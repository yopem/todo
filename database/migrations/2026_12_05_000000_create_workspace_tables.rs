use laravel::db::{AnyTransaction, col};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("projects", |table| {
            table.id();
            table.string("name").length(255);
            table.string("color").length(32);
        })
        .await?;

    tx.schema()
        .create("sections", |table| {
            table.id();
            table.foreign_id("project_id").constrained().cascade_on_delete();
            table.string("name").length(255);
            table.index(["project_id"]);
        })
        .await?;

    tx.schema()
        .create("labels", |table| {
            table.id();
            table.string("name").length(255);
            table.string("color").length(32);
        })
        .await?;

    tx.schema()
        .create("tasks", |table| {
            table.id();
            table.foreign_id("project_id").nullable().constrained().cascade_on_delete();
            table.foreign_id("section_id").nullable().constrained().null_on_delete();
            table.foreign_id("parent_id").nullable().references("tasks").cascade_on_delete();
            table.string("title").length(255);
            table.text("description").nullable();
            table.string("due_date").length(10).nullable();
            table.string("due_time").length(5).nullable();
            table.small_integer("priority");
            table.boolean("completed");
            table.check("tasks_priority_range", col("priority").ge(1) & col("priority").le(4));
            table.index(["project_id"]);
            table.index(["section_id"]);
            table.index(["parent_id"]);
        })
        .await?;

    tx.schema()
        .create("label_task", |table| {
            table.foreign_id("task_id").constrained().cascade_on_delete();
            table.foreign_id("label_id").constrained().cascade_on_delete();
            table.unique(["task_id", "label_id"]);
            table.index(["label_id"]);
        })
        .await
}
