// Gerado por scripts/generate.ts. Não edite.

use crate::harness::{self, Contract};

#[test]
fn types() {
    let mut t = Contract::shapes();
    t.shape::<ferrazio::notify::BadgeDto>("BadgeDto");
    t.shape::<ferrazio::notify::InboxPageDto>("InboxPageDto");
    t.shape::<ferrazio::notify::MutationResultDto>("MutationResultDto");
    t.shape::<ferrazio::notify::NotificationItemDto>("NotificationItemDto");
    t.shape::<ferrazio::notify::NotifySeverity>("NotifySeverity");
    t.shape::<ferrazio::notify::PreferenceDto>("PreferenceDto");
    t.shape::<ferrazio::notify::PreferencesDto>("PreferencesDto");
    t.shape::<ferrazio::notify::PushLocale>("PushLocale");
    t.shape::<ferrazio::notify::PushPlatform>("PushPlatform");
    t.shape::<ferrazio::notify::PushProvider>("PushProvider");
    t.shape::<ferrazio::notify::RegisterPushDeviceBody>("RegisterPushDeviceBody");
    t.shape::<ferrazio::notify::SetPreferenceBody>("SetPreferenceBody");
    t.finish();
}

#[tokio::test]
async fn calls_0() {
    let mut t = Contract::calls().await;
    t.call(
        "POST",
        "/v1/notify/items/{id}/archive",
        "/v1/notify/items/s%201/archive",
        &[],
        &[],
        |fz| Box::pin(async move { fz.notify().archive_item("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/notify/badge",
        "/v1/notify/badge",
        &[],
        &[],
        |fz| Box::pin(async move { fz.notify().get_badge().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/notify/preferences",
        "/v1/notify/preferences",
        &[],
        &[],
        |fz| Box::pin(async move { fz.notify().get_preferences().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/notify/push-preferences",
        "/v1/notify/push-preferences",
        &[],
        &[],
        |fz| Box::pin(async move { fz.notify().get_push_preferences().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/notify/inbox",
        "/v1/notify/inbox",
        &["unread_only=true", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.notify()
                    .list_inbox()
                    .unread_only(true)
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
        "/v1/notify/read-all",
        "/v1/notify/read-all",
        &[],
        &[],
        |fz| Box::pin(async move { fz.notify().mark_all_read().send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/notify/seen",
        "/v1/notify/seen",
        &[],
        &[],
        |fz| Box::pin(async move { fz.notify().mark_all_seen().send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/notify/items/{id}/read",
        "/v1/notify/items/s%201/read",
        &[],
        &[],
        |fz| Box::pin(async move { fz.notify().mark_read("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/notify/ping",
        "/v1/notify/ping",
        &[],
        &[],
        |fz| Box::pin(async move { fz.notify().ping().send().await.map(drop) }),
    )
    .await;
    t.call(
        "PUT",
        "/v1/notify/push-devices",
        "/v1/notify/push-devices",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.notify()
                    .register_push_device(&harness::sample("RegisterPushDeviceBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/notify/push-devices/{token}",
        "/v1/notify/push-devices/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.notify().remove_push_device("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "PUT",
        "/v1/notify/preferences/{event_type}",
        "/v1/notify/preferences/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.notify()
                    .set_preference("s 1", &harness::sample("SetPreferenceBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/notify/push-preferences/{event_type}",
        "/v1/notify/push-preferences/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.notify()
                    .set_push_preference("s 1", &harness::sample("SetPreferenceBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}
