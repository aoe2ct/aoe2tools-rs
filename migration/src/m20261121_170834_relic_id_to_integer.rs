use sea_orm_migration::{prelude::*, schema::*};

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261121_170834_relic_id_to_integer"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table("players_new")
                    .if_not_exists()
                    .col(big_integer("relic_id").primary_key())
                    .col(string("discord").not_null())
                    .col(string("name").not_null())
                    .col(string("timezone").not_null())
                    .to_owned(),
            )
            .await?;
        let db = manager.get_connection();

        // Use `execute_unprepared` if the SQL statement doesn't have value bindings
        db.execute_unprepared("INSERT INTO players_new SELECT * FROM players")
            .await?;
        manager
            .drop_table(Table::drop().table("players").to_owned())
            .await?;
        manager
            .rename_table(Table::rename().table("players_new", "players").to_owned())
            .await
    }

    async fn down(&self, _manager: &SchemaManager) -> Result<(), DbErr> {
        // Replace the sample below with your own migration scripts
        todo!();
    }
}
