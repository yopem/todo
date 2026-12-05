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
npm run build
cargo run -- migrate
cargo run -- user:create       # Enter your name, email, and password.
cargo run -- serve --host 127.0.0.1 --port 8000
```

Open <http://127.0.0.1:8000>, sign in, and create a workspace. To share it, first create an account for each person with `user:create`. Then open **Members** in the workspace and add each account by email. Only owners can add or remove members. Keep both the app and database on loopback for local development.

If you migrate a database with existing tasks, migration moves the tasks into an unclaimed **Legacy workspace**. Use `cargo run -- workspace:claim-legacy <workspace-id> <owner-id>` to assign it to the intended account. Confirm both IDs in the database before you run this command. Until then, no account can open the legacy workspace.

## Use the workspace

- Capture unassigned tasks in **Inbox**. Use **Today** for due and overdue tasks and **Upcoming** for planning ahead.
- Add projects and sections. Switch a project between **List**, **Board**, and **Calendar** without moving its tasks. Bookmark a workspace URL to return to its view, layout, and calendar position. Use Back and Forward to move between views.
- Add dates, optional times and durations, priorities, labels, and subtasks from the task editor. Saving a subtask returns to its parent task. Set **Repeat** on a dated top-level task to repeat daily, weekly, or monthly. Completing it creates the next task from its due date. The next task keeps its details and labels but does not copy subtasks.
- On phones, the calendar opens in **3 days**. Switch to **Week** or **Month** for a longer range. Use **Jump to date** to go to a date. Drag a task to another day to change its date. In **Week** and **3 days**, drag a timed task up or down to change its start time, or drag its lower edge to change its duration. The task editor also supports these changes with a keyboard or touch.
- Search task names and descriptions. Use label views, **Priority 1**, or **No date** to narrow the list. Reopen tasks from **Completed**.

Open `/workspaces/<id>/calendar.ics` while signed in to download open dated tasks. The feed is read-only and requires a workspace member's session. Calendar clients without a Todo session cannot subscribe to this URL. Times use the calendar client's local time zone.

Select **Add filter** to save a query in this browser. A saved filter URL works only in the browser that stores the filter. Separate terms with spaces to require every term. For example, `"release plan" priority:p1 due:overdue` finds open overdue priority-one tasks with that phrase. Queries also support `due:today|upcoming|none`, `project:inbox` or `project:<id>`, `label:<id>`, and `is:open|completed`.

Set **Reminder (minutes before start)** on a timed task to show an in-app reminder. Dismissals apply to the current account and workspace in this browser. Reminders do not appear when the app is closed.

## Sync a calendar

An operator can sync one workspace with one dedicated CalDAV calendar. Use the direct collection URL with a trailing slash, not a discovery URL. Use HTTPS except for local tests on a loopback IP. Do not share the collection with another workspace or database copy.

```bash
read -rsp 'CalDAV password: ' TODO_CALDAV_PASSWORD; printf '\n'
export TODO_CALDAV_PASSWORD
cargo run -- calendar:sync 42 'https://dav.example.net/user/todo/' 'operator'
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
npm run build
```

## Search and sharing

`/about` is the public product page. `/sitemap.xml` lists only that page, and `/robots.txt` links to the sitemap. Set `APP_URL` to the canonical origin to generate absolute sitemap and social image URLs.

The workspace and calendar subscription use `noindex`. This does not control access. Keep the Todo server on loopback or behind access controls.

## License

[MIT](LICENSE.md)
