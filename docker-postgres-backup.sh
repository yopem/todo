#!/bin/bash
set -euo pipefail
umask 077
export LC_ALL=C
backup_dir=/var/lib/postgresql/data/backups

fail() {
    printf '%s\n' "$1" >&2
    exit 1
}

case ${1:-} in
    schedule)
        if [[ $EUID == 0 ]]; then
            install -d -m 700 -o postgres -g postgres "$backup_dir"
            exec gosu postgres "$0" schedule
        fi
        trap 'exit 0' TERM INT
        while true; do
            "$0" once || printf '%s\n' 'Scheduled PostgreSQL backup failed.' >&2
            sleep 86400 &
            wait "$!"
        done
        ;;
    once) ;;
    *) fail 'Use schedule or once.' ;;
esac

[[ $EUID != 0 ]] || fail 'Run the backup as postgres.'
cd "$backup_dir"
exec 9>.lock
flock -n 9 || fail 'Another backup is running.'

partial=.todo-backup.partial
rm -f -- "$partial"
archive=todo-$(date -u +%Y%m%dT%H%M%SZ).dump
[[ ! -e $archive && ! -L $archive ]] || fail 'Backup archive already exists.'
trap 'rm -f -- "$partial"' EXIT

pg_dump --format=custom --no-password --lock-wait-timeout=60s --file="$partial" >/dev/null 2>&1 \
    || fail 'PostgreSQL dump failed. Check the connection, permissions, and backup volume.'
ln -T -- "$partial" "$archive" || fail 'Could not publish the PostgreSQL backup.'

shopt -s nullglob
archives=()
for file in todo-*.dump; do
    if [[ $file =~ ^todo-[0-9]{8}T[0-9]{6}Z\.dump$ && -f $file && ! -L $file ]]; then
        archives+=("$file")
    fi
done
for ((i = 0; i < ${#archives[@]} - 7; i++)); do
    rm -- "${archives[i]}" || fail 'Backup saved, but retention failed.'
done
printf '%s\n' 'PostgreSQL backup saved.'
