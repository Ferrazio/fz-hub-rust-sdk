// Gerado por scripts/generate.ts. Não edite.

use crate::harness::{self, Contract};

#[test]
fn types() {
    let mut t = Contract::shapes();
    t.shape::<ferrazio::sessions::ChangePasswordBody>("ChangePasswordBody");
    t.shape::<ferrazio::sessions::ListSessionsResponse>("ListSessionsResponse");
    t.shape::<ferrazio::sessions::RememberSessionResponse>("RememberSessionResponse");
    t.shape::<ferrazio::sessions::RevokeAllSessionsResponse>("RevokeAllSessionsResponse");
    t.shape::<ferrazio::sessions::SessionInfoSchema>("SessionInfoSchema");
    t.shape::<ferrazio::sessions::SwitchOrganizationBody>("SwitchOrganizationBody");
    t.shape::<ferrazio::sessions::SwitchOrganizationResponse>("SwitchOrganizationResponse");
    t.finish();
}

#[tokio::test]
async fn calls_0() {
    let mut t = Contract::calls().await;
    t.call(
        "POST",
        "/v1/auth/password",
        "/v1/auth/password",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sessions()
                    .change_password(&harness::sample("ChangePasswordBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/auth/sessions",
        "/v1/auth/sessions",
        &[],
        &[],
        |fz| Box::pin(async move { fz.sessions().list_sessions().send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/auth/session/remember",
        "/v1/auth/session/remember",
        &[],
        &[],
        |fz| Box::pin(async move { fz.sessions().remember_session().send().await.map(drop) }),
    )
    .await;
    t.call(
        "DELETE",
        "/v1/auth/sessions",
        "/v1/auth/sessions",
        &["keep_current=true"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sessions()
                    .revoke_all_sessions()
                    .keep_current(true)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/auth/sessions/{session_id}",
        "/v1/auth/sessions/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.sessions().revoke_session("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/auth/session/organization",
        "/v1/auth/session/organization",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sessions()
                    .switch_organization(&harness::sample("SwitchOrganizationBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}
