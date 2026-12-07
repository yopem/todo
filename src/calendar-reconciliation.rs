use std::collections::{BTreeMap, HashMap, HashSet};
use std::time::Duration;

use laravel::db;
use laravel::model::{create, update};
use laravel::time::Timestamp;
use percent_encoding::percent_decode_str;
use reqwest::Url;

use crate::calendar_event::{self, CalendarEvent};
use crate::calendar_sync::{CalendarResource, CalendarTransport, TransportError};
use crate::models::{Project, Task, Workspace};

const LIMIT: usize = 250;
const MAX_DECODED_BYTES: usize = 16 * 1024 * 1024;
const UID_SUFFIX: &str = "@todo-caldav";

#[derive(Debug, thiserror::Error)]
pub(crate) enum SyncError {
    #[error("use a Nano ID for the workspace and an explicit calendar URL with a trailing slash")]
    InvalidSelection,
    #[error("workspace does not exist")]
    MissingWorkspace,
    #[error("calendar sync is disabled for workspaces with restricted projects")]
    RestrictedProjects,
    #[error("workspace or calendar is bound to a different connection")]
    DifferentConnection,
    #[error(
        "calendar sync is already running for this workspace, or a previous run stopped without releasing its lock"
    )]
    Busy,
    #[error("calendar sync exceeded its time limit; inspect the journal before retrying any unconfirmed write")]
    Timeout,
    #[error("calendar sync exceeds a work limit ({LIMIT} members, tasks or mappings; 16 MiB of decoded content)")]
    Limit,
    #[error("calendar sync database operation failed (SQLSTATE: {0}); inspect the database and sync lock")]
    Database(String),
    #[error("{0}")]
    Transport(#[from] TransportError),
}

impl From<laravel::Error> for SyncError {
    fn from(error: laravel::Error) -> Self {
        let code = error
            .downcast_ref::<db::sqlx::Error>()
            .and_then(db::sqlx::Error::as_database_error)
            .and_then(|error| error.code())
            .filter(|code| code.len() == 5 && code.bytes().all(|byte| byte.is_ascii_alphanumeric()));
        Self::Database(code.map_or_else(|| "unavailable".into(), |code| code.into_owned()))
    }
}

#[derive(Default)]
pub(crate) struct Report {
    pub exported: usize,
    pub imported: usize,
    pub pushed: usize,
    pub pulled: usize,
    pub skipped: usize,
    pub conflicts: Vec<(Option<String>, &'static str)>,
}

#[derive(db::FromRow)]
struct Link {
    task_id: String,
    href: String,
    uid: String,
    accepted: Option<String>,
    pending: Option<String>,
}

struct Remote {
    resource: CalendarResource,
    event: Option<CalendarEvent>,
}

pub(crate) async fn sync(
    workspace_id: &str,
    collection: &str,
    username: &str,
    password: &str,
) -> Result<Report, SyncError> {
    let transport = CalendarTransport::new(collection, username, password)?;
    let url = Url::parse(collection).map_err(|_| SyncError::InvalidSelection)?;
    if nid::Nanoid::<21>::try_from_str(workspace_id).is_err()
        || url.path() == "/"
        || !url.path().ends_with('/')
        || !url
            .path()
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"/-._~".contains(&byte))
    {
        return Err(SyncError::InvalidSelection);
    }
    let collection_url = url.as_str();
    let namespace = acquire(workspace_id, collection_url, username).await?;
    let result = tokio::time::timeout(
        Duration::from_secs(120),
        reconcile(workspace_id, &namespace, url.path(), &transport),
    )
    .await;
    release(workspace_id).await?;
    result.map_err(|_| SyncError::Timeout)?
}

async fn acquire(workspace_id: &str, collection_url: &str, username: &str) -> Result<String, SyncError> {
    let existing = db::transaction(async |_| {
        if Workspace::query()
            .filter(Workspace::id.eq(workspace_id))
            .lock_for_update()
            .first()
            .await?
            .is_none()
        {
            return Ok(None);
        }
        if Project::query()
            .filter(Project::workspace_id.eq(workspace_id) & Project::restricted.eq(true))
            .exists()
            .await?
        {
            return Ok(Some(Err(SyncError::RestrictedProjects)));
        }
        db::query!(
            "INSERT INTO calendar_sync_connections (workspace_id, collection_url, username)
             VALUES ({workspace_id}, {collection_url}, {username}) ON CONFLICT DO NOTHING"
        )
        .insert()
        .await?;
        let claimed = db::query!(
            "UPDATE calendar_sync_connections SET running = true
             WHERE workspace_id = {workspace_id} AND collection_url = {collection_url}
             AND username = {username} AND NOT running RETURNING namespace::text AS namespace"
        )
        .select_one()
        .await?;
        if let Some(row) = claimed {
            return Ok(Some(Ok(row.try_get("namespace")?)));
        }
        let busy = db::query!(
            "SELECT workspace_id FROM calendar_sync_connections WHERE workspace_id = {workspace_id}
             AND collection_url = {collection_url} AND username = {username} AND running"
        )
        .select_one()
        .await?
        .is_some();
        Ok(Some(Err(if busy {
            SyncError::Busy
        } else {
            SyncError::DifferentConnection
        })))
    })
    .await?;
    existing.ok_or(SyncError::MissingWorkspace)?
}

async fn release(workspace_id: &str) -> laravel::Result<()> {
    db::query!("UPDATE calendar_sync_connections SET running = false WHERE workspace_id = {workspace_id}")
        .update()
        .await?;
    Ok(())
}

async fn reconcile(
    workspace_id: &str,
    namespace: &str,
    path: &str,
    transport: &CalendarTransport,
) -> Result<Report, SyncError> {
    let (links, tasks) = db::transaction(async |_| {
        let limit = (LIMIT + 1) as i64;
        let links = db::query!(
            "SELECT task_id, href, uid, accepted, pending FROM calendar_sync_events
             WHERE workspace_id = {workspace_id} ORDER BY task_id LIMIT {limit}"
        )
        .select_as::<Link>()
        .await?;
        let tasks = Task::query()
            .filter(Task::active_in_workspace(workspace_id) & Task::due_date.is_not_null() & Task::recurrence.is_null())
            .order_by(Task::id.asc())
            .limit(LIMIT as u64 + 1)
            .get()
            .await?;
        Ok((links, tasks))
    })
    .await?;
    if links.len() > LIMIT || tasks.len() > LIMIT {
        return Err(SyncError::Limit);
    }
    let remote = read_remote(transport).await?;
    let mut counts = HashMap::new();
    for event in remote.values().filter_map(|member| member.event.as_ref()) {
        *counts.entry(event.uid.as_str()).or_insert(0) += 1;
    }
    let mapped_paths: HashSet<_> = links.iter().map(|link| path_key(&link.href)).collect();
    let mapped_uids: HashSet<_> = links.iter().map(|link| link.uid.as_str()).collect();
    let mut tasks: BTreeMap<_, _> = tasks.into_iter().map(|task| (task.id.clone(), task)).collect();
    let mut report = Report::default();
    let mut slots = LIMIT - links.len();
    for link in &links {
        let task = tasks.remove(&link.task_id);
        let member = remote.get(&path_key(&link.href));
        let issue = if counts.get(link.uid.as_str()).is_some_and(|&count| count > 1) {
            Some("duplicate remote UID")
        } else {
            reconcile_link(workspace_id, transport, link, task.as_ref(), member, &mut report).await?
        };
        if let Some(issue) = issue {
            report.conflicts.push((Some(link.task_id.clone()), issue));
        }
    }
    let reserved_path = format!("{path}todo-{namespace}-");
    for (key, member) in &remote {
        let Some(event) = &member.event else {
            report.skipped += 1;
            continue;
        };
        if mapped_paths.contains(key) {
            continue;
        }
        if mapped_uids.contains(event.uid.as_str()) {
            continue;
        }
        if event.uid.ends_with(UID_SUFFIX)
            || key.starts_with(reserved_path.as_bytes())
            || counts[event.uid.as_str()] != 1
        {
            report
                .conflicts
                .push((None, "reserved Todo identity or duplicate remote UID"));
            continue;
        }
        let Some(accepted) = checkpoint(event) else {
            report.skipped += 1;
            continue;
        };
        if slots == 0 {
            report.conflicts.push((None, "no free calendar mapping slots"));
            continue;
        }
        import(workspace_id, &member.resource.href, event, &accepted).await?;
        slots -= 1;
        report.imported += 1;
    }
    for task in tasks.values() {
        let identity = format!("todo-{namespace}-{}", task.id);
        let uid = format!("{identity}{UID_SUFFIX}");
        let href = format!("{path}{identity}.ics");
        let Some((pending, wire)) = local_event(task, &uid).and_then(|event| outbound(&event)) else {
            report.skipped += 1;
            continue;
        };
        if remote.contains_key(&path_key(&href)) || counts.contains_key(uid.as_str()) {
            report
                .conflicts
                .push((Some(task.id.clone()), "new event href or UID is already in use"));
            continue;
        }
        if slots == 0 {
            report
                .conflicts
                .push((Some(task.id.clone()), "no free calendar mapping slots"));
            continue;
        }
        let task_id = task.id.as_str();
        db::query!(
            "INSERT INTO calendar_sync_events (workspace_id, task_id, href, uid, pending)
             VALUES ({workspace_id}, {task_id}, {href}, {uid}, {pending})"
        )
        .insert()
        .await?;
        slots -= 1;
        match transport.create(&href, &wire).await {
            Ok(()) => {
                accept(workspace_id, task_id, &pending).await?;
                report.exported += 1;
            }
            Err(TransportError::Conflict) => report
                .conflicts
                .push((Some(task_id.to_owned()), "conditional create failed")),
            Err(error) => return Err(error.into()),
        }
    }
    Ok(report)
}

async fn read_remote(transport: &CalendarTransport) -> Result<BTreeMap<Vec<u8>, Remote>, SyncError> {
    let resources = transport.inventory().await?;
    if resources.len() > LIMIT {
        return Err(SyncError::Limit);
    }
    let mut remote = BTreeMap::new();
    let mut decoded_bytes = 0;
    for resource in resources {
        let event = match transport.get(&resource.href, &resource.etag).await {
            Ok(body) => {
                let event = calendar_event::decode(&body).ok();
                if event.is_some() {
                    decoded_bytes += body.len();
                    if decoded_bytes > MAX_DECODED_BYTES {
                        return Err(SyncError::Limit);
                    }
                }
                event
            }
            Err(TransportError::TooLarge | TransportError::Protocol("body is not UTF-8")) => None,
            Err(error) => return Err(error.into()),
        };
        remote.insert(path_key(&resource.href), Remote { resource, event });
    }
    Ok(remote)
}

async fn reconcile_link(
    workspace_id: &str,
    transport: &CalendarTransport,
    link: &Link,
    task: Option<&Task>,
    member: Option<&Remote>,
    report: &mut Report,
) -> Result<Option<&'static str>, SyncError> {
    let task_id = link.task_id.as_str();
    let Some(member) = member else {
        return Ok(Some("mapped remote resource is missing or moved"));
    };
    let Some(event) = member.event.as_ref().filter(|event| event.uid == link.uid) else {
        return Ok(Some(
            "mapped remote resource has unsupported content or a different UID",
        ));
    };
    let Some(remote) = checkpoint(event) else {
        return Ok(Some("mapped remote event exceeds Todo field limits"));
    };
    let accepted = if let Some(pending) = &link.pending {
        if pending != &remote {
            return Ok(Some("pending write not confirmed"));
        }
        accept(workspace_id, task_id, &remote).await?;
        Some(remote.as_str())
    } else {
        link.accepted.as_deref()
    };
    let Some((local, wire)) = task
        .and_then(|task| local_event(task, &link.uid))
        .and_then(|event| outbound(&event))
    else {
        return Ok(Some("mapped task is missing or cannot be represented"));
    };
    if local == remote {
        if accepted != Some(remote.as_str()) {
            accept(workspace_id, task_id, &remote).await?;
        }
    } else if accepted == Some(local.as_str()) {
        if let Some(issue) = pull(workspace_id, task_id, &local, event, &remote).await? {
            return Ok(Some(issue));
        }
        report.pulled += 1;
    } else if accepted == Some(remote.as_str()) {
        if !push(workspace_id, task_id, transport, &member.resource, &local, &wire).await? {
            return Ok(Some("conditional update failed"));
        }
        report.pushed += 1;
    } else {
        return Ok(Some("both sides changed"));
    }
    Ok(None)
}

async fn push(
    workspace_id: &str,
    task_id: &str,
    transport: &CalendarTransport,
    resource: &CalendarResource,
    pending: &str,
    wire: &str,
) -> Result<bool, SyncError> {
    db::query!(
        "UPDATE calendar_sync_events SET pending = {pending}
         WHERE workspace_id = {workspace_id} AND task_id = {task_id}"
    )
    .update()
    .await?;
    match transport.update(&resource.href, &resource.etag, wire).await {
        Ok(()) => accept(workspace_id, task_id, pending).await?,
        Err(TransportError::Conflict) => {
            db::query!(
                "UPDATE calendar_sync_events SET pending = NULL
                 WHERE workspace_id = {workspace_id} AND task_id = {task_id}"
            )
            .update()
            .await?;
            return Ok(false);
        }
        Err(error) => return Err(error.into()),
    }
    Ok(true)
}

async fn pull(
    workspace_id: &str,
    task_id: &str,
    local: &str,
    event: &CalendarEvent,
    accepted: &str,
) -> laravel::Result<Option<&'static str>> {
    db::transaction(async |_| {
        lock_workspace(workspace_id).await?;
        let Some(mut task) = Task::query()
            .filter(Task::active_in_workspace(workspace_id) & Task::id.eq(task_id))
            .lock_for_update()
            .first()
            .await?
        else {
            return Ok(Some("task changed during sync"));
        };
        let current = local_event(&task, &event.uid).and_then(|event| checkpoint(&event));
        if current.as_deref() != Some(local) {
            return Ok(Some("task changed during sync"));
        }
        if task.reminder_minutes.is_some() && event.due_time.is_none() {
            return Ok(Some("task reminder requires a timed event"));
        }
        update!(task {
            title: &event.summary,
            description: &event.description,
            due_date: Some(event.due_date.as_str()),
            due_time: &event.due_time,
            duration_minutes: event.duration_minutes
        })
        .await?;
        accept(workspace_id, task_id, accepted).await?;
        Ok(None)
    })
    .await
}

async fn import(workspace_id: &str, href: &str, event: &CalendarEvent, accepted: &str) -> laravel::Result<()> {
    db::transaction(async |_| {
        lock_workspace(workspace_id).await?;
        let task = create!(Task {
            id: crate::models::new_id(),
            workspace_id,
            title: &event.summary,
            description: &event.description,
            project_id: None,
            section_id: None,
            parent_id: None,
            due_date: Some(event.due_date.as_str()),
            due_time: &event.due_time,
            duration_minutes: event.duration_minutes,
            reminder_minutes: None,
            priority: 4,
            completed: false,
            recurrence: None
        })
        .await?;
        db::query!(
            "INSERT INTO calendar_sync_events (workspace_id, task_id, href, uid, accepted)
             VALUES ({workspace_id}, {task.id}, {href}, {event.uid}, {accepted})"
        )
        .insert()
        .await?;
        Ok(())
    })
    .await
}

async fn lock_workspace(workspace_id: &str) -> laravel::Result<()> {
    Workspace::query()
        .filter(Workspace::id.eq(workspace_id))
        .lock_for_update()
        .first_or_fail()
        .await?;
    Ok(())
}

async fn accept(workspace_id: &str, task_id: &str, accepted: &str) -> laravel::Result<()> {
    db::query!(
        "UPDATE calendar_sync_events SET accepted = {accepted}, pending = NULL
         WHERE workspace_id = {workspace_id} AND task_id = {task_id}"
    )
    .update()
    .await?;
    Ok(())
}

fn path_key(href: &str) -> Vec<u8> {
    percent_decode_str(href).collect()
}

fn local_event(task: &Task, uid: &str) -> Option<CalendarEvent> {
    if task.recurrence.is_some() {
        return None;
    }
    Some(CalendarEvent {
        uid: uid.to_owned(),
        summary: task.title.clone(),
        description: task.description.clone(),
        due_date: task.due_date.clone()?,
        due_time: task.due_time.clone(),
        duration_minutes: task.duration_minutes,
    })
}

fn outbound(event: &CalendarEvent) -> Option<(String, String)> {
    Some((
        checkpoint(event)?,
        calendar_event::encode(event, Timestamp::now()).ok()?,
    ))
}

fn checkpoint(event: &CalendarEvent) -> Option<String> {
    if event.uid.len() > 1024
        || event.summary.chars().count() > 255
        || event
            .description
            .as_ref()
            .is_some_and(|text| text.chars().count() > 10_000)
    {
        return None;
    }
    // A fixed DTSTAMP keeps the checkpoint independent of the time of the edit.
    calendar_event::encode(event, Timestamp::UNIX_EPOCH).ok()
}
