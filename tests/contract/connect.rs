// Gerado por scripts/generate.ts. Não edite.

use crate::harness::{self, Contract};

#[test]
fn types() {
    let mut t = Contract::shapes();
    t.shape::<ferrazio::connect::AdoOrganizationDto>("AdoOrganizationDto");
    t.shape::<ferrazio::connect::AdoOrganizationPageDto>("AdoOrganizationPageDto");
    t.shape::<ferrazio::connect::AdoProjectDto>("AdoProjectDto");
    t.shape::<ferrazio::connect::AdoProjectPageDto>("AdoProjectPageDto");
    t.shape::<ferrazio::connect::ConnectConnectionDto>("ConnectConnectionDto");
    t.shape::<ferrazio::connect::ConnectConnectionPageDto>("ConnectConnectionPageDto");
    t.shape::<ferrazio::connect::ConnectConnectionStatus>("ConnectConnectionStatus");
    t.shape::<ferrazio::connect::ConnectProvider>("ConnectProvider");
    t.shape::<ferrazio::connect::FinishConnectionBody>("FinishConnectionBody");
    t.shape::<ferrazio::connect::StartConnectionBody>("StartConnectionBody");
    t.shape::<ferrazio::connect::StartConnectionDto>("StartConnectionDto");
    t.shape::<ferrazio::connect::VerifyConnectionDto>("VerifyConnectionDto");
    t.finish();
}

#[tokio::test]
async fn calls_0() {
    let mut t = Contract::calls().await;
    t.call(
        "DELETE",
        "/v1/connect/connections/{id}",
        "/v1/connect/connections/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.connect().disconnect("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/connect/connections/finish",
        "/v1/connect/connections/finish",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.connect()
                    .finish_connection(&harness::sample("FinishConnectionBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/connect/connections/{id}",
        "/v1/connect/connections/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.connect().get_connection("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/connect/connections/{id}/ado/organizations",
        "/v1/connect/connections/s%201/ado/organizations",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.connect()
                    .list_ado_organizations("s 1")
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
        "/v1/connect/connections/{id}/ado/organizations/{org}/projects",
        "/v1/connect/connections/s%201/ado/organizations/s%201/projects",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.connect()
                    .list_ado_projects("s 1", "s 1")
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
        "/v1/connect/connections",
        "/v1/connect/connections",
        &[
            "page_size=7",
            "page_token=s 1",
            "provider=s 1",
            "include_revoked=true",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.connect()
                    .list_connections()
                    .page_size(7)
                    .page_token("s 1")
                    .provider("s 1")
                    .include_revoked(true)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/connect/oauth/callback",
        "/v1/connect/oauth/callback",
        &["state=s 1", "code=s 1", "error=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.connect()
                    .oauth_callback()
                    .state("s 1")
                    .code("s 1")
                    .error("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/connect/connections/start",
        "/v1/connect/connections/start",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.connect()
                    .start_connection(&harness::sample("StartConnectionBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/connect/connections/{id}/verify",
        "/v1/connect/connections/s%201/verify",
        &[],
        &[],
        |fz| Box::pin(async move { fz.connect().verify_connection("s 1").send().await.map(drop) }),
    )
    .await;
    t.finish();
}
