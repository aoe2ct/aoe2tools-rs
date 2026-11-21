pub use sea_orm_migration::prelude::*;

mod m20220101_000001_create_players_table;
mod m20261121_164954_create_tournaments_table;
mod m20261121_165636_create_stage_table;
mod m20261121_170834_relic_id_to_integer;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20220101_000001_create_players_table::Migration),
            Box::new(m20261121_164954_create_tournaments_table::Migration),
            Box::new(m20261121_165636_create_stage_table::Migration),
            Box::new(m20261121_170834_relic_id_to_integer::Migration),
        ]
    }
}
