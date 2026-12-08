pub use super::_entities::comments::{ActiveModel, Entity, Model};
use sea_orm::{ActiveModelBehavior, ActiveValue, ConnectionTrait, DbErr};

#[async_trait::async_trait]
impl ActiveModelBehavior for ActiveModel {
    async fn before_save<C>(mut self, _db: &C, insert: bool) -> Result<Self, DbErr>
    where
        C: ConnectionTrait,
    {
        if insert && self.status.is_not_set() {
            self.status = ActiveValue::set("public".into());
        }
        if let ActiveValue::Set(ref status) | ActiveValue::Unchanged(ref status) = self.status {
            if !["public", "private", "archived"].contains(&status.as_str()) {
                return Err(DbErr::Custom("Invalid visibility".into()));
            }
        }
        if let ActiveValue::Set(ref value) | ActiveValue::Unchanged(ref value) = self.commenter {
            if !(1..=80).contains(&value.trim().chars().count()) {
                return Err(DbErr::Custom("Invalid commenter length".into()));
            }
        }
        if let ActiveValue::Set(ref value) | ActiveValue::Unchanged(ref value) = self.body {
            if !(1..=2000).contains(&value.trim().chars().count()) {
                return Err(DbErr::Custom("Invalid body length".into()));
            }
        }
        self.updated_at = ActiveValue::set(chrono::Utc::now().into());
        Ok(self)
    }
}

impl Model {
    /// Inserts only while the article is public, in the same database statement.
    ///
    /// # Errors
    /// Returns database or validation errors. A hidden/deleted article returns `None`.
    pub async fn create_public(
        db: &sea_orm::DatabaseConnection,
        article_id: i32,
        commenter: &str,
        body: &str,
    ) -> Result<Option<Self>, DbErr> {
        use sea_orm::{FromQueryResult, Statement};
        if !(1..=80).contains(&commenter.trim().chars().count())
            || !(1..=2000).contains(&body.trim().chars().count())
        {
            return Err(DbErr::Custom("Invalid comment content".into()));
        }
        let row=db.query_one_raw(Statement::from_sql_and_values(db.get_database_backend(),
            "INSERT INTO comments (article_id, commenter, body, status) SELECT id, $2, $3, 'public' FROM articles WHERE id = $1 AND status = 'public' RETURNING *",
            [article_id.into(),commenter.into(),body.into()])).await?;
        row.map(|row| Self::from_query_result(&row, "")).transpose()
    }
}
