use crate::models::{
    _entities::{articles::Column as ArticleColumn, comments::Column as CommentColumn},
    articles, comments, users,
};
use loco_rs::{
    environment::Environment,
    prelude::*,
    task::{Task, TaskInfo, Vars},
};

pub struct Demo;
#[async_trait]
impl Task for Demo {
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "demo".into(),
            detail: "Create local demo writer and example articles. Development/test only.".into(),
        }
    }
    async fn run(&self, ctx: &AppContext, _vars: &Vars) -> Result<()> {
        if !matches!(
            ctx.environment,
            Environment::Development | Environment::Test
        ) {
            return Err(Error::string(
                "The demo task is restricted to development and test.",
            ));
        }
        let user = if let Some(user) = users::Entity::find()
            .filter(crate::models::_entities::users::Column::Email.eq("writer@example.com"))
            .one(&ctx.db)
            .await?
        {
            user
        } else {
            users::Model::create_with_password(
                &ctx.db,
                &users::RegisterParams {
                    email: "writer@example.com".into(),
                    password: "write-something-good".into(),
                    name: "The Cheetoh editor".into(),
                },
            )
            .await?
        };
        for (title,body,status) in [
            ("A small home for good ideas", "Every journal starts with a blank page. This one starts with a simple idea: writing should feel easy, and reading should feel calm.\n\nCheetoh is an experiment in building a small publishing application. It has room for drafts, finished thoughts, and the conversations that follow.\n\nThis is sample content. Sign in, make it your own, or start something new.", "public"),
            ("A draft, without the pressure", "Some ideas need a little time before they are ready to be shared. This private draft is only visible in your writing workspace.\n\nUse the visibility selector when you are ready to publish.", "private"),
            ("From the notebook", "Not everything needs to stay on the front page. Archived articles remain in your workspace and can be published again whenever you choose.", "archived")
        ] {
            let existing=articles::Entity::find().filter(ArticleColumn::AuthorId.eq(user.id)).filter(ArticleColumn::Title.eq(title)).one(&ctx.db).await?;
            let article=if let Some(article)=existing{article}else{articles::ActiveModel{author_id:Set(user.id),title:Set(title.into()),body:Set(body.into()),status:Set(status.into()),..Default::default()}.insert(&ctx.db).await?};
            if status=="public" && comments::Entity::find().filter(CommentColumn::ArticleId.eq(article.id)).all(&ctx.db).await?.is_empty(){
                comments::ActiveModel{article_id:Set(article.id),commenter:Set("Sample reader".into()),body:Set("A first comment to show how the conversation looks. You can remove this from the comments workspace.".into()),..Default::default()}.insert(&ctx.db).await?;
            }
        }
        tracing::info!("Demo ready: writer@example.com / write-something-good (existing account passwords are unchanged)");
        Ok(())
    }
}
