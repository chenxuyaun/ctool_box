// Generic Repository trait + JSON helpers re-export
use serde::{de::DeserializeOwned, Serialize};
use std::fmt::Debug;

use crate::domain::AppResult;

pub use super::json::{from_json, from_json_or_default, to_json};

/// Generic CRUD repository trait — not bound to any ORM
pub trait Repository<T, Id>
where
    T: Debug + Clone + Serialize + DeserializeOwned + Send + Sync,
    Id: Debug + Clone + Send + Sync,
{
    fn get(&self, conn: &rusqlite::Connection, id: Id) -> AppResult<Option<T>>;
    fn list(&self, conn: &rusqlite::Connection) -> AppResult<Vec<T>>;
    fn insert(&self, conn: &rusqlite::Connection, value: &T) -> AppResult<T>;
    fn update(&self, conn: &rusqlite::Connection, value: &T) -> AppResult<T>;
    fn delete(&self, conn: &rusqlite::Connection, id: Id) -> AppResult<()>;
}
