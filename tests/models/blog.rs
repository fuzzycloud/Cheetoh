use cheetoh::{
    app::App,
    models::users::{Model as User, RegisterParams},
};
use loco_rs::testing::prelude::*;
use sea_orm::{ConnectionTrait, Statement};
use serial_test::serial;

// Removing the migration, default visibility, or foreign keys must break this test.
#[tokio::test]
#[serial]
async fn blog_domain() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let author = User::create_with_password(
        db,
        &RegisterParams {
            email: "writer@example.com".into(),
            password: "correct-horse-battery".into(),
            name: "Writer".into(),
        },
    )
    .await
    .unwrap();
    let backend = db.get_database_backend();
    db.execute_raw(Statement::from_sql_and_values(
        backend,
        "INSERT INTO articles (author_id, title, body) VALUES ($1, $2, $3)",
        [
            author.id.into(),
            "A small publishing tool".into(),
            "A complete article body.".into(),
        ],
    ))
    .await
    .unwrap();
    for (title, body) in [("", "Long enough body"), ("Title", "short")] {
        assert!(db
            .execute_raw(Statement::from_sql_and_values(
                backend,
                "INSERT INTO articles (author_id, title, body) VALUES ($1, $2, $3)",
                [author.id.into(), title.into(), body.into()]
            ))
            .await
            .is_err());
    }
    let article = db
        .query_one_raw(Statement::from_string(
            backend,
            "SELECT id, status FROM articles".to_string(),
        ))
        .await
        .unwrap()
        .unwrap();
    let id: i32 = article.try_get("", "id").unwrap();
    assert_eq!(article.try_get::<String>("", "status").unwrap(), "private");
    assert!(db
        .execute_raw(Statement::from_sql_and_values(
            backend,
            "UPDATE articles SET status = 'unknown' WHERE id = $1",
            [id.into()]
        ))
        .await
        .is_err());
    assert!(db
        .execute_raw(Statement::from_sql_and_values(
            backend,
            "DELETE FROM users WHERE id = $1",
            [author.id.into()]
        ))
        .await
        .is_err());
    db.execute_raw(Statement::from_sql_and_values(
        backend,
        "INSERT INTO comments (article_id, commenter, body) VALUES ($1, $2, $3)",
        [id.into(), "Reader".into(), "I enjoyed this article.".into()],
    ))
    .await
    .unwrap();
    db.execute_raw(Statement::from_sql_and_values(
        backend,
        "DELETE FROM articles WHERE id = $1",
        [id.into()],
    ))
    .await
    .unwrap();
    let row = db
        .query_one_raw(Statement::from_string(
            backend,
            "SELECT COUNT(*) AS n FROM comments".to_string(),
        ))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(row.try_get::<i64>("", "n").unwrap(), 0);
}

#[tokio::test]
#[serial]
async fn demo_seed_is_repeatable() {
    use loco_rs::task::{Task, Vars};
    use sea_orm::{EntityTrait, PaginatorTrait};
    let boot = boot_test::<App>().await.unwrap();
    cheetoh::tasks::demo::Demo
        .run(&boot.app_context, &Vars::default())
        .await
        .unwrap();
    cheetoh::tasks::demo::Demo
        .run(&boot.app_context, &Vars::default())
        .await
        .unwrap();
    assert_eq!(
        cheetoh::models::articles::Entity::find()
            .count(&boot.app_context.db)
            .await
            .unwrap(),
        3
    );
    let user = User::find_by_email(&boot.app_context.db, "writer@example.com")
        .await
        .unwrap();
    assert!(user.verify_password("write-something-good"));
}

#[tokio::test]
#[serial]
async fn models_reject_unicode_blank_content() {
    use cheetoh::models::{articles, comments};
    use sea_orm::{ActiveModelTrait, Set};
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let author = User::create_with_password(
        db,
        &RegisterParams {
            email: "unicode@example.com".into(),
            password: "long-password".into(),
            name: "Author".into(),
        },
    )
    .await
    .unwrap();
    assert!(articles::ActiveModel {
        author_id: Set(author.id),
        title: Set("\u{00a0}".into()),
        body: Set("A complete article body.".into()),
        ..Default::default()
    }
    .insert(db)
    .await
    .is_err());
    let article = articles::ActiveModel {
        author_id: Set(author.id),
        title: Set("A valid title".into()),
        body: Set("A complete article body.".into()),
        ..Default::default()
    }
    .insert(db)
    .await
    .unwrap();
    assert!(comments::ActiveModel {
        article_id: Set(article.id),
        commenter: Set("\u{00a0}".into()),
        body: Set("A comment".into()),
        ..Default::default()
    }
    .insert(db)
    .await
    .is_err());
}

#[tokio::test]
#[serial]
async fn comment_insert_rechecks_publication_atomically() {
    use cheetoh::models::{articles, comments};
    use sea_orm::{ActiveModelTrait, EntityTrait, IntoActiveModel, PaginatorTrait, Set};
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let author = User::create_with_password(
        db,
        &RegisterParams {
            email: "race@example.com".into(),
            password: "long-password".into(),
            name: "Author".into(),
        },
    )
    .await
    .unwrap();
    let article = articles::ActiveModel {
        author_id: Set(author.id),
        title: Set("A public article".into()),
        body: Set("A complete article body.".into()),
        status: Set("public".into()),
        ..Default::default()
    }
    .insert(db)
    .await
    .unwrap();
    let id = article.id;
    let mut hidden = article.into_active_model();
    hidden.status = Set("private".into());
    hidden.update(db).await.unwrap();
    assert!(
        comments::Model::create_public(db, id, "Guest", "A late comment")
            .await
            .unwrap()
            .is_none()
    );
    assert_eq!(comments::Entity::find().count(db).await.unwrap(), 0);
    articles::Entity::delete_by_id(id).exec(db).await.unwrap();
    assert!(
        comments::Model::create_public(db, id, "Guest", "Another late comment")
            .await
            .unwrap()
            .is_none()
    );
}
