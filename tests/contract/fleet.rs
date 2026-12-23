// Gerado por scripts/generate.ts. Não edite.

use crate::harness::Contract;

#[test]
fn types() {
    let mut t = Contract::shapes();
    t.shape::<ferrazio::fleet::FleetHandshakeAcceptDto>("FleetHandshakeAcceptDto");
    t.shape::<ferrazio::fleet::FleetJoinAcceptDto>("FleetJoinAcceptDto");
    t.shape::<ferrazio::fleet::PendingRunnerDto>("PendingRunnerDto");
    t.shape::<ferrazio::fleet::RunnerAgentDto>("RunnerAgentDto");
    t.shape::<ferrazio::fleet::RunnerConnectionDto>("RunnerConnectionDto");
    t.shape::<ferrazio::fleet::RunnerHostDto>("RunnerHostDto");
    t.shape::<ferrazio::fleet::RunnerPageDto>("RunnerPageDto");
    t.shape::<ferrazio::fleet::FleetConnectionEngine>("FleetConnectionEngine");
    t.finish();
}

#[tokio::test]
async fn calls_0() {
    let mut t = Contract::calls().await;
    t.call(
        "POST",
        "/v1/fleet/agent/call",
        "/v1/fleet/agent/call",
        &[],
        &["x-fz-session"],
        |fz| Box::pin(async move { fz.fleet().call("abc", "s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/fleet/agent/handshake",
        "/v1/fleet/agent/handshake",
        &[],
        &[],
        |fz| Box::pin(async move { fz.fleet().handshake("texto").send().await.map(drop) }),
    )
    .await;
    t.call("POST", "/v1/fleet/join", "/v1/fleet/join", &[], &[], |fz| {
        Box::pin(async move { fz.fleet().join("texto").send().await.map(drop) })
    })
    .await;
    t.call(
        "GET",
        "/v1/fleet/runners",
        "/v1/fleet/runners",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fleet()
                    .list_fleet_runners()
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
        "/v1/fleet/agent/pending",
        "/v1/fleet/agent/pending",
        &[],
        &["x-fz-session"],
        |fz| Box::pin(async move { fz.fleet().pending("abc", "s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/fleet/runners/{id}/revoke",
        "/v1/fleet/runners/s%201/revoke",
        &[],
        &[],
        |fz| Box::pin(async move { fz.fleet().revoke_fleet_runner("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/fleet/runners/agents/{id}/revoke",
        "/v1/fleet/runners/agents/s%201/revoke",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fleet()
                    .revoke_fleet_runner_agent("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}
