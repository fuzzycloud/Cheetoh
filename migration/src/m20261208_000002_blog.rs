use loco_rs::schema::table_auto_tz;
use sea_orm_migration::{prelude::*, schema::*};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                table_auto_tz(Alias::new("articles"))
                    .col(pk_auto(Alias::new("id")))
                    .col(integer(Alias::new("author_id")))
                    .col(string(Alias::new("title")))
                    .col(text(Alias::new("body")))
                    .col(string(Alias::new("status")).default("private"))
                    .check(Expr::cust("status IN ('public', 'private', 'archived')"))
                    .check(Expr::cust("length(trim(title)) BETWEEN 1 AND 200"))
                    .check(Expr::cust("length(trim(body)) BETWEEN 10 AND 100000"))
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_articles_author")
                            .from(Alias::new("articles"), Alias::new("author_id"))
                            .to(Alias::new("users"), Alias::new("id"))
                            .on_delete(ForeignKeyAction::Restrict),
                    )
                    .to_owned(),
            )
            .await?;
        manager
            .create_table(
                table_auto_tz(Alias::new("comments"))
                    .col(pk_auto(Alias::new("id")))
                    .col(integer(Alias::new("article_id")))
                    .col(string(Alias::new("commenter")))
                    .col(text(Alias::new("body")))
                    .col(string(Alias::new("status")).default("public"))
                    .check(Expr::cust("status IN ('public', 'private', 'archived')"))
                    .check(Expr::cust("length(trim(commenter)) BETWEEN 1 AND 80"))
                    .check(Expr::cust("length(trim(body)) BETWEEN 1 AND 2000"))
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_comments_article")
                            .from(Alias::new("comments"), Alias::new("article_id"))
                            .to(Alias::new("articles"), Alias::new("id"))
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;
        for (table, column) in [
            ("articles", "author_id"),
            ("articles", "status"),
            ("comments", "article_id"),
        ] {
            manager
                .create_index(
                    Index::create()
                        .name(format!("idx_{table}_{column}"))
                        .table(Alias::new(table))
                        .col(Alias::new(column))
                        .to_owned(),
                )
                .await?;
        }
        Ok(())
    }
    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        for table in ["comments", "articles"] {
            manager
                .drop_table(Table::drop().table(Alias::new(table)).to_owned())
                .await?;
        }
        Ok(())
    }
}
