#!/usr/bin/env bash
set -euo pipefail

binary=$(realpath "${1:?Pass path to built Todo binary}")
fixture=$(mktemp -d)
pid=
pg_started=
first_sync=
proxy_pid=
cleanup() {
    if [[ -n "$proxy_pid" ]]; then kill "$proxy_pid" 2>/dev/null || true; wait "$proxy_pid" 2>/dev/null || true; fi
    if [[ -n "$pid" ]]; then kill -CONT "$pid" 2>/dev/null || true; kill "$pid" 2>/dev/null || true; wait "$pid" 2>/dev/null || true; fi
    if [[ -n "$first_sync" ]]; then wait "$first_sync" 2>/dev/null || true; fi
    if [[ -n "$pg_started" ]]; then pg_ctl -D "$fixture/db" -m immediate -w stop >/dev/null; fi
    rm -rf -- "$fixture"
}
trap cleanup EXIT
cd "$fixture"
ports=$(python3 -c 'import socket; a, b = socket.socket(), socket.socket(); a.bind(("127.0.0.1", 0)); b.bind(("127.0.0.1", 0)); print(a.getsockname()[1], b.getsockname()[1])')
read -r pg_port dav_port <<< "$ports"
initdb -D "$fixture/db" -U fixture -A trust --no-locale >/dev/null
pg_ctl -D "$fixture/db" -l "$fixture/postgres.log" -o "-h 127.0.0.1 -p $pg_port -k $fixture" -w start >/dev/null
pg_started=1
unset PGHOST PGPORT PGDATABASE PGSERVICE PGSERVICEFILE
export DATABASE_URL="postgres://fixture@127.0.0.1:$pg_port/postgres"
export DB_CONNECTION=postgres DB_WRITE_URL="$DATABASE_URL" DB_READ_URL="$DATABASE_URL"
export APP_ENV=testing APP_DEBUG=false OTEL_SDK_DISABLED=true
export TODO_CALDAV_PASSWORD='calendar-fixture-secret'
printf '%s\n' "owner:$TODO_CALDAV_PASSWORD" > users
printf '%s\n' '[server]' "hosts = 127.0.0.1:$dav_port" '[auth]' 'type = htpasswd' \
    "htpasswd_filename = $fixture/users" 'htpasswd_encryption = plain' '[rights]' 'type = owner_only' \
    '[storage]' "filesystem_folder = $fixture/storage" > radicale.conf
if [[ -z "${RADICALE_BIN:-}" ]]; then
    uv venv --python python3 venv
    uv pip install --python venv/bin/python 'Radicale==3.5.6'
    RADICALE_BIN="$fixture/venv/bin/radicale"
fi
"$RADICALE_BIN" --version
"$RADICALE_BIN" --config radicale.conf > radicale.log 2>&1 &
pid=$!
base="http://127.0.0.1:$dav_port"
calendar="$base/owner/reconcile/"
dav() { curl --silent --show-error --noproxy '*' -u "owner:$TODO_CALDAV_PASSWORD" "$@"; }
for _ in {1..50}; do
    kill -0 "$pid"
    if dav -f -X PROPFIND -H 'Depth: 0' "$base/owner/" -o /dev/null 2>/dev/null; then break; fi
    sleep 0.1
done
[[ $(dav -o /dev/null -w '%{http_code}' -X MKCALENDAR "$calendar") == 201 ]]
"$binary" migrate --force
sql() { psql "$DATABASE_URL" -XAtq -v ON_ERROR_STOP=1 "$@"; }
assert_sql() { local value; value=$(sql -c "$1"); if [[ "$value" != "$2" ]]; then printf 'Unexpected SQL result: %s != %s\n' "$value" "$2" >&2; exit 1; fi; }
sql <<'SQL'
INSERT INTO workspaces (id, name, created_at, updated_at) VALUES ('fixtureXworkspaceXone','Local',now(),now()), ('fixtureXworkspaceXtwo','Other',now(),now());
INSERT INTO projects (id,workspace_id,name,color) VALUES ('fixtureXprojectXprima','fixtureXworkspaceXone','Project','blue');
INSERT INTO sections (id,workspace_id,project_id,name) VALUES ('fixtureXsectionXprima','fixtureXworkspaceXone','fixtureXprojectXprima','Section');
INSERT INTO labels (id,workspace_id,name,color) VALUES ('fixtureXlabelXprimary','fixtureXworkspaceXone','Label','red');
INSERT INTO tasks (id,workspace_id,title,priority,completed,project_id,section_id,parent_id,due_date,due_time,reminder_offsets,recurrence)
VALUES ('fixtureXtaskXparentXX','fixtureXworkspaceXone','Parent',4,false,'fixtureXprojectXprima','fixtureXsectionXprima',NULL,NULL,NULL,'[]',NULL),
       ('fixtureXtaskXmappedXX','fixtureXworkspaceXone','Local title',2,true,'fixtureXprojectXprima','fixtureXsectionXprima','fixtureXtaskXparentXX','2030-01-01','09:00','[30, 0]',NULL),
       ('fixtureXtaskXrecurrin','fixtureXworkspaceXone','Recurring',4,false,NULL,NULL,NULL,'2030-01-01',NULL,'[]','daily'),
       ('fixtureXtaskXprivateX','fixtureXworkspaceXtwo','Private',4,false,NULL,NULL,NULL,'2030-01-01',NULL,'[]',NULL);
INSERT INTO label_task (workspace_id,label_id,task_id) VALUES ('fixtureXworkspaceXone','fixtureXlabelXprimary','fixtureXtaskXmappedXX');
SQL
sync() {
    local expected=$1 code=0
    "$binary" calendar:sync "${2:-fixtureXworkspaceXone}" "$calendar" owner > command.log 2>&1 || code=$?
    if [[ $code != "$expected" ]]; then printf 'Unexpected sync exit: %s != %s\n' "$code" "$expected" >&2; head -20 command.log >&2; exit 1; fi
    if grep -Fq -- "$TODO_CALDAV_PASSWORD" command.log; then printf 'Calendar password appeared in command output\n' >&2; exit 1; fi
}
put() {
    local member=$1 uid=$2 summary=$3 extra=${4:-} start=${5:-'DTSTART:20300101T090000'} code
    code=$(printf 'BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Fixture//EN\r\nBEGIN:VEVENT\r\nUID:%s\r\nDTSTAMP:20300101T090000Z\r\n%s\r\nSUMMARY:%s\r\n%sEND:VEVENT\r\nEND:VCALENDAR\r\n' \
        "$uid" "$start" "$summary" "$extra" | dav -o /dev/null -w '%{http_code}' -X PUT -H 'Content-Type: text/calendar' --data-binary @- "$calendar$member")
    [[ $code == 201 || $code == 204 ]]
}
body() {
    dav -f "$calendar$1" | python3 -c 'import re, sys; sys.stdout.buffer.write(re.sub(rb"\r\n[ \t]", b"", sys.stdin.buffer.read()).replace(b"\r", b""))'
}
put imported.ics remote-id 'Remote new'
put recurring.ics unsupported-id 'Unsupported' $'RRULE:FREQ=DAILY\r\n'
unsupported=$(body recurring.ics)
sync 0
href=$(sql -c "SELECT href FROM calendar_sync_events WHERE workspace_id='fixtureXworkspaceXone' AND task_id='fixtureXtaskXmappedXX'")
member=${href##*/}
uid=$(sql -c "SELECT uid FROM calendar_sync_events WHERE workspace_id='fixtureXworkspaceXone' AND task_id='fixtureXtaskXmappedXX'")
[[ -n $member && -n $uid ]]
[[ $(body "$member") == *'SUMMARY:Local title'* ]]
[[ $(body recurring.ics) == "$unsupported" ]]
assert_sql 'SELECT count(*) FROM calendar_sync_events' 2
assert_sql "SELECT count(*) FROM tasks WHERE workspace_id='fixtureXworkspaceXone' AND title='Remote new'" 1
sync 0
assert_sql "SELECT count(*) FROM tasks WHERE workspace_id='fixtureXworkspaceXone' AND title='Remote new'" 1
sync 1 fixtureXworkspaceXtwo
assert_sql 'SELECT count(*) FROM calendar_sync_connections' 1
printf '%s\n' 'PASS: first run, idempotence, unsupported events, workspace isolation'

sql -c "UPDATE tasks SET status='draft' WHERE id='fixtureXtaskXparentXX'"
put "$member" "$uid" 'Remote edit'
sync 2
assert_sql "SELECT title FROM tasks WHERE id='fixtureXtaskXmappedXX'" 'Local title'
[[ $(body "$member") == *'SUMMARY:Remote edit'* ]]
sql -c "UPDATE tasks SET status='active' WHERE id='fixtureXtaskXparentXX'"
sync 0
assert_sql "SELECT concat_ws(',',title,completed,priority,project_id,section_id,parent_id,reminder_offsets) FROM tasks WHERE id='fixtureXtaskXmappedXX'" 'Remote edit,t,2,fixtureXprojectXprima,fixtureXsectionXprima,fixtureXtaskXparentXX,[30, 0]'
assert_sql "SELECT label_id FROM label_task WHERE workspace_id='fixtureXworkspaceXone' AND task_id='fixtureXtaskXmappedXX'" 'fixtureXlabelXprimary'
put "$member" "$uid" 'All day' '' 'DTSTART;VALUE=DATE:20300101'
sync 2
grep -Fq 'requires a timed event' command.log
assert_sql "SELECT concat_ws(',',due_time,reminder_offsets) FROM tasks WHERE id='fixtureXtaskXmappedXX'" '09:00,[30, 0]'
put "$member" "$uid" 'Remote edit'
sql -c "UPDATE tasks SET title='Local edit' WHERE id='fixtureXtaskXmappedXX'"
sync 0
[[ $(body "$member") == *'SUMMARY:Local edit'* ]]
[[ $(body "$member") == *"UID:$uid"* ]]
sql -c "UPDATE tasks SET title='Same edit' WHERE id='fixtureXtaskXmappedXX'"
put "$member" "$uid" 'Same edit'
sync 0
sql -c "UPDATE tasks SET title='Local divergence' WHERE id='fixtureXtaskXmappedXX'"
put "$member" "$uid" 'Remote divergence'
sync 2
assert_sql "SELECT title FROM tasks WHERE id='fixtureXtaskXmappedXX'" 'Local divergence'
[[ $(body "$member") == *'SUMMARY:Remote divergence'* ]]
printf '%s\n' 'PASS: pulls retain Todo metadata, pushes retain identity, divergent edits retain both versions'

# Reproduce the durable state left by a create whose response did not arrive.
sql -c "UPDATE calendar_sync_events SET pending=accepted, accepted=NULL WHERE task_id='fixtureXtaskXmappedXX'"
sync 2
grep -Fq 'pending write not confirmed' command.log
assert_sql "SELECT count(*) FROM calendar_sync_events WHERE task_id='fixtureXtaskXmappedXX' AND accepted IS NULL AND pending IS NOT NULL" 1
sql -c "UPDATE tasks SET title='Same edit' WHERE id='fixtureXtaskXmappedXX'"
put "$member" "$uid" 'Same edit'
sync 0
assert_sql "SELECT count(*) FROM calendar_sync_events WHERE task_id='fixtureXtaskXmappedXX' AND accepted IS NOT NULL AND pending IS NULL" 1
sql -c "UPDATE calendar_sync_events SET pending=accepted, accepted=NULL WHERE task_id='fixtureXtaskXmappedXX'"
[[ $(dav -o /dev/null -w '%{http_code}' -X DELETE "$calendar$member") == 200 || $(dav -o /dev/null -w '%{http_code}' "$calendar$member") == 404 ]]
sync 2
[[ $(dav -o /dev/null -w '%{http_code}' "$calendar$member") == 404 ]]
assert_sql "SELECT count(*) FROM tasks WHERE id='fixtureXtaskXmappedXX'" 1
put moved.ics "$uid" 'Moved'
sync 2
assert_sql "SELECT count(*) FROM tasks WHERE title='Moved'" 0
sql -c "DELETE FROM tasks WHERE title='Remote new'"
sync 2
[[ $(body imported.ics) == *'SUMMARY:Remote new'* ]]
printf '%s\n' 'PASS: uncertain create, missing and moved resources, both deletion directions'

kill -STOP "$pid"
"$binary" calendar:sync fixtureXworkspaceXone "$calendar" owner > first-sync.log 2>&1 &
first_sync=$!
for _ in {1..50}; do
    kill -0 "$first_sync"
    if [[ $(sql -c "SELECT running FROM calendar_sync_connections WHERE workspace_id='fixtureXworkspaceXone'") == t ]]; then break; fi
    sleep 0.1
done
assert_sql "SELECT running FROM calendar_sync_connections WHERE workspace_id='fixtureXworkspaceXone'" t
sql -c "SET lock_timeout='1s'; UPDATE tasks SET title=title WHERE id='fixtureXtaskXmappedXX'"
sync 1
grep -Fq 'already running' command.log
kill -CONT "$pid"
code=0
wait "$first_sync" || code=$?
first_sync=
[[ $code == 2 ]]
assert_sql "SELECT running FROM calendar_sync_connections WHERE workspace_id='fixtureXworkspaceXone'" f
printf '%s\n' 'PASS: concurrent sync refused; HTTP does not hold a task lock'

[[ $(dav -o /dev/null -w '%{http_code}' -X MKCALENDAR "$base/owner/lost-response/") == 201 ]]
python3 - "$dav_port" > proxy.port 2> proxy.log <<'PY' &
import http.client
import sys
from contextlib import closing
from http.server import BaseHTTPRequestHandler, HTTPServer

class Proxy(BaseHTTPRequestHandler):
    drop_create = True

    def relay(self):
        self.log_message("forwarding %s", self.command)
        upstream = http.client.HTTPConnection("127.0.0.1", int(sys.argv[1]), timeout=5)
        with closing(upstream):
            body = self.rfile.read(int(self.headers.get("Content-Length", "0")))
            upstream.request(self.command, self.path, body or None, dict(self.headers))
            response = upstream.getresponse()
            body = response.read()
            if self.command == "PUT" and response.status == 201 and Proxy.drop_create:
                Proxy.drop_create = False
                return
            self.send_response(response.status)
            for name, value in response.getheaders():
                if name.lower() not in ("connection", "server", "date", "transfer-encoding", "content-length"):
                    self.send_header(name, value)
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

    do_PROPFIND = do_PUT = do_GET = relay

server = HTTPServer(("127.0.0.1", 0), Proxy)
print(server.server_port, flush=True)
server.serve_forever()
PY
proxy_pid=$!
for _ in {1..200}; do
    if [[ -s proxy.port ]] || ! kill -0 "$proxy_pid" 2>/dev/null; then break; fi
    sleep 0.1
done
if ! read -r proxy_port < proxy.port; then
    printf 'The CalDAV test proxy did not start.\n' >&2
    tail -10 proxy.log >&2
    exit 1
fi
calendar="http://127.0.0.1:$proxy_port/owner/lost-response/"
sync 1 fixtureXworkspaceXtwo
assert_sql "SELECT count(*) FROM calendar_sync_events WHERE task_id='fixtureXtaskXprivateX' AND accepted IS NULL AND pending IS NOT NULL" 1
lost_href=$(sql -c "SELECT href FROM calendar_sync_events WHERE task_id='fixtureXtaskXprivateX'")
[[ $(body "${lost_href##*/}") == *'SUMMARY:Private'* ]]
sync 0 fixtureXworkspaceXtwo
assert_sql "SELECT count(*) FROM calendar_sync_events WHERE workspace_id='fixtureXworkspaceXtwo' AND accepted IS NOT NULL AND pending IS NULL" 1
assert_sql "SELECT count(*) FROM tasks WHERE workspace_id='fixtureXworkspaceXtwo'" 1
[[ $(grep -c 'forwarding PUT' proxy.log) == 1 ]]
printf '%s\n' 'PASS: lost HTTP response recovered from actual remote content without a second PUT'
