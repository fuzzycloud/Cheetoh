pub use super::_entities::articles::{ActiveModel, Entity, Model};
use sea_orm::{ActiveModelBehavior, ActiveValue, ConnectionTrait, DbErr};

#[async_trait::async_trait]
impl ActiveModelBehavior for ActiveModel {
    async fn before_save<C>(mut self, _db: &C, insert: bool) -> Result<Self, DbErr>
    where
        C: ConnectionTrait,
    {
        if insert && self.status.is_not_set() {
            self.status = ActiveValue::set("private".into());
        }
        if let ActiveValue::Set(ref status) | ActiveValue::Unchanged(ref status) = self.status {
            if !["public", "private", "archived"].contains(&status.as_str()) {
                return Err(DbErr::Custom("Invalid visibility".into()));
            }
        }
        if let ActiveValue::Set(ref value) | ActiveValue::Unchanged(ref value) = self.title {
            if !(1..=200).contains(&value.trim().chars().count()) {
                return Err(DbErr::Custom("Invalid title length".into()));
            }
        }
        if let ActiveValue::Set(ref value) | ActiveValue::Unchanged(ref value) = self.body {
            if !(10..=100_000).contains(&value.trim().chars().count()) {
                return Err(DbErr::Custom("Invalid body length".into()));
            }
        }
        self.updated_at = ActiveValue::set(chrono::Utc::now().into());
        Ok(self)
    }
}
