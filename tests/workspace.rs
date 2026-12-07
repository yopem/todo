use app::models::{User, Workspace, new_id};
use laravel::testing::prelude::*;
use serde_json::Value;

async fn setup() -> (User, String) {
    let user = User::factory().create().await.unwrap();
    let workspace = Workspace::create_with_owner("Test workspace", &user.id).await.unwrap();
    (user, format!("/workspaces/{}", workspace.id))
}

async fn workspace(app: &Application, user: &User, path: &str) -> Value {
    let response = app.get(path).acting_as(user).await;
    response.assert_ok();
    let page = response.assert_inertia();
    page.component("workspace");
    Value::Object(page.page().props.clone())
}

fn id(props: &Value, list: &str, index: usize) -> String {
    props[list][index]["id"].as_str().expect("text ID").to_owned()
}

#[laravel::test]
async fn workspace_persists_task_details_and_partial_updates(app: Application) {
    let (user, path) = setup().await;
    let props = workspace(&app, &user, &path).await;
    for list in ["projects", "sections", "labels", "tasks"] {
        assert_eq!(props[list], json!([]));
    }

    app.post(format!("{path}/projects"))
        .acting_as(&user)
        .json(json!({"name": "Home", "color": "#aa0000"}))
        .await
        .assert_redirect_to(&path);
    app.post(format!("{path}/labels"))
        .acting_as(&user)
        .json(json!({"name": "Errands", "color": "#008000"}))
        .await
        .assert_redirect_to(&path);
    let props = workspace(&app, &user, &path).await;
    let project = id(&props, "projects", 0);
    let label = id(&props, "labels", 0);

    app.patch(format!("{path}/projects/{project}"))
        .acting_as(&user)
        .json(json!({"name": "Household"}))
        .await
        .assert_redirect_to(&path);
    app.patch(format!("{path}/labels/{label}"))
        .acting_as(&user)
        .json(json!({"color": "#0000aa"}))
        .await
        .assert_redirect_to(&path);
    app.post(format!("{path}/sections"))
        .acting_as(&user)
        .json(json!({"project_id": project, "name": "Kitchen"}))
        .await
        .assert_redirect_to(&path);
    let section = id(&workspace(&app, &user, &path).await, "sections", 0);
    app.patch(format!("{path}/sections/{section}"))
        .acting_as(&user)
        .json(json!({"name": "Shopping"}))
        .await
        .assert_redirect_to(&path);
    app.post(format!("{path}/tasks"))
        .acting_as(&user)
        .json(json!({
            "title": "Buy milk", "description": "Two bottles", "project_id": project,
            "section_id": section, "due_date": "2028-02-29", "due_time": "09:05",
            "priority": 1, "labels": [label, label]
        }))
        .await
        .assert_redirect_to(&path);
    let task = id(&workspace(&app, &user, &path).await, "tasks", 0);
    app.patch(format!("{path}/tasks/{task}"))
        .acting_as(&user)
        .json(json!({"completed": true, "description": null}))
        .await
        .assert_redirect_to(&path);

    let props = workspace(&app, &user, &path).await;
    assert_eq!(
        props["projects"],
        json!([{"id": project, "name": "Household", "color": "#aa0000", "status": "active"}])
    );
    assert_eq!(
        props["labels"],
        json!([{"id": label, "name": "Errands", "color": "#0000aa", "status": "active"}])
    );
    assert_eq!(
        props["sections"],
        json!([{"id": section, "project_id": project, "name": "Shopping", "status": "active"}])
    );
    assert_eq!(
        props["tasks"],
        json!([{
            "id": task, "status": "active", "title": "Buy milk", "project_id": project, "section_id": section,
            "parent_id": null, "description": null, "due_date": "2028-02-29", "due_time": "09:05",
            "priority": 1, "completed": true, "labels": [label], "recurrence": null,
            "duration_minutes": null, "reminder_minutes": null
        }])
    );

    app.patch(format!("{path}/tasks/{task}"))
        .acting_as(&user)
        .json(json!({"due_date": null, "due_time": null, "labels": []}))
        .await
        .assert_redirect_to(&path);
    let props = workspace(&app, &user, &path).await;
    assert_eq!(props["tasks"][0]["due_date"], Value::Null);
    assert_eq!(props["tasks"][0]["due_time"], Value::Null);
    assert_eq!(props["tasks"][0]["labels"], json!([]));
}

#[laravel::test]
async fn task_reminder_follows_partial_schedule_updates(app: Application) {
    let (user, path) = setup().await;
    app.post(format!("{path}/tasks"))
        .acting_as(&user)
        .json(json!({"title": "Time block", "due_date": "2028-02-29", "due_time": "09:05", "reminder_minutes": 0}))
        .await
        .assert_redirect_to(&path);
    let props = workspace(&app, &user, &path).await;
    assert_eq!(props["tasks"][0]["reminder_minutes"], 0);
    let url = format!("{path}/tasks/{}", id(&props, "tasks", 0));

    app.patch(&url)
        .acting_as(&user)
        .json(json!({"due_date": "2028-03-01"}))
        .await
        .assert_redirect_to(&path);
    let props = workspace(&app, &user, &path).await;
    assert_eq!(props["tasks"][0]["due_date"], "2028-03-01");
    assert_eq!(props["tasks"][0]["due_time"], "09:05");
    assert_eq!(props["tasks"][0]["reminder_minutes"], 0);

    app.patch(&url)
        .acting_as(&user)
        .json(json!({"reminder_minutes": null}))
        .await
        .assert_redirect_to(&path);
    assert_eq!(
        workspace(&app, &user, &path).await["tasks"][0].get("reminder_minutes"),
        Some(&Value::Null)
    );

    for field in ["due_time", "due_date"] {
        app.patch(&url)
            .acting_as(&user)
            .json(json!({"reminder_minutes": 10080}))
            .await
            .assert_redirect_to(&path);
        let before = workspace(&app, &user, &path).await;
        assert_eq!(before["tasks"][0]["reminder_minutes"], 10080);
        app.patch(&url)
            .acting_as(&user)
            .json(json!({field: null, "reminder_minutes": 0}))
            .await
            .assert_invalid(&["reminder_minutes"]);
        assert_eq!(workspace(&app, &user, &path).await["tasks"], before["tasks"]);

        app.patch(&url)
            .acting_as(&user)
            .json(json!({field: null}))
            .await
            .assert_redirect_to(&path);
        let props = workspace(&app, &user, &path).await;
        assert_eq!(props["tasks"][0][field], Value::Null);
        assert_eq!(props["tasks"][0]["reminder_minutes"], Value::Null);
        app.patch(&url)
            .acting_as(&user)
            .json(json!({"reminder_minutes": 0}))
            .await
            .assert_invalid(&["reminder_minutes"]);

        app.patch(&url)
            .acting_as(&user)
            .json(json!({"due_date": "2028-03-01", "due_time": "09:05"}))
            .await
            .assert_redirect_to(&path);
        assert_eq!(
            workspace(&app, &user, &path).await["tasks"][0]["reminder_minutes"],
            Value::Null
        );
    }
}

#[laravel::test]
async fn task_reminder_rejects_invalid_values_and_schedules(app: Application) {
    let (user, path) = setup().await;
    app.post(format!("{path}/tasks"))
        .acting_as(&user)
        .json(json!({"title": "No reminder", "reminder_minutes": null}))
        .await
        .assert_redirect_to(&path);
    let props = workspace(&app, &user, &path).await;
    assert_eq!(props["tasks"][0].get("reminder_minutes"), Some(&Value::Null));
    let url = format!("{path}/tasks/{}", id(&props, "tasks", 0));
    for reminder in [json!(-1), json!(10081), json!(1.5), json!("many"), json!(true)] {
        app.post(format!("{path}/tasks")).acting_as(&user)
            .json(json!({"title": "Invalid reminder", "due_date": "2028-02-29", "due_time": "09:05", "reminder_minutes": reminder}))
            .await
            .assert_invalid(&["reminder_minutes"]);
        app.patch(&url)
            .acting_as(&user)
            .json(json!({"due_date": "2028-02-29", "due_time": "09:05", "reminder_minutes": reminder}))
            .await
            .assert_invalid(&["reminder_minutes"]);
    }
    for (date, time) in [(None, None), (None, Some("09:05")), (Some("2028-02-29"), None)] {
        app.post(format!("{path}/tasks"))
            .acting_as(&user)
            .json(json!({"title": "Missing date or time", "due_date": date, "due_time": time, "reminder_minutes": 0}))
            .await
            .assert_invalid(&["reminder_minutes"]);
    }
    assert_eq!(workspace(&app, &user, &path).await["tasks"], props["tasks"]);
}

#[laravel::test]
async fn task_duration_follows_partial_schedule_updates(app: Application) {
    let (user, path) = setup().await;
    app.post(format!("{path}/tasks"))
        .acting_as(&user)
        .json(json!({"title": "Time block", "due_date": "2028-02-29", "due_time": "09:05", "duration_minutes": 1}))
        .await
        .assert_redirect_to(&path);
    let props = workspace(&app, &user, &path).await;
    assert_eq!(props["tasks"][0]["duration_minutes"], 1);
    let url = format!("{path}/tasks/{}", id(&props, "tasks", 0));

    app.patch(&url)
        .acting_as(&user)
        .json(json!({"due_date": "2028-03-01"}))
        .await
        .assert_redirect_to(&path);
    let props = workspace(&app, &user, &path).await;
    assert_eq!(props["tasks"][0]["due_date"], "2028-03-01");
    assert_eq!(props["tasks"][0]["due_time"], "09:05");
    assert_eq!(props["tasks"][0]["duration_minutes"], 1);

    app.patch(&url)
        .acting_as(&user)
        .json(json!({"duration_minutes": null}))
        .await
        .assert_redirect_to(&path);
    assert_eq!(
        workspace(&app, &user, &path).await["tasks"][0]["duration_minutes"],
        Value::Null
    );

    for field in ["due_time", "due_date"] {
        app.patch(&url)
            .acting_as(&user)
            .json(json!({"duration_minutes": 1440}))
            .await
            .assert_redirect_to(&path);
        let before = workspace(&app, &user, &path).await;
        assert_eq!(before["tasks"][0]["duration_minutes"], 1440);
        app.patch(&url)
            .acting_as(&user)
            .json(json!({field: null, "duration_minutes": 30}))
            .await
            .assert_invalid(&["duration_minutes"]);
        assert_eq!(workspace(&app, &user, &path).await["tasks"], before["tasks"]);

        app.patch(&url)
            .acting_as(&user)
            .json(json!({field: null}))
            .await
            .assert_redirect_to(&path);
        let props = workspace(&app, &user, &path).await;
        assert_eq!(props["tasks"][0][field], Value::Null);
        assert_eq!(props["tasks"][0]["duration_minutes"], Value::Null);
        app.patch(&url)
            .acting_as(&user)
            .json(json!({"duration_minutes": 30}))
            .await
            .assert_invalid(&["duration_minutes"]);

        app.patch(&url)
            .acting_as(&user)
            .json(json!({"due_date": "2028-03-01", "due_time": "09:05"}))
            .await
            .assert_redirect_to(&path);
        assert_eq!(
            workspace(&app, &user, &path).await["tasks"][0]["duration_minutes"],
            Value::Null
        );
    }
}

#[laravel::test]
async fn task_duration_rejects_invalid_values_and_schedules(app: Application) {
    let (user, path) = setup().await;
    app.post(format!("{path}/tasks"))
        .acting_as(&user)
        .json(json!({"title": "No duration", "duration_minutes": null}))
        .await
        .assert_redirect_to(&path);
    let props = workspace(&app, &user, &path).await;
    assert_eq!(props["tasks"][0]["duration_minutes"], Value::Null);
    let url = format!("{path}/tasks/{}", id(&props, "tasks", 0));
    for duration in [json!(0), json!(-1), json!(1441), json!(1.5), json!("many"), json!(true)] {
        app.post(format!("{path}/tasks")).acting_as(&user)
            .json(json!({"title": "Invalid duration", "due_date": "2028-02-29", "due_time": "09:05", "duration_minutes": duration}))
            .await
            .assert_invalid(&["duration_minutes"]);
        app.patch(&url)
            .acting_as(&user)
            .json(json!({"due_date": "2028-02-29", "due_time": "09:05", "duration_minutes": duration}))
            .await
            .assert_invalid(&["duration_minutes"]);
    }
    for (date, time) in [(None, None), (None, Some("09:05")), (Some("2028-02-29"), None)] {
        app.post(format!("{path}/tasks"))
            .acting_as(&user)
            .json(json!({"title": "Missing date or time", "due_date": date, "due_time": time, "duration_minutes": 30}))
            .await
            .assert_invalid(&["duration_minutes"]);
    }
    assert_eq!(workspace(&app, &user, &path).await["tasks"], props["tasks"]);
}

#[laravel::test]
async fn invalid_mutations_do_not_change_workspace(app: Application) {
    let (user, path) = setup().await;
    app.post(format!("{path}/projects"))
        .acting_as(&user)
        .json(json!({"name": "  "}))
        .await
        .assert_invalid(&["name"]);
    app.post(format!("{path}/labels"))
        .acting_as(&user)
        .json(json!({"name": "Tag", "color": null}))
        .await
        .assert_invalid(&["color"]);
    app.post(format!("{path}/sections"))
        .acting_as(&user)
        .json(json!({"name": "Section", "project_id": 0}))
        .await
        .assert_invalid(&["project_id"]);
    app.post(format!("{path}/tasks"))
        .acting_as(&user)
        .json(json!({"title": ""}))
        .await
        .assert_invalid(&["title"]);
    app.post(format!("{path}/tasks"))
        .acting_as(&user)
        .json(json!({"title": "Invalid", "priority": 5, "due_date": "2027-02-29", "due_time": "24:00"}))
        .await
        .assert_invalid(&["priority", "due_date", "due_time"]);
    app.post(format!("{path}/projects"))
        .acting_as(&user)
        .json(json!({"name": "First"}))
        .await
        .assert_redirect();
    let project = id(&workspace(&app, &user, &path).await, "projects", 0);
    app.post(format!("{path}/sections"))
        .acting_as(&user)
        .json(json!({"name": "Section", "project_id": project}))
        .await
        .assert_redirect();
    let section = id(&workspace(&app, &user, &path).await, "sections", 0);
    app.post(format!("{path}/tasks"))
        .acting_as(&user)
        .json(json!({"title": "Wrong section", "section_id": section}))
        .await
        .assert_invalid(&["section_id"]);
    app.post(format!("{path}/tasks"))
        .acting_as(&user)
        .json(json!({"title": "Root"}))
        .await
        .assert_redirect();
    let task = id(&workspace(&app, &user, &path).await, "tasks", 0);
    app.post(format!("{path}/tasks"))
        .acting_as(&user)
        .json(json!({"title": "Wrong project", "parent_id": task, "project_id": project}))
        .await
        .assert_invalid(&["parent_id"]);
    app.post(format!("{path}/tasks"))
        .acting_as(&user)
        .json(json!({"title": "Child", "parent_id": task}))
        .await
        .assert_redirect();
    let child = id(&workspace(&app, &user, &path).await, "tasks", 1);

    for parent in [&task, &child] {
        app.patch(format!("{path}/tasks/{task}"))
            .acting_as(&user)
            .json(json!({"parent_id": parent}))
            .await
            .assert_invalid(&["parent_id"]);
    }
    let missing = new_id();
    app.patch(format!("{path}/tasks/{task}"))
        .acting_as(&user)
        .json(json!({"title": "Not saved", "labels": [missing]}))
        .await
        .assert_invalid(&["labels"]);
    app.patch(format!("{path}/tasks/{task}"))
        .acting_as(&user)
        .json(json!({"completed": null}))
        .await
        .assert_invalid(&["completed"]);
    app.delete(format!("{path}/tasks/{missing}"))
        .acting_as(&user)
        .await
        .assert_not_found();
    app.patch(format!("{path}/projects/{missing}"))
        .acting_as(&user)
        .json(json!({"name": "Unknown"}))
        .await
        .assert_not_found();
    app.get("/not-a-view").await.assert_not_found();

    let props = workspace(&app, &user, &path).await;
    assert_eq!(props["tasks"].as_array().unwrap().len(), 2);
    assert_eq!(
        props["tasks"][0],
        json!({
            "id": task, "status": "active", "title": "Root", "project_id": null, "section_id": null,
            "parent_id": null, "description": null, "due_date": null, "due_time": null,
            "priority": 4, "completed": false, "labels": [], "recurrence": null,
            "duration_minutes": null, "reminder_minutes": null
        })
    );
    assert_eq!(props["tasks"][1]["parent_id"], task);
}

#[laravel::test]
async fn moves_and_deletions_preserve_workspace_relationships(app: Application) {
    let (user, path) = setup().await;
    for name in ["First", "Second"] {
        app.post(format!("{path}/projects"))
            .acting_as(&user)
            .json(json!({"name": name}))
            .await
            .assert_redirect();
    }
    app.post(format!("{path}/labels"))
        .acting_as(&user)
        .json(json!({"name": "Keep tasks"}))
        .await
        .assert_redirect();
    let props = workspace(&app, &user, &path).await;
    let first = id(&props, "projects", 0);
    let second = id(&props, "projects", 1);
    let label = id(&props, "labels", 0);
    app.post(format!("{path}/sections"))
        .acting_as(&user)
        .json(json!({"name": "Section", "project_id": first}))
        .await
        .assert_redirect();
    let section = id(&workspace(&app, &user, &path).await, "sections", 0);

    app.post(format!("{path}/tasks"))
        .acting_as(&user)
        .json(json!({"title": "Parent", "project_id": first, "section_id": section, "labels": [label]}))
        .await
        .assert_redirect();
    let parent = id(&workspace(&app, &user, &path).await, "tasks", 0);
    app.post(format!("{path}/tasks"))
        .acting_as(&user)
        .json(json!({"title": "Child", "parent_id": parent, "project_id": first, "section_id": section}))
        .await
        .assert_redirect();
    let child = id(&workspace(&app, &user, &path).await, "tasks", 1);
    app.post(format!("{path}/tasks"))
        .acting_as(&user)
        .json(json!({"title": "Grandchild", "parent_id": child, "project_id": first, "section_id": section}))
        .await
        .assert_redirect();
    app.post(format!("{path}/tasks"))
        .acting_as(&user)
        .json(json!({"title": "Inbox task"}))
        .await
        .assert_redirect();

    app.patch(format!("{path}/sections/{section}"))
        .acting_as(&user)
        .json(json!({"project_id": second}))
        .await
        .assert_redirect();
    for task in &workspace(&app, &user, &path).await["tasks"].as_array().unwrap()[..3] {
        assert_eq!(task["project_id"], second);
    }
    app.delete(format!("{path}/labels/{label}"))
        .acting_as(&user)
        .await
        .assert_redirect_to(&path);
    app.delete(format!("{path}/labels/{label}/permanent"))
        .acting_as(&user)
        .await
        .assert_redirect_to(&path);
    app.delete(format!("{path}/sections/{section}"))
        .acting_as(&user)
        .await
        .assert_redirect_to(&path);
    app.delete(format!("{path}/sections/{section}/permanent"))
        .acting_as(&user)
        .await
        .assert_redirect_to(&path);
    let props = workspace(&app, &user, &path).await;
    assert_eq!(props["labels"], json!([]));
    assert_eq!(props["sections"], json!([]));
    for task in &props["tasks"].as_array().unwrap()[..3] {
        assert_eq!(task["project_id"], second);
        assert_eq!(task["section_id"], Value::Null);
        assert_eq!(task["labels"], json!([]));
    }

    app.patch(format!("{path}/tasks/{parent}"))
        .acting_as(&user)
        .json(json!({"project_id": first}))
        .await
        .assert_redirect();
    for task in &workspace(&app, &user, &path).await["tasks"].as_array().unwrap()[..3] {
        assert_eq!(task["project_id"], first);
    }
    app.delete(format!("{path}/tasks/{child}"))
        .acting_as(&user)
        .await
        .assert_redirect_to(&path);
    app.delete(format!("{path}/tasks/{child}/permanent"))
        .acting_as(&user)
        .await
        .assert_redirect_to(&path);
    let props = workspace(&app, &user, &path).await;
    assert_eq!(props["tasks"].as_array().unwrap().len(), 2);
    assert_eq!(props["tasks"][0]["id"], parent);
    app.delete(format!("{path}/projects/{first}"))
        .acting_as(&user)
        .await
        .assert_redirect_to(&path);
    app.delete(format!("{path}/projects/{first}/permanent"))
        .acting_as(&user)
        .await
        .assert_redirect_to(&path);
    let props = workspace(&app, &user, &path).await;
    assert_eq!(props["projects"].as_array().unwrap().len(), 1);
    assert_eq!(props["tasks"].as_array().unwrap().len(), 1);
    assert_eq!(props["tasks"][0]["title"], "Inbox task");
}

#[laravel::test]
async fn recurrence_advances_once_and_preserves_task_details(app: Application) {
    let (user, path) = setup().await;
    app.post(format!("{path}/projects"))
        .acting_as(&user)
        .json(json!({"name": "Home"}))
        .await
        .assert_redirect();
    let project = id(&workspace(&app, &user, &path).await, "projects", 0);
    app.post(format!("{path}/sections"))
        .acting_as(&user)
        .json(json!({"project_id": project, "name": "Kitchen"}))
        .await
        .assert_redirect();
    app.post(format!("{path}/labels"))
        .acting_as(&user)
        .json(json!({"name": "Chores"}))
        .await
        .assert_redirect();
    let props = workspace(&app, &user, &path).await;
    let section = id(&props, "sections", 0);
    let label = id(&props, "labels", 0);

    app.post(format!("{path}/tasks"))
        .acting_as(&user)
        .json(
            json!({"title": "Water plants", "project_id": project, "section_id": section,
            "due_date": "2028-01-31", "due_time": "09:05", "description": "Use rainwater",
            "priority": 2, "recurrence": "monthly", "duration_minutes": 60, "reminder_minutes": 15}),
        )
        .await
        .assert_redirect_to(&path);
    let original = id(&workspace(&app, &user, &path).await, "tasks", 0);
    app.post(format!("{path}/tasks"))
        .acting_as(&user)
        .json(
            json!({"title": "Fill can", "project_id": project, "section_id": section,
            "parent_id": original}),
        )
        .await
        .assert_redirect_to(&path);

    let url = format!("{path}/tasks/{original}");
    app.patch(&url).acting_as(&user)
        .json(json!({"completed": true, "title": "Water ferns", "labels": [label, label], "duration_minutes": 45, "reminder_minutes": 0}))
        .await
        .assert_redirect_to(&path);
    for completed in [true, false, true] {
        app.patch(&url)
            .acting_as(&user)
            .json(json!({"completed": completed}))
            .await
            .assert_redirect_to(&path);
    }
    let props = workspace(&app, &user, &path).await;
    assert_eq!(props["tasks"].as_array().unwrap().len(), 3);
    let next = id(&props, "tasks", 2);
    assert_eq!(props["tasks"][0]["completed"], true);
    assert_eq!(props["tasks"][0]["due_date"], "2028-01-31");
    assert_eq!(props["tasks"][1]["parent_id"], original);
    assert_eq!(props["tasks"][1]["completed"], false);
    assert_eq!(
        props["tasks"][2],
        json!({"id": next, "status": "active", "title": "Water ferns", "project_id": project,
        "section_id": section, "parent_id": null, "due_date": "2028-02-29", "due_time": "09:05",
        "priority": 2, "description": "Use rainwater", "completed": false, "labels": [label],
        "recurrence": "monthly", "duration_minutes": 45, "reminder_minutes": 0})
    );

    app.patch(format!("{path}/tasks/{next}"))
        .acting_as(&user)
        .json(json!({"completed": true}))
        .await
        .assert_redirect_to(&path);
    let props = workspace(&app, &user, &path).await;
    assert_eq!(props["tasks"].as_array().unwrap().len(), 4);
    assert_eq!(props["tasks"][3]["due_date"], "2028-03-29");
    assert_eq!(props["tasks"][3]["duration_minutes"], 45);
    assert_eq!(props["tasks"][3]["reminder_minutes"], 0);
    assert_eq!(props["tasks"][3]["completed"], false);

    app.delete(format!("{path}/tasks/{next}"))
        .acting_as(&user)
        .await
        .assert_redirect_to(&path);
    app.delete(format!("{path}/tasks/{next}/permanent"))
        .acting_as(&user)
        .await
        .assert_redirect_to(&path);
    for completed in [false, true] {
        app.patch(&url)
            .acting_as(&user)
            .json(json!({"completed": completed}))
            .await
            .assert_redirect_to(&path);
    }
    assert_eq!(
        workspace(&app, &user, &path).await["tasks"].as_array().unwrap().len(),
        3
    );
}

#[laravel::test]
async fn recurrence_requires_a_date_and_a_top_level_task(app: Application) {
    let (user, path) = setup().await;
    app.post(format!("{path}/tasks"))
        .acting_as(&user)
        .json(json!({"title": "Bad cadence", "due_date": "2028-01-01", "recurrence": "yearly"}))
        .await
        .assert_invalid(&["recurrence"]);
    app.post(format!("{path}/tasks"))
        .acting_as(&user)
        .json(json!({"title": "Undated", "recurrence": "daily"}))
        .await
        .assert_invalid(&["due_date"]);
    app.post(format!("{path}/tasks"))
        .acting_as(&user)
        .json(json!({"title": "Parent"}))
        .await
        .assert_redirect_to(&path);
    let parent = id(&workspace(&app, &user, &path).await, "tasks", 0);
    app.post(format!("{path}/tasks"))
        .acting_as(&user)
        .json(json!({"title": "Child", "parent_id": parent, "due_date": "2028-01-01", "recurrence": "weekly"}))
        .await
        .assert_invalid(&["recurrence"]);
    app.post(format!("{path}/tasks"))
        .acting_as(&user)
        .json(json!({"title": "Start without recurrence", "due_date": "2028-01-01"}))
        .await
        .assert_redirect_to(&path);
    let task = id(&workspace(&app, &user, &path).await, "tasks", 1);
    let url = format!("{path}/tasks/{task}");
    app.patch(&url)
        .acting_as(&user)
        .json(json!({"recurrence": "weekly"}))
        .await
        .assert_redirect_to(&path);
    app.patch(&url)
        .acting_as(&user)
        .json(json!({"due_date": null}))
        .await
        .assert_invalid(&["due_date"]);
    app.patch(&url)
        .acting_as(&user)
        .json(json!({"parent_id": parent}))
        .await
        .assert_invalid(&["recurrence"]);
    let props = workspace(&app, &user, &path).await;
    assert_eq!(props["tasks"].as_array().unwrap().len(), 2);
    assert_eq!(props["tasks"][1]["recurrence"], "weekly");
    assert_eq!(props["tasks"][1]["due_date"], "2028-01-01");
    assert_eq!(props["tasks"][1]["parent_id"], Value::Null);

    app.patch(&url)
        .acting_as(&user)
        .json(json!({"recurrence": null, "due_date": null, "parent_id": parent, "completed": true}))
        .await
        .assert_redirect_to(&path);
    let props = workspace(&app, &user, &path).await;
    assert_eq!(props["tasks"].as_array().unwrap().len(), 2);
    assert_eq!(props["tasks"][1]["recurrence"], Value::Null);
    assert_eq!(props["tasks"][1]["parent_id"], parent);
    assert_eq!(props["tasks"][1]["due_date"], Value::Null);
    assert_eq!(props["tasks"][1]["completed"], true);
}

#[laravel::test]
async fn recurrence_uses_the_saved_date_and_rejects_overflow(app: Application) {
    let (user, path) = setup().await;
    for (index, recurrence, due, expected) in [
        (0, "daily", "2000-02-28", "2000-02-29"),
        (2, "weekly", "2000-12-27", "2001-01-03"),
    ] {
        app.post(format!("{path}/tasks"))
            .acting_as(&user)
            .json(json!({"title": recurrence, "due_date": due, "recurrence": recurrence}))
            .await
            .assert_redirect_to(&path);
        let task = id(&workspace(&app, &user, &path).await, "tasks", index);
        app.patch(format!("{path}/tasks/{task}"))
            .acting_as(&user)
            .json(json!({"completed": true}))
            .await
            .assert_redirect_to(&path);
        let props = workspace(&app, &user, &path).await;
        assert_eq!(props["tasks"].as_array().unwrap().len(), index + 2);
        assert_eq!(props["tasks"][index + 1]["due_date"], expected);
        assert_eq!(props["tasks"][index + 1]["recurrence"], recurrence);
        assert_eq!(props["tasks"][index + 1]["completed"], false);
    }
    app.post(format!("{path}/tasks"))
        .acting_as(&user)
        .json(json!({"title": "Historical", "due_date": "2027-01-31", "recurrence": "monthly", "completed": true}))
        .await
        .assert_redirect_to(&path);
    assert_eq!(
        workspace(&app, &user, &path).await["tasks"].as_array().unwrap().len(),
        5
    );

    app.post(format!("{path}/tasks"))
        .acting_as(&user)
        .json(json!({"title": "Last date", "due_date": "9999-12-31", "recurrence": "daily"}))
        .await
        .assert_redirect_to(&path);
    let task = id(&workspace(&app, &user, &path).await, "tasks", 5);
    app.patch(format!("{path}/tasks/{task}"))
        .acting_as(&user)
        .json(json!({"completed": true, "title": "Not saved"}))
        .await
        .assert_invalid(&["due_date"]);
    let props = workspace(&app, &user, &path).await;
    assert_eq!(props["tasks"].as_array().unwrap().len(), 6);
    assert_eq!(props["tasks"][5]["title"], "Last date");
    assert_eq!(props["tasks"][5]["completed"], false);
}

#[laravel::test]
async fn recurrence_advances_by_custom_intervals(app: Application) {
    let (user, path) = setup().await;
    let pattern = json!({"interval": 2});
    for (index, recurrence, due, expected) in [
        (0, "daily", "2000-02-28", "2000-03-01"),
        (2, "weekly", "2000-12-27", "2001-01-10"),
        (4, "monthly", "2001-07-31", "2001-09-30"),
    ] {
        app.post(format!("{path}/tasks"))
            .acting_as(&user)
            .json(
                json!({"title": recurrence, "due_date": due, "recurrence": recurrence, "recurrence_pattern": pattern}),
            )
            .await
            .assert_redirect_to(&path);
        let props = workspace(&app, &user, &path).await;
        assert_eq!(props["tasks"][index]["recurrence_pattern"], pattern);
        let task = id(&props, "tasks", index);
        app.patch(format!("{path}/tasks/{task}"))
            .acting_as(&user)
            .json(json!({"completed": true}))
            .await
            .assert_redirect_to(&path);
        let props = workspace(&app, &user, &path).await;
        assert_eq!(props["tasks"].as_array().unwrap().len(), index + 2);
        let next = &props["tasks"][index + 1];
        assert_eq!(next["due_date"], expected);
        assert_eq!(next["recurrence"], recurrence);
        assert_eq!(next["recurrence_pattern"], pattern);
        assert_eq!(next["completed"], false);
    }
}

#[laravel::test]
async fn recurrence_uses_selected_weekdays_in_eligible_weeks(app: Application) {
    let (user, path) = setup().await;
    let pattern = json!({"interval": 2, "weekdays": [5, 1]});
    app.post(format!("{path}/tasks"))
        .acting_as(&user)
        .json(
            json!({"title": "Repeat", "due_date": "2020-12-29", "recurrence": "weekly", "recurrence_pattern": pattern}),
        )
        .await
        .assert_redirect_to(&path);
    for (index, due) in [(0, "2021-01-01"), (1, "2021-01-11"), (2, "2021-01-15")] {
        let task = id(&workspace(&app, &user, &path).await, "tasks", index);
        app.patch(format!("{path}/tasks/{task}"))
            .acting_as(&user)
            .json(json!({"completed": true, "title": "Updated"}))
            .await
            .assert_redirect_to(&path);
        let props = workspace(&app, &user, &path).await;
        assert_eq!(props["tasks"].as_array().unwrap().len(), index + 2);
        assert_eq!(props["tasks"][index + 1]["due_date"], due);
        assert_eq!(props["tasks"][index + 1]["recurrence_pattern"], pattern);
    }
}

#[laravel::test]
async fn recurrence_validates_custom_patterns_and_accepts_legacy_updates(app: Application) {
    let (user, path) = setup().await;
    let tasks_url = format!("{path}/tasks");
    for (cadence, pattern) in [
        (Some("daily"), json!({"interval": 0})),
        (Some("daily"), json!({"interval": 1000})),
        (Some("weekly"), json!({"interval": 1, "weekdays": []})),
        (Some("weekly"), json!({"interval": 1, "weekdays": [0, 8]})),
        (Some("weekly"), json!({"interval": 1, "weekdays": [2, 2]})),
        (Some("monthly"), json!({"interval": 1, "weekdays": [2]})),
        (None, json!({"interval": 2})),
    ] {
        app.post(&tasks_url)
            .acting_as(&user)
            .json(json!({"title": "Invalid", "due_date": "2021-01-01", "recurrence": cadence, "recurrence_pattern": pattern}))
            .await
            .assert_invalid(&["recurrence_pattern"]);
    }
    let pattern = json!({"interval": 1, "weekdays": [5]});
    app.post(&tasks_url)
        .acting_as(&user)
        .json(json!({"title": "No date", "recurrence": "weekly", "recurrence_pattern": pattern}))
        .await
        .assert_invalid(&["due_date"]);
    app.post(&tasks_url)
        .acting_as(&user)
        .json(json!({"title": "Parent"}))
        .await
        .assert_redirect_to(&path);
    let parent = id(&workspace(&app, &user, &path).await, "tasks", 0);
    app.post(&tasks_url)
        .acting_as(&user)
        .json(json!({"title": "Child", "due_date": "2021-01-01", "parent_id": parent, "recurrence": "weekly", "recurrence_pattern": pattern}))
        .await
        .assert_invalid(&["recurrence"]);
    app.post(&tasks_url)
        .acting_as(&user)
        .json(json!({"title": "Repeat", "due_date": "2021-01-01", "recurrence": "weekly"}))
        .await
        .assert_redirect_to(&path);
    let task = id(&workspace(&app, &user, &path).await, "tasks", 1);
    let url = format!("{tasks_url}/{task}");
    app.patch(&url)
        .acting_as(&user)
        .json(json!({"recurrence_pattern": pattern}))
        .await
        .assert_redirect_to(&path);
    assert_eq!(
        workspace(&app, &user, &path).await["tasks"][1]["recurrence_pattern"],
        pattern
    );
    app.patch(&url)
        .acting_as(&user)
        .json(json!({"recurrence": "daily"}))
        .await
        .assert_redirect_to(&path);
    let props = workspace(&app, &user, &path).await;
    assert_eq!(props["tasks"].as_array().unwrap().len(), 2);
    assert_eq!(props["tasks"][1]["recurrence"], "daily");
    assert!(props["tasks"][1].get("recurrence_pattern").is_none());
    app.patch(&url)
        .acting_as(&user)
        .json(json!({"recurrence": "weekly", "recurrence_pattern": pattern}))
        .await
        .assert_redirect_to(&path);
    app.patch(&url)
        .acting_as(&user)
        .json(json!({"recurrence": null, "due_date": null, "completed": true}))
        .await
        .assert_redirect_to(&path);
    let props = workspace(&app, &user, &path).await;
    assert_eq!(props["tasks"].as_array().unwrap().len(), 2);
    assert_eq!(props["tasks"][1]["recurrence"], Value::Null);
    assert!(props["tasks"][1].get("recurrence_pattern").is_none());
}
