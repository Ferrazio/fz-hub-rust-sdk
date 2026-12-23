// Gerado por scripts/generate.ts. Não edite.

use crate::harness::{self, Contract};

#[test]
fn types() {
    let mut t = Contract::shapes();
    t.shape::<ferrazio::integrations::AiChainStepBody>("AiChainStepBody");
    t.shape::<ferrazio::integrations::AiConsentDto>("AiConsentDto");
    t.shape::<ferrazio::integrations::AiModelOptionsDto>("AiModelOptionsDto");
    t.shape::<ferrazio::integrations::AiProviderOptionDto>("AiProviderOptionDto");
    t.shape::<ferrazio::integrations::AiProvidersDto>("AiProvidersDto");
    t.shape::<ferrazio::integrations::AiPurposeOptionsDto>("AiPurposeOptionsDto");
    t.shape::<ferrazio::integrations::AllowedAiModelsBody>("AllowedAiModelsBody");
    t.shape::<ferrazio::integrations::ChooseAiModelBody>("ChooseAiModelBody");
    t.shape::<ferrazio::integrations::IntegrationAttentionKind>("IntegrationAttentionKind");
    t.shape::<ferrazio::integrations::IntegrationCatalogDto>("IntegrationCatalogDto");
    t.shape::<ferrazio::integrations::IntegrationCategory>("IntegrationCategory");
    t.shape::<ferrazio::integrations::IntegrationConnectKind>("IntegrationConnectKind");
    t.shape::<ferrazio::integrations::IntegrationConnectionDto>("IntegrationConnectionDto");
    t.shape::<ferrazio::integrations::IntegrationConnectionPageDto>("IntegrationConnectionPageDto");
    t.shape::<ferrazio::integrations::IntegrationConnectionState>("IntegrationConnectionState");
    t.shape::<ferrazio::integrations::IntegrationProviderDto>("IntegrationProviderDto");
    t.shape::<ferrazio::integrations::IntegrationSourceConnectionDto>(
        "IntegrationSourceConnectionDto",
    );
    t.shape::<ferrazio::integrations::IntegrationSourceSyncDto>("IntegrationSourceSyncDto");
    t.shape::<ferrazio::integrations::SetAiChainBody>("SetAiChainBody");
    t.shape::<ferrazio::integrations::AiChainDto>("AiChainDto");
    t.shape::<ferrazio::integrations::AiChainSavedStepDto>("AiChainSavedStepDto");
    t.shape::<ferrazio::integrations::AiChainStepDto>("AiChainStepDto");
    t.shape::<ferrazio::integrations::AiModelOptionDto>("AiModelOptionDto");
    t.shape::<ferrazio::integrations::AiPurposeDto>("AiPurposeDto");
    t.shape::<ferrazio::integrations::AiTokenPriceDto>("AiTokenPriceDto");
    t.finish();
}

#[tokio::test]
async fn calls_0() {
    let mut t = Contract::calls().await;
    t.call(
        "GET",
        "/v1/integrations/catalog",
        "/v1/integrations/catalog",
        &[],
        &[],
        |fz| Box::pin(async move { fz.integrations().get_catalog().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/integrations/attention",
        "/v1/integrations/attention",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.integrations()
                    .list_attention()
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
        "/v1/integrations/connections",
        "/v1/integrations/connections",
        &[
            "page_size=7",
            "page_token=s 1",
            "category=marketplace",
            "state=connected",
            "source=s 1",
            "include_disconnected=true",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.integrations()
                    .list_connections()
                    .page_size(7)
                    .page_token("s 1")
                    .category(ferrazio::integrations::IntegrationCategory::from(
                        "marketplace",
                    ))
                    .state(ferrazio::integrations::IntegrationConnectionState::from(
                        "connected",
                    ))
                    .source("s 1")
                    .include_disconnected(true)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/integrations/ai/consent",
        "/v1/integrations/ai/consent",
        &[],
        &[],
        |fz| Box::pin(async move { fz.integrations().ai().accept_ai().send().await.map(drop) }),
    )
    .await;
    t.call(
        "PUT",
        "/v1/integrations/ai/models/{purpose}",
        "/v1/integrations/ai/models/attendance",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.integrations()
                    .ai()
                    .choose_ai_model(
                        ferrazio::integrations::AiPurposeDto::from("attendance"),
                        &harness::sample("ChooseAiModelBody"),
                    )
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/integrations/ai/chain",
        "/v1/integrations/ai/chain",
        &["purpose=attendance", "agent_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.integrations()
                    .ai()
                    .get_ai_chain(ferrazio::integrations::AiPurposeDto::from("attendance"))
                    .agent_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/integrations/ai/consent",
        "/v1/integrations/ai/consent",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.integrations()
                    .ai()
                    .get_ai_consent()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/integrations/ai/models",
        "/v1/integrations/ai/models",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.integrations()
                    .ai()
                    .list_ai_model_options()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/integrations/ai/providers",
        "/v1/integrations/ai/providers",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.integrations()
                    .ai()
                    .list_ai_providers()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/integrations/ai/chain",
        "/v1/integrations/ai/chain",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.integrations()
                    .ai()
                    .put_ai_chain(&harness::sample("SetAiChainBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/integrations/ai/models/{purpose}/allowed",
        "/v1/integrations/ai/models/attendance/allowed",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.integrations()
                    .ai()
                    .put_allowed_ai_models(
                        ferrazio::integrations::AiPurposeDto::from("attendance"),
                        &harness::sample("AllowedAiModelsBody"),
                    )
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/integrations/ai/consent",
        "/v1/integrations/ai/consent",
        &[],
        &[],
        |fz| Box::pin(async move { fz.integrations().ai().revoke_ai().send().await.map(drop) }),
    )
    .await;
    t.finish();
}
