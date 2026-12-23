// Gerado por scripts/generate.ts. Não edite.

use crate::harness::{self, Contract};

#[test]
fn types() {
    let mut t = Contract::shapes();
    t.shape::<ferrazio::mcp::McpPlanDto>("McpPlanDto");
    t.shape::<ferrazio::mcp::ProtectedResourceDto>("ProtectedResourceDto");
    t.shape::<ferrazio::mcp::AiGuideExecutePlanBody>("AiGuideExecutePlanBody");
    t.shape::<ferrazio::mcp::AiGuidePlanField>("AiGuidePlanField");
    t.shape::<ferrazio::mcp::AiGuidePlanNeeds>("AiGuidePlanNeeds");
    t.shape::<ferrazio::mcp::AiGuidePlanStatus>("AiGuidePlanStatus");
    t.shape::<ferrazio::mcp::AiGuidePlanStep>("AiGuidePlanStep");
    t.shape::<ferrazio::mcp::AiGuidePlanStepStatus>("AiGuidePlanStepStatus");
    t.finish();
}

#[tokio::test]
async fn calls_0() {
    let mut t = Contract::calls().await;
    t.call(
        "POST",
        "/v1/mcp/plans/{id}/execute",
        "/v1/mcp/plans/s%201/execute",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.mcp()
                    .execute_plan("s 1", &harness::sample("AiGuideExecutePlanBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/mcp/plans/{id}",
        "/v1/mcp/plans/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.mcp().get_plan("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/mcp",
        "/mcp",
        &[],
        &["mcp-protocol-version", "mcp-method", "mcp-name"],
        |fz| {
            Box::pin(async move {
                fz.mcp()
                    .handle(&serde_json::Map::new())
                    .mcp_protocol_version("s 1")
                    .mcp_method("s 1")
                    .mcp_name("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/mcp/plans/{id}/opened",
        "/v1/mcp/plans/s%201/opened",
        &[],
        &[],
        |fz| Box::pin(async move { fz.mcp().open_plan("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/mcp/plans/{id}/refuse",
        "/v1/mcp/plans/s%201/refuse",
        &[],
        &[],
        |fz| Box::pin(async move { fz.mcp().refuse_plan("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/.well-known/oauth-protected-resource/mcp",
        "/.well-known/oauth-protected-resource/mcp",
        &[],
        &[],
        |fz| Box::pin(async move { fz.mcp().resource_metadata().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/.well-known/oauth-protected-resource",
        "/.well-known/oauth-protected-resource",
        &[],
        &[],
        |fz| Box::pin(async move { fz.mcp().root_resource_metadata().send().await.map(drop) }),
    )
    .await;
    t.finish();
}
