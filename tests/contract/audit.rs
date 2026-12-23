// Gerado por scripts/generate.ts. Não edite.

use crate::harness::{self, Contract};

#[test]
fn types() {
    let mut t = Contract::shapes();
    t.shape::<ferrazio::audit::AuditAccessLogMode>("AuditAccessLogMode");
    t.shape::<ferrazio::audit::AuditActorKind>("AuditActorKind");
    t.shape::<ferrazio::audit::AuditArchiveStatus>("AuditArchiveStatus");
    t.shape::<ferrazio::audit::AuditCaptureCatalogDto>("AuditCaptureCatalogDto");
    t.shape::<ferrazio::audit::AuditCaptureCodeLabelDto>("AuditCaptureCodeLabelDto");
    t.shape::<ferrazio::audit::AuditCaptureKindDto>("AuditCaptureKindDto");
    t.shape::<ferrazio::audit::AuditCaptureMode>("AuditCaptureMode");
    t.shape::<ferrazio::audit::AuditCapturePolicy>("AuditCapturePolicy");
    t.shape::<ferrazio::audit::AuditCapturePolicyUpdateBody>("AuditCapturePolicyUpdateBody");
    t.shape::<ferrazio::audit::AuditCaptureRule>("AuditCaptureRule");
    t.shape::<ferrazio::audit::AuditChainVerificationDto>("AuditChainVerificationDto");
    t.shape::<ferrazio::audit::AuditDailyArchiveDto>("AuditDailyArchiveDto");
    t.shape::<ferrazio::audit::AuditDailyArchiveFileDto>("AuditDailyArchiveFileDto");
    t.shape::<ferrazio::audit::AuditDailyArchivePageDto>("AuditDailyArchivePageDto");
    t.shape::<ferrazio::audit::AuditPolicyAuthorKind>("AuditPolicyAuthorKind");
    t.shape::<ferrazio::audit::AuditRequestDto>("AuditRequestDto");
    t.shape::<ferrazio::audit::AuditRequestPageDto>("AuditRequestPageDto");
    t.shape::<ferrazio::audit::AuditRetentionPolicy>("AuditRetentionPolicy");
    t.shape::<ferrazio::audit::AuditRetentionPolicyUpdateBody>("AuditRetentionPolicyUpdateBody");
    t.shape::<ferrazio::audit::AuditWriteEventDto>("AuditWriteEventDto");
    t.shape::<ferrazio::audit::AuditWriteEventPageDto>("AuditWriteEventPageDto");
    t.finish();
}

#[tokio::test]
async fn calls_0() {
    let mut t = Contract::calls().await;
    t.call(
        "GET",
        "/v1/audit/archives/{file_id}/download",
        "/v1/audit/archives/s%201/download",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.audit()
                    .download_daily_archive("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/audit/capture-policy",
        "/v1/audit/capture-policy",
        &[],
        &[],
        |fz| Box::pin(async move { fz.audit().get_capture_policy().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/audit/retention-policy",
        "/v1/audit/retention-policy",
        &[],
        &[],
        |fz| Box::pin(async move { fz.audit().get_retention_policy().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/audit/capture-catalog",
        "/v1/audit/capture-catalog",
        &[],
        &[],
        |fz| Box::pin(async move { fz.audit().list_capture_catalog().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/audit/archives",
        "/v1/audit/archives",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.audit()
                    .list_daily_archives()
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
        "/v1/audit/requests",
        "/v1/audit/requests",
        &[
            "actor_id=s 1",
            "actor_type=USER",
            "api_key_id=s 1",
            "method=s 1",
            "status_min=7",
            "status_max=7",
            "path_prefix=s 1",
            "ip=s 1",
            "request_id=s 1",
            "occurred_from=s 1",
            "occurred_to=s 1",
            "writes_only=true",
            "text=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.audit()
                    .list_requests()
                    .actor_id("s 1")
                    .actor_type(ferrazio::audit::AuditActorKind::from("USER"))
                    .api_key_id("s 1")
                    .method("s 1")
                    .status_min(7)
                    .status_max(7)
                    .path_prefix("s 1")
                    .ip("s 1")
                    .request_id("s 1")
                    .occurred_from("s 1")
                    .occurred_to("s 1")
                    .writes_only(true)
                    .text("s 1")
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
        "/v1/audit/events",
        "/v1/audit/events",
        &[
            "correlation_id=s 1",
            "entity_type=s 1",
            "entity_id=s 1",
            "actor_id=s 1",
            "action=s 1",
            "actor_type=USER",
            "text=s 1",
            "occurred_from=s 1",
            "occurred_to=s 1",
            "event_id=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.audit()
                    .list_write_events()
                    .correlation_id("s 1")
                    .entity_type("s 1")
                    .entity_id("s 1")
                    .actor_id("s 1")
                    .action("s 1")
                    .actor_type(ferrazio::audit::AuditActorKind::from("USER"))
                    .text("s 1")
                    .occurred_from("s 1")
                    .occurred_to("s 1")
                    .event_id("s 1")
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
        "PUT",
        "/v1/audit/capture-policy",
        "/v1/audit/capture-policy",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.audit()
                    .update_capture_policy(&harness::sample("AuditCapturePolicyUpdateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/audit/retention-policy",
        "/v1/audit/retention-policy",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.audit()
                    .update_retention_policy(&harness::sample("AuditRetentionPolicyUpdateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/audit/entities/{entity_type}/{entity_id}/verify",
        "/v1/audit/entities/s%201/s%201/verify",
        &[],
        &[],
        |fz| Box::pin(async move { fz.audit().verify_chain("s 1", "s 1").send().await.map(drop) }),
    )
    .await;
    t.finish();
}
