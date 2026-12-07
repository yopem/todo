use app::models::{User, Workspace};
use laravel::testing::prelude::*;
use serde_json::Value;

async fn planner(app: &Application, user: &User, path: &str) -> Value {
    let response = app.get(path).acting_as(user).await;
    response.assert_ok();
    Value::Object(response.assert_inertia().page().props.clone())
}

async fn add(app: &Application, user: &User, path: &str, kind: &str, input: Value) -> String {
    app.post(format!("{path}/{kind}"))
        .acting_as(user)
        .json(input)
        .await
        .assert_redirect_to(path);
    planner(app, user, path).await[kind].as_array().unwrap().last().unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned()
}

#[laravel::test(app = app::testing::authenticated)]
async fn snapshot_survives_source_purge_and_creates_independent_projects(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let workspace = Workspace::create_with_owner("Planning", &user.id).await?;
    let path = format!("/workspaces/{}", workspace.id);
    let project = add(
        &app,
        &user,
        &path,
        "projects",
        json!({"name": "Launch", "color": "#16a34a"}),
    )
    .await;
    let section = add(
        &app,
        &user,
        &path,
        "sections",
        json!({"project_id": project, "name": "Prepare"}),
    )
    .await;
    add(
        &app,
        &user,
        &path,
        "sections",
        json!({"project_id": project, "name": "Empty"}),
    )
    .await;
    let draft_section = add(
        &app,
        &user,
        &path,
        "sections",
        json!({"project_id": project, "name": "Draft section", "status": "draft"}),
    )
    .await;
    let trash_section = add(
        &app,
        &user,
        &path,
        "sections",
        json!({"project_id": project, "name": "Trash section"}),
    )
    .await;
    app.delete(format!("{path}/sections/{trash_section}"))
        .acting_as(&user)
        .await
        .assert_redirect_to(&path);
    let label = add(&app, &user, &path, "labels", json!({"name": "Personal tag"})).await;
    let root = add(&app, &user, &path, "tasks", json!({"project_id": project, "section_id": section, "title": "Ship", "description": "Checklist", "priority": 2, "labels": [label], "due_date": "2030-01-01", "due_time": "09:00", "duration_minutes": 30, "reminder_minutes": 15, "recurrence": "weekly"})).await;
    let child = add(
        &app,
        &user,
        &path,
        "tasks",
        json!({"project_id": project, "section_id": section, "title": "Check", "parent_id": root}),
    )
    .await;
    let leaf = add(
        &app,
        &user,
        &path,
        "tasks",
        json!({"project_id": project, "section_id": section, "title": "Review", "parent_id": child}),
    )
    .await;
    let done = add(
        &app,
        &user,
        &path,
        "tasks",
        json!({"project_id": project, "title": "Done", "completed": true}),
    )
    .await;
    add(
        &app,
        &user,
        &path,
        "tasks",
        json!({"project_id": project, "title": "Open under done", "parent_id": done}),
    )
    .await;
    let draft = add(
        &app,
        &user,
        &path,
        "tasks",
        json!({"project_id": project, "title": "Draft", "status": "draft"}),
    )
    .await;
    add(
        &app,
        &user,
        &path,
        "tasks",
        json!({"project_id": project, "title": "Open under draft", "parent_id": draft}),
    )
    .await;
    let trashed = add(
        &app,
        &user,
        &path,
        "tasks",
        json!({"project_id": project, "title": "Trashed"}),
    )
    .await;
    app.delete(format!("{path}/tasks/{trashed}"))
        .acting_as(&user)
        .await
        .assert_redirect_to(&path);
    add(
        &app,
        &user,
        &path,
        "tasks",
        json!({"project_id": project, "section_id": draft_section, "title": "Open in draft section"}),
    )
    .await;
    let unsectioned = add(
        &app,
        &user,
        &path,
        "tasks",
        json!({"project_id": project, "title": "No section"}),
    )
    .await;
    // A task can move below a parent created after it.
    app.patch(format!("{path}/tasks/{leaf}"))
        .acting_as(&user)
        .json(json!({"parent_id": unsectioned, "section_id": null}))
        .await
        .assert_redirect_to(&path);
    add(&app, &user, &path, "tasks", json!({"title": "Inbox task"})).await;

    let source = format!("{path}/projects/{project}");
    app.post(format!("{source}/template"))
        .acting_as(&user)
        .await
        .assert_redirect_to(&path);
    let templates = &planner(&app, &user, &path).await["projectTemplates"];
    let template = templates[0]["id"].as_str().unwrap();
    assert_eq!(*templates, json!([{"id": template, "name": "Launch"}]));
    app.patch(&source)
        .acting_as(&user)
        .json(json!({"name": "Changed"}))
        .await
        .assert_redirect_to(&path);
    app.delete(&source).acting_as(&user).await.assert_redirect_to(&path);
    app.delete(format!("{source}/permanent"))
        .acting_as(&user)
        .await
        .assert_redirect_to(&path);

    let template_path = format!("{path}/project-templates/{template}");
    let copy_path = format!("{template_path}/projects");
    let mut previous_task_ids = vec![root, child, leaf, unsectioned];
    let mut previous_section = section;
    for name in ["First copy", "Second copy"] {
        let response = app.post(&copy_path).acting_as(&user).json(json!({"name": name})).await;
        response.assert_redirect();
        let props = planner(&app, &user, &path).await;
        let copy = props["projects"]
            .as_array()
            .unwrap()
            .iter()
            .find(|project| project["name"] == name)
            .unwrap();
        let id = copy["id"].as_str().unwrap();
        response.assert_redirect_to(format!("{path}/projects/{id}"));
        assert_ne!(id, project);
        assert_eq!(copy["color"], "#16a34a");
        assert_eq!(copy["status"], "active");
        let sections: Vec<_> = props["sections"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|section| section["project_id"] == id)
            .collect();
        assert_eq!(
            sections.iter().map(|section| &section["name"]).collect::<Vec<_>>(),
            vec!["Prepare", "Empty"]
        );
        assert_ne!(sections[0]["id"], previous_section);
        previous_section = sections[0]["id"].as_str().unwrap().to_owned();
        let tasks: Vec<_> = props["tasks"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|task| task["project_id"] == id)
            .collect();
        assert_eq!(
            tasks.iter().map(|task| &task["title"]).collect::<Vec<_>>(),
            vec!["Ship", "Check", "Review", "No section"]
        );
        assert_eq!(tasks[0]["description"], "Checklist");
        assert_eq!(tasks[0]["priority"], 2);
        assert_eq!(tasks[0]["section_id"], sections[0]["id"]);
        assert_eq!(tasks[1]["section_id"], sections[0]["id"]);
        assert!(tasks[3]["section_id"].is_null());
        assert_eq!(tasks[1]["parent_id"], tasks[0]["id"]);
        assert_eq!(tasks[2]["parent_id"], tasks[3]["id"]);
        for task in tasks {
            let id = task["id"].as_str().unwrap().to_owned();
            assert!(!previous_task_ids.contains(&id));
            previous_task_ids.push(id);
            assert_eq!(task["status"], "active");
            assert_eq!(task["completed"], false);
            assert_eq!(task["labels"], json!([]));
            for field in [
                "due_date",
                "due_time",
                "duration_minutes",
                "reminder_minutes",
                "recurrence",
            ] {
                assert!(task[field].is_null(), "{field}");
            }
        }
    }
    app.delete(&template_path)
        .acting_as(&user)
        .await
        .assert_redirect_to(&path);
    app.post(&copy_path)
        .acting_as(&user)
        .json(json!({"name": "Gone"}))
        .await
        .assert_not_found();
    let props = planner(&app, &user, &path).await;
    assert_eq!(props["projectTemplates"], json!([]));
    assert_eq!(props["projects"].as_array().unwrap().len(), 2);
    Ok(())
}

#[laravel::test(app = app::testing::authenticated)]
async fn templates_require_the_creators_account_and_workspace(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let member = User::factory().create().await?;
    let outsider = User::factory().create().await?;
    let workspace = Workspace::create_with_owner("Team", &owner.id).await?;
    let other = Workspace::create_with_owner("Other", &member.id).await?;
    let path = format!("/workspaces/{}", workspace.id);
    let other_path = format!("/workspaces/{}", other.id);
    app.post(format!("{path}/members"))
        .acting_as(&owner)
        .json(json!({"email": member.email}))
        .await
        .assert_no_content();
    let project = add(
        &app,
        &owner,
        &path,
        "projects",
        json!({"name": "Launch", "status": "draft"}),
    )
    .await;
    let source = format!("{path}/projects/{project}");
    let save = format!("{source}/template");
    app.post(&save)
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    app.post(&save).acting_as(&member).await.assert_not_found();
    app.patch(&source)
        .acting_as(&owner)
        .json(json!({"status": "active"}))
        .await
        .assert_redirect_to(&path);
    app.post(&save).acting_as(&outsider).await.assert_not_found();
    app.post(format!("{other_path}/projects/{project}/template"))
        .acting_as(&member)
        .await
        .assert_not_found();
    app.post(&save).acting_as(&member).await.assert_redirect_to(&path);
    app.delete(&source).acting_as(&owner).await.assert_redirect_to(&path);
    app.post(&save).acting_as(&member).await.assert_not_found();

    let listed = planner(&app, &member, &path).await;
    assert_eq!(listed["projectTemplates"].as_array().unwrap().len(), 1);
    let template = listed["projectTemplates"][0]["id"].as_str().unwrap();
    assert_eq!(planner(&app, &owner, &path).await["projectTemplates"], json!([]));
    assert_eq!(planner(&app, &member, &other_path).await["projectTemplates"], json!([]));
    let template_path = format!("{path}/project-templates/{template}");
    let copy_path = format!("{template_path}/projects");
    let data = json!({"name": "Copy"});
    app.post(&copy_path).json(data.clone()).await.assert_unauthorized();
    app.delete(&template_path)
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    for actor in [&owner, &outsider] {
        app.post(&copy_path)
            .acting_as(actor)
            .json(data.clone())
            .await
            .assert_not_found();
        app.delete(&template_path).acting_as(actor).await.assert_not_found();
    }
    let foreign = format!("{other_path}/project-templates/{template}");
    app.post(format!("{foreign}/projects"))
        .acting_as(&member)
        .json(data)
        .await
        .assert_not_found();
    app.delete(&foreign).acting_as(&member).await.assert_not_found();
    app.post(&copy_path)
        .acting_as(&member)
        .header("Accept", "application/json")
        .json(json!({"name": "  "}))
        .await
        .assert_status(422);
    assert_eq!(
        planner(&app, &member, &path).await["projects"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    app.post(&copy_path)
        .acting_as(&member)
        .json(json!({"name": "Empty copy"}))
        .await
        .assert_redirect();
    app.delete(format!("{path}/members/{}", member.id))
        .acting_as(&owner)
        .await
        .assert_no_content();
    app.get(&path).acting_as(&member).await.assert_not_found();
    app.post(&copy_path)
        .acting_as(&member)
        .json(json!({"name": "Revoked"}))
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn anonymous_workspace_access_does_not_enable_private_templates(app: Application) -> laravel::Result<()> {
    let response = app.get("/").await;
    let location = response.headers()["location"].to_str().unwrap();
    let path = location.strip_suffix("/today").unwrap();
    let response = app.get(path).await;
    response.assert_ok();
    assert_eq!(response.assert_inertia().page().props["projectTemplates"], json!([]));
    app.post(format!("{path}/projects"))
        .json(json!({"name": "Anonymous project"}))
        .await
        .assert_redirect_to(path);
    let response = app.get(path).await;
    let inertia = response.assert_inertia();
    let project = &inertia.page().props["projects"][0];
    let id = project["id"].as_str().unwrap();
    app.post(format!("{path}/projects/{id}/template"))
        .await
        .assert_forbidden();
    app.post(format!("{path}/project-templates/{id}/projects"))
        .json(json!({"name": "Copy"}))
        .await
        .assert_forbidden();
    app.delete(format!("{path}/project-templates/{id}"))
        .await
        .assert_forbidden();
    Ok(())
}
