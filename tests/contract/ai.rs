// Gerado por scripts/generate.ts. Não edite.

use crate::harness::{self, Contract};

#[test]
fn types() {
    let mut t = Contract::shapes();
    t.shape::<ferrazio::ai::AgentCreatedFromTemplate>("AgentCreatedFromTemplate");
    t.shape::<ferrazio::ai::AgentGrant>("AgentGrant");
    t.shape::<ferrazio::ai::AgentGrantBody>("AgentGrantBody");
    t.shape::<ferrazio::ai::AgentGrantsPage>("AgentGrantsPage");
    t.shape::<ferrazio::ai::AgentTemplate>("AgentTemplate");
    t.shape::<ferrazio::ai::AgentTemplateList>("AgentTemplateList");
    t.shape::<ferrazio::ai::AgentTemplateRequirement>("AgentTemplateRequirement");
    t.shape::<ferrazio::ai::AgentTemplateRequirementState>("AgentTemplateRequirementState");
    t.shape::<ferrazio::ai::AgentTemplateTrigger>("AgentTemplateTrigger");
    t.shape::<ferrazio::ai::AgentTemplateTriggerMode>("AgentTemplateTriggerMode");
    t.shape::<ferrazio::ai::AiCapBoost>("AiCapBoost");
    t.shape::<ferrazio::ai::AiCapBoostCreateBody>("AiCapBoostCreateBody");
    t.shape::<ferrazio::ai::AiCapBoostList>("AiCapBoostList");
    t.shape::<ferrazio::ai::AiCapBoostUpdateBody>("AiCapBoostUpdateBody");
    t.shape::<ferrazio::ai::AiChatAttachBody>("AiChatAttachBody");
    t.shape::<ferrazio::ai::AiChatAttachment>("AiChatAttachment");
    t.shape::<ferrazio::ai::AiChatAttachmentKind>("AiChatAttachmentKind");
    t.shape::<ferrazio::ai::AiChatConversation>("AiChatConversation");
    t.shape::<ferrazio::ai::AiChatConversationDetail>("AiChatConversationDetail");
    t.shape::<ferrazio::ai::AiChatConversationsPage>("AiChatConversationsPage");
    t.shape::<ferrazio::ai::AiChatCreateConversationBody>("AiChatCreateConversationBody");
    t.shape::<ferrazio::ai::AiChatLimits>("AiChatLimits");
    t.shape::<ferrazio::ai::AiChatLimitsBody>("AiChatLimitsBody");
    t.shape::<ferrazio::ai::AiChatMemberLimitBody>("AiChatMemberLimitBody");
    t.shape::<ferrazio::ai::AiChatMessage>("AiChatMessage");
    t.shape::<ferrazio::ai::AiChatMessageFile>("AiChatMessageFile");
    t.shape::<ferrazio::ai::AiChatMessageRole>("AiChatMessageRole");
    t.shape::<ferrazio::ai::AiChatMessageStatus>("AiChatMessageStatus");
    t.shape::<ferrazio::ai::AiChatMessagesPage>("AiChatMessagesPage");
    t.shape::<ferrazio::ai::AiChatMode>("AiChatMode");
    t.shape::<ferrazio::ai::AiChatModels>("AiChatModels");
    t.shape::<ferrazio::ai::AiChatRegenerateBody>("AiChatRegenerateBody");
    t.shape::<ferrazio::ai::AiChatSendBody>("AiChatSendBody");
    t.shape::<ferrazio::ai::AiChatSpend>("AiChatSpend");
    t.shape::<ferrazio::ai::AiChatStop>("AiChatStop");
    t.shape::<ferrazio::ai::AiChatUpdateConversationBody>("AiChatUpdateConversationBody");
    t.shape::<ferrazio::ai::AiChatUsage>("AiChatUsage");
    t.shape::<ferrazio::ai::AiConsumer>("AiConsumer");
    t.shape::<ferrazio::ai::AiConsumerBody>("AiConsumerBody");
    t.shape::<ferrazio::ai::AiConsumerKind>("AiConsumerKind");
    t.shape::<ferrazio::ai::AiConsumerList>("AiConsumerList");
    t.shape::<ferrazio::ai::AiGuideAction>("AiGuideAction");
    t.shape::<ferrazio::ai::AiGuideActionStatus>("AiGuideActionStatus");
    t.shape::<ferrazio::ai::AiGuideCreateConversationBody>("AiGuideCreateConversationBody");
    t.shape::<ferrazio::ai::AiGuideDocKind>("AiGuideDocKind");
    t.shape::<ferrazio::ai::AiGuideLink>("AiGuideLink");
    t.shape::<ferrazio::ai::AiGuidePlan>("AiGuidePlan");
    t.shape::<ferrazio::ai::AiGuideScreen>("AiGuideScreen");
    t.shape::<ferrazio::ai::AiGuideScreenDoc>("AiGuideScreenDoc");
    t.shape::<ferrazio::ai::AiGuideSendBody>("AiGuideSendBody");
    t.shape::<ferrazio::ai::AiGuideSettings>("AiGuideSettings");
    t.shape::<ferrazio::ai::AiGuideSettingsBody>("AiGuideSettingsBody");
    t.shape::<ferrazio::ai::AiGuideSpend>("AiGuideSpend");
    t.shape::<ferrazio::ai::AiGuideStatus>("AiGuideStatus");
    t.shape::<ferrazio::ai::AiGuideUsage>("AiGuideUsage");
    t.shape::<ferrazio::ai::AttendanceLimits>("AttendanceLimits");
    t.shape::<ferrazio::ai::AttendanceLimitsBody>("AttendanceLimitsBody");
    t.shape::<ferrazio::ai::CreateAgentFromTemplateBody>("CreateAgentFromTemplateBody");
    t.shape::<ferrazio::ai::RevokeBody>("RevokeBody");
    t.shape::<ferrazio::ai::Agent>("Agent");
    t.shape::<ferrazio::ai::AgentAddDocumentBody>("AgentAddDocumentBody");
    t.shape::<ferrazio::ai::AgentBusinessDay>("AgentBusinessDay");
    t.shape::<ferrazio::ai::AgentCatalogItem>("AgentCatalogItem");
    t.shape::<ferrazio::ai::AgentCatalogSettings>("AgentCatalogSettings");
    t.shape::<ferrazio::ai::AgentCompanyProfile>("AgentCompanyProfile");
    t.shape::<ferrazio::ai::AgentConsumerKind>("AgentConsumerKind");
    t.shape::<ferrazio::ai::AgentDailyLimits>("AgentDailyLimits");
    t.shape::<ferrazio::ai::AgentDocument>("AgentDocument");
    t.shape::<ferrazio::ai::AgentDocumentMarkdown>("AgentDocumentMarkdown");
    t.shape::<ferrazio::ai::AgentDocumentsPage>("AgentDocumentsPage");
    t.shape::<ferrazio::ai::AgentDraft>("AgentDraft");
    t.shape::<ferrazio::ai::AgentFaq>("AgentFaq");
    t.shape::<ferrazio::ai::AgentForbiddenTopicAction>("AgentForbiddenTopicAction");
    t.shape::<ferrazio::ai::AgentHeardAudio>("AgentHeardAudio");
    t.shape::<ferrazio::ai::AgentKnowledgeHit>("AgentKnowledgeHit");
    t.shape::<ferrazio::ai::AgentLimitAction>("AgentLimitAction");
    t.shape::<ferrazio::ai::AgentLink>("AgentLink");
    t.shape::<ferrazio::ai::AgentLinksPage>("AgentLinksPage");
    t.shape::<ferrazio::ai::AgentModelAttempt>("AgentModelAttempt");
    t.shape::<ferrazio::ai::AgentModelBody>("AgentModelBody");
    t.shape::<ferrazio::ai::AgentOpeningRange>("AgentOpeningRange");
    t.shape::<ferrazio::ai::AgentSchedule>("AgentSchedule");
    t.shape::<ferrazio::ai::AgentSearchBody>("AgentSearchBody");
    t.shape::<ferrazio::ai::AgentSearchResult>("AgentSearchResult");
    t.shape::<ferrazio::ai::AgentSeenImage>("AgentSeenImage");
    t.shape::<ferrazio::ai::AgentSensitiveTopic>("AgentSensitiveTopic");
    t.shape::<ferrazio::ai::AgentSetStatusBody>("AgentSetStatusBody");
    t.shape::<ferrazio::ai::AgentSettingsBody>("AgentSettingsBody");
    t.shape::<ferrazio::ai::AgentSettingsDto>("AgentSettingsDto");
    t.shape::<ferrazio::ai::AgentSimulateBody>("AgentSimulateBody");
    t.shape::<ferrazio::ai::AgentSimulatedMessage>("AgentSimulatedMessage");
    t.shape::<ferrazio::ai::AgentSimulation>("AgentSimulation");
    t.shape::<ferrazio::ai::AgentSpeakerRole>("AgentSpeakerRole");
    t.shape::<ferrazio::ai::AgentStatusValue>("AgentStatusValue");
    t.shape::<ferrazio::ai::AgentTopicScope>("AgentTopicScope");
    t.shape::<ferrazio::ai::AgentTurn>("AgentTurn");
    t.shape::<ferrazio::ai::AgentTurnsPage>("AgentTurnsPage");
    t.shape::<ferrazio::ai::AgentsPage>("AgentsPage");
    t.shape::<ferrazio::ai::AiChainDto>("AiChainDto");
    t.shape::<ferrazio::ai::AiChainSavedStepDto>("AiChainSavedStepDto");
    t.shape::<ferrazio::ai::AiChainStepDto>("AiChainStepDto");
    t.shape::<ferrazio::ai::AiGuideExecutePlanBody>("AiGuideExecutePlanBody");
    t.shape::<ferrazio::ai::AiGuidePlanField>("AiGuidePlanField");
    t.shape::<ferrazio::ai::AiGuidePlanNeeds>("AiGuidePlanNeeds");
    t.shape::<ferrazio::ai::AiGuidePlanStatus>("AiGuidePlanStatus");
    t.shape::<ferrazio::ai::AiGuidePlanStep>("AiGuidePlanStep");
    t.shape::<ferrazio::ai::AiGuidePlanStepStatus>("AiGuidePlanStepStatus");
    t.shape::<ferrazio::ai::AiModelOptionDto>("AiModelOptionDto");
    t.shape::<ferrazio::ai::AiPurposeDto>("AiPurposeDto");
    t.shape::<ferrazio::ai::AiTokenPriceDto>("AiTokenPriceDto");
    t.shape::<ferrazio::ai::AiUsageAgentDto>("AiUsageAgentDto");
    t.shape::<ferrazio::ai::AiUsageDayDto>("AiUsageDayDto");
    t.shape::<ferrazio::ai::AiUsageDto>("AiUsageDto");
    t.shape::<ferrazio::ai::AiUsageTotalsDto>("AiUsageTotalsDto");
    t.shape::<ferrazio::ai::UpdateDocumentMarkdown>("UpdateDocumentMarkdown");
    t.finish();
}

#[tokio::test]
async fn calls_0() {
    let mut t = Contract::calls().await;
    t.call(
        "POST",
        "/v1/ai/agents/{id}/activate",
        "/v1/ai/agents/s%201/activate",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .agents()
                    .activate_agent("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/ai/agents/{id}/documents",
        "/v1/ai/agents/s%201/documents",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .agents()
                    .add_document("s 1", &harness::sample("AgentAddDocumentBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/ai/agents/requests/{link_id}/approve",
        "/v1/ai/agents/requests/s%201/approve",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .agents()
                    .approve_agent_request("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call("POST", "/v1/ai/agents", "/v1/ai/agents", &[], &[], |fz| {
        Box::pin(async move {
            fz.ai()
                .agents()
                .create_agent(&harness::sample("AgentDraft"))
                .send()
                .await
                .map(drop)
        })
    })
    .await;
    t.call(
        "POST",
        "/v1/ai/agents/templates/{template_id}/agents",
        "/v1/ai/agents/templates/s%201/agents",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .agents()
                    .create_agent_from_template(
                        "s 1",
                        &harness::sample("CreateAgentFromTemplateBody"),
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
        "/v1/ai/agents/{id}",
        "/v1/ai/agents/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.ai().agents().delete_agent("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "DELETE",
        "/v1/ai/agents/{id}/documents/{doc_id}",
        "/v1/ai/agents/s%201/documents/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .agents()
                    .delete_agent_document("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/ai/agents/requests/{link_id}/deny",
        "/v1/ai/agents/requests/s%201/deny",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .agents()
                    .deny_agent_request("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/ai/agents/{id}",
        "/v1/ai/agents/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.ai().agents().get_agent("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/ai/agents/{id}/model",
        "/v1/ai/agents/s%201/model",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .agents()
                    .get_agent_model("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/ai/agents/usage",
        "/v1/ai/agents/usage",
        &[
            "from=2026-01-02",
            "to=2026-01-02",
            "timezone=s 1",
            "cycle=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .agents()
                    .get_ai_usage()
                    .from(harness::date())
                    .to(harness::date())
                    .timezone("s 1")
                    .cycle("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/ai/agents/{id}/documents/{doc_id}/markdown",
        "/v1/ai/agents/s%201/documents/s%201/markdown",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .agents()
                    .get_document_markdown("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/ai/agents/{id}/documents/{doc_id}/original",
        "/v1/ai/agents/s%201/documents/s%201/original",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .agents()
                    .get_document_original("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/ai/agents/profile",
        "/v1/ai/agents/profile",
        &[],
        &[],
        |fz| Box::pin(async move { fz.ai().agents().get_profile().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/ai/agents/settings",
        "/v1/ai/agents/settings",
        &[],
        &[],
        |fz| Box::pin(async move { fz.ai().agents().get_settings().send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/ai/agents/{id}/grants",
        "/v1/ai/agents/s%201/grants",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .agents()
                    .grant_agent_access("s 1", &harness::sample("AgentGrantBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/ai/agents/{id}/grants",
        "/v1/ai/agents/s%201/grants",
        &["page_size=7", "page_token=s 1", "include_revoked=true"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .agents()
                    .list_agent_grants("s 1")
                    .page_size(7)
                    .page_token("s 1")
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
        "/v1/ai/agents/{id}/links",
        "/v1/ai/agents/s%201/links",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .agents()
                    .list_agent_links("s 1")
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
        "/v1/ai/agents/requests",
        "/v1/ai/agents/requests",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .agents()
                    .list_agent_requests()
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
        "/v1/ai/agents",
        "/v1/ai/agents",
        &["page_size=7", "page_token=s 1", "archived=true"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .agents()
                    .list_agents()
                    .page_size(7)
                    .page_token("s 1")
                    .archived(true)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/ai/agents/templates",
        "/v1/ai/agents/templates",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .agents()
                    .list_agent_templates()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/ai/agents/{id}/documents",
        "/v1/ai/agents/s%201/documents",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .agents()
                    .list_documents("s 1")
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
        "/v1/ai/agents/{id}/turns",
        "/v1/ai/agents/s%201/turns",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .agents()
                    .list_turns("s 1")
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
        "/v1/ai/agents/{id}/model",
        "/v1/ai/agents/s%201/model",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .agents()
                    .put_agent_model("s 1", &harness::sample("AgentModelBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/ai/agents/{id}/documents/{doc_id}/markdown",
        "/v1/ai/agents/s%201/documents/s%201/markdown",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .agents()
                    .put_document_markdown("s 1", "s 1", &harness::sample("UpdateDocumentMarkdown"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/ai/agents/profile",
        "/v1/ai/agents/profile",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .agents()
                    .put_profile(&harness::sample("AgentCompanyProfile"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/ai/agents/settings",
        "/v1/ai/agents/settings",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .agents()
                    .put_settings(&harness::sample("AgentSettingsBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/ai/agents/{id}/documents/{doc_id}/release",
        "/v1/ai/agents/s%201/documents/s%201/release",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .agents()
                    .release_document("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/ai/agents/{id}/grants/{grant_id}/revoke",
        "/v1/ai/agents/s%201/grants/s%201/revoke",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .agents()
                    .revoke_agent_grant("s 1", "s 1", &harness::sample("RevokeBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/ai/agents/{id}/search",
        "/v1/ai/agents/s%201/search",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .agents()
                    .search_knowledge("s 1", &harness::sample("AgentSearchBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/ai/agents/{id}/status",
        "/v1/ai/agents/s%201/status",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .agents()
                    .set_agent_status("s 1", &harness::sample("AgentSetStatusBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/ai/agents/{id}/simulate",
        "/v1/ai/agents/s%201/simulate",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .agents()
                    .simulate("s 1", &harness::sample("AgentSimulateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/ai/agents/{id}",
        "/v1/ai/agents/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .agents()
                    .update_agent("s 1", &harness::sample("AgentDraft"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/ai/chat/conversations/{id}/attachments",
        "/v1/ai/chat/conversations/s%201/attachments",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .chat()
                    .attach_file("s 1", &harness::sample("AiChatAttachBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/ai/chat/caps/boosts/{id}",
        "/v1/ai/chat/caps/boosts/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.ai().chat().chat_cancel("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/ai/chat/caps/boosts",
        "/v1/ai/chat/caps/boosts",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .chat()
                    .chat_create(&harness::sample("AiCapBoostCreateBody"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/ai/chat/caps/boosts",
        "/v1/ai/chat/caps/boosts",
        &["member_id=s 1", "organization_only=true"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .chat()
                    .chat_list()
                    .member_id("s 1")
                    .organization_only(true)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/ai/chat/caps/boosts/{id}",
        "/v1/ai/chat/caps/boosts/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .chat()
                    .chat_update("s 1", &harness::sample("AiCapBoostUpdateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/ai/chat/conversations",
        "/v1/ai/chat/conversations",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .chat()
                    .create_conversation(&harness::sample("AiChatCreateConversationBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/ai/chat/conversations/{id}/attachments/{attachment_id}",
        "/v1/ai/chat/conversations/s%201/attachments/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .chat()
                    .delete_attachment("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}

#[tokio::test]
async fn calls_1() {
    let mut t = Contract::calls().await;
    t.call(
        "DELETE",
        "/v1/ai/chat/conversations/{id}",
        "/v1/ai/chat/conversations/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .chat()
                    .delete_conversation("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/ai/chat/conversations/{id}",
        "/v1/ai/chat/conversations/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .chat()
                    .get_conversation("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/ai/chat/limits",
        "/v1/ai/chat/limits",
        &[],
        &[],
        |fz| Box::pin(async move { fz.ai().chat().get_limits().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/ai/chat/conversations",
        "/v1/ai/chat/conversations",
        &["archived=true", "q=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .chat()
                    .list_conversations()
                    .archived(true)
                    .q("s 1")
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
        "/v1/ai/chat/conversations/{id}/messages",
        "/v1/ai/chat/conversations/s%201/messages",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .chat()
                    .list_messages("s 1")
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
        "/v1/ai/chat/models",
        "/v1/ai/chat/models",
        &["mode=chat"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .chat()
                    .list_models()
                    .mode(ferrazio::ai::AiChatMode::from("chat"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/ai/chat/usage",
        "/v1/ai/chat/usage",
        &["month=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .chat()
                    .list_usage()
                    .month("s 1")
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
        "/v1/ai/chat/usage/me",
        "/v1/ai/chat/usage/me",
        &["month=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .chat()
                    .my_usage()
                    .month("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/ai/chat/limits",
        "/v1/ai/chat/limits",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .chat()
                    .put_limits(&harness::sample("AiChatLimitsBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/ai/chat/limits/members/{member_id}",
        "/v1/ai/chat/limits/members/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .chat()
                    .put_member_limit("s 1", &harness::sample("AiChatMemberLimitBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/ai/chat/conversations/{id}/regenerate",
        "/v1/ai/chat/conversations/s%201/regenerate",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .chat()
                    .regenerate_message("s 1", &harness::sample("AiChatRegenerateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/ai/chat/conversations/{id}/messages",
        "/v1/ai/chat/conversations/s%201/messages",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .chat()
                    .send_message("s 1", &harness::sample("AiChatSendBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/ai/chat/conversations/{id}/messages/{message_id}/stop",
        "/v1/ai/chat/conversations/s%201/messages/s%201/stop",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .chat()
                    .stop_message("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/ai/chat/conversations/{id}",
        "/v1/ai/chat/conversations/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .chat()
                    .update_conversation("s 1", &harness::sample("AiChatUpdateConversationBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/ai/agents/limits",
        "/v1/ai/agents/limits",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .consumers()
                    .get_attendance_limits()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/ai/consumers",
        "/v1/ai/consumers",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .consumers()
                    .list_ai_consumers()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/ai/agents/limits",
        "/v1/ai/agents/limits",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .consumers()
                    .put_attendance_limits(&harness::sample("AttendanceLimitsBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/ai/consumers/{kind}",
        "/v1/ai/consumers/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .consumers()
                    .set_ai_consumer("s 1", &harness::sample("AiConsumerBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/ai/guide/conversations",
        "/v1/ai/guide/conversations",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .guide()
                    .create_conversation(&harness::sample("AiGuideCreateConversationBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/ai/guide/plans/{id}/execute",
        "/v1/ai/guide/plans/s%201/execute",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .guide()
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
        "/v1/ai/guide/conversations/{id}",
        "/v1/ai/guide/conversations/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .guide()
                    .get_conversation("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/ai/guide/plans/{id}",
        "/v1/ai/guide/plans/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.ai().guide().get_plan("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/ai/guide/screen",
        "/v1/ai/guide/screen",
        &["n=s 1", "route=s 1", "title=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .guide()
                    .get_screen()
                    .n("s 1")
                    .route("s 1")
                    .title("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/ai/guide/settings",
        "/v1/ai/guide/settings",
        &[],
        &[],
        |fz| Box::pin(async move { fz.ai().guide().get_settings().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/ai/guide/status",
        "/v1/ai/guide/status",
        &[],
        &[],
        |fz| Box::pin(async move { fz.ai().guide().get_status().send().await.map(drop) }),
    )
    .await;
    t.call(
        "DELETE",
        "/v1/ai/guide/caps/boosts/{id}",
        "/v1/ai/guide/caps/boosts/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.ai().guide().guide_cancel("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/ai/guide/caps/boosts",
        "/v1/ai/guide/caps/boosts",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .guide()
                    .guide_create(&harness::sample("AiCapBoostCreateBody"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/ai/guide/caps/boosts",
        "/v1/ai/guide/caps/boosts",
        &["member_id=s 1", "organization_only=true"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .guide()
                    .guide_list()
                    .member_id("s 1")
                    .organization_only(true)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/ai/guide/caps/boosts/{id}",
        "/v1/ai/guide/caps/boosts/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .guide()
                    .guide_update("s 1", &harness::sample("AiCapBoostUpdateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/ai/guide/conversations",
        "/v1/ai/guide/conversations",
        &["archived=true", "q=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .guide()
                    .list_conversations()
                    .archived(true)
                    .q("s 1")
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
        "/v1/ai/guide/conversations/{id}/messages",
        "/v1/ai/guide/conversations/s%201/messages",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .guide()
                    .list_messages("s 1")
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
        "/v1/ai/guide/usage",
        "/v1/ai/guide/usage",
        &["month=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .guide()
                    .list_usage()
                    .month("s 1")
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
        "/v1/ai/guide/usage/me",
        "/v1/ai/guide/usage/me",
        &["month=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .guide()
                    .my_usage()
                    .month("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/ai/guide/plans/{id}/opened",
        "/v1/ai/guide/plans/s%201/opened",
        &[],
        &[],
        |fz| Box::pin(async move { fz.ai().guide().open_plan("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "PUT",
        "/v1/ai/guide/settings",
        "/v1/ai/guide/settings",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .guide()
                    .put_settings(&harness::sample("AiGuideSettingsBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/ai/guide/plans/{id}/refuse",
        "/v1/ai/guide/plans/s%201/refuse",
        &[],
        &[],
        |fz| Box::pin(async move { fz.ai().guide().refuse_plan("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/ai/guide/conversations/{id}/messages",
        "/v1/ai/guide/conversations/s%201/messages",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .guide()
                    .send_message("s 1", &harness::sample("AiGuideSendBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/ai/guide/conversations/{id}/messages/{message_id}/stop",
        "/v1/ai/guide/conversations/s%201/messages/s%201/stop",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.ai()
                    .guide()
                    .stop_message("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}
