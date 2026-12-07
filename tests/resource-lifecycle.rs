use app::models::{User, Workspace};
use laravel::testing::prelude::*;
use nid::Nanoid;
use serde_json::Value;

async fn planner(app: &Application, user: &User, path: &str) -> Value {
    let response = app.get(path).acting_as(user).await;
    response.assert_ok();
    Value::Object(response.assert_inertia().page().props.clone())
}

fn resource_id(data: &Value) -> String {
    let id = data["id"].as_str().expect("text ID");
    assert!(Nanoid::<21>::try_from_str(id).is_ok());
    id.to_owned()
}

#[laravel::test(app = app::testing::authenticated)]
async fn planner_resources_can_draft_publish_trash_restore_and_purge(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let workspace = Workspace::create_with_owner("Lifecycle", &user.id).await?;
    let path = format!("/workspaces/{}", workspace.id);
    let mut project_id = String::new();
    for (kind, mut input) in [
        ("projects", json!({"name": "Project", "status": "draft"})),
        ("sections", json!({"name": "Section", "status": "draft"})),
        ("labels", json!({"name": "Label", "status": "draft"})),
        (
            "tasks",
            json!({"title": "Task", "status": "draft", "deadline": "2030-01-02"}),
        ),
    ] {
        if kind == "sections" {
            input["project_id"] = json!(project_id);
        }
        app.post(format!("{path}/{kind}"))
            .acting_as(&user)
            .json(input)
            .await
            .assert_redirect_to(&path);
        let props = planner(&app, &user, &path).await;
        let id = resource_id(&props[kind][0]);
        let endpoint = format!("{path}/{kind}/{id}");
        let trash = format!("{endpoint}/trash");
        let purge = format!("{endpoint}/permanent");
        let deadline = if kind == "tasks" {
            json!("2030-01-02")
        } else {
            Value::Null
        };
        assert_eq!(props[kind][0]["status"], "draft");
        assert_eq!(props[kind][0]["deadline"], deadline);
        app.delete(&purge).acting_as(&user).await.assert_not_found();
        app.delete(&endpoint).acting_as(&user).await.assert_redirect_to(&path);
        let trashed = planner(&app, &user, &path).await;
        assert_eq!(trashed[kind][0]["status"], "in_trash");
        assert_eq!(trashed[kind][0]["deadline"], deadline);
        app.delete(&trash).acting_as(&user).await.assert_redirect_to(&path);
        let restored = planner(&app, &user, &path).await;
        assert_eq!(restored[kind][0]["status"], "draft");
        assert_eq!(restored[kind][0]["deadline"], deadline);
        app.patch(&endpoint)
            .acting_as(&user)
            .json(json!({"status": "active"}))
            .await
            .assert_redirect_to(&path);
        let published = planner(&app, &user, &path).await;
        assert_eq!(published[kind][0]["status"], "active");
        assert_eq!(published[kind][0]["deadline"], deadline);
        if kind == "projects" {
            project_id = id;
            continue;
        }
        app.delete(&endpoint).acting_as(&user).await.assert_redirect_to(&path);
        app.delete(&purge).acting_as(&user).await.assert_redirect_to(&path);
        assert_eq!(planner(&app, &user, &path).await[kind], json!([]));
    }
    let project = format!("{path}/projects/{project_id}");
    app.delete(&project).acting_as(&user).await.assert_redirect_to(&path);
    app.delete(format!("{project}/permanent"))
        .acting_as(&user)
        .await
        .assert_redirect_to(&path);
    assert_eq!(planner(&app, &user, &path).await["projects"], json!([]));
    Ok(())
}

#[laravel::test(app = app::testing::authenticated)]
async fn inactive_ancestors_hide_tasks_without_breaking_links(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let outsider = User::factory().create().await?;
    let workspace = Workspace::create_with_owner("Lifecycle visibility", &owner.id).await?;
    let other = Workspace::create_with_owner("Different workspace", &outsider.id).await?;
    let path = format!("/workspaces/{}", workspace.id);
    let other_path = format!("/workspaces/{}", other.id);
    app.post(format!("{path}/projects"))
        .acting_as(&owner)
        .json(json!({"name": "Hide project"}))
        .await
        .assert_redirect_to(&path);
    let project = resource_id(&planner(&app, &owner, &path).await["projects"][0]);
    app.post(format!("{path}/tasks"))
        .acting_as(&owner)
        .json(json!({"title": "Visible parent", "project_id": project, "due_date": "2030-01-01"}))
        .await
        .assert_redirect_to(&path);
    let root = resource_id(&planner(&app, &owner, &path).await["tasks"][0]);
    app.post(format!("{path}/tasks"))
        .acting_as(&owner)
        .json(json!({"title": "Visible child", "project_id": project, "parent_id": root, "due_date": "2030-01-01"}))
        .await
        .assert_redirect_to(&path);
    let child = resource_id(&planner(&app, &owner, &path).await["tasks"][1]);
    let project_path = format!("{path}/projects/{project}");
    let feed = format!("{path}/calendar.ics");
    app.get(&feed).acting_as(&owner).await.assert_see("Visible child");
    app.delete(&project_path)
        .acting_as(&owner)
        .await
        .assert_redirect_to(&path);
    app.delete(format!("{other_path}/projects/{project}/permanent"))
        .acting_as(&outsider)
        .await
        .assert_not_found();
    app.delete(format!("{project_path}/trash"))
        .acting_as(&outsider)
        .await
        .assert_not_found();
    let hidden = planner(&app, &owner, &path).await;
    assert_eq!(hidden["activeTaskIds"], json!([]));
    assert_eq!(hidden["tasks"][1]["id"], child);
    assert_eq!(hidden["tasks"][1]["parent_id"], root);
    app.get(&feed).acting_as(&owner).await.assert_dont_see("Visible child");
    app.patch(&project_path)
        .acting_as(&owner)
        .json(json!({"status": "active"}))
        .await
        .assert_not_found();
    app.delete(format!("{project_path}/trash"))
        .acting_as(&owner)
        .await
        .assert_redirect_to(&path);
    app.get(&feed).acting_as(&owner).await.assert_see("Visible child");
    assert_eq!(
        planner(&app, &owner, &path).await["activeTaskIds"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    Ok(())
}
