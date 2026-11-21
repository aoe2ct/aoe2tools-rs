use sea_orm_migration::{prelude::*, schema::*};

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261121_165636_create_stages_table"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table("tournaments")
                    .if_not_exists()
                    .col(string("tournament_id").primary_key())
                    .col(big_integer("order").primary_key())
                    .col(string("format").not_null())
                    .col(date("start_date"))
                    .col(date("end_date"))
                    .col(string("set_type").not_null())
                    .col(tiny_integer("set_length").not_null())
                    .col(string_null("map_draft"))
                    .col(string_null("civ_draft"))
                    .foreign_key(
                        ForeignKey::create()
                            .from("stage", "tournament_id")
                            .to("tournaments", "id")
                            .on_delete(ForeignKeyAction::NoAction)
                            .on_update(ForeignKeyAction::NoAction),
                    )
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, _manager: &SchemaManager) -> Result<(), DbErr> {
        // Replace the sample below with your own migration scripts
        todo!();
    }
}
