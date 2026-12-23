// Gerado por scripts/generate.ts. Não edite.

use crate::harness::{self, Contract};

#[test]
fn types() {
    let mut t = Contract::shapes();
    t.shape::<ferrazio::vision::VisionAnnotationBody>("VisionAnnotationBody");
    t.shape::<ferrazio::vision::VisionAnnotationDto>("VisionAnnotationDto");
    t.shape::<ferrazio::vision::VisionAnnotationsDto>("VisionAnnotationsDto");
    t.shape::<ferrazio::vision::VisionAudienceDto>("VisionAudienceDto");
    t.shape::<ferrazio::vision::VisionAudienceHitDto>("VisionAudienceHitDto");
    t.shape::<ferrazio::vision::VisionAudienceHitsDto>("VisionAudienceHitsDto");
    t.shape::<ferrazio::vision::VisionAudienceKind>("VisionAudienceKind");
    t.shape::<ferrazio::vision::VisionAudiencePanelDto>("VisionAudiencePanelDto");
    t.shape::<ferrazio::vision::VisionAudiencePanelsDto>("VisionAudiencePanelsDto");
    t.shape::<ferrazio::vision::VisionColumnType>("VisionColumnType");
    t.shape::<ferrazio::vision::VisionCreateTemplateBody>("VisionCreateTemplateBody");
    t.shape::<ferrazio::vision::VisionDatasetColumnDto>("VisionDatasetColumnDto");
    t.shape::<ferrazio::vision::VisionDatasetColumnType>("VisionDatasetColumnType");
    t.shape::<ferrazio::vision::VisionDatasetDto>("VisionDatasetDto");
    t.shape::<ferrazio::vision::VisionDatasetRole>("VisionDatasetRole");
    t.shape::<ferrazio::vision::VisionDatasetVersionDto>("VisionDatasetVersionDto");
    t.shape::<ferrazio::vision::VisionDatasetsDto>("VisionDatasetsDto");
    t.shape::<ferrazio::vision::VisionDeviceBody>("VisionDeviceBody");
    t.shape::<ferrazio::vision::VisionDeviceDto>("VisionDeviceDto");
    t.shape::<ferrazio::vision::VisionDeviceFeedDto>("VisionDeviceFeedDto");
    t.shape::<ferrazio::vision::VisionDeviceStatus>("VisionDeviceStatus");
    t.shape::<ferrazio::vision::VisionDeviceWithCodeDto>("VisionDeviceWithCodeDto");
    t.shape::<ferrazio::vision::VisionDevicesDto>("VisionDevicesDto");
    t.shape::<ferrazio::vision::VisionDrillBody>("VisionDrillBody");
    t.shape::<ferrazio::vision::VisionDuplicateBody>("VisionDuplicateBody");
    t.shape::<ferrazio::vision::VisionDuplicateDto>("VisionDuplicateDto");
    t.shape::<ferrazio::vision::VisionFiltersBody>("VisionFiltersBody");
    t.shape::<ferrazio::vision::VisionFromTemplateBody>("VisionFromTemplateBody");
    t.shape::<ferrazio::vision::VisionHistoryAction>("VisionHistoryAction");
    t.shape::<ferrazio::vision::VisionHistoryEntryDto>("VisionHistoryEntryDto");
    t.shape::<ferrazio::vision::VisionHistoryPageDto>("VisionHistoryPageDto");
    t.shape::<ferrazio::vision::VisionLayoutBody>("VisionLayoutBody");
    t.shape::<ferrazio::vision::VisionLayoutWidgetBody>("VisionLayoutWidgetBody");
    t.shape::<ferrazio::vision::VisionLinkBody>("VisionLinkBody");
    t.shape::<ferrazio::vision::VisionLinkDto>("VisionLinkDto");
    t.shape::<ferrazio::vision::VisionLinkStatus>("VisionLinkStatus");
    t.shape::<ferrazio::vision::VisionLinkWithTokenDto>("VisionLinkWithTokenDto");
    t.shape::<ferrazio::vision::VisionLinksDto>("VisionLinksDto");
    t.shape::<ferrazio::vision::VisionMemberDto>("VisionMemberDto");
    t.shape::<ferrazio::vision::VisionMemberRole>("VisionMemberRole");
    t.shape::<ferrazio::vision::VisionMembersDto>("VisionMembersDto");
    t.shape::<ferrazio::vision::VisionOpenLinkBody>("VisionOpenLinkBody");
    t.shape::<ferrazio::vision::VisionOutputColumnDto>("VisionOutputColumnDto");
    t.shape::<ferrazio::vision::VisionPairBody>("VisionPairBody");
    t.shape::<ferrazio::vision::VisionPairDto>("VisionPairDto");
    t.shape::<ferrazio::vision::VisionPanelAudienceDto>("VisionPanelAudienceDto");
    t.shape::<ferrazio::vision::VisionPanelAudiencesDto>("VisionPanelAudiencesDto");
    t.shape::<ferrazio::vision::VisionPanelDataDto>("VisionPanelDataDto");
    t.shape::<ferrazio::vision::VisionPanelDto>("VisionPanelDto");
    t.shape::<ferrazio::vision::VisionPanelPageDto>("VisionPanelPageDto");
    t.shape::<ferrazio::vision::VisionPanelRole>("VisionPanelRole");
    t.shape::<ferrazio::vision::VisionPreferencesBody>("VisionPreferencesBody");
    t.shape::<ferrazio::vision::VisionPreviewBody>("VisionPreviewBody");
    t.shape::<ferrazio::vision::VisionPublicPanelDto>("VisionPublicPanelDto");
    t.shape::<ferrazio::vision::VisionRefreshDto>("VisionRefreshDto");
    t.shape::<ferrazio::vision::VisionRestoreBody>("VisionRestoreBody");
    t.shape::<ferrazio::vision::VisionSavePanelBody>("VisionSavePanelBody");
    t.shape::<ferrazio::vision::VisionSaveThemeBody>("VisionSaveThemeBody");
    t.shape::<ferrazio::vision::VisionSetAudienceBody>("VisionSetAudienceBody");
    t.shape::<ferrazio::vision::VisionSetDatasetMemberBody>("VisionSetDatasetMemberBody");
    t.shape::<ferrazio::vision::VisionSetMemberBody>("VisionSetMemberBody");
    t.shape::<ferrazio::vision::VisionShareRole>("VisionShareRole");
    t.shape::<ferrazio::vision::VisionSourceColumnDto>("VisionSourceColumnDto");
    t.shape::<ferrazio::vision::VisionSourceDto>("VisionSourceDto");
    t.shape::<ferrazio::vision::VisionSourceKind>("VisionSourceKind");
    t.shape::<ferrazio::vision::VisionSourceState>("VisionSourceState");
    t.shape::<ferrazio::vision::VisionSourcesDto>("VisionSourcesDto");
    t.shape::<ferrazio::vision::VisionTemplateDto>("VisionTemplateDto");
    t.shape::<ferrazio::vision::VisionTemplatesDto>("VisionTemplatesDto");
    t.shape::<ferrazio::vision::VisionThemeDto>("VisionThemeDto");
    t.shape::<ferrazio::vision::VisionThemesDto>("VisionThemesDto");
    t.shape::<ferrazio::vision::VisionTransferBody>("VisionTransferBody");
    t.shape::<ferrazio::vision::VisionUpdateTemplateBody>("VisionUpdateTemplateBody");
    t.shape::<ferrazio::vision::VisionVersionAction>("VisionVersionAction");
    t.shape::<ferrazio::vision::VisionVersionDto>("VisionVersionDto");
    t.shape::<ferrazio::vision::VisionVersionPageDto>("VisionVersionPageDto");
    t.shape::<ferrazio::vision::VisionWidgetDataDto>("VisionWidgetDataDto");
    t.shape::<ferrazio::vision::VisionWidgetDataStatus>("VisionWidgetDataStatus");
    t.shape::<ferrazio::vision::VisionWidgetDto>("VisionWidgetDto");
    t.shape::<ferrazio::vision::VisionWidgetKind>("VisionWidgetKind");
    t.finish();
}

#[tokio::test]
async fn calls_0() {
    let mut t = Contract::calls().await;
    t.call(
        "DELETE",
        "/v1/vision/themes/{id}/default",
        "/v1/vision/themes/s%201/default",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .clear_vision_default_theme("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/vision/panels/{id}/annotations",
        "/v1/vision/panels/s%201/annotations",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .create_vision_annotation("s 1", &harness::sample("VisionAnnotationBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/vision/devices",
        "/v1/vision/devices",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .create_vision_device(&harness::sample("VisionDeviceBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/vision/panels/{id}/links",
        "/v1/vision/panels/s%201/links",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .create_vision_link("s 1", &harness::sample("VisionLinkBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/vision/panels",
        "/v1/vision/panels",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .create_vision_panel(&harness::sample("VisionSavePanelBody"))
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
        "/v1/vision/templates/{id}/panels",
        "/v1/vision/templates/s%201/panels",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .create_vision_panel_from_template(
                        "s 1",
                        &harness::sample("VisionFromTemplateBody"),
                    )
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
        "/v1/vision/templates",
        "/v1/vision/templates",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .create_vision_template(&harness::sample("VisionCreateTemplateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/vision/themes",
        "/v1/vision/themes",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .create_vision_theme(&harness::sample("VisionSaveThemeBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/vision/panels/{id}/annotations/{annotation_id}",
        "/v1/vision/panels/s%201/annotations/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .delete_vision_annotation("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/vision/datasets/{id}",
        "/v1/vision/datasets/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .delete_vision_dataset("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/vision/panels/{id}",
        "/v1/vision/panels/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .delete_vision_panel("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/vision/templates/{id}",
        "/v1/vision/templates/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .delete_vision_template("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/vision/themes/{id}",
        "/v1/vision/themes/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .delete_vision_theme("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/vision/panels/{id}/widgets/{widget_id}/drill",
        "/v1/vision/panels/s%201/widgets/s%201/drill",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .drill_vision_widget("s 1", "s 1", &harness::sample("VisionDrillBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/vision/panels/{id}/duplicate",
        "/v1/vision/panels/s%201/duplicate",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .duplicate_vision_panel("s 1", &harness::sample("VisionDuplicateBody"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/vision/datasets/{id}",
        "/v1/vision/datasets/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.vision().get_vision_dataset("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/vision/panels/{id}",
        "/v1/vision/panels/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.vision().get_vision_panel("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/vision/panels/{id}/data",
        "/v1/vision/panels/s%201/data",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .get_vision_panel_data("s 1", &harness::sample("VisionFiltersBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/vision/templates/{id}",
        "/v1/vision/templates/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .get_vision_template("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/vision/themes/{id}",
        "/v1/vision/themes/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.vision().get_vision_theme("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/vision/panels/{id}/annotations",
        "/v1/vision/panels/s%201/annotations",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .list_vision_annotations("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/vision/audiences/{kind}/{audience_id}/panels",
        "/v1/vision/audiences/s%201/s%201/panels",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .list_vision_audience_panels("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/vision/panels/{id}/audiences",
        "/v1/vision/panels/s%201/audiences",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .list_vision_audiences("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/vision/datasets/{id}/members",
        "/v1/vision/datasets/s%201/members",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .list_vision_dataset_members("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/vision/datasets",
        "/v1/vision/datasets",
        &[],
        &[],
        |fz| Box::pin(async move { fz.vision().list_vision_datasets().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/vision/devices",
        "/v1/vision/devices",
        &[],
        &[],
        |fz| Box::pin(async move { fz.vision().list_vision_devices().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/vision/panels/{id}/history",
        "/v1/vision/panels/s%201/history",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .list_vision_history("s 1")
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
        "/v1/vision/panels/{id}/links",
        "/v1/vision/panels/s%201/links",
        &[],
        &[],
        |fz| Box::pin(async move { fz.vision().list_vision_links("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/vision/panels/{id}/members",
        "/v1/vision/panels/s%201/members",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .list_vision_members("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/vision/panels",
        "/v1/vision/panels",
        &["scope=s 1", "q=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .list_vision_panels()
                    .scope("s 1")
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
        "/v1/vision/sources",
        "/v1/vision/sources",
        &[],
        &[],
        |fz| Box::pin(async move { fz.vision().list_vision_sources().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/vision/templates",
        "/v1/vision/templates",
        &[],
        &[],
        |fz| Box::pin(async move { fz.vision().list_vision_templates().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/vision/themes",
        "/v1/vision/themes",
        &[],
        &[],
        |fz| Box::pin(async move { fz.vision().list_vision_themes().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/vision/panels/{id}/versions",
        "/v1/vision/panels/s%201/versions",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .list_vision_versions("s 1")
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
        "/v1/vision/sources/preview",
        "/v1/vision/sources/preview",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .preview_vision_source(&harness::sample("VisionPreviewBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/vision/panels/{id}/refresh",
        "/v1/vision/panels/s%201/refresh",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .refresh_vision_panel("s 1", &harness::sample("VisionFiltersBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/vision/panels/{id}/audiences/{kind}/{audience_id}",
        "/v1/vision/panels/s%201/audiences/s%201/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .remove_vision_audience("s 1", "s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/vision/datasets/{id}/members/{user_id}",
        "/v1/vision/datasets/s%201/members/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .remove_vision_dataset_member("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/vision/panels/{id}/members/{user_id}",
        "/v1/vision/panels/s%201/members/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .remove_vision_member("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/vision/panels/{id}/versions/{version}/restore",
        "/v1/vision/panels/s%201/versions/7/restore",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .restore_vision_version("s 1", 7, &harness::sample("VisionRestoreBody"))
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
        "DELETE",
        "/v1/vision/devices/{id}",
        "/v1/vision/devices/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .revoke_vision_device("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/vision/panels/{id}/links/{link_id}",
        "/v1/vision/panels/s%201/links/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .revoke_vision_link("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/vision/panels/{id}/layout",
        "/v1/vision/panels/s%201/layout",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .save_vision_layout("s 1", &harness::sample("VisionLayoutBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/vision/audiences",
        "/v1/vision/audiences",
        &["q=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .search_vision_audiences()
                    .q("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/vision/panels/{id}/audiences",
        "/v1/vision/panels/s%201/audiences",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .set_vision_audience("s 1", &harness::sample("VisionSetAudienceBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/vision/datasets/{id}/members",
        "/v1/vision/datasets/s%201/members",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .set_vision_dataset_member(
                        "s 1",
                        &harness::sample("VisionSetDatasetMemberBody"),
                    )
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/vision/themes/{id}/default",
        "/v1/vision/themes/s%201/default",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .set_vision_default_theme("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/vision/panels/{id}/members",
        "/v1/vision/panels/s%201/members",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .set_vision_member("s 1", &harness::sample("VisionSetMemberBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/vision/panels/{id}/preferences",
        "/v1/vision/panels/s%201/preferences",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .set_vision_preferences("s 1", &harness::sample("VisionPreferencesBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/vision/templates/{id}/shared",
        "/v1/vision/templates/s%201/shared",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .share_vision_template("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/vision/panels/{id}/transfer",
        "/v1/vision/panels/s%201/transfer",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .transfer_vision_panel("s 1", &harness::sample("VisionTransferBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/vision/templates/{id}/shared",
        "/v1/vision/templates/s%201/shared",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .unshare_vision_template("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/vision/devices/{id}",
        "/v1/vision/devices/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .update_vision_device("s 1", &harness::sample("VisionDeviceBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/vision/panels/{id}",
        "/v1/vision/panels/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .update_vision_panel("s 1", &harness::sample("VisionSavePanelBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/vision/templates/{id}",
        "/v1/vision/templates/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .update_vision_template("s 1", &harness::sample("VisionUpdateTemplateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/vision/themes/{id}",
        "/v1/vision/themes/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .update_vision_theme("s 1", &harness::sample("VisionSaveThemeBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/vision/public/embed",
        "/v1/vision/public/embed",
        &[],
        &["x-vision-link"],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .public()
                    .embed_vision_link("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/vision/public/feed",
        "/v1/vision/public/feed",
        &[],
        &["x-vision-device"],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .public()
                    .get_vision_device_feed("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/vision/public/link",
        "/v1/vision/public/link",
        &[],
        &["x-vision-link"],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .public()
                    .open_vision_link(&harness::sample("VisionOpenLinkBody"), "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/vision/public/pair",
        "/v1/vision/public/pair",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vision()
                    .public()
                    .pair_vision_device(&harness::sample("VisionPairBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}
