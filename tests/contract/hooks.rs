// Gerado por scripts/generate.ts. Não edite.

use crate::harness::{self, Contract};

#[test]
fn types() {
    let mut t = Contract::shapes();
    t.shape::<ferrazio::hooks::AttemptDto>("AttemptDto");
    t.shape::<ferrazio::hooks::EventFieldDto>("EventFieldDto");
    t.shape::<ferrazio::hooks::EventTypeDto>("EventTypeDto");
    t.shape::<ferrazio::hooks::HookDeliveryReplayBody>("HookDeliveryReplayBody");
    t.shape::<ferrazio::hooks::HookDestinationHeaderBody>("HookDestinationHeaderBody");
    t.shape::<ferrazio::hooks::HookSubscriptionCreateBody>("HookSubscriptionCreateBody");
    t.shape::<ferrazio::hooks::HookSubscriptionDto>("HookSubscriptionDto");
    t.shape::<ferrazio::hooks::HookSubscriptionUpdateBody>("HookSubscriptionUpdateBody");
    t.shape::<ferrazio::hooks::HookSubscriptionsListDto>("HookSubscriptionsListDto");
    t.shape::<ferrazio::hooks::HooksAttemptOutcome>("HooksAttemptOutcome");
    t.shape::<ferrazio::hooks::HooksDeliveryMethod>("HooksDeliveryMethod");
    t.shape::<ferrazio::hooks::HooksDeliveryStatus>("HooksDeliveryStatus");
    t.shape::<ferrazio::hooks::WebhookDeliveriesListDto>("WebhookDeliveriesListDto");
    t.shape::<ferrazio::hooks::WebhookDeliveryDto>("WebhookDeliveryDto");
    t.shape::<ferrazio::hooks::HookJwk>("HookJwk");
    t.shape::<ferrazio::hooks::HookJwks>("HookJwks");
    t.shape::<ferrazio::hooks::HooksSigningKeyRole>("HooksSigningKeyRole");
    t.finish();
}

#[tokio::test]
async fn calls_0() {
    let mut t = Contract::calls().await;
    t.call(
        "POST",
        "/v1/hooks/subscriptions",
        "/v1/hooks/subscriptions",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hooks()
                    .create(&harness::sample("HookSubscriptionCreateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/hooks/subscriptions/{id}",
        "/v1/hooks/subscriptions/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.hooks().delete("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/hooks/subscriptions/{id}",
        "/v1/hooks/subscriptions/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.hooks().get_one("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/hooks/deliveries/{id}/attempts",
        "/v1/hooks/deliveries/s%201/attempts",
        &[],
        &[],
        |fz| Box::pin(async move { fz.hooks().list_attempts("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/hooks/deliveries",
        "/v1/hooks/deliveries",
        &[
            "subscription_id=s 1",
            "status=pending",
            "event_type=s 1",
            "event_id=s 1",
            "flow_id=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hooks()
                    .list_deliveries()
                    .subscription_id("s 1")
                    .status(ferrazio::hooks::HooksDeliveryStatus::from("pending"))
                    .event_type("s 1")
                    .event_id("s 1")
                    .flow_id("s 1")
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
        "/v1/hooks/event-types",
        "/v1/hooks/event-types",
        &["prefix=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hooks()
                    .list_event_types()
                    .prefix("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hooks/signing-keys",
        "/v1/hooks/signing-keys",
        &[],
        &[],
        |fz| Box::pin(async move { fz.hooks().list_signing_keys().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/hooks/subscriptions",
        "/v1/hooks/subscriptions",
        &["organization_id=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hooks()
                    .list_subscriptions()
                    .organization_id("s 1")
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
        "/v1/hooks/deliveries/{id}/replay",
        "/v1/hooks/deliveries/s%201/replay",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hooks()
                    .replay("s 1", &harness::sample("HookDeliveryReplayBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/hooks/subscriptions/{id}",
        "/v1/hooks/subscriptions/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hooks()
                    .update("s 1", &harness::sample("HookSubscriptionUpdateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}
