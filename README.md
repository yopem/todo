# Yopem Todo

Plan tasks in a self-hosted workspace. Capture ideas in Inbox, organize
projects, and see what is due today or coming up next.

![Yopem Todo preview](./preview.png)

## Features

### Project views

Switch between a list, board, and calendar without moving tasks.

### Recurring tasks

Set a daily, weekly, or monthly schedule. Complete a task to create its
next occurrence.

### Calendar sync

Download a read-only calendar or sync supported events with a CalDAV
server.

## Tech Stack

- **Backend**: Laravel for Rust 0.4
- **Frontend**: Inertia.js v3, React, and TypeScript
- **UI**: Yopem UI and StyleX
- **Database**: PostgreSQL
- **Authentication**: Optional Yopem Accounts sign-in via TinyAuth OIDC
- **Build tools**: Cargo, Vite Plus, and pnpm

## Prerequisites

### For Local Development

- Git and the Rust toolchain in `rust-toolchain.toml`
- [Vite Plus](https://viteplus.dev/) and the Node.js and pnpm versions in `package.json`
- Podman for the local PostgreSQL container

### For Docker Setup

- Docker Engine with Docker Compose

## Installation

### Local Development Setup

```sh
git clone https://github.com/yopem/todo.git
cd todo
```

Install Rust, [Vite+](https://viteplus.dev/), and Podman. Vite+ sets up Node.js and pnpm. Create the database container once:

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
vp install --frozen-lockfile
pnpm exec lefthook install
vp run build:ssr
cargo run -- migrate
cargo run -- serve
```

In a second terminal, run `vp run ssr` to render public pages on the server. This includes workspace pages when sign-in is off. When sign-in is on, workspace pages render in the browser.

Open <http://127.0.0.1:8000> and create a workspace. `vp run dev` and `cargo run -- serve` both read `APP_PORT` from `.env`. If you change `APP_PORT`, set `APP_URL` to the same port. Keep the app and database on loopback for local development.

New databases use NIDs for users and planner records from the first migration. If your development database used the old migration history, stop the app and workers and run `cargo run -- migrate:fresh`. This deletes all data in the configured database. Do not run it against a database you want to keep.

### Docker Setup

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

Keep the key and database password when you update the deployment. Confirm the target database before you apply migrations. Then start the app:

```sh
docker compose up -d --wait db
docker compose run --rm --no-deps app migrate --force
docker compose up -d --wait app
```

The app does not run migrations at startup. Only the HTTP port is available on the host, and only on loopback. In production, put an HTTPS reverse proxy on the same host and forward requests to `127.0.0.1:APP_PORT`. Set `SESSION_SECURE_COOKIE=true` when you serve the app over HTTPS. To protect private workspaces, [set up sign-in](#sign-in-with-accounts) before you make Todo public. Keep PostgreSQL and the SSR server off the public network.

At the reverse proxy, redirect HTTP to HTTPS. Check HTTPS on every subdomain before you enable HSTS with `includeSubDomains`. Set per-client request limits, with lower limits on `/auth/login` and `/auth/callback`. Return `429` and `Retry-After` when a client exceeds a limit. Do not trust client-supplied forwarding headers. Monitor `/up` for liveness and `/ready` for database readiness. Compose also checks the private SSR service. Set alerts for sustained application errors, slow responses, sign-in failures, and database saturation.

For development, run `docker compose up --watch` instead of detached mode to rebuild when source files change. This rebuilds the app; it does not use Vite hot reload. For a production update, back up PostgreSQL and build the app image. Stop the app, run the migration command above, then start the app. `docker compose down` stops the deployment but keeps the database. Do not use `down -v` unless you want to delete its data.

## Environment Variables

Use `.env.example` as a template. Keep `.env` out of Git. Set `APP_URL`
to the browser origin, generate `APP_KEY` once, and check `DATABASE_URL`
before you run migrations.

### Sign in with Accounts

Leave `AUTH_MODE` unset or set it to `off` or `false` for anonymous use. Set it to `true` to require sign-in. Todo stops at startup if the value is not supported. Laravel reads blank values as unset. In anonymous mode, anyone who can reach Todo can read and change all workspaces. Keep this mode on a trusted network.

For sign-in, use an existing Todo registration or register a confidential client for this app and environment with [Accounts](https://github.com/yopem/accounts/tree/main/integrations). Set these server variables:

- `AUTH_MODE=true`
- `TINYAUTH_APPURL=https://accounts.yopem.com`, or the issuer for this environment.
- `TINYAUTH_OIDC_CLIENTS_TODO_CLIENTID` and `TINYAUTH_OIDC_CLIENTS_TODO_CLIENTSECRET` from the registration. Keep the secret out of source code, browser configuration, and logs.
- `TINYAUTH_OIDC_REDIRECTURI` to the exact URL registered for Todo, such as `https://todo.yopem.com/auth/callback`. Use HTTPS in production. For local development, use a registered loopback callback, such as `http://localhost:8000/auth/callback`, and use the same origin in `APP_URL`. Configure the reverse proxy to omit query strings from access logs for the callback path.

Run migrations before you enable sign-in. Use a server-side session store. If you run more than one instance, use a shared database or Redis session store. When signed-out users open Todo, it sends them to Accounts. Users can reuse their Accounts session. Accounts can still ask for consent. **Sign out** ends only the Todo session and opens a confirmation page. Select **Open Todo** to start sign-in again.

At first sign-in, Todo creates a **Personal** workspace and opens **Today**. Use **Workspaces** to switch workspaces or create another one. A workspace owner can add a user in **Members** by verified email. Todo identifies each account by its issuer and subject, not its email. For an existing local account, have an operator verify the pairwise subject for this Todo registration and map it to the intended `users.id` in `oidc_identities` before sign-in. Do not link accounts only by matching email. This keeps the existing user's workspace access.

A workspace created in anonymous mode has no owner. To give an account access after you enable sign-in, have an operator add an `owner` row to `workspace_members`. Confirm both IDs before you assign ownership.

### Optional analytics

Analytics is off by default. To enable it, set `PUBLIC_ANALYTICS_ENABLED=true`, set `PUBLIC_ANALYTICS_PRIVACY_URL` to your HTTPS privacy notice, and configure at least one provider:

- **GA4:** Set `PUBLIC_GA_MEASUREMENT_ID` and the server-only `GA_MEASUREMENT_PROTOCOL_SECRET` from the same GA4 web stream.
- **Umami Cloud:** Set `PUBLIC_UMAMI_SCRIPT_URL=https://cloud.umami.is/script.js` and `PUBLIC_UMAMI_WEBSITE_ID`. Todo uses the URL to select Umami Cloud. It does not load the script. Umami receives a server user agent and IP address, so use event counts, not visitor counts.

Rebuild the frontend after you change a public analytics setting. With Compose, run `docker compose build app` and use the update steps above. Keep the GA4 secret in the server environment, not in build arguments.

Users can allow or reject analytics and withdraw consent in **Analytics preferences**. Todo sends fixed screen names and counts successful task creation and completion. It does not send workspace IDs, task text, account details, raw URLs, or referrers. No provider script runs in the browser. Withdrawal stops new events; it does not erase events already sent. Your privacy notice must describe the enabled providers and their retention.

## Usage

### Shared starter

Todo uses the Ledger `starter-v1` baseline. Follow the update steps in the
Ledger README for shared changes. Keep workspace access, identity enrollment,
calendar sync, task events, and database migrations in Todo. Do not replace
Todo with a Ledger export.

### Use the workspace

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

### Sync a calendar

An operator can sync one workspace with one dedicated CalDAV calendar. Set `WORKSPACE_ID` to the ID in the workspace URL. Use the direct collection URL with a trailing slash, not a discovery URL. Use HTTPS except for local tests on a loopback IP. Do not share the collection with another workspace or database copy.

```bash
read -rsp 'CalDAV password: ' TODO_CALDAV_PASSWORD; printf '\n'
export TODO_CALDAV_PASSWORD
cargo run -- calendar:sync "$WORKSPACE_ID" 'https://dav.example.net/user/todo/' 'operator'
unset TODO_CALDAV_PASSWORD
```

Run the command again to sync changes. It imports and exports the title, description, date, time, and duration of supported single events. It supports all-day and floating-time events, not recurring events or events that specify a time zone or UTC. It does not sync reminders or task completion. The command does not save the password.

The command does not delete data on either side. If both sides changed, or if a mapped task or event is missing, it reports a conflict rather than overwriting the remaining data. A conflict returns exit code `2`; other errors return `1`. Some independent changes can succeed before an error. Match the two sides or restore the missing item before you run the command again. Do not remove mappings to clear conflicts. If a sync process stops unexpectedly, an operator must verify that no request remains active before clearing that workspace's `running` flag in `calendar_sync_connections`.

### Search and sharing

`/robots.txt` asks crawlers not to crawl `/api/`. The workspace, calendar subscription, and sign-out confirmation use `noindex`. These rules do not control access. Keep the Todo server on loopback or behind access controls.

## Available Commands

| Command | Purpose |
| --- | --- |
| `vp run dev` | Start local development servers. |
| `vp run build:ssr` | Build browser and server assets. |
| `vp run ssr` | Start the internal rendering server. |
| `vp run check` | Check formatting and lint rules. |
| `vp run types:check` | Check TypeScript types. |

### Checks

After you install frontend dependencies, run `pnpm exec lefthook install` to enable Git checks. The hooks check a temporary copy of the staged files or commits sent to `origin`. They do not change your files.

Use a separate database for tests. The test harness can reset its database.

```sh
podman exec todo-workspace-postgres createdb -U todo todo_test
DATABASE_URL=postgres://todo:todo@127.0.0.1:35432/todo_test \
  cargo test --test workspace --test workspace-access --test workspace-isolation -- --test-threads=1
cargo fmt --check
cargo clippy --all-targets
cargo test --test calendar-event --test calendar-transport
vp check
vp run types:check
vp run build:ssr
```

## License

[MIT](LICENSE.md)
