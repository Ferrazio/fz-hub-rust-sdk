// Gerado por scripts/generate.ts. Não edite.

use crate::harness::{self, Contract};

#[test]
fn types() {
    let mut t = Contract::shapes();
    t.shape::<ferrazio::boards::BoardRoleName>("BoardRoleName");
    t.shape::<ferrazio::boards::BoardVisibility>("BoardVisibility");
    t.shape::<ferrazio::boards::BoardsBoard>("BoardsBoard");
    t.shape::<ferrazio::boards::BoardsBoardDetail>("BoardsBoardDetail");
    t.shape::<ferrazio::boards::BoardsBoardUpdate>("BoardsBoardUpdate");
    t.shape::<ferrazio::boards::BoardsBoardsPage>("BoardsBoardsPage");
    t.shape::<ferrazio::boards::BoardsCard>("BoardsCard");
    t.shape::<ferrazio::boards::BoardsCardEvent>("BoardsCardEvent");
    t.shape::<ferrazio::boards::BoardsCardMove>("BoardsCardMove");
    t.shape::<ferrazio::boards::BoardsCardTransfer>("BoardsCardTransfer");
    t.shape::<ferrazio::boards::BoardsCardType>("BoardsCardType");
    t.shape::<ferrazio::boards::BoardsCardTypeUpdate>("BoardsCardTypeUpdate");
    t.shape::<ferrazio::boards::BoardsCardTypes>("BoardsCardTypes");
    t.shape::<ferrazio::boards::BoardsCardUpdate>("BoardsCardUpdate");
    t.shape::<ferrazio::boards::BoardsCardsPage>("BoardsCardsPage");
    t.shape::<ferrazio::boards::BoardsColumn>("BoardsColumn");
    t.shape::<ferrazio::boards::BoardsColumnDraft>("BoardsColumnDraft");
    t.shape::<ferrazio::boards::BoardsColumnOrder>("BoardsColumnOrder");
    t.shape::<ferrazio::boards::BoardsColumnUpdate>("BoardsColumnUpdate");
    t.shape::<ferrazio::boards::BoardsEmptyTrashBody>("BoardsEmptyTrashBody");
    t.shape::<ferrazio::boards::BoardsEmptyTrashResult>("BoardsEmptyTrashResult");
    t.shape::<ferrazio::boards::BoardsField>("BoardsField");
    t.shape::<ferrazio::boards::BoardsFieldOption>("BoardsFieldOption");
    t.shape::<ferrazio::boards::BoardsFieldUpdate>("BoardsFieldUpdate");
    t.shape::<ferrazio::boards::BoardsFieldValue>("BoardsFieldValue");
    t.shape::<ferrazio::boards::BoardsFields>("BoardsFields");
    t.shape::<ferrazio::boards::BoardsHistoryPage>("BoardsHistoryPage");
    t.shape::<ferrazio::boards::BoardsMember>("BoardsMember");
    t.shape::<ferrazio::boards::BoardsMemberInput>("BoardsMemberInput");
    t.shape::<ferrazio::boards::BoardsMembers>("BoardsMembers");
    t.shape::<ferrazio::boards::BoardsMembersUpdate>("BoardsMembersUpdate");
    t.shape::<ferrazio::boards::BoardsNewBoard>("BoardsNewBoard");
    t.shape::<ferrazio::boards::BoardsNewCard>("BoardsNewCard");
    t.shape::<ferrazio::boards::BoardsNewCardType>("BoardsNewCardType");
    t.shape::<ferrazio::boards::BoardsNewField>("BoardsNewField");
    t.shape::<ferrazio::boards::BoardsNewProcess>("BoardsNewProcess");
    t.shape::<ferrazio::boards::BoardsProcess>("BoardsProcess");
    t.shape::<ferrazio::boards::BoardsProcessSave>("BoardsProcessSave");
    t.shape::<ferrazio::boards::BoardsProcessSwap>("BoardsProcessSwap");
    t.shape::<ferrazio::boards::BoardsProcesses>("BoardsProcesses");
    t.shape::<ferrazio::boards::BoardsReasonDraft>("BoardsReasonDraft");
    t.shape::<ferrazio::boards::BoardsSettingsUpdate>("BoardsSettingsUpdate");
    t.shape::<ferrazio::boards::BoardsSituation>("BoardsSituation");
    t.shape::<ferrazio::boards::BoardsSituationDraft>("BoardsSituationDraft");
    t.shape::<ferrazio::boards::BoardsStatus>("BoardsStatus");
    t.shape::<ferrazio::boards::BoardsStatusDestination>("BoardsStatusDestination");
    t.shape::<ferrazio::boards::BoardsStatusDraft>("BoardsStatusDraft");
    t.shape::<ferrazio::boards::BoardsStatusMapping>("BoardsStatusMapping");
    t.shape::<ferrazio::boards::BoardsStatusReason>("BoardsStatusReason");
    t.shape::<ferrazio::boards::BoardsTemplate>("BoardsTemplate");
    t.shape::<ferrazio::boards::BoardsTemplateColumn>("BoardsTemplateColumn");
    t.shape::<ferrazio::boards::BoardsTemplates>("BoardsTemplates");
    t.shape::<ferrazio::boards::BoardsTransition>("BoardsTransition");
    t.shape::<ferrazio::boards::BoardsTrashItem>("BoardsTrashItem");
    t.shape::<ferrazio::boards::BoardsTrashPage>("BoardsTrashPage");
    t.shape::<ferrazio::boards::BoardsTrashReceipt>("BoardsTrashReceipt");
    t.shape::<ferrazio::boards::BoardsTypeField>("BoardsTypeField");
    t.shape::<ferrazio::boards::BoardsTypeFields>("BoardsTypeFields");
    t.shape::<ferrazio::boards::BoardsTypeFieldsUpdate>("BoardsTypeFieldsUpdate");
    t.shape::<ferrazio::boards::CardEventKindName>("CardEventKindName");
    t.shape::<ferrazio::boards::ColumnKindName>("ColumnKindName");
    t.shape::<ferrazio::boards::FieldKindName>("FieldKindName");
    t.shape::<ferrazio::boards::TrashKindName>("TrashKindName");
    t.finish();
}

#[tokio::test]
async fn calls_0() {
    let mut t = Contract::calls().await;
    t.call(
        "POST",
        "/v1/boards/{id}/archive",
        "/v1/boards/s%201/archive",
        &[],
        &[],
        |fz| Box::pin(async move { fz.boards().archive_board("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/boards/cards/{card_id}/history",
        "/v1/boards/cards/s%201/history",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.boards()
                    .card_history("s 1")
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/boards",
        "/v1/boards",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.boards()
                    .create_board(&harness::sample("BoardsNewBoard"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/boards/{id}/cards",
        "/v1/boards/s%201/cards",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.boards()
                    .create_card("s 1", &harness::sample("BoardsNewCard"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/boards/card-types",
        "/v1/boards/card-types",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.boards()
                    .create_card_type(&harness::sample("BoardsNewCardType"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/boards/{id}/columns",
        "/v1/boards/s%201/columns",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.boards()
                    .create_column("s 1", &harness::sample("BoardsColumnDraft"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/boards/fields",
        "/v1/boards/fields",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.boards()
                    .create_field(&harness::sample("BoardsNewField"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/boards/processes",
        "/v1/boards/processes",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.boards()
                    .create_process(&harness::sample("BoardsNewProcess"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/boards/{id}",
        "/v1/boards/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.boards().delete_board("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "DELETE",
        "/v1/boards/cards/{card_id}",
        "/v1/boards/cards/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.boards().delete_card("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "DELETE",
        "/v1/boards/card-types/{type_id}",
        "/v1/boards/card-types/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.boards().delete_card_type("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "DELETE",
        "/v1/boards/{id}/columns/{column_id}",
        "/v1/boards/s%201/columns/s%201",
        &["to=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.boards()
                    .delete_column("s 1", "s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/boards/fields/{field_id}",
        "/v1/boards/fields/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.boards().delete_field("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "DELETE",
        "/v1/boards/processes/{process_id}",
        "/v1/boards/processes/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.boards().delete_process("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/boards/trash/empty",
        "/v1/boards/trash/empty",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.boards()
                    .empty_trash()
                    .body(&harness::sample("BoardsEmptyTrashBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/boards/{id}",
        "/v1/boards/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.boards().get_board("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/boards/cards/{card_id}",
        "/v1/boards/cards/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.boards().get_card("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/boards/processes/{process_id}",
        "/v1/boards/processes/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.boards().get_process("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/boards",
        "/v1/boards",
        &[
            "q=s 1",
            "archived=true",
            "unit_id=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.boards()
                    .list_boards()
                    .q("s 1")
                    .archived(true)
                    .unit_id("s 1")
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/boards/{id}/cards",
        "/v1/boards/s%201/cards",
        &[
            "column_id=s 1",
            "type_id=s 1",
            "unit_id=s 1",
            "q=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.boards()
                    .list_cards("s 1")
                    .column_id("s 1")
                    .type_id("s 1")
                    .unit_id("s 1")
                    .q("s 1")
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/boards/card-types",
        "/v1/boards/card-types",
        &["include_retired=true"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.boards()
                    .list_card_types()
                    .include_retired(true)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/boards/fields",
        "/v1/boards/fields",
        &[],
        &[],
        |fz| Box::pin(async move { fz.boards().list_fields().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/boards/{id}/members",
        "/v1/boards/s%201/members",
        &[],
        &[],
        |fz| Box::pin(async move { fz.boards().list_members("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/boards/processes",
        "/v1/boards/processes",
        &[],
        &[],
        |fz| Box::pin(async move { fz.boards().list_processes().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/boards/templates",
        "/v1/boards/templates",
        &[],
        &[],
        |fz| Box::pin(async move { fz.boards().list_templates().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/boards/trash",
        "/v1/boards/trash",
        &[
            "board_id=s 1",
            "kind=board",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.boards()
                    .list_trash()
                    .board_id("s 1")
                    .kind(ferrazio::boards::TrashKindName::from("board"))
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/boards/card-types/fields",
        "/v1/boards/card-types/fields",
        &[],
        &[],
        |fz| Box::pin(async move { fz.boards().list_type_fields().send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/boards/cards/{card_id}/move",
        "/v1/boards/cards/s%201/move",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.boards()
                    .move_card("s 1", &harness::sample("BoardsCardMove"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/boards/trash/{kind}/{id}",
        "/v1/boards/trash/board/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.boards()
                    .purge_trash_item(ferrazio::boards::TrashKindName::from("board"), "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/boards/{id}/columns/order",
        "/v1/boards/s%201/columns/order",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.boards()
                    .reorder_columns("s 1", &harness::sample("BoardsColumnOrder"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/boards/{id}/restore",
        "/v1/boards/s%201/restore",
        &[],
        &[],
        |fz| Box::pin(async move { fz.boards().restore_board("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/boards/cards/{card_id}/restore",
        "/v1/boards/cards/s%201/restore",
        &[],
        &[],
        |fz| Box::pin(async move { fz.boards().restore_card("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/boards/card-types/{type_id}/restore",
        "/v1/boards/card-types/s%201/restore",
        &[],
        &[],
        |fz| Box::pin(async move { fz.boards().restore_card_type("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/boards/{id}/columns/{column_id}/restore",
        "/v1/boards/s%201/columns/s%201/restore",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.boards()
                    .restore_column("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/boards/fields/{field_id}/restore",
        "/v1/boards/fields/s%201/restore",
        &[],
        &[],
        |fz| Box::pin(async move { fz.boards().restore_field("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "PUT",
        "/v1/boards/processes/{process_id}",
        "/v1/boards/processes/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.boards()
                    .save_process("s 1", &harness::sample("BoardsProcessSave"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/boards/processes/{process_id}/default",
        "/v1/boards/processes/s%201/default",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.boards()
                    .set_default_process("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/boards/{id}/members",
        "/v1/boards/s%201/members",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.boards()
                    .set_members("s 1", &harness::sample("BoardsMembersUpdate"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/boards/card-types/{type_id}/fields",
        "/v1/boards/card-types/s%201/fields",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.boards()
                    .set_type_fields("s 1", &harness::sample("BoardsTypeFieldsUpdate"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/boards/{id}/process",
        "/v1/boards/s%201/process",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.boards()
                    .swap_process("s 1", &harness::sample("BoardsProcessSwap"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}

#[tokio::test]
async fn calls_1() {
    let mut t = Contract::calls().await;
    t.call(
        "POST",
        "/v1/boards/cards/{card_id}/transfer",
        "/v1/boards/cards/s%201/transfer",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.boards()
                    .transfer_card("s 1", &harness::sample("BoardsCardTransfer"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/boards/{id}/unarchive",
        "/v1/boards/s%201/unarchive",
        &[],
        &[],
        |fz| Box::pin(async move { fz.boards().unarchive_board("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "PATCH",
        "/v1/boards/{id}",
        "/v1/boards/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.boards()
                    .update_board("s 1", &harness::sample("BoardsBoardUpdate"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/boards/cards/{card_id}",
        "/v1/boards/cards/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.boards()
                    .update_card("s 1", &harness::sample("BoardsCardUpdate"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/boards/card-types/{type_id}",
        "/v1/boards/card-types/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.boards()
                    .update_card_type("s 1", &harness::sample("BoardsCardTypeUpdate"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/boards/{id}/columns/{column_id}",
        "/v1/boards/s%201/columns/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.boards()
                    .update_column("s 1", "s 1", &harness::sample("BoardsColumnUpdate"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/boards/fields/{field_id}",
        "/v1/boards/fields/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.boards()
                    .update_field("s 1", &harness::sample("BoardsFieldUpdate"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/boards/{id}/settings",
        "/v1/boards/s%201/settings",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.boards()
                    .update_settings("s 1", &harness::sample("BoardsSettingsUpdate"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}
