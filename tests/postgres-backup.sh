#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname -- "$0")/.."
image=docker.io/library/postgres:17
mkdir -p docs
fixture=$(mktemp -d "$PWD/docs/postgres-backup.XXXXXX")
source_db= backup= restore_db=
cleanup() {
    for container in "$backup" "$restore_db" "$source_db"; do
        if [[ -n $container ]]; then podman rm -fv "$container" >/dev/null; fi
    done
    rm -rf -- "$fixture"
}
trap cleanup EXIT
trap 'printf "Backup test failed at line %s\n" "$LINENO" >&2' ERR

export POSTGRES_PASSWORD PGPASSWORD
POSTGRES_PASSWORD=$(openssl rand -hex 24)
PGPASSWORD=$POSTGRES_PASSWORD
chmod 755 "$fixture"
printf '%s\n' '#!/bin/bash' 'printf "%s\n" "${FIXTURE_STAMP:?}"' > "$fixture/date"
printf '%s\n' '#!/bin/bash' \
    'printf "%s\n" "$@" > /var/lib/postgresql/data/backups/fixture-argv' \
    'exec /usr/lib/postgresql/17/bin/pg_dump "$@"' > "$fixture/pg_dump"
chmod 755 "$fixture/date" "$fixture/pg_dump"

source_db=$(podman run -d --pull=never -p 127.0.0.1::5432 --env POSTGRES_PASSWORD \
    --env POSTGRES_INITDB_ARGS=--auth-host=scram-sha-256 "$image")
podman port "$source_db" 5432/tcp
for _ in {1..100}; do
    if podman exec "$source_db" pg_isready -h 127.0.0.1 -U postgres -q; then break; fi
    sleep 0.2
done
podman exec -i "$source_db" psql -X -v ON_ERROR_STOP=1 -U postgres <<'SQL'
CREATE TABLE backup_fixture (id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY, title text NOT NULL);
INSERT INTO backup_fixture (title) VALUES ('first task'), ('second task');
SQL

backup=$(podman run -d --pull=never --init --network "container:$source_db" \
    --env PGPASSWORD --env PGHOST=127.0.0.1 --env PGUSER=postgres --env PGDATABASE=postgres \
    --env FIXTURE_STAMP=20300101T000009Z --env PATH=/fixture:/usr/local/bin:/usr/bin:/bin:/usr/lib/postgresql/17/bin \
    --volume "$fixture:/fixture:ro" --volume "$PWD/docker-postgres-backup.sh:/usr/local/bin/todo-postgres-backup:ro" \
    --entrypoint /usr/local/bin/todo-postgres-backup "$image" schedule)
archive_dir=/var/lib/postgresql/data/backups
archive=$archive_dir/todo-20300101T000009Z.dump
for _ in {1..100}; do
    if podman exec --user postgres "$backup" test -s "$archive"; then break; fi
    sleep 0.2
done
[[ $(podman exec --user postgres "$backup" stat -c '%a' "$archive_dir" "$archive") == $'700\n600' ]]
podman exec --user postgres "$backup" pg_restore --list "$archive" >/dev/null
logs=$(podman logs "$backup" 2>&1)
[[ $logs == *'PostgreSQL backup saved.'* && $logs != *"$POSTGRES_PASSWORD"* ]]
argv=$(podman exec --user postgres "$backup" cat "$archive_dir/fixture-argv")
[[ -n $argv && $argv != *"$POSTGRES_PASSWORD"* && $argv != *postgresql://* ]]
printf '%s\n' 'PASS: scheduler, custom archive, private modes, and credentials absent from output and argv'

in_backup() { podman exec --user postgres "$backup" bash -ec "$1" bash "$archive_dir"; }
in_backup 'cd "$1"; for second in {01..08}; do printf "%s\n" "$second" > "todo-20300101T0000${second}Z.dump"; done; printf "keep\n" > todo-not-managed.dump'
checksums() { in_backup 'cd "$1"; sha256sum -- *.dump'; }
before=$(checksums)
expect_failure() {
    local expected=$1 output
    shift
    if output=$(podman exec --user postgres "$@" "$backup" /usr/local/bin/todo-postgres-backup once 2>&1); then
        printf '%s\n' 'Unexpected backup success' >&2
        return 1
    fi
    [[ $output == *"$expected"* && $output != *"$POSTGRES_PASSWORD"* ]]
    [[ $(checksums) == "$before" ]]
    in_backup 'test ! -e "$1/.todo-backup.partial"'
}
PGPASSWORD=invalid-fixture-password expect_failure 'PostgreSQL dump failed' --env PGPASSWORD --env FIXTURE_STAMP=20300101T000010Z
expect_failure 'Backup archive already exists'
printf '%s\n' 'PASS: failed dump and name collision published nothing, changed no archive, and pruned nothing'

podman exec --detach --user postgres "$backup" bash -ec 'cd "$1"; flock .lock bash -c "touch fixture-locked; while [[ -e fixture-locked ]]; do sleep 0.2; done"' bash "$archive_dir"
for _ in {1..100}; do
    if in_backup 'test -f "$1/fixture-locked"'; then break; fi
    sleep 0.2
done
expect_failure 'Another backup is running'
in_backup 'rm "$1/fixture-locked"'
podman exec --user postgres "$backup" flock "$archive_dir/.lock" true
podman exec --user postgres --env FIXTURE_STAMP=20300101T000010Z "$backup" /usr/local/bin/todo-postgres-backup once
expected=$(printf 'todo-20300101T0000%sZ.dump\n' {04..10}; printf '%s\n' todo-not-managed.dump)
[[ $(in_backup 'cd "$1"; LC_ALL=C printf "%s\n" todo-*.dump') == "$expected" ]]
[[ $(in_backup 'cd "$1"; read -r line < todo-not-managed.dump; printf "%s\n" "$line"') == keep ]]
printf '%s\n' 'PASS: overlap rejected; retention kept newest seven archives and preserved unrelated file'

restore_db=$(podman run -d --pull=never --network none --env POSTGRES_HOST_AUTH_METHOD=trust "$image")
for _ in {1..100}; do
    if podman exec "$restore_db" pg_isready -h 127.0.0.1 -U postgres -q; then break; fi
    sleep 0.2
done
podman exec "$restore_db" createdb -U postgres todo_restore
podman exec --user postgres "$backup" cat "$archive" | podman exec -i "$restore_db" \
    pg_restore --no-password --single-transaction --no-owner --no-acl -U postgres -d todo_restore
sql() { podman exec "$1" psql -XAtq -v ON_ERROR_STOP=1 -U postgres -d "$2" -c "$3"; }
query="SELECT string_agg(id || ':' || title, ',' ORDER BY id) FROM backup_fixture;"
[[ $(sql "$restore_db" todo_restore "$query") == '1:first task,2:second task' ]]
[[ $(sql "$restore_db" todo_restore "SELECT count(*) FROM pg_constraint WHERE conrelid='backup_fixture'::regclass AND contype='p';") == 1 ]]
[[ $(sql "$restore_db" todo_restore "INSERT INTO backup_fixture (title) VALUES ('restore only') RETURNING id;") == 3 ]]
[[ $(sql "$source_db" postgres "$query") == '1:first task,2:second task' ]]
printf '%s\n' 'PASS: network-isolated restore preserved rows, primary key, and identity sequence; source unchanged'
