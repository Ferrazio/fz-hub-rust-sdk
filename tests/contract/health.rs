// Gerado por scripts/generate.ts. Não edite.

use crate::harness::Contract;

#[test]
fn types() {
    let mut t = Contract::shapes();
    t.shape::<ferrazio::health::AllHealthResponse>("AllHealthResponse");
    t.shape::<ferrazio::health::HealthResponse>("HealthResponse");
    t.finish();
}

#[tokio::test]
async fn calls_0() {
    let mut t = Contract::calls().await;
    t.call(
        "GET",
        "/v1/healthz/all",
        "/v1/healthz/all",
        &[],
        &["x-health-key"],
        |fz| Box::pin(async move { fz.health().healthz_all("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/healthz/archive",
        "/v1/healthz/archive",
        &[],
        &["x-health-key"],
        |fz| Box::pin(async move { fz.health().healthz_archive("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/healthz/audit",
        "/v1/healthz/audit",
        &[],
        &["x-health-key"],
        |fz| Box::pin(async move { fz.health().healthz_audit("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/healthz/billing",
        "/v1/healthz/billing",
        &[],
        &["x-health-key"],
        |fz| Box::pin(async move { fz.health().healthz_billing("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/healthz/catalog",
        "/v1/healthz/catalog",
        &[],
        &["x-health-key"],
        |fz| Box::pin(async move { fz.health().healthz_catalog("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/healthz/checkout",
        "/v1/healthz/checkout",
        &[],
        &["x-health-key"],
        |fz| Box::pin(async move { fz.health().healthz_checkout("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/healthz/fiscal",
        "/v1/healthz/fiscal",
        &[],
        &["x-health-key"],
        |fz| Box::pin(async move { fz.health().healthz_fiscal("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/healthz/flow",
        "/v1/healthz/flow",
        &[],
        &["x-health-key"],
        |fz| Box::pin(async move { fz.health().healthz_flow("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/healthz/gateway",
        "/v1/healthz/gateway",
        &[],
        &["x-health-key"],
        |fz| Box::pin(async move { fz.health().healthz_gateway("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/healthz/hooks",
        "/v1/healthz/hooks",
        &[],
        &["x-health-key"],
        |fz| Box::pin(async move { fz.health().healthz_hooks("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/healthz/iam",
        "/v1/healthz/iam",
        &[],
        &["x-health-key"],
        |fz| Box::pin(async move { fz.health().healthz_iam("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/healthz/mailer",
        "/v1/healthz/mailer",
        &[],
        &["x-health-key"],
        |fz| Box::pin(async move { fz.health().healthz_mailer("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/healthz/marketplace",
        "/v1/healthz/marketplace",
        &[],
        &["x-health-key"],
        |fz| {
            Box::pin(async move {
                fz.health()
                    .healthz_marketplace("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/healthz/notify",
        "/v1/healthz/notify",
        &[],
        &["x-health-key"],
        |fz| Box::pin(async move { fz.health().healthz_notify("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/healthz/pay",
        "/v1/healthz/pay",
        &[],
        &["x-health-key"],
        |fz| Box::pin(async move { fz.health().healthz_pay("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/healthz/reports",
        "/v1/healthz/reports",
        &[],
        &["x-health-key"],
        |fz| Box::pin(async move { fz.health().healthz_reports("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/healthz/scheduler",
        "/v1/healthz/scheduler",
        &[],
        &["x-health-key"],
        |fz| Box::pin(async move { fz.health().healthz_scheduler("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/healthz/shipping",
        "/v1/healthz/shipping",
        &[],
        &["x-health-key"],
        |fz| Box::pin(async move { fz.health().healthz_shipping("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/healthz/social",
        "/v1/healthz/social",
        &[],
        &["x-health-key"],
        |fz| Box::pin(async move { fz.health().healthz_social("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/healthz/stock",
        "/v1/healthz/stock",
        &[],
        &["x-health-key"],
        |fz| Box::pin(async move { fz.health().healthz_stock("s 1").send().await.map(drop) }),
    )
    .await;
    t.finish();
}
