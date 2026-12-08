use super::session::current;
use crate::{
    models::{_entities::articles::Column, articles, comments, users},
    views::blog::page,
};
use axum::{http::StatusCode, Form};
use loco_rs::prelude::*;
use sea_orm::QuerySelect;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Default, Deserialize)]
pub struct Pagination {
    pub page: Option<u64>,
}

#[derive(Clone, Default, Deserialize, Serialize)]
pub struct ArticleForm {
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub body: String,
    #[serde(default = "private")]
    pub status: String,
}
fn private() -> String {
    "private".into()
}

impl ArticleForm {
    #[must_use]
    pub fn errors(&self) -> BTreeMap<&'static str, &'static str> {
        let mut errors = BTreeMap::new();
        if !(1..=200).contains(&self.title.trim().chars().count()) {
            errors.insert("title", "Use a title between 1 and 200 characters.");
        }
        if !(10..=100_000).contains(&self.body.trim().chars().count()) {
            errors.insert("body", "Write between 10 and 100,000 characters.");
        }
        if !["public", "private", "archived"].contains(&self.status.as_str()) {
            errors.insert("status", "Choose a valid visibility.");
        }
        errors
    }
}

/// Finds an article owned by this author.
///
/// # Errors
/// Returns not-found for a missing or differently owned article, or a database error.
pub async fn owned(ctx: &AppContext, id: i32, user: &users::Model) -> Result<articles::Model> {
    articles::Entity::find_by_id(id)
        .filter(Column::AuthorId.eq(user.id))
        .one(&ctx.db)
        .await?
        .ok_or(Error::NotFound)
}

/// Finds a publicly readable article.
///
/// # Errors
/// Returns not-found for nonpublic/missing articles, or a database error.
pub async fn published(ctx: &AppContext, id: i32) -> Result<articles::Model> {
    articles::Entity::find_by_id(id)
        .filter(Column::Status.eq("public"))
        .one(&ctx.db)
        .await?
        .ok_or(Error::NotFound)
}

async fn index(
    State(ctx): State<AppContext>,
    session: Session,
    ViewEngine(v): ViewEngine<TeraView>,
    Query(params): Query<Pagination>,
) -> Result<Response> {
    let user = current(&ctx, &session).await?;
    let number = params.page.unwrap_or(1).clamp(1, 100_000);
    let query = articles::Entity::find().filter(Column::Status.eq("public"));
    let mut rows = query
        .order_by_desc(Column::CreatedAt)
        .order_by_desc(Column::Id)
        .offset((number - 1) * 10)
        .limit(11)
        .all(&ctx.db)
        .await?;
    let has_next = rows.len() > 10 && number < 100_000;
    rows.truncate(10);
    page(
        &v,
        user.as_ref(),
        "The journal",
        "blog/index.html",
        data!({"articles": rows, "page":number,"has_next":has_next}),
        StatusCode::OK,
    )
}

async fn show(
    State(ctx): State<AppContext>,
    session: Session,
    ViewEngine(v): ViewEngine<TeraView>,
    Path(id): Path<i32>,
    Query(params): Query<Pagination>,
) -> Result<Response> {
    let article = published(&ctx, id).await?;
    detail(
        &ctx,
        &session,
        &v,
        article,
        data!({"error":"", "input":{"commenter":"","body":""}, "page":params.page.unwrap_or(1)}),
        StatusCode::OK,
    )
    .await
}

/// Renders an article and its public conversation.
///
/// # Errors
/// Returns database, session, or template errors.
pub async fn detail(
    ctx: &AppContext,
    session: &Session,
    v: &TeraView,
    article: articles::Model,
    feedback: serde_json::Value,
    status: StatusCode,
) -> Result<Response> {
    let user = current(ctx, session).await?;
    let author = users::Entity::find_by_id(article.author_id)
        .one(&ctx.db)
        .await?
        .ok_or(Error::NotFound)?;
    let number = feedback["page"].as_u64().unwrap_or(1).clamp(1, 100_000);
    let query = comments::Entity::find()
        .filter(crate::models::_entities::comments::Column::ArticleId.eq(article.id))
        .filter(crate::models::_entities::comments::Column::Status.eq("public"));
    let mut rows = query
        .order_by_desc(crate::models::_entities::comments::Column::Id)
        .offset((number - 1) * 50)
        .limit(51)
        .all(&ctx.db)
        .await?;
    let has_next = rows.len() > 50 && number < 100_000;
    rows.truncate(50);
    page(
        v,
        user.as_ref(),
        &article.title,
        "blog/article.html",
        data!({"article":article,"author":author.name,"comments":rows,"error":feedback["error"],"input":feedback["input"],"page":number,"has_next":has_next}),
        status,
    )
}

async fn manage(
    State(ctx): State<AppContext>,
    session: Session,
    ViewEngine(v): ViewEngine<TeraView>,
    Query(params): Query<Pagination>,
) -> Result<Response> {
    let Some(user) = current(&ctx, &session).await? else {
        return format::redirect("/sign-in");
    };
    let number = params.page.unwrap_or(1).clamp(1, 100_000);
    let query = articles::Entity::find().filter(Column::AuthorId.eq(user.id));
    let mut rows = query
        .order_by_desc(Column::UpdatedAt)
        .order_by_desc(Column::Id)
        .offset((number - 1) * 20)
        .limit(21)
        .all(&ctx.db)
        .await?;
    let has_next = rows.len() > 20 && number < 100_000;
    rows.truncate(20);
    page(
        &v,
        Some(&user),
        "Your writing",
        "blog/manage.html",
        data!({"articles":rows,"page":number,"has_next":has_next}),
        StatusCode::OK,
    )
}

fn edit_page(
    v: &TeraView,
    user: &users::Model,
    id: Option<i32>,
    input: &ArticleForm,
    errors: &BTreeMap<&str, &str>,
    status: StatusCode,
) -> Result<Response> {
    let action = id.map_or_else(
        || "/manage/articles".to_owned(),
        |id| format!("/manage/articles/{id}"),
    );
    page(
        v,
        Some(user),
        if id.is_some() {
            "Edit article"
        } else {
            "New article"
        },
        "blog/edit.html",
        data!({"article_id":id,"action":action,"input":input,"errors":errors}),
        status,
    )
}

async fn new(
    State(ctx): State<AppContext>,
    session: Session,
    ViewEngine(v): ViewEngine<TeraView>,
) -> Result<Response> {
    let Some(user) = current(&ctx, &session).await? else {
        return format::redirect("/sign-in");
    };
    edit_page(
        &v,
        &user,
        None,
        &ArticleForm {
            status: private(),
            ..Default::default()
        },
        &BTreeMap::new(),
        StatusCode::OK,
    )
}

async fn edit(
    State(ctx): State<AppContext>,
    session: Session,
    ViewEngine(v): ViewEngine<TeraView>,
    Path(id): Path<i32>,
) -> Result<Response> {
    let Some(user) = current(&ctx, &session).await? else {
        return format::redirect("/sign-in");
    };
    let row = owned(&ctx, id, &user).await?;
    edit_page(
        &v,
        &user,
        Some(id),
        &ArticleForm {
            title: row.title,
            body: row.body,
            status: row.status,
        },
        &BTreeMap::new(),
        StatusCode::OK,
    )
}

async fn create(
    State(ctx): State<AppContext>,
    session: Session,
    ViewEngine(v): ViewEngine<TeraView>,
    Form(input): Form<ArticleForm>,
) -> Result<Response> {
    let Some(user) = current(&ctx, &session).await? else {
        return format::redirect("/sign-in");
    };
    let errors = input.errors();
    if !errors.is_empty() {
        return edit_page(
            &v,
            &user,
            None,
            &input,
            &errors,
            StatusCode::UNPROCESSABLE_ENTITY,
        );
    }
    let row = articles::ActiveModel {
        author_id: Set(user.id),
        title: Set(input.title.trim().into()),
        body: Set(input.body.trim().into()),
        status: Set(input.status),
        ..Default::default()
    }
    .insert(&ctx.db)
    .await?;
    format::redirect(&format!("/manage/articles/{}/edit", row.id))
}

async fn update(
    State(ctx): State<AppContext>,
    session: Session,
    ViewEngine(v): ViewEngine<TeraView>,
    Path(id): Path<i32>,
    Form(input): Form<ArticleForm>,
) -> Result<Response> {
    let Some(user) = current(&ctx, &session).await? else {
        return format::redirect("/sign-in");
    };
    let row = owned(&ctx, id, &user).await?;
    let errors = input.errors();
    if !errors.is_empty() {
        return edit_page(
            &v,
            &user,
            Some(id),
            &input,
            &errors,
            StatusCode::UNPROCESSABLE_ENTITY,
        );
    }
    let mut row = row.into_active_model();
    row.title = Set(input.title.trim().into());
    row.body = Set(input.body.trim().into());
    row.status = Set(input.status);
    row.update(&ctx.db).await?;
    format::redirect("/manage")
}

async fn confirm_delete(
    State(ctx): State<AppContext>,
    session: Session,
    ViewEngine(v): ViewEngine<TeraView>,
    Path(id): Path<i32>,
) -> Result<Response> {
    let Some(user) = current(&ctx, &session).await? else {
        return format::redirect("/sign-in");
    };
    let article = owned(&ctx, id, &user).await?;
    page(
        &v,
        Some(&user),
        "Delete article",
        "blog/delete.html",
        data!({"article":article}),
        StatusCode::OK,
    )
}

async fn destroy(
    State(ctx): State<AppContext>,
    session: Session,
    Path(id): Path<i32>,
) -> Result<Response> {
    let Some(user) = current(&ctx, &session).await? else {
        return format::redirect("/sign-in");
    };
    owned(&ctx, id, &user).await?.delete(&ctx.db).await?;
    format::redirect("/manage")
}

pub fn routes() -> Routes {
    Routes::new()
        .add("/", get(index))
        .add("/articles/{id}", get(show))
        .add("/manage", get(manage))
        .add("/manage/articles/new", get(new))
        .add("/manage/articles", post(create))
        .add("/manage/articles/{id}/edit", get(edit))
        .add("/manage/articles/{id}", post(update))
        .add("/manage/articles/{id}/delete", get(confirm_delete))
        .add("/manage/articles/{id}/delete", post(destroy))
}
