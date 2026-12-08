use super::{articles, session::current};
use crate::initializers::comment_limits::CommentLimits;
use crate::{
    models::{_entities::comments::Column, comments},
    views::blog::page,
};
use axum::{
    extract::ConnectInfo,
    http::{header, HeaderValue, StatusCode},
    Extension, Form,
};
use loco_rs::prelude::*;
use sea_orm::QuerySelect;
use serde::{Deserialize, Serialize};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};

#[derive(Deserialize, Serialize)]
pub struct CommentForm {
    #[serde(default)]
    pub commenter: String,
    #[serde(default)]
    pub body: String,
}
#[derive(Deserialize)]
struct Visibility {
    status: String,
}

async fn create(
    State(ctx): State<AppContext>,
    session: Session,
    ViewEngine(v): ViewEngine<TeraView>,
    Path(id): Path<i32>,
    Extension(limits): Extension<CommentLimits>,
    peer: Option<Extension<ConnectInfo<SocketAddr>>>,
    Form(input): Form<CommentForm>,
) -> Result<Response> {
    let article = articles::published(&ctx, id).await?;
    if !(1..=80).contains(&input.commenter.trim().chars().count())
        || !(1..=2000).contains(&input.body.trim().chars().count())
    {
        return articles::detail(
            &ctx,
            &session,
            &v,
            article,
            data!({"error":"Enter a name (1–80 characters) and a comment (1–2,000 characters).", "input":input}),
            StatusCode::UNPROCESSABLE_ENTITY,
        )
        .await;
    }
    let ip = peer.map_or(
        IpAddr::V4(Ipv4Addr::LOCALHOST),
        |Extension(ConnectInfo(addr))| addr.ip(),
    );
    if !limits.allow(ip) {
        let mut response = articles::detail(
            &ctx,
            &session,
            &v,
            article,
            data!({"error":"Please wait a minute before posting another comment.", "input":input}),
            StatusCode::TOO_MANY_REQUESTS,
        )
        .await?;
        response
            .headers_mut()
            .insert(header::RETRY_AFTER, HeaderValue::from_static("60"));
        return Ok(response);
    }
    comments::Model::create_public(&ctx.db, id, input.commenter.trim(), input.body.trim())
        .await?
        .ok_or(Error::NotFound)?;
    format::redirect(&format!("/articles/{id}#comments"))
}

async fn moderate(
    State(ctx): State<AppContext>,
    session: Session,
    ViewEngine(v): ViewEngine<TeraView>,
    Path(id): Path<i32>,
    Query(params): Query<articles::Pagination>,
) -> Result<Response> {
    let Some(user) = current(&ctx, &session).await? else {
        return format::redirect("/sign-in");
    };
    let article = articles::owned(&ctx, id, &user).await?;
    let number = params.page.unwrap_or(1).clamp(1, 100_000);
    let query = comments::Entity::find().filter(Column::ArticleId.eq(id));
    let mut comments = query
        .order_by_desc(Column::Id)
        .offset((number - 1) * 20)
        .limit(21)
        .all(&ctx.db)
        .await?;
    let has_next = comments.len() > 20 && number < 100_000;
    comments.truncate(20);
    page(
        &v,
        Some(&user),
        "Comments",
        "blog/moderate.html",
        data!({"article":article,"comments":comments,"page":number,"has_next":has_next}),
        StatusCode::OK,
    )
}

async fn change_status(
    State(ctx): State<AppContext>,
    session: Session,
    Path((id, comment_id)): Path<(i32, i32)>,
    Form(input): Form<Visibility>,
) -> Result<Response> {
    let Some(user) = current(&ctx, &session).await? else {
        return format::redirect("/sign-in");
    };
    articles::owned(&ctx, id, &user).await?;
    let row = comments::Entity::find_by_id(comment_id)
        .filter(Column::ArticleId.eq(id))
        .one(&ctx.db)
        .await?
        .ok_or(Error::NotFound)?;
    if !["public", "private", "archived"].contains(&input.status.as_str()) {
        return bad_request("Invalid visibility");
    }
    let mut row = row.into_active_model();
    row.status = Set(input.status);
    row.update(&ctx.db).await?;
    format::redirect(&format!("/manage/articles/{id}/comments"))
}

async fn destroy(
    State(ctx): State<AppContext>,
    session: Session,
    Path((id, comment_id)): Path<(i32, i32)>,
) -> Result<Response> {
    let Some(user) = current(&ctx, &session).await? else {
        return format::redirect("/sign-in");
    };
    articles::owned(&ctx, id, &user).await?;
    comments::Entity::find_by_id(comment_id)
        .filter(Column::ArticleId.eq(id))
        .one(&ctx.db)
        .await?
        .ok_or(Error::NotFound)?
        .delete(&ctx.db)
        .await?;
    format::redirect(&format!("/manage/articles/{id}/comments"))
}

pub fn routes() -> Routes {
    Routes::new()
        .add("/articles/{id}/comments", post(create))
        .add("/manage/articles/{id}/comments", get(moderate))
        .add(
            "/articles/{id}/comments/{comment_id}/status",
            post(change_status),
        )
        .add("/articles/{id}/comments/{comment_id}/delete", post(destroy))
}
