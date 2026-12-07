# Todo

Todo is a local task planner. It uses Laravel for Rust, React with Inertia, PostgreSQL, and the [Yopem UI design system](https://ui.yopem.com/llms.txt). The app's styles use StyleX; Yopem supplies the base stylesheet for its reset and StyleX output.

## Run locally

Install Rust, Node.js, npm, and Podman. Create the database container once:

```sh
podman volume create todo-workspace-postgres
podman run -d --name todo-workspace-postgres \
  --publish 127.0.0.1:35432:5432 \
  --volume todo-workspace-postgres:/var/lib/postgresql/data \
  --env POSTGRES_USER=todo --env POSTGRES_PASSWORD=todo --env POSTGRES_DB=todo \
  docker.io/library/postgres:17
```

On later runs, use `podman start todo-workspace-postgres` if the container is stopped. Wait for `podman exec todo-workspace-postgres pg_isready -U todo -d todo` to succeed. Then run:

```sh
cp -n .env.example .env
cargo run -- key:generate      # Skip if .env already has an APP_KEY.
npm ci
npm run build:ssr
cargo run -- migrate
cargo run -- serve
```

In a second terminal, run `npm run ssr` to render public pages on the server. This includes workspace pages when sign-in is off. When sign-in is on, workspace pages render in the browser.

Open <http://127.0.0.1:8000> and create a workspace. `vp run dev` and `cargo run -- serve` both read `APP_PORT` from `.env`. If you change `APP_PORT`, set `APP_URL` to the same port. Keep the app and database on loopback for local development.

New databases use NIDs for users and planner records from the first migration. If your development database used the old migration history, stop the app and workers and run `cargo run -- migrate:fresh`. This deletes all data in the configured database. Do not run it against a database you want to keep.

## Sign in with Yopem Accounts

Leave `AUTH_MODE` unset or set it to `false` for anonymous use. Only the exact value `true` requires sign-in. In anonymous mode, anyone who can reach Todo can read and change all workspaces. Keep this mode on a trusted network.

For sign-in, use an existing Todo registration or register a confidential client for this app and environment with [Yopem Accounts](https://github.com/yopem/accounts/tree/main/integrations). Set these server variables:

- `AUTH_MODE=true`
- `TINYAUTH_APPURL=https://accounts.yopem.com`, or the issuer for this environment.
- `TINYAUTH_OIDC_CLIENTS_TODO_CLIENTID` and `TINYAUTH_OIDC_CLIENTS_TODO_CLIENTSECRET` from the registration. Keep the secret out of source code, browser configuration, and logs.
- `TINYAUTH_OIDC_REDIRECTURI` to the exact URL registered for Todo, such as `https://todo.yopem.com/auth/callback`. Use HTTPS in production. For local development, use a registered loopback callback, such as `http://localhost:8000/auth/callback`, and use the same origin in `APP_URL`. Configure the reverse proxy to omit query strings from access logs for the callback path.

Run migrations before you enable sign-in. Use a server-side session store. If you run more than one instance, use a shared database or Redis session store. When signed-out users open Todo, it sends them to Yopem Accounts. Users can reuse their Yopem Accounts session. Yopem Accounts can still ask for consent. **Sign out** ends only the Todo session and opens a confirmation page. Select **Open Todo** to start sign-in again.

At first sign-in, Todo creates a **Personal** workspace and opens **Today**. Use **Workspaces** to switch workspaces or create another one. A workspace owner can add a user in **Members** by verified email. Todo identifies each account by its issuer and subject, not its email. For an existing local account, have an operator verify the pairwise subject for this Todo registration and map it to the intended `users.id` in `oidc_identities` before sign-in. Do not link accounts only by matching email. This keeps the existing user's workspace access.

A workspace created in anonymous mode has no owner. To give an account access after you enable sign-in, have an operator add an `owner` row to `workspace_members`. Confirm both IDs before you assign ownership.

## Run with Docker Compose

Use Docker with Compose v2.22 or later. Use a separate checkout and `.env` file for each deployment. Copy `.env.example` to `.env` if the file does not exist. Then set these values:

| Setting | Development | Production |
| --- | --- | --- |
| `APP_ENV` | `local` | `production` |
| `APP_DEBUG` | `true` | `false` |
| `APP_PORT` | `8000` (default) | `8000` (default), or a free port |
| `APP_URL` | `http://127.0.0.1:8000` (use your `APP_PORT`) | Your public HTTPS origin |
| `POSTGRES_PASSWORD` | A local password | A unique password from `openssl rand -hex 32` |

Use only letters and digits in `POSTGRES_PASSWORD` so it works in the database URL. Compose sets `DATABASE_URL` for its own PostgreSQL service. Do not store or commit `.env` in Git. Build the image. Then print a new key and put it in `APP_KEY` in `.env`:

```sh
docker compose build app
docker compose run --rm --no-deps app key:generate --show
```

Keep the key and database password when you update the deployment. Start the services:

```sh
docker compose up -d --wait
```

Compose runs migrations before the app starts. Only the HTTP port is available on the host, and only on loopback. In production, put an HTTPS reverse proxy on the same host and forward requests to `127.0.0.1:APP_PORT`. Set `SESSION_SECURE_COOKIE=true` when you serve the app over HTTPS. To protect private workspaces, [set up sign-in](#sign-in-with-yopem-accounts) before you make Todo public. Keep PostgreSQL and the SSR server off the public network.

For development, run `docker compose up --watch` instead of detached mode to rebuild when source files change. This rebuilds the app; it does not use Vite hot reload. For a production update, back up PostgreSQL, then run `docker compose up -d --build --wait`. `docker compose down` stops the deployment but keeps the database. Do not use `down -v` unless you want to delete its data.

## Use the workspace

- Capture unassigned tasks in **Inbox**. Use **Today** for due and overdue tasks and **Upcoming** for planning ahead.
- Add projects and sections. Switch a project between **List**, **Board**, and **Calendar** without moving its tasks. Bookmark a workspace URL to return to its view, layout, and calendar position. Use Back and Forward to move between views.
- Add dates, optional times and durations, priorities, labels, and subtasks from the task editor. Saving a subtask returns to its parent task. Set **Repeat** on a dated top-level task to repeat daily, weekly, or monthly. Completing it creates the next task from its due date. The next task keeps its details and labels but does not copy subtasks.
- On phones, the calendar opens in **3 days**. Switch to **Week** or **Month** for a longer range. Use **Jump to date** to go to a date. Drag a task to another day to change its date. In **Week** and **3 days**, drag a timed task up or down to change its start time, or drag its lower edge to change its duration. The task editor also supports these changes with a keyboard or touch.
- Search task names and descriptions. Use label views, **Priority 1**, or **No date** to narrow the list. Reopen tasks from **Completed**.
- Set a task, project, section, or label to **Draft** to keep it out of the planner. Open **Drafts** to edit it. Set it to **Active** to show it in the planner.
- To remove an item, select **Move to trash**. Open **Trash** to restore it or delete it permanently. Read the deletion notice before you confirm.

Open `/workspaces/<id>/calendar.ics` to download open dated tasks. The feed is read-only. When sign-in is on, the feed requires a workspace member's session and calendar clients without a Todo session cannot subscribe. Times use the calendar client's local time zone.

Select **Add filter** to save a query in this browser. A saved filter URL works only in the browser that stores the filter. Separate terms with spaces to require every term. For example, `"release plan" priority:p1 due:overdue` finds open overdue priority-one tasks with that phrase. Queries also support `due:today|upcoming|none`, `project:inbox` or `project:<id>`, `label:<id>`, and `is:open|completed`.

Set **Reminder (minutes before start)** on a timed task to show an in-app reminder. Dismissals apply to the current account and workspace in this browser. Reminders do not appear when the app is closed.

### Send task reminders by email

With sign-in and email delivery enabled, save a date, time, and one or more reminder offsets on a task. Reopen the task and select **Email me task reminders**. This choice applies only to your verified account email. Other members must opt in for themselves. Select **Turn off email reminders** to stop. To change the saved time zone, turn email reminders off, then enable them from a browser set to the new time zone.

Email uses the time zone saved at opt-in. Later changes to the task date, time, and offsets use that same zone. PostgreSQL resolves a repeated clock time to the later instant and moves a clock time in a daylight-saving gap forward by the size of the gap. The next task in a repeating series does not inherit email opt-in. In-app reminders still use the browser's local time.

Operator setup:

1. Apply database migrations. Enable account sign-in (`AUTH_MODE=true`).
2. Install a sendmail-compatible mail transfer agent or relay client. Put its `sendmail` command on the scheduler's `PATH`. Set `MAIL_MAILER=sendmail` and set `MAIL_FROM_ADDRESS` to a sender the relay permits. Configure relay credentials and delivery policy outside Todo.
3. Set `QUEUE_CONNECTION=database`. Run `./todo queue:work` under a process supervisor. Use the same environment and database for the web app, worker, and scheduler. From the deployed app directory, run the compiled binary with `schedule:run` once per minute. For example:

   ```cron
   PATH=/usr/local/bin:/usr/bin:/usr/sbin:/bin:/sbin
   * * * * * cd /srv/todo && ./todo schedule:run >> /var/log/todo-schedule.log 2>&1
   ```

   The browser can be closed. The scheduler queues a scan; the worker checks for due reminders and hands mail to the relay. Monitor scheduler, worker, and relay logs.

Each scan takes up to 10 unclaimed reminders due in the past 24 hours, but not before opt-in. It skips completed and hidden tasks and subscriptions removed with workspace access. Todo commits a database claim before it hands mail to `sendmail`. Each task, account, local date and time, and offset gets at most one application attempt. A crash, timeout, or error after the claim can lose the message; Todo does not retry it. Turning email off cannot recall mail already given to the relay. A successful handoff does not guarantee inbox delivery or prevent duplicates inside the mail system.

## Sync a calendar

An operator can sync one workspace with one dedicated CalDAV calendar. Set `WORKSPACE_ID` to the ID in the workspace URL. Use the direct collection URL with a trailing slash, not a discovery URL. Use HTTPS except for local tests on a loopback IP. Do not share the collection with another workspace or database copy.

```bash
read -rsp 'CalDAV password: ' TODO_CALDAV_PASSWORD; printf '\n'
export TODO_CALDAV_PASSWORD
cargo run -- calendar:sync "$WORKSPACE_ID" 'https://dav.example.net/user/todo/' 'operator'
unset TODO_CALDAV_PASSWORD
```

Run the command again to sync changes. It imports and exports the title, description, date, time, and duration of supported single events. It supports all-day and floating-time events, not recurring events or events that specify a time zone or UTC. It does not sync reminders or task completion. The command does not save the password.

The command does not delete data on either side. If both sides changed, or if a mapped task or event is missing, it reports a conflict rather than overwriting the remaining data. A conflict returns exit code `2`; other errors return `1`. Some independent changes can succeed before an error. Match the two sides or restore the missing item before you run the command again. Do not remove mappings to clear conflicts. If a sync process stops unexpectedly, an operator must verify that no request remains active before clearing that workspace's `running` flag in `calendar_sync_connections`.

## Checks

Use a separate database for tests. The test harness can reset its database.

```sh
podman exec todo-workspace-postgres createdb -U todo todo_test
DATABASE_URL=postgres://todo:todo@127.0.0.1:35432/todo_test \
  cargo test --test workspace --test workspace-access --test workspace-isolation -- --test-threads=1
cargo fmt --check
cargo clippy --all-targets
cargo test --test calendar-event --test calendar-transport
npm run check
npm run types:check
npm run build:ssr
```

## Search and sharing

`/robots.txt` asks crawlers not to crawl `/api/`. The workspace, calendar subscription, and sign-out confirmation use `noindex`. These rules do not control access. Keep the Todo server on loopback or behind access controls.

## License

[MIT](LICENSE.md)
