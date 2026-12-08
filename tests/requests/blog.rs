use cheetoh::{
    app::App,
    models::users::{Model as User, RegisterParams},
};
use loco_rs::testing::prelude::*;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
use serial_test::serial;

fn token(html: &str) -> String {
    html.split("name=\"authenticity_token\" value=\"")
        .nth(1)
        .expect("form includes CSRF token")
        .split('"')
        .next()
        .unwrap()
        .to_owned()
}

#[tokio::test]
#[serial]
async fn blog_lifecycle() {
    request_with_config::<App, _, _>(RequestConfigBuilder::new().save_cookies(true).build(), |server, ctx| async move {
        User::create_with_password(&ctx.db, &RegisterParams { email: "writer@example.com".into(), password: "long-password".into(), name: "Writer".into() }).await.unwrap();
        let home = server.get("/").await;
        home.assert_status_ok();
        assert!(home.text().contains("Cheetoh"));
        server.get("/manage").await.assert_status_see_other();
        let page = server.get("/sign-in").await;
        page.assert_status_ok();
        let csrf = token(&page.text());
        server.post("/sign-in").form(&serde_json::json!({"email":"writer@example.com","password":"long-password"})).await.assert_status_forbidden();
        server.post("/sign-in").add_header("x-csrf-token", csrf.as_str()).form(&serde_json::json!({"email":"writer@example.com","password":"wrong"})).await.assert_status_unauthorized();
        server.post("/sign-in").add_header("x-csrf-token", csrf.as_str()).form(&serde_json::json!({"email":"writer@example.com","password":"long-password"})).await.assert_status_see_other();
        server.get("/manage").await.assert_status_ok();
        let invalid = server.post("/manage/articles").add_header("x-csrf-token", csrf.as_str()).form(&serde_json::json!({"title":"A retained title","body":"tiny","status":"private"})).await;
        invalid.assert_status_unprocessable_entity();
        assert!(invalid.text().contains("A retained title"));
        server.post("/manage/articles").add_header("x-csrf-token", csrf.as_str()).form(&serde_json::json!({"title":"First article","body":"A complete article with enough text.","status":"private"})).await.assert_status_see_other();
        let article = cheetoh::models::articles::Entity::find().one(&ctx.db).await.unwrap().unwrap();
        server.get(&format!("/articles/{}", article.id)).await.assert_status_not_found();
        server.post(&format!("/manage/articles/{}", article.id)).add_header("x-csrf-token", csrf.as_str()).form(&serde_json::json!({"title":"First article","body":"<script>alert(1)</script> and a complete article.","status":"public"})).await.assert_status_see_other();
        let public = server.get(&format!("/articles/{}", article.id)).await;
        public.assert_status_ok();
        assert!(!public.text().contains("<script>alert(1)</script>"));
        server.post("/sign-out").add_header("x-csrf-token", csrf.as_str()).await.assert_status_see_other();
        server.get("/manage").await.assert_status_see_other();
        server.post(&format!("/articles/{}/comments", article.id)).add_header("x-csrf-token", csrf.as_str()).form(&serde_json::json!({"commenter":"Guest","body":"A thoughtful response."})).await.assert_status_see_other();
        let comment = cheetoh::models::comments::Entity::find().filter(cheetoh::models::_entities::comments::Column::ArticleId.eq(article.id)).one(&ctx.db).await.unwrap().unwrap();
        server.post(&format!("/articles/{}/comments/{}/delete", article.id, comment.id)).add_header("x-csrf-token", csrf.as_str()).await.assert_status_see_other();
        assert!(cheetoh::models::comments::Entity::find_by_id(comment.id).one(&ctx.db).await.unwrap().is_some());
        server.post("/sign-in").add_header("x-csrf-token", csrf.as_str()).form(&serde_json::json!({"email":"writer@example.com","password":"long-password"})).await.assert_status_see_other();
        server.post(&format!("/articles/{}/comments/{}/status", article.id, comment.id)).add_header("x-csrf-token", csrf.as_str()).form(&serde_json::json!({"status":"private"})).await.assert_status_see_other();
        assert!(!server.get(&format!("/articles/{}", article.id)).await.text().contains("A thoughtful response."));
        server.get(&format!("/manage/articles/{}/delete", article.id)).await.assert_status_ok();
        server.post(&format!("/manage/articles/{}/delete", article.id)).add_header("x-csrf-token", csrf.as_str()).await.assert_status_see_other();
        assert!(cheetoh::models::comments::Entity::find_by_id(comment.id).one(&ctx.db).await.unwrap().is_none());
    }).await;
}

// Author scoping must reject direct requests, not only hide UI links.
#[tokio::test]
#[serial]
async fn author_isolation_and_visibility() {
    request_with_config::<App, _, _>(RequestConfigBuilder::new().save_cookies(true).build(), |server,ctx| async move {
        use cheetoh::models::{articles,comments};
        use sea_orm::{ActiveModelTrait,Set};
        let mut authors=Vec::new();
        for email in ["owner@example.com","other@example.com"] {
            authors.push(User::create_with_password(&ctx.db,&RegisterParams{email:email.into(),password:"long-password".into(),name:"Author".into()}).await.unwrap());
        }
        let mut ids=Vec::new();
        for status in ["private","archived","public"] {
            let row=articles::ActiveModel{author_id:Set(authors[0].id),title:Set(format!("{status} article")),body:Set("Enough words in this body.".into()),status:Set(status.into()),..Default::default()}.insert(&ctx.db).await.unwrap();
            ids.push(row.id);
        }
        let csrf=token(&server.get("/sign-in").await.text());
        server.post("/sign-in").add_header("x-csrf-token",csrf.as_str()).form(&serde_json::json!({"email":"other@example.com","password":"long-password"})).await.assert_status_see_other();
        for id in &ids {
            server.get(&format!("/manage/articles/{id}/edit")).await.assert_status_not_found();
            server.post(&format!("/manage/articles/{id}")).add_header("x-csrf-token",csrf.as_str()).form(&serde_json::json!({"title":"Stolen","body":"Trying to change someone else's post.","status":"public"})).await.assert_status_not_found();
            server.post(&format!("/manage/articles/{id}/delete")).add_header("x-csrf-token",csrf.as_str()).await.assert_status_not_found();
        }
        let home=server.get("/").await.text();
        assert!(!home.contains("private article"));assert!(!home.contains("archived article"));assert!(home.contains("public article"));
        for id in &ids[..2] {
            server.get(&format!("/articles/{id}")).await.assert_status_not_found();
            server.post(&format!("/articles/{id}/comments")).add_header("x-csrf-token",csrf.as_str()).form(&serde_json::json!({"commenter":"Guest","body":"No leaking private posts"})).await.assert_status_not_found();
        }
        let comment=comments::ActiveModel{article_id:Set(ids[2]),commenter:Set("Reader".into()),body:Set("Keep this comment".into()),..Default::default()}.insert(&ctx.db).await.unwrap();
        server.post(&format!("/articles/{}/comments/{}/delete",ids[2],comment.id)).add_header("x-csrf-token",csrf.as_str()).await.assert_status_not_found();
        server.post("/sign-out").add_header("x-csrf-token",csrf.as_str()).await;
        server.post("/sign-in").add_header("x-csrf-token",csrf.as_str()).form(&serde_json::json!({"email":"owner@example.com","password":"long-password"})).await;
        server.post(&format!("/articles/{}/comments/{}/delete",ids[0],comment.id)).add_header("x-csrf-token",csrf.as_str()).await.assert_status_not_found();
        assert!(comments::Entity::find_by_id(comment.id).one(&ctx.db).await.unwrap().is_some());
    }).await;
}

#[tokio::test]
#[serial]
async fn comment_throttling_and_csrf() {
    request_with_config::<App, _, _>(
        RequestConfigBuilder::new().save_cookies(true).build(),
        |server, ctx| async move {
            use cheetoh::models::articles;
            use sea_orm::{ActiveModelTrait, Set};
            let user = User::create_with_password(
                &ctx.db,
                &RegisterParams {
                    email: "rate@example.com".into(),
                    password: "long-password".into(),
                    name: "Author".into(),
                },
            )
            .await
            .unwrap();
            let row = articles::ActiveModel {
                author_id: Set(user.id),
                title: Set("Rate limited article".into()),
                body: Set("Enough words in this body.".into()),
                status: Set("public".into()),
                ..Default::default()
            }
            .insert(&ctx.db)
            .await
            .unwrap();
            let url = format!("/articles/{}/comments", row.id);
            let csrf = token(&server.get(&format!("/articles/{}", row.id)).await.text());
            let form = serde_json::json!({"commenter":"Guest","body":"A legitimate comment"});
            server
                .post(&url)
                .form(&form)
                .await
                .assert_status_forbidden();
            server
                .post(&url)
                .add_header("x-csrf-token", "forged")
                .form(&form)
                .await
                .assert_status_forbidden();
            server
                .post(&url)
                .add_header("x-csrf-token", csrf.as_str())
                .add_header("origin", "https://evil.example")
                .form(&form)
                .await
                .assert_status_forbidden();
            for _ in 0..5 {
                server
                    .post(&url)
                    .add_header("x-csrf-token", csrf.as_str())
                    .form(&form)
                    .await
                    .assert_status_see_other();
            }
            let response = server
                .post(&url)
                .add_header("x-csrf-token", csrf.as_str())
                .add_header("x-forwarded-for", "8.8.8.8")
                .form(&form)
                .await;
            assert_eq!(response.status_code(), 429);
            assert!(response.text().contains("wait"));
        },
    )
    .await;
}

#[tokio::test]
#[serial]
async fn public_pagination_and_invalid_comments() {
    request_with_config::<App, _, _>(
        RequestConfigBuilder::new().save_cookies(true).build(),
        |server, ctx| async move {
            use cheetoh::models::articles;
            use sea_orm::{ActiveModelTrait, Set};
            let user = User::create_with_password(
                &ctx.db,
                &RegisterParams {
                    email: "pages@example.com".into(),
                    password: "long-password".into(),
                    name: "Author".into(),
                },
            )
            .await
            .unwrap();
            let mut last = 0;
            for n in 0..11 {
                last = articles::ActiveModel {
                    author_id: Set(user.id),
                    title: Set(format!("Article number {n}")),
                    body: Set("Enough words in this body.".into()),
                    status: Set("public".into()),
                    ..Default::default()
                }
                .insert(&ctx.db)
                .await
                .unwrap()
                .id;
            }
            let first = server.get("/").await.text();
            let second = server.get("/?page=2").await.text();
            assert!(first.contains("Article number 10"));
            assert!(!first.contains("Article number 0"));
            assert!(second.contains("Article number 0"));
            let csrf = token(&server.get(&format!("/articles/{last}")).await.text());
            let result = server
                .post(&format!("/articles/{last}/comments"))
                .add_header("x-csrf-token", csrf.as_str())
                .form(&serde_json::json!({"commenter":"Kept name","body":" "}))
                .await;
            result.assert_status_unprocessable_entity();
            assert!(result.text().contains("Kept name"));
        },
    )
    .await;
}

#[tokio::test]
#[serial]
async fn comments_are_paginated() {
    request_with_config::<App, _, _>(
        RequestConfigBuilder::new().save_cookies(true).build(),
        |server, ctx| async move {
            use cheetoh::models::{articles, comments};
            use sea_orm::{ActiveModelTrait, Set};
            let author = User::create_with_password(
                &ctx.db,
                &RegisterParams {
                    email: "comments@example.com".into(),
                    password: "long-password".into(),
                    name: "Author".into(),
                },
            )
            .await
            .unwrap();
            let row = articles::ActiveModel {
                author_id: Set(author.id),
                title: Set("An active discussion".into()),
                body: Set("Enough words in this body.".into()),
                status: Set("public".into()),
                ..Default::default()
            }
            .insert(&ctx.db)
            .await
            .unwrap();
            for n in 0..51 {
                comments::ActiveModel {
                    article_id: Set(row.id),
                    commenter: Set("Reader".into()),
                    body: Set(format!("Comment number [{n}]")),
                    ..Default::default()
                }
                .insert(&ctx.db)
                .await
                .unwrap();
            }
            let first = server.get(&format!("/articles/{}", row.id)).await.text();
            assert!(first.contains("Comment number [50]"));
            assert!(!first.contains("Comment number [0]"));
            let second = server
                .get(&format!("/articles/{}?page=2", row.id))
                .await
                .text();
            assert!(second.contains("Comment number [0]"));
            assert!(!second.contains("Comment number [50]"));
        },
    )
    .await;
}

#[tokio::test]
#[serial]
async fn unicode_articles_fit_browser_forms_and_oversize_is_rejected() {
    request_with_config::<App, _, _>(RequestConfigBuilder::new().save_cookies(true).build(), |server,ctx| async move {
        User::create_with_password(&ctx.db,&RegisterParams{email:"long@example.com".into(),password:"long-password".into(),name:"Author".into()}).await.unwrap();
        let csrf=token(&server.get("/sign-in").await.text());
        server.post("/sign-in").add_header("x-csrf-token",csrf.as_str()).form(&serde_json::json!({"email":"long@example.com","password":"long-password"})).await;
        server.post("/manage/articles").add_header("x-csrf-token",csrf.as_str()).form(&serde_json::json!({"title":"A Unicode draft","body":"文".repeat(60_000),"status":"private"})).await.assert_status_see_other();
        server.post("/manage/articles").add_header("x-csrf-token",csrf.as_str()).form(&serde_json::json!({"title":"Too large","body":"x".repeat(2_100_000),"status":"private"})).await.assert_status_payload_too_large();
    }).await;
}

#[tokio::test]
#[serial]
async fn csrf_token_with_replaced_cookie_cannot_write() {
    request_with_config::<App, _, _>(
        RequestConfigBuilder::new().save_cookies(true).build(),
        |mut server, ctx| async move {
            use cheetoh::models::{articles, comments};
            use sea_orm::{ActiveModelTrait, PaginatorTrait, Set};
            let user = User::create_with_password(
                &ctx.db,
                &RegisterParams {
                    email: "stale@example.com".into(),
                    password: "long-password".into(),
                    name: "Author".into(),
                },
            )
            .await
            .unwrap();
            let row = articles::ActiveModel {
                author_id: Set(user.id),
                title: Set("A public article".into()),
                body: Set("Enough words in this body.".into()),
                status: Set("public".into()),
                ..Default::default()
            }
            .insert(&ctx.db)
            .await
            .unwrap();
            let url = format!("/articles/{}", row.id);
            let old = token(&server.get(&url).await.text());
            server.clear_cookies();
            let _new = token(&server.get(&url).await.text());
            server
                .post(&format!("{url}/comments"))
                .add_header("x-csrf-token", old.as_str())
                .form(&serde_json::json!({"commenter":"Guest","body":"Must not be saved"}))
                .await
                .assert_status_forbidden();
            assert_eq!(comments::Entity::find().count(&ctx.db).await.unwrap(), 0);
        },
    )
    .await;
}

#[tokio::test]
#[serial]
async fn omitted_fields_preserve_other_form_inputs() {
    request_with_config::<App, _, _>(
        RequestConfigBuilder::new().save_cookies(true).build(),
        |server, ctx| async move {
            use cheetoh::models::articles;
            use sea_orm::{ActiveModelTrait, Set};
            let user = User::create_with_password(
                &ctx.db,
                &RegisterParams {
                    email: "missing@example.com".into(),
                    password: "long-password".into(),
                    name: "Author".into(),
                },
            )
            .await
            .unwrap();
            let csrf = token(&server.get("/sign-in").await.text());
            server
                .post("/sign-in")
                .add_header("x-csrf-token", csrf.as_str())
                .form(
                    &serde_json::json!({"email":"missing@example.com","password":"long-password"}),
                )
                .await;
            let response = server
                .post("/manage/articles")
                .add_header("x-csrf-token", csrf.as_str())
                .form(&serde_json::json!({"title":"Keep this title"}))
                .await;
            response.assert_status_unprocessable_entity();
            assert!(response.text().contains("Keep this title"));
            let article = articles::ActiveModel {
                author_id: Set(user.id),
                title: Set("A public article".into()),
                body: Set("Enough words in this body.".into()),
                status: Set("public".into()),
                ..Default::default()
            }
            .insert(&ctx.db)
            .await
            .unwrap();
            let response = server
                .post(&format!("/articles/{}/comments", article.id))
                .add_header("x-csrf-token", csrf.as_str())
                .form(&serde_json::json!({"body":"Keep this comment"}))
                .await;
            response.assert_status_unprocessable_entity();
            assert!(response.text().contains("Keep this comment"));
        },
    )
    .await;
}
