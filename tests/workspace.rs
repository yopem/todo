use laravel::testing::prelude::*;
use serde_json::Value;

async fn workspace(app: &Application) -> Value {
    let response = app.get("/").header("X-Inertia", "true").await;
    response.assert_ok();
    let page = response.json();
    assert_eq!(page["component"], "Workspace");
    page["props"].clone()
}

fn id(props: &Value, list: &str, index: usize) -> i64 {
    props[list][index]["id"].as_i64().expect("numeric ID")
}

#[laravel::test]
async fn workspace_persists_task_details_and_partial_updates(app: Application) {
    let props = workspace(&app).await;
    for list in ["projects", "sections", "labels", "tasks"] {
        assert_eq!(props[list], json!([]));
    }

    app.post("/projects")
        .json(json!({"name": "Home", "color": "#aa0000"}))
        .await
        .assert_redirect_to("/");
    app.post("/labels")
        .json(json!({"name": "Errands", "color": "#008000"}))
        .await
        .assert_redirect_to("/");
    let props = workspace(&app).await;
    let project = id(&props, "projects", 0);
    let label = id(&props, "labels", 0);

    app.patch(format!("/projects/{project}"))
        .json(json!({"name": "Household"}))
        .await
        .assert_redirect_to("/");
    app.patch(format!("/labels/{label}"))
        .json(json!({"color": "#0000aa"}))
        .await
        .assert_redirect_to("/");
    app.post("/sections")
        .json(json!({"project_id": project, "name": "Kitchen"}))
        .await
        .assert_redirect_to("/");
    let section = id(&workspace(&app).await, "sections", 0);
    app.patch(format!("/sections/{section}"))
        .json(json!({"name": "Shopping"}))
        .await
        .assert_redirect_to("/");
    app.post("/tasks")
        .json(json!({
            "title": "Buy milk", "description": "Two bottles", "project_id": project,
            "section_id": section, "due_date": "2028-02-29", "due_time": "09:05",
            "priority": 1, "labels": [label, label]
        }))
        .await
        .assert_redirect_to("/");
    let task = id(&workspace(&app).await, "tasks", 0);
    app.patch(format!("/tasks/{task}"))
        .json(json!({"completed": true, "description": null}))
        .await
        .assert_redirect_to("/");

    let props = workspace(&app).await;
    assert_eq!(
        props["projects"],
        json!([{"id": project, "name": "Household", "color": "#aa0000"}])
    );
    assert_eq!(
        props["labels"],
        json!([{"id": label, "name": "Errands", "color": "#0000aa"}])
    );
    assert_eq!(
        props["sections"],
        json!([{"id": section, "project_id": project, "name": "Shopping"}])
    );
    assert_eq!(
        props["tasks"],
        json!([{
            "id": task, "title": "Buy milk", "project_id": project, "section_id": section,
            "parent_id": null, "description": null, "due_date": "2028-02-29", "due_time": "09:05",
            "priority": 1, "completed": true, "labels": [label]
        }])
    );

    app.patch(format!("/tasks/{task}"))
        .json(json!({"due_date": null, "due_time": null, "labels": []}))
        .await
        .assert_redirect_to("/");
    let props = workspace(&app).await;
    assert_eq!(props["tasks"][0]["due_date"], Value::Null);
    assert_eq!(props["tasks"][0]["due_time"], Value::Null);
    assert_eq!(props["tasks"][0]["labels"], json!([]));
}

#[laravel::test]
async fn invalid_mutations_do_not_change_workspace(app: Application) {
    app.post("/projects")
        .json(json!({"name": "  "}))
        .await
        .assert_invalid(&["name"]);
    app.post("/labels")
        .json(json!({"name": "Tag", "color": null}))
        .await
        .assert_invalid(&["color"]);
    app.post("/sections")
        .json(json!({"name": "Section", "project_id": 0}))
        .await
        .assert_invalid(&["project_id"]);
    app.post("/tasks")
        .json(json!({"title": ""}))
        .await
        .assert_invalid(&["title"]);
    app.post("/tasks")
        .json(json!({"title": "Invalid", "priority": 5, "due_date": "2027-02-29", "due_time": "24:00"}))
        .await
        .assert_invalid(&["priority", "due_date", "due_time"]);
    app.post("/projects")
        .json(json!({"name": "First"}))
        .await
        .assert_redirect();
    let project = id(&workspace(&app).await, "projects", 0);
    app.post("/sections")
        .json(json!({"name": "Section", "project_id": project}))
        .await
        .assert_redirect();
    let section = id(&workspace(&app).await, "sections", 0);
    app.post("/tasks")
        .json(json!({"title": "Wrong section", "section_id": section}))
        .await
        .assert_invalid(&["section_id"]);
    app.post("/tasks")
        .json(json!({"title": "Root"}))
        .await
        .assert_redirect();
    let task = id(&workspace(&app).await, "tasks", 0);
    app.post("/tasks")
        .json(json!({"title": "Wrong project", "parent_id": task, "project_id": project}))
        .await
        .assert_invalid(&["parent_id"]);
    app.post("/tasks")
        .json(json!({"title": "Child", "parent_id": task}))
        .await
        .assert_redirect();
    let child = id(&workspace(&app).await, "tasks", 1);

    for parent in [task, child] {
        app.patch(format!("/tasks/{task}"))
            .json(json!({"parent_id": parent}))
            .await
            .assert_invalid(&["parent_id"]);
    }
    app.patch(format!("/tasks/{task}"))
        .json(json!({"title": "Not saved", "labels": [0]}))
        .await
        .assert_invalid(&["labels"]);
    app.patch(format!("/tasks/{task}"))
        .json(json!({"completed": null}))
        .await
        .assert_invalid(&["completed"]);
    app.delete("/tasks/0").await.assert_not_found();
    app.patch("/projects/0")
        .json(json!({"name": "Unknown"}))
        .await
        .assert_not_found();
    app.get("/not-a-view").await.assert_not_found();

    let props = workspace(&app).await;
    assert_eq!(props["tasks"].as_array().unwrap().len(), 2);
    assert_eq!(
        props["tasks"][0],
        json!({
            "id": task, "title": "Root", "project_id": null, "section_id": null,
            "parent_id": null, "description": null, "due_date": null, "due_time": null,
            "priority": 4, "completed": false, "labels": []
        })
    );
    assert_eq!(props["tasks"][1]["parent_id"], task);
}

#[laravel::test]
async fn moves_and_deletions_preserve_workspace_relationships(app: Application) {
    for name in ["First", "Second"] {
        app.post("/projects")
            .json(json!({"name": name}))
            .await
            .assert_redirect();
    }
    app.post("/labels")
        .json(json!({"name": "Keep tasks"}))
        .await
        .assert_redirect();
    let props = workspace(&app).await;
    let first = id(&props, "projects", 0);
    let second = id(&props, "projects", 1);
    let label = id(&props, "labels", 0);
    app.post("/sections")
        .json(json!({"name": "Section", "project_id": first}))
        .await
        .assert_redirect();
    let section = id(&workspace(&app).await, "sections", 0);

    app.post("/tasks")
        .json(json!({"title": "Parent", "project_id": first, "section_id": section, "labels": [label]}))
        .await
        .assert_redirect();
    let parent = id(&workspace(&app).await, "tasks", 0);
    app.post("/tasks")
        .json(json!({"title": "Child", "parent_id": parent, "project_id": first, "section_id": section}))
        .await
        .assert_redirect();
    let child = id(&workspace(&app).await, "tasks", 1);
    app.post("/tasks")
        .json(json!({"title": "Grandchild", "parent_id": child, "project_id": first, "section_id": section}))
        .await
        .assert_redirect();
    app.post("/tasks")
        .json(json!({"title": "Inbox task"}))
        .await
        .assert_redirect();

    app.patch(format!("/sections/{section}"))
        .json(json!({"project_id": second}))
        .await
        .assert_redirect();
    for task in &workspace(&app).await["tasks"].as_array().unwrap()[..3] {
        assert_eq!(task["project_id"], second);
    }
    app.delete(format!("/labels/{label}")).await.assert_redirect_to("/");
    app.delete(format!("/sections/{section}")).await.assert_redirect_to("/");
    let props = workspace(&app).await;
    assert_eq!(props["labels"], json!([]));
    assert_eq!(props["sections"], json!([]));
    for task in &props["tasks"].as_array().unwrap()[..3] {
        assert_eq!(task["project_id"], second);
        assert_eq!(task["section_id"], Value::Null);
        assert_eq!(task["labels"], json!([]));
    }

    app.patch(format!("/tasks/{parent}"))
        .json(json!({"project_id": first}))
        .await
        .assert_redirect();
    for task in &workspace(&app).await["tasks"].as_array().unwrap()[..3] {
        assert_eq!(task["project_id"], first);
    }
    app.delete(format!("/tasks/{child}")).await.assert_redirect_to("/");
    let props = workspace(&app).await;
    assert_eq!(props["tasks"].as_array().unwrap().len(), 2);
    assert_eq!(props["tasks"][0]["id"], parent);
    app.delete(format!("/projects/{first}")).await.assert_redirect_to("/");
    let props = workspace(&app).await;
    assert_eq!(props["projects"].as_array().unwrap().len(), 1);
    assert_eq!(props["tasks"].as_array().unwrap().len(), 1);
    assert_eq!(props["tasks"][0]["title"], "Inbox task");
}
