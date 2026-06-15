use super::Migration;

pub struct MigrationV001;

impl Migration for MigrationV001 {
    fn version(&self) -> i64 {
        1
    }

    fn sql(&self) -> &'static str {
        include_str!("../../../sql/v001_initial.sql")
    }
}
