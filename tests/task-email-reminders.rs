use app::models::{Task, User, Workspace};
use app::task_email_reminders::{TaskReminderMail, send_due};
use laravel::model::update;
use laravel::testing::prelude::*;
use laravel::{mail, process};

fn email_app() -> Application {
    app::testing::configure()
        .with_env("AUTH_MODE", "true")
        .with_env("MAIL_MAILER", "sendmail")
        .create()
}

#[laravel::test(app = email_app)]
async fn opt_in_requires_verified_access_and_is_private(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let member = User::factory().create().await?;
    let outsider = User::factory().create().await?;
    let unverified = User::factory().unverified().create().await?;
    let workspace = Workspace::create_with_owner("Planning", &owner.id).await?;
    let other = Workspace::create_with_owner("Other", &outsider.id).await?;
    let path = format!("/workspaces/{}", workspace.id);
    for guest in [&member, &unverified] {
        add_member(&app, &path, &owner, guest).await;
    }
    let task = create_task(&app, &path, &owner, "Private appointment", json!({})).await?;
    let route = format!("{path}/tasks/{}/email-reminders", task.id);
    let zone = json!({"timezone": "America/Los_Angeles"});
    app.post(&route).json(zone.clone()).await.assert_unauthorized();
    app.post(&route)
        .acting_as(&outsider)
        .json(zone.clone())
        .await
        .assert_not_found();
    app.post(format!("/workspaces/{}/tasks/{}/email-reminders", other.id, task.id))
        .acting_as(&outsider)
        .json(zone.clone())
        .await
        .assert_not_found();
    app.post(&route)
        .acting_as(&unverified)
        .json(zone.clone())
        .await
        .assert_forbidden();
    app.post(&route)
        .acting_as(&member)
        .json(json!({"timezone": "Bad/Zone"}))
        .await
        .assert_status(422);
    let untimed = create_task(
        &app,
        &path,
        &owner,
        "Untimed",
        json!({"due_time": null, "reminder_offsets": []}),
    )
    .await?;
    app.post(format!("{path}/tasks/{}/email-reminders", untimed.id))
        .acting_as(&member)
        .json(zone.clone())
        .await
        .assert_status(422);
    app.post(&route)
        .acting_as(&member)
        .json(zone)
        .await
        .assert_redirect_to(&path);

    app.delete(&route).acting_as(&owner).await.assert_redirect_to(&path);
    let response = app.get(&path).acting_as(&member).await;
    let page = response.assert_inertia();
    assert_eq!(
        page.page().props["emailReminderTimezones"],
        json!({task.id.clone(): "America/Los_Angeles"})
    );
    let response = app.get(&path).acting_as(&owner).await;
    let page = response.assert_inertia();
    assert_eq!(page.page().props["emailReminderTimezones"], json!({}));
    assert!(
        !page.page().props["emailReminderTimezones"]
            .to_string()
            .contains(&member.email)
    );
    Ok(())
}

#[laravel::test(app = email_app)]
async fn scheduler_sends_each_due_offset_once_to_the_current_account(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let mut member = User::factory().create().await?;
    let workspace = Workspace::create_with_owner("Planning", &owner.id).await?;
    let path = format!("/workspaces/{}", workspace.id);
    add_member(&app, &path, &owner, &member).await;
    let task = create_task(&app, &path, &owner, "Private appointment", json!({})).await?;
    let route = format!("{path}/tasks/{}/email-reminders", task.id);
    let fake = mail::fake();
    let first = "2099-07-01T15:30:00Z".parse()?;
    send_due(first).await?;
    fake.assert_nothing_sent();
    app.post(&route)
        .acting_as(&member)
        .json(json!({
            "timezone": "America/Los_Angeles", "email": owner.email, "user_id": owner.id
        }))
        .await
        .assert_redirect_to(&path);
    update!(member {
        email: "new-account@example.test"
    })
    .await?;
    send_due("2099-07-01T15:29:59Z".parse()?).await?;
    fake.assert_nothing_sent();
    send_due(first).await?;
    send_due(first).await?;
    fake.assert_sent_times::<TaskReminderMail>(1);
    fake.assert_sent_where::<TaskReminderMail>(|sent| {
        sent.has_to(&member.email)
            && !sent.has_to(&owner.email)
            && sent
                .text()
                .is_some_and(|text| text.contains("Private appointment") && text.contains("30 minutes"))
    });
    send_due("2099-07-01T16:00:00Z".parse()?).await?;
    fake.assert_sent_times::<TaskReminderMail>(2);
    Ok(())
}

#[laravel::test(app = email_app)]
async fn scheduler_skips_disabled_hidden_revoked_and_stale_reminders(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let member = User::factory().create().await?;
    let workspace = Workspace::create_with_owner("Planning", &owner.id).await?;
    let path = format!("/workspaces/{}", workspace.id);
    add_member(&app, &path, &owner, &member).await;
    let parent = create_task(&app, &path, &owner, "Parent", json!({})).await?;
    for (title, changes) in [
        ("Disabled", json!({})),
        ("Completed", json!({})),
        ("Trashed", json!({})),
        ("Hidden child", json!({"parent_id": parent.id})),
        ("Revoked", json!({})),
        ("Stale", json!({"due_date": "2099-06-29"})),
    ] {
        let task = create_task(&app, &path, &owner, title, changes).await?;
        let task_url = format!("{path}/tasks/{}", task.id);
        let route = format!("{task_url}/email-reminders");
        let requester = if title == "Revoked" { &member } else { &owner };
        app.post(&route)
            .acting_as(requester)
            .json(json!({"timezone": "UTC"}))
            .await
            .assert_redirect_to(&path);
        match title {
            "Disabled" => {
                app.delete(&route).acting_as(&owner).await.assert_redirect_to(&path);
            }
            "Completed" => {
                app.patch(&task_url)
                    .acting_as(&owner)
                    .json(json!({"completed": true}))
                    .await
                    .assert_redirect_to(&path);
            }
            "Trashed" => {
                app.delete(&task_url).acting_as(&owner).await.assert_redirect_to(&path);
            }
            _ => (),
        }
    }
    app.delete(format!("{path}/tasks/{}", parent.id))
        .acting_as(&owner)
        .await
        .assert_redirect_to(&path);
    app.delete(format!("{path}/members/{}", member.id))
        .acting_as(&owner)
        .json(json!({}))
        .await
        .assert_no_content();
    add_member(&app, &path, &owner, &member).await;
    let fake = mail::fake();
    send_due("2099-07-01T09:00:00Z".parse()?).await?;
    fake.assert_nothing_sent();
    Ok(())
}

#[laravel::test(app = email_app)]
async fn failed_sendmail_handoff_is_not_retried(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let workspace = Workspace::create_with_owner("Planning", &user.id).await?;
    let path = format!("/workspaces/{}", workspace.id);
    let task = create_task(&app, &path, &user, "Local relay reminder", json!({})).await?;
    app.post(format!("{path}/tasks/{}/email-reminders", task.id))
        .acting_as(&user)
        .json(json!({"timezone": "UTC"}))
        .await
        .assert_redirect_to(&path);

    let processes = process::fake()
        .with("sendmail *", process::result().timed_out())
        .prevent_stray_processes();
    let due = "2099-07-01T08:30:00Z".parse()?;
    send_due(due).await?;
    send_due(due).await?;
    assert_eq!(processes.ran().len(), 1);
    processes.assert_ran_where(|invocation| {
        invocation.program() == "sendmail"
            && invocation.arguments().len() == 5
            && invocation.arguments()[4] == user.email.as_str()
            && invocation.input().is_some_and(|input| {
                let mime = String::from_utf8_lossy(input);
                mime.contains("Subject: Task reminder") && mime.contains("Local relay reminder")
            })
    });
    Ok(())
}

#[laravel::test]
async fn anonymous_mode_does_not_accept_email_opt_in(app: Application) {
    app.post("/workspaces/unknown/tasks/unknown/email-reminders")
        .json(json!({"timezone": "UTC"}))
        .await
        .assert_unauthorized();
}

async fn add_member(app: &Application, path: &str, owner: &User, member: &User) {
    app.post(format!("{path}/members"))
        .acting_as(owner)
        .json(json!({"email": member.email}))
        .await
        .assert_no_content();
}

async fn create_task(
    app: &Application,
    path: &str,
    owner: &User,
    title: &str,
    changes: serde_json::Value,
) -> laravel::Result<Task> {
    let mut body = json!({"title": title, "due_date": "2099-07-01", "due_time": "09:00", "reminder_offsets": [30, 0]});
    body.as_object_mut()
        .unwrap()
        .extend(changes.as_object().unwrap().clone());
    app.post(format!("{path}/tasks"))
        .acting_as(owner)
        .json(body)
        .await
        .assert_redirect_to(path);
    Task::first_where(Task::title.eq(title)).await.map(Option::unwrap)
}
