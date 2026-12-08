use crate::{models::users, views::blog::page};
use axum::{http::StatusCode, Form};
use loco_rs::prelude::*;

/// Resolves a session identifier to an existing author.
///
/// # Errors
/// Returns database errors; absent or invalid identifiers are anonymous.
pub async fn current(ctx: &AppContext, session: &Session) -> Result<Option<users::Model>> {
    let Some(pid) = session.user_id() else {
        return Ok(None);
    };
    let Ok(pid) = uuid::Uuid::parse_str(&pid) else {
        return Ok(None);
    };
    Ok(users::Entity::find()
        .filter(crate::models::_entities::users::Column::Pid.eq(pid))
        .one(&ctx.db)
        .await?)
}

async fn form(ViewEngine(v): ViewEngine<TeraView>) -> Result<Response> {
    page(
        &v,
        None,
        "Sign in",
        "blog/sign_in.html",
        data!({"email":"", "error":""}),
        StatusCode::OK,
    )
}

async fn sign_in(
    State(ctx): State<AppContext>,
    session: Session,
    ViewEngine(v): ViewEngine<TeraView>,
    Form(input): Form<users::LoginParams>,
) -> Result<Response> {
    let user = users::Entity::find()
        .filter(crate::models::_entities::users::Column::Email.eq(input.email.trim()))
        .one(&ctx.db)
        .await?;
    if let Some(user) = user.filter(|user| user.verify_password(&input.password)) {
        return Ok((
            session.renew().set_user_id(user.pid.to_string()),
            format::redirect("/manage")?,
        )
            .into_response());
    }
    page(
        &v,
        None,
        "Sign in",
        "blog/sign_in.html",
        data!({"email": input.email, "error":"Email or password is incorrect."}),
        StatusCode::UNAUTHORIZED,
    )
}

async fn sign_out(session: Session) -> Result<Response> {
    Ok((session.clear(), format::redirect("/")?).into_response())
}

pub fn routes() -> Routes {
    Routes::new()
        .add("/sign-in", get(form))
        .add("/sign-in", post(sign_in))
        .add("/sign-out", post(sign_out))
}
