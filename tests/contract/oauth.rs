// Gerado por scripts/generate.ts. Não edite.

use crate::harness::{self, Contract};

#[test]
fn types() {
    let mut t = Contract::shapes();
    t.shape::<ferrazio::oauth::OAuthCallbackBody>("OAuthCallbackBody");
    t.shape::<ferrazio::oauth::OAuthCallbackResponse>("OAuthCallbackResponse");
    t.shape::<ferrazio::oauth::OAuthHandoffBody>("OAuthHandoffBody");
    t.shape::<ferrazio::oauth::OAuthHandoffResponse>("OAuthHandoffResponse");
    t.shape::<ferrazio::oauth::OAuthInitiateBody>("OAuthInitiateBody");
    t.shape::<ferrazio::oauth::OAuthInitiateResponse>("OAuthInitiateResponse");
    t.shape::<ferrazio::oauth::OAuthLinkCallbackBody>("OAuthLinkCallbackBody");
    t.shape::<ferrazio::oauth::OAuthLinkInitiateBody>("OAuthLinkInitiateBody");
    t.shape::<ferrazio::oauth::OAuthLoginOkResponse>("OAuthLoginOkResponse");
    t.shape::<ferrazio::oauth::MfaRequiredResponse>("MfaRequiredResponse");
    t.finish();
}

#[tokio::test]
async fn calls_0() {
    let mut t = Contract::calls().await;
    t.call(
        "POST",
        "/v1/auth/oauth/callback",
        "/v1/auth/oauth/callback",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.oauth()
                    .callback(&harness::sample("OAuthCallbackBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/auth/oauth/handoff",
        "/v1/auth/oauth/handoff",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.oauth()
                    .handoff(&harness::sample("OAuthHandoffBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/auth/oauth/initiate",
        "/v1/auth/oauth/initiate",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.oauth()
                    .initiate(&harness::sample("OAuthInitiateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/auth/oauth/link/callback",
        "/v1/auth/oauth/link/callback",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.oauth()
                    .link_callback(&harness::sample("OAuthLinkCallbackBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/auth/oauth/link/initiate",
        "/v1/auth/oauth/link/initiate",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.oauth()
                    .link_initiate(&harness::sample("OAuthLinkInitiateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/auth/oauth/identities/{identity_id}",
        "/v1/auth/oauth/identities/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.oauth()
                    .unlink_oauth_identity("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}
