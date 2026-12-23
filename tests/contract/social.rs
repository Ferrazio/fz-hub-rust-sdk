// Gerado por scripts/generate.ts. Não edite.

use crate::harness::{self, Contract};

#[test]
fn types() {
    let mut t = Contract::shapes();
    t.shape::<ferrazio::social::AddNoteBody>("AddNoteBody");
    t.shape::<ferrazio::social::ArticleBody>("ArticleBody");
    t.shape::<ferrazio::social::AssignConversationBody>("AssignConversationBody");
    t.shape::<ferrazio::social::BotFiring>("BotFiring");
    t.shape::<ferrazio::social::BotFiringStatusValue>("BotFiringStatusValue");
    t.shape::<ferrazio::social::BotFiringsPage>("BotFiringsPage");
    t.shape::<ferrazio::social::BotKeywordMatchValue>("BotKeywordMatchValue");
    t.shape::<ferrazio::social::BotNextStepValue>("BotNextStepValue");
    t.shape::<ferrazio::social::BotPostScopeValue>("BotPostScopeValue");
    t.shape::<ferrazio::social::BotRule>("BotRule");
    t.shape::<ferrazio::social::BotRuleDraft>("BotRuleDraft");
    t.shape::<ferrazio::social::BotRuleStatusValue>("BotRuleStatusValue");
    t.shape::<ferrazio::social::BotRulesPage>("BotRulesPage");
    t.shape::<ferrazio::social::BotTestBody>("BotTestBody");
    t.shape::<ferrazio::social::BotTestResult>("BotTestResult");
    t.shape::<ferrazio::social::BotTriggerValue>("BotTriggerValue");
    t.shape::<ferrazio::social::CapabilitiesDto>("CapabilitiesDto");
    t.shape::<ferrazio::social::CompleteWhatsappSignupBody>("CompleteWhatsappSignupBody");
    t.shape::<ferrazio::social::ConnectionAgentBody>("ConnectionAgentBody");
    t.shape::<ferrazio::social::ConnectionAiAgent>("ConnectionAiAgent");
    t.shape::<ferrazio::social::ConnectionDto>("ConnectionDto");
    t.shape::<ferrazio::social::ConnectionEventDto>("ConnectionEventDto");
    t.shape::<ferrazio::social::ConnectionEventsPageDto>("ConnectionEventsPageDto");
    t.shape::<ferrazio::social::ConnectionHealthDayDto>("ConnectionHealthDayDto");
    t.shape::<ferrazio::social::ConnectionHealthPageDto>("ConnectionHealthPageDto");
    t.shape::<ferrazio::social::ConnectionsPageDto>("ConnectionsPageDto");
    t.shape::<ferrazio::social::ContactDto>("ContactDto");
    t.shape::<ferrazio::social::ConversationDto>("ConversationDto");
    t.shape::<ferrazio::social::ConversationsPageDto>("ConversationsPageDto");
    t.shape::<ferrazio::social::CreateConnectionBody>("CreateConnectionBody");
    t.shape::<ferrazio::social::CreateContactPersonBody>("CreateContactPersonBody");
    t.shape::<ferrazio::social::CreateLabelBody>("CreateLabelBody");
    t.shape::<ferrazio::social::DailyQuotaDto>("DailyQuotaDto");
    t.shape::<ferrazio::social::EntryBody>("EntryBody");
    t.shape::<ferrazio::social::FinishMetaLoginBody>("FinishMetaLoginBody");
    t.shape::<ferrazio::social::HelpdeskArticleDto>("HelpdeskArticleDto");
    t.shape::<ferrazio::social::HelpdeskArticlePageDto>("HelpdeskArticlePageDto");
    t.shape::<ferrazio::social::HelpdeskArticleStatus>("HelpdeskArticleStatus");
    t.shape::<ferrazio::social::HelpdeskCategoryBody>("HelpdeskCategoryBody");
    t.shape::<ferrazio::social::HelpdeskCategoryDto>("HelpdeskCategoryDto");
    t.shape::<ferrazio::social::HelpdeskCategoryListDto>("HelpdeskCategoryListDto");
    t.shape::<ferrazio::social::HelpdeskEntryInputKind>("HelpdeskEntryInputKind");
    t.shape::<ferrazio::social::HelpdeskEntryKind>("HelpdeskEntryKind");
    t.shape::<ferrazio::social::HelpdeskTicketDto>("HelpdeskTicketDto");
    t.shape::<ferrazio::social::HelpdeskTicketEntryDto>("HelpdeskTicketEntryDto");
    t.shape::<ferrazio::social::HelpdeskTicketEntryPageDto>("HelpdeskTicketEntryPageDto");
    t.shape::<ferrazio::social::HelpdeskTicketOpenedDto>("HelpdeskTicketOpenedDto");
    t.shape::<ferrazio::social::HelpdeskTicketPageDto>("HelpdeskTicketPageDto");
    t.shape::<ferrazio::social::HelpdeskTicketStatus>("HelpdeskTicketStatus");
    t.shape::<ferrazio::social::InboxSlaDto>("InboxSlaDto");
    t.shape::<ferrazio::social::InstagramLoginDto>("InstagramLoginDto");
    t.shape::<ferrazio::social::InstagramLoginInputDto>("InstagramLoginInputDto");
    t.shape::<ferrazio::social::InstagramSessionDto>("InstagramSessionDto");
    t.shape::<ferrazio::social::InstagramSessionsDto>("InstagramSessionsDto");
    t.shape::<ferrazio::social::InteractionDto>("InteractionDto");
    t.shape::<ferrazio::social::InteractionsPageDto>("InteractionsPageDto");
    t.shape::<ferrazio::social::LabelDto>("LabelDto");
    t.shape::<ferrazio::social::LabelsDto>("LabelsDto");
    t.shape::<ferrazio::social::LinkChallengeDto>("LinkChallengeDto");
    t.shape::<ferrazio::social::LinkContactPersonBody>("LinkContactPersonBody");
    t.shape::<ferrazio::social::MarkReadBody>("MarkReadBody");
    t.shape::<ferrazio::social::MarkReadResultDto>("MarkReadResultDto");
    t.shape::<ferrazio::social::MediaDto>("MediaDto");
    t.shape::<ferrazio::social::MessageDto>("MessageDto");
    t.shape::<ferrazio::social::MessagesPageDto>("MessagesPageDto");
    t.shape::<ferrazio::social::MetaLoginDto>("MetaLoginDto");
    t.shape::<ferrazio::social::MetaPageCandidateDto>("MetaPageCandidateDto");
    t.shape::<ferrazio::social::ModerateCommentBody>("ModerateCommentBody");
    t.shape::<ferrazio::social::MuteConversationBody>("MuteConversationBody");
    t.shape::<ferrazio::social::NoteDto>("NoteDto");
    t.shape::<ferrazio::social::NotesPageDto>("NotesPageDto");
    t.shape::<ferrazio::social::OpenConversationBody>("OpenConversationBody");
    t.shape::<ferrazio::social::OpenTicketBody>("OpenTicketBody");
    t.shape::<ferrazio::social::OptOutSettingsDto>("OptOutSettingsDto");
    t.shape::<ferrazio::social::PauseConnectionBody>("PauseConnectionBody");
    t.shape::<ferrazio::social::PrivacyRequestStatusDto>("PrivacyRequestStatusDto");
    t.shape::<ferrazio::social::QuickRepliesDto>("QuickRepliesDto");
    t.shape::<ferrazio::social::QuickReplyDto>("QuickReplyDto");
    t.shape::<ferrazio::social::RatingBody>("RatingBody");
    t.shape::<ferrazio::social::ReactionBody>("ReactionBody");
    t.shape::<ferrazio::social::RenameConnectionBody>("RenameConnectionBody");
    t.shape::<ferrazio::social::ReplyToCommentBody>("ReplyToCommentBody");
    t.shape::<ferrazio::social::SaveInstagramSessionBody>("SaveInstagramSessionBody");
    t.shape::<ferrazio::social::SaveOptOutSettingsBody>("SaveOptOutSettingsBody");
    t.shape::<ferrazio::social::SaveQuickReplyBody>("SaveQuickReplyBody");
    t.shape::<ferrazio::social::SelectMetaLoginPageBody>("SelectMetaLoginPageBody");
    t.shape::<ferrazio::social::SendInstagramLoginInputBody>("SendInstagramLoginInputBody");
    t.shape::<ferrazio::social::SendMessageBody>("SendMessageBody");
    t.shape::<ferrazio::social::SendMessageResultDto>("SendMessageResultDto");
    t.shape::<ferrazio::social::SetConnectionCapsBody>("SetConnectionCapsBody");
    t.shape::<ferrazio::social::SetConnectionServiceBody>("SetConnectionServiceBody");
    t.shape::<ferrazio::social::SetConnectionUsagesBody>("SetConnectionUsagesBody");
    t.shape::<ferrazio::social::SetConversationLabelsBody>("SetConversationLabelsBody");
    t.shape::<ferrazio::social::SetConversationStatusBody>("SetConversationStatusBody");
    t.shape::<ferrazio::social::SocialAddLiveItemBody>("SocialAddLiveItemBody");
    t.shape::<ferrazio::social::SocialAdoptOrphanedContactsBody>("SocialAdoptOrphanedContactsBody");
    t.shape::<ferrazio::social::SocialAssignmentFallbackKind>("SocialAssignmentFallbackKind");
    t.shape::<ferrazio::social::SocialAssignmentModeKind>("SocialAssignmentModeKind");
    t.shape::<ferrazio::social::SocialAssignmentPoliciesDto>("SocialAssignmentPoliciesDto");
    t.shape::<ferrazio::social::SocialAssignmentPolicyDeletedDto>(
        "SocialAssignmentPolicyDeletedDto",
    );
    t.shape::<ferrazio::social::SocialAssignmentPolicyDto>("SocialAssignmentPolicyDto");
    t.shape::<ferrazio::social::SocialAssignmentScopeKind>("SocialAssignmentScopeKind");
    t.shape::<ferrazio::social::SocialCaptionRule>("SocialCaptionRule");
    t.shape::<ferrazio::social::SocialCommentAction>("SocialCommentAction");
    t.shape::<ferrazio::social::SocialConnectionStatus>("SocialConnectionStatus");
    t.shape::<ferrazio::social::SocialConnectionUsage>("SocialConnectionUsage");
    t.shape::<ferrazio::social::SocialContactKind>("SocialContactKind");
    t.shape::<ferrazio::social::SocialContactOwnerChangeDto>("SocialContactOwnerChangeDto");
    t.shape::<ferrazio::social::SocialContactOwnerChangeReason>("SocialContactOwnerChangeReason");
    t.shape::<ferrazio::social::SocialContactOwnerDetailDto>("SocialContactOwnerDetailDto");
    t.shape::<ferrazio::social::SocialContactOwnerDto>("SocialContactOwnerDto");
    t.shape::<ferrazio::social::SocialContactOwnersPageDto>("SocialContactOwnersPageDto");
    t.shape::<ferrazio::social::SocialContactPortfolioMoveDto>("SocialContactPortfolioMoveDto");
    t.shape::<ferrazio::social::SocialConversationBox>("SocialConversationBox");
    t.shape::<ferrazio::social::SocialConversationStatus>("SocialConversationStatus");
    t.shape::<ferrazio::social::SocialCreatePostBody>("SocialCreatePostBody");
    t.shape::<ferrazio::social::SocialCreatePublicLinkBody>("SocialCreatePublicLinkBody");
    t.shape::<ferrazio::social::SocialCreateTemplateBody>("SocialCreateTemplateBody");
    t.shape::<ferrazio::social::SocialForwardMessageBody>("SocialForwardMessageBody");
    t.shape::<ferrazio::social::SocialInstagramLoginFailure>("SocialInstagramLoginFailure");
    t.shape::<ferrazio::social::SocialInstagramLoginInputKind>("SocialInstagramLoginInputKind");
    t.shape::<ferrazio::social::SocialInstagramLoginStatus>("SocialInstagramLoginStatus");
    t.shape::<ferrazio::social::SocialInstagramLoginStep>("SocialInstagramLoginStep");
    t.shape::<ferrazio::social::SocialInstagramSessionProblem>("SocialInstagramSessionProblem");
    t.shape::<ferrazio::social::SocialInstagramSessionStatus>("SocialInstagramSessionStatus");
    t.shape::<ferrazio::social::SocialInteractionKind>("SocialInteractionKind");
    t.shape::<ferrazio::social::SocialLiveItemDto>("SocialLiveItemDto");
    t.shape::<ferrazio::social::SocialLiveRequestDto>("SocialLiveRequestDto");
    t.shape::<ferrazio::social::SocialLiveRequestsDto>("SocialLiveRequestsDto");
    t.shape::<ferrazio::social::SocialLiveSessionDetailDto>("SocialLiveSessionDetailDto");
    t.shape::<ferrazio::social::SocialLiveSessionDto>("SocialLiveSessionDto");
    t.shape::<ferrazio::social::SocialLiveSessionWithTokenDto>("SocialLiveSessionWithTokenDto");
    t.shape::<ferrazio::social::SocialLiveSessionsDto>("SocialLiveSessionsDto");
    t.shape::<ferrazio::social::SocialLiveStatus>("SocialLiveStatus");
    t.shape::<ferrazio::social::SocialMessageDirection>("SocialMessageDirection");
    t.shape::<ferrazio::social::SocialMessageQuoteDto>("SocialMessageQuoteDto");
    t.shape::<ferrazio::social::SocialMetaLoginFailure>("SocialMetaLoginFailure");
    t.shape::<ferrazio::social::SocialMetaLoginStatus>("SocialMetaLoginStatus");
    t.shape::<ferrazio::social::SocialPersonType>("SocialPersonType");
    t.shape::<ferrazio::social::SocialPostAssetDto>("SocialPostAssetDto");
    t.shape::<ferrazio::social::SocialPostDto>("SocialPostDto");
    t.shape::<ferrazio::social::SocialPostFormatDto>("SocialPostFormatDto");
    t.shape::<ferrazio::social::SocialPostFormatsDto>("SocialPostFormatsDto");
    t.shape::<ferrazio::social::SocialPostKind>("SocialPostKind");
    t.shape::<ferrazio::social::SocialPostStatus>("SocialPostStatus");
    t.shape::<ferrazio::social::SocialPostTargetDto>("SocialPostTargetDto");
    t.shape::<ferrazio::social::SocialPostsPageDto>("SocialPostsPageDto");
    t.shape::<ferrazio::social::SocialPrivacyRequestKind>("SocialPrivacyRequestKind");
    t.shape::<ferrazio::social::SocialPrivacyRequestStatus>("SocialPrivacyRequestStatus");
    t.shape::<ferrazio::social::SocialProvider>("SocialProvider");
    t.shape::<ferrazio::social::SocialPublicConnectionLinkDto>("SocialPublicConnectionLinkDto");
    t.shape::<ferrazio::social::SocialPublicLinkCreatedDto>("SocialPublicLinkCreatedDto");
    t.shape::<ferrazio::social::SocialPublicLinkDto>("SocialPublicLinkDto");
    t.shape::<ferrazio::social::SocialPublicLinksDto>("SocialPublicLinksDto");
    t.shape::<ferrazio::social::SocialPublicLiveDto>("SocialPublicLiveDto");
    t.shape::<ferrazio::social::SocialPublicLiveItemDto>("SocialPublicLiveItemDto");
    t.shape::<ferrazio::social::SocialQueueDistributionKind>("SocialQueueDistributionKind");
    t.shape::<ferrazio::social::SocialReplyPrivateBody>("SocialReplyPrivateBody");
    t.shape::<ferrazio::social::SocialReplyPrivateDto>("SocialReplyPrivateDto");
    t.shape::<ferrazio::social::SocialSchedulePostBody>("SocialSchedulePostBody");
    t.shape::<ferrazio::social::SocialSendOutcome>("SocialSendOutcome");
    t.shape::<ferrazio::social::SocialSendRouteDto>("SocialSendRouteDto");
    t.shape::<ferrazio::social::SocialSendRoutesDto>("SocialSendRoutesDto");
    t.shape::<ferrazio::social::SocialServiceMode>("SocialServiceMode");
    t.shape::<ferrazio::social::SocialServiceSessionCloseReason>("SocialServiceSessionCloseReason");
    t.shape::<ferrazio::social::SocialServiceSessionDto>("SocialServiceSessionDto");
    t.shape::<ferrazio::social::SocialServiceSessionOpenReason>("SocialServiceSessionOpenReason");
    t.shape::<ferrazio::social::SocialServiceSessionRouting>("SocialServiceSessionRouting");
    t.shape::<ferrazio::social::SocialServiceSessionsDto>("SocialServiceSessionsDto");
    t.shape::<ferrazio::social::SocialSetAssignmentPolicyBody>("SocialSetAssignmentPolicyBody");
    t.shape::<ferrazio::social::SocialSetCurrentLiveItemBody>("SocialSetCurrentLiveItemBody");
    t.shape::<ferrazio::social::SocialStartLiveBody>("SocialStartLiveBody");
    t.shape::<ferrazio::social::SocialStartPublicLinkBody>("SocialStartPublicLinkBody");
    t.shape::<ferrazio::social::SocialSuppressionReason>("SocialSuppressionReason");
    t.shape::<ferrazio::social::SocialTemplateCategory>("SocialTemplateCategory");
    t.shape::<ferrazio::social::SocialTemplateDto>("SocialTemplateDto");
    t.shape::<ferrazio::social::SocialTemplateStatus>("SocialTemplateStatus");
    t.shape::<ferrazio::social::SocialTemplatesPageDto>("SocialTemplatesPageDto");
    t.shape::<ferrazio::social::SocialTransferContactOwnerBody>("SocialTransferContactOwnerBody");
    t.shape::<ferrazio::social::SocialTransferContactPortfolioBody>(
        "SocialTransferContactPortfolioBody",
    );
    t.shape::<ferrazio::social::SocialWarmupDecision>("SocialWarmupDecision");
    t.shape::<ferrazio::social::StartConnectionInstagramLoginBody>(
        "StartConnectionInstagramLoginBody",
    );
    t.shape::<ferrazio::social::StartInstagramLoginBody>("StartInstagramLoginBody");
    t.shape::<ferrazio::social::StartLinkBody>("StartLinkBody");
    t.shape::<ferrazio::social::SuppressRecipientBody>("SuppressRecipientBody");
    t.shape::<ferrazio::social::SuppressionDto>("SuppressionDto");
    t.shape::<ferrazio::social::SuppressionsPageDto>("SuppressionsPageDto");
    t.shape::<ferrazio::social::UpdateTicketBody>("UpdateTicketBody");
    t.shape::<ferrazio::social::WarmupPausedBody>("WarmupPausedBody");
    t.shape::<ferrazio::social::WarmupStatusDto>("WarmupStatusDto");
    t.shape::<ferrazio::social::WarmupTargetBody>("WarmupTargetBody");
    t.shape::<ferrazio::social::WarmupWindowBody>("WarmupWindowBody");
    t.shape::<ferrazio::social::WhatsappSignupConfigDto>("WhatsappSignupConfigDto");
    t.shape::<ferrazio::social::Agent>("Agent");
    t.shape::<ferrazio::social::AgentAddDocumentBody>("AgentAddDocumentBody");
    t.shape::<ferrazio::social::AgentBusinessDay>("AgentBusinessDay");
    t.shape::<ferrazio::social::AgentCatalogItem>("AgentCatalogItem");
    t.shape::<ferrazio::social::AgentCatalogSettings>("AgentCatalogSettings");
    t.shape::<ferrazio::social::AgentCompanyProfile>("AgentCompanyProfile");
    t.shape::<ferrazio::social::AgentConsumerKind>("AgentConsumerKind");
    t.shape::<ferrazio::social::AgentDailyLimits>("AgentDailyLimits");
    t.shape::<ferrazio::social::AgentDocument>("AgentDocument");
    t.shape::<ferrazio::social::AgentDocumentMarkdown>("AgentDocumentMarkdown");
    t.shape::<ferrazio::social::AgentDocumentsPage>("AgentDocumentsPage");
    t.shape::<ferrazio::social::AgentDraft>("AgentDraft");
    t.shape::<ferrazio::social::AgentFaq>("AgentFaq");
    t.shape::<ferrazio::social::AgentForbiddenTopicAction>("AgentForbiddenTopicAction");
    t.shape::<ferrazio::social::AgentHeardAudio>("AgentHeardAudio");
    t.shape::<ferrazio::social::AgentKnowledgeHit>("AgentKnowledgeHit");
    t.shape::<ferrazio::social::AgentLimitAction>("AgentLimitAction");
    t.shape::<ferrazio::social::AgentLink>("AgentLink");
    t.shape::<ferrazio::social::AgentLinksPage>("AgentLinksPage");
    t.shape::<ferrazio::social::AgentModelAttempt>("AgentModelAttempt");
    t.shape::<ferrazio::social::AgentModelBody>("AgentModelBody");
    t.shape::<ferrazio::social::AgentOpeningRange>("AgentOpeningRange");
    t.shape::<ferrazio::social::AgentSchedule>("AgentSchedule");
    t.shape::<ferrazio::social::AgentSearchBody>("AgentSearchBody");
    t.shape::<ferrazio::social::AgentSearchResult>("AgentSearchResult");
    t.shape::<ferrazio::social::AgentSeenImage>("AgentSeenImage");
    t.shape::<ferrazio::social::AgentSensitiveTopic>("AgentSensitiveTopic");
    t.shape::<ferrazio::social::AgentSetStatusBody>("AgentSetStatusBody");
    t.shape::<ferrazio::social::AgentSettingsBody>("AgentSettingsBody");
    t.shape::<ferrazio::social::AgentSettingsDto>("AgentSettingsDto");
    t.shape::<ferrazio::social::AgentSimulateBody>("AgentSimulateBody");
    t.shape::<ferrazio::social::AgentSimulatedMessage>("AgentSimulatedMessage");
    t.shape::<ferrazio::social::AgentSimulation>("AgentSimulation");
    t.shape::<ferrazio::social::AgentSpeakerRole>("AgentSpeakerRole");
    t.shape::<ferrazio::social::AgentStatusValue>("AgentStatusValue");
    t.shape::<ferrazio::social::AgentTopicScope>("AgentTopicScope");
    t.shape::<ferrazio::social::AgentTurn>("AgentTurn");
    t.shape::<ferrazio::social::AgentTurnsPage>("AgentTurnsPage");
    t.shape::<ferrazio::social::AgentsPage>("AgentsPage");
    t.shape::<ferrazio::social::AiChainDto>("AiChainDto");
    t.shape::<ferrazio::social::AiChainSavedStepDto>("AiChainSavedStepDto");
    t.shape::<ferrazio::social::AiChainStepDto>("AiChainStepDto");
    t.shape::<ferrazio::social::AiPurposeDto>("AiPurposeDto");
    t.shape::<ferrazio::social::AiTokenPriceDto>("AiTokenPriceDto");
    t.shape::<ferrazio::social::AiUsageAgentDto>("AiUsageAgentDto");
    t.shape::<ferrazio::social::AiUsageDayDto>("AiUsageDayDto");
    t.shape::<ferrazio::social::AiUsageDto>("AiUsageDto");
    t.shape::<ferrazio::social::AiUsageTotalsDto>("AiUsageTotalsDto");
    t.shape::<ferrazio::social::UpdateDocumentMarkdown>("UpdateDocumentMarkdown");
    t.finish();
}

#[tokio::test]
async fn calls_0() {
    let mut t = Contract::calls().await;
    t.call(
        "POST",
        "/v1/social/live-sessions/{id}/items",
        "/v1/social/live-sessions/s%201/items",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .add_live_item("s 1", &harness::sample("SocialAddLiveItemBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/social/conversations/{id}/notes",
        "/v1/social/conversations/s%201/notes",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .add_note("s 1", &harness::sample("AddNoteBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/social/contact-owners/adopt",
        "/v1/social/contact-owners/adopt",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .adopt_orphaned_contacts(&harness::sample("SocialAdoptOrphanedContactsBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/social/conversations/{id}/archive",
        "/v1/social/conversations/s%201/archive",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .archive_conversation("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/social/conversations/{id}/assign",
        "/v1/social/conversations/s%201/assign",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .assign_conversation("s 1", &harness::sample("AssignConversationBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/social/connections/{id}/meta-login",
        "/v1/social/connections/s%201/meta-login",
        &[],
        &[],
        |fz| Box::pin(async move { fz.social().begin_meta_login("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "DELETE",
        "/v1/social/connections/{id}/instagram-login/{login_id}",
        "/v1/social/connections/s%201/instagram-login/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .cancel_connection_instagram_login("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/social/instagram-session/login/{id}",
        "/v1/social/instagram-session/login/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .cancel_instagram_login("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/social/posts/{id}/cancel",
        "/v1/social/posts/s%201/cancel",
        &["connection_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .cancel_post("s 1")
                    .connection_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/social/connections/{id}/whatsapp-signup",
        "/v1/social/connections/s%201/whatsapp-signup",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .complete_whatsapp_signup("s 1", &harness::sample("CompleteWhatsappSignupBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/social/connections",
        "/v1/social/connections",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .create_connection(&harness::sample("CreateConnectionBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/social/labels",
        "/v1/social/labels",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .create_label(&harness::sample("CreateLabelBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/social/posts",
        "/v1/social/posts",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .create_post(&harness::sample("SocialCreatePostBody"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/social/connections/{id}/public-links",
        "/v1/social/connections/s%201/public-links",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .create_public_link("s 1", &harness::sample("SocialCreatePublicLinkBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/social/connections/{id}/templates",
        "/v1/social/connections/s%201/templates",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .create_template("s 1", &harness::sample("SocialCreateTemplateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/social/assignment-policies/{scope_kind}/{scope_id}",
        "/v1/social/assignment-policies/s%201/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .delete_assignment_policy("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/social/connections/{id}",
        "/v1/social/connections/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.social().delete_connection("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "DELETE",
        "/v1/social/instagram-session/{account_id}",
        "/v1/social/instagram-session/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .delete_instagram_session("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/social/labels/{id}",
        "/v1/social/labels/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.social().delete_label("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "DELETE",
        "/v1/social/notes/{id}",
        "/v1/social/notes/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.social().delete_note("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "DELETE",
        "/v1/social/assignment-policies/organization",
        "/v1/social/assignment-policies/organization",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .delete_organization_assignment_policy()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/social/quick-replies/{id}",
        "/v1/social/quick-replies/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.social().delete_quick_reply("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "PATCH",
        "/v1/social/notes/{id}",
        "/v1/social/notes/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .edit_note("s 1", &harness::sample("AddNoteBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/social/live-sessions/{id}/end",
        "/v1/social/live-sessions/s%201/end",
        &[],
        &[],
        |fz| Box::pin(async move { fz.social().end_live_session("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/social/connections/{id}/warmup",
        "/v1/social/connections/s%201/warmup",
        &[],
        &[],
        |fz| Box::pin(async move { fz.social().enroll_warmup("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/social/service-sessions",
        "/v1/social/service-sessions",
        &["protocol=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .find_service_sessions_by_protocol("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/social/meta-logins/{id}/finish",
        "/v1/social/meta-logins/s%201/finish",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .finish_meta_login("s 1", &harness::sample("FinishMetaLoginBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/social/messages/{id}/forward",
        "/v1/social/messages/s%201/forward",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .forward_message("s 1", &harness::sample("SocialForwardMessageBody"))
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
        "/v1/social/connections/{id}",
        "/v1/social/connections/s%201",
        &["usage=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .get_connection("s 1")
                    .usage("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/social/connections/{id}/instagram-login/{login_id}",
        "/v1/social/connections/s%201/instagram-login/s%201",
        &["after_seq=7"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .get_connection_instagram_login("s 1", "s 1")
                    .after_seq(7)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/social/conversations/{id}/contact-owner",
        "/v1/social/conversations/s%201/contact-owner",
        &[],
        &[],
        |fz| Box::pin(async move { fz.social().get_contact_owner("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/social/conversations/{id}",
        "/v1/social/conversations/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.social().get_conversation("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/social/instagram-session/login/{id}",
        "/v1/social/instagram-session/login/s%201",
        &["after_seq=7"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .get_instagram_login("s 1")
                    .after_seq(7)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/social/connections/{id}/link",
        "/v1/social/connections/s%201/link",
        &[],
        &[],
        |fz| Box::pin(async move { fz.social().get_link_challenge("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/social/live-sessions/{id}",
        "/v1/social/live-sessions/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.social().get_live_session("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/social/messages/{id}/media",
        "/v1/social/messages/s%201/media",
        &[],
        &[],
        |fz| Box::pin(async move { fz.social().get_message_media("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/social/messages/{id}/media/content",
        "/v1/social/messages/s%201/media/content",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .get_message_media_content("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/social/meta-logins/{id}",
        "/v1/social/meta-logins/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.social().get_meta_login("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/social/opt-out",
        "/v1/social/opt-out",
        &[],
        &[],
        |fz| Box::pin(async move { fz.social().get_opt_out_settings().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/social/posts/{id}",
        "/v1/social/posts/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.social().get_post("s 1").send().await.map(drop) }),
    )
    .await;
    t.finish();
}

#[tokio::test]
async fn calls_1() {
    let mut t = Contract::calls().await;
    t.call(
        "GET",
        "/v1/social/templates/{id}",
        "/v1/social/templates/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.social().get_template("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/social/connections/{id}/warmup",
        "/v1/social/connections/s%201/warmup",
        &[],
        &[],
        |fz| Box::pin(async move { fz.social().get_warmup("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/social/whatsapp-signup",
        "/v1/social/whatsapp-signup",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .get_whatsapp_signup_config()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/social/conversations/{id}/ignore",
        "/v1/social/conversations/s%201/ignore",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .ignore_conversation("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/social/inbox/sla",
        "/v1/social/inbox/sla",
        &[],
        &[],
        |fz| Box::pin(async move { fz.social().inbox_sla().send().await.map(drop) }),
    )
    .await;
    t.call(
        "DELETE",
        "/v1/social/connections/{id}/warmup",
        "/v1/social/connections/s%201/warmup",
        &[],
        &[],
        |fz| Box::pin(async move { fz.social().leave_warmup("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/social/conversations/{id}/person",
        "/v1/social/conversations/s%201/person",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .link_contact_person("s 1", &harness::sample("LinkContactPersonBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/social/assignment-policies",
        "/v1/social/assignment-policies",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .list_assignment_policies()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/social/connections/{id}/events",
        "/v1/social/connections/s%201/events",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .list_connection_events("s 1")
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
        "/v1/social/connections/{id}/health",
        "/v1/social/connections/s%201/health",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .list_connection_health("s 1")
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
        "/v1/social/connections",
        "/v1/social/connections",
        &[
            "organization_id=s 1",
            "provider=s 1",
            "status=s 1",
            "usage=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .list_connections()
                    .organization_id("s 1")
                    .provider("s 1")
                    .status("s 1")
                    .usage("s 1")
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
        "/v1/social/contact-owners",
        "/v1/social/contact-owners",
        &[
            "owner_member_id=s 1",
            "orphaned_only=true",
            "orphaned_from_member_id=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .list_contact_owners()
                    .owner_member_id("s 1")
                    .orphaned_only(true)
                    .orphaned_from_member_id("s 1")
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
        "/v1/social/conversations",
        "/v1/social/conversations",
        &[
            "connection_id=s 1",
            "organization_id=s 1",
            "unassigned_only=true",
            "assigned_member_id=s 1",
            "assigned_unit_id=s 1",
            "status=s 1",
            "label_id=s 1",
            "awaiting_only=true",
            "search=s 1",
            "box=inbox",
            "unread=true",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .list_conversations()
                    .connection_id("s 1")
                    .organization_id("s 1")
                    .unassigned_only(true)
                    .assigned_member_id("s 1")
                    .assigned_unit_id("s 1")
                    .status("s 1")
                    .label_id("s 1")
                    .awaiting_only(true)
                    .search("s 1")
                    .r#box(ferrazio::social::SocialConversationBox::from("inbox"))
                    .unread(true)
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
        "/v1/social/conversations/{id}/service-sessions",
        "/v1/social/conversations/s%201/service-sessions",
        &["limit=7"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .list_conversation_service_sessions("s 1")
                    .limit(7)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/social/instagram-session",
        "/v1/social/instagram-session",
        &[],
        &[],
        |fz| Box::pin(async move { fz.social().list_instagram_sessions().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/social/interactions",
        "/v1/social/interactions",
        &[
            "connection_id=s 1",
            "pending_only=true",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .list_interactions()
                    .connection_id("s 1")
                    .pending_only(true)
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
        "/v1/social/labels",
        "/v1/social/labels",
        &[],
        &[],
        |fz| Box::pin(async move { fz.social().list_labels().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/social/live-sessions/{id}/requests",
        "/v1/social/live-sessions/s%201/requests",
        &[],
        &[],
        |fz| Box::pin(async move { fz.social().list_live_requests("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/social/connections/{id}/live-sessions",
        "/v1/social/connections/s%201/live-sessions",
        &[],
        &[],
        |fz| Box::pin(async move { fz.social().list_live_sessions("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/social/conversations/{id}/messages",
        "/v1/social/conversations/s%201/messages",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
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
        "/v1/social/conversations/{id}/notes",
        "/v1/social/conversations/s%201/notes",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .list_notes("s 1")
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
        "/v1/social/connections/{id}/post-formats",
        "/v1/social/connections/s%201/post-formats",
        &[],
        &[],
        |fz| Box::pin(async move { fz.social().list_post_formats("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/social/posts",
        "/v1/social/posts",
        &[
            "connection_id=s 1",
            "status=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .list_posts()
                    .connection_id("s 1")
                    .status("s 1")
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
        "/v1/social/connections/{id}/public-links",
        "/v1/social/connections/s%201/public-links",
        &[],
        &[],
        |fz| Box::pin(async move { fz.social().list_public_links("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/social/quick-replies",
        "/v1/social/quick-replies",
        &[],
        &[],
        |fz| Box::pin(async move { fz.social().list_quick_replies().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/social/send-routes",
        "/v1/social/send-routes",
        &["to=s 1"],
        &[],
        |fz| Box::pin(async move { fz.social().list_send_routes("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/social/suppressions",
        "/v1/social/suppressions",
        &["provider=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .list_suppressions()
                    .provider("s 1")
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
        "/v1/social/connections/{id}/templates",
        "/v1/social/connections/s%201/templates",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .list_templates("s 1")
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
        "/v1/social/conversations/{id}/read",
        "/v1/social/conversations/s%201/read",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .mark_read("s 1", &harness::sample("MarkReadBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/social/meta-login/callback",
        "/v1/social/meta-login/callback",
        &["state=s 1", "code=s 1", "error=s 1", "error_reason=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .meta_login_callback()
                    .state("s 1")
                    .code("s 1")
                    .error("s 1")
                    .error_reason("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/social/interactions/{id}/moderate",
        "/v1/social/interactions/s%201/moderate",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .moderate_comment("s 1", &harness::sample("ModerateCommentBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/social/conversations/{id}/mute",
        "/v1/social/conversations/s%201/mute",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .mute_conversation("s 1", &harness::sample("MuteConversationBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/social/conversations",
        "/v1/social/conversations",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .open_conversation(&harness::sample("OpenConversationBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/social/connections/{id}/pause",
        "/v1/social/connections/s%201/pause",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .pause_connection("s 1", &harness::sample("PauseConnectionBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/social/meta/data-deletion/{code}",
        "/v1/social/meta/data-deletion/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .privacy_request_status("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/social/messages/{id}/reaction",
        "/v1/social/messages/s%201/reaction",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .react_to_message("s 1", &harness::sample("ReactionBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/social/templates/{id}/refresh",
        "/v1/social/templates/s%201/refresh",
        &[],
        &[],
        |fz| Box::pin(async move { fz.social().refresh_template("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "DELETE",
        "/v1/social/live-sessions/{id}/items/{item_id}",
        "/v1/social/live-sessions/s%201/items/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .remove_live_item("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/social/messages/{id}/reaction",
        "/v1/social/messages/s%201/reaction",
        &[],
        &[],
        |fz| Box::pin(async move { fz.social().remove_reaction("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "PATCH",
        "/v1/social/connections/{id}",
        "/v1/social/connections/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .rename_connection("s 1", &harness::sample("RenameConnectionBody"))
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
async fn calls_2() {
    let mut t = Contract::calls().await;
    t.call(
        "POST",
        "/v1/social/messages/{id}/reply-private",
        "/v1/social/messages/s%201/reply-private",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .reply_private("s 1", &harness::sample("SocialReplyPrivateBody"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/social/interactions/{id}/reply",
        "/v1/social/interactions/s%201/reply",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .reply_to_comment("s 1", &harness::sample("ReplyToCommentBody"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/social/connections/{id}/resume",
        "/v1/social/connections/s%201/resume",
        &[],
        &[],
        |fz| Box::pin(async move { fz.social().resume_connection("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "DELETE",
        "/v1/social/messages/{id}",
        "/v1/social/messages/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.social().revoke_message("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "DELETE",
        "/v1/social/public-links/{id}",
        "/v1/social/public-links/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.social().revoke_public_link("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/social/live-sessions/{id}/rotate-token",
        "/v1/social/live-sessions/s%201/rotate-token",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .rotate_live_session_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/social/instagram-session",
        "/v1/social/instagram-session",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .save_instagram_session(&harness::sample("SaveInstagramSessionBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/social/opt-out",
        "/v1/social/opt-out",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .save_opt_out_settings(&harness::sample("SaveOptOutSettingsBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/social/quick-replies",
        "/v1/social/quick-replies",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .save_quick_reply(&harness::sample("SaveQuickReplyBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/social/posts/{id}/schedule",
        "/v1/social/posts/s%201/schedule",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .schedule_post("s 1", &harness::sample("SocialSchedulePostBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/social/meta-logins/{id}/select",
        "/v1/social/meta-logins/s%201/select",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .select_meta_login_page("s 1", &harness::sample("SelectMetaLoginPageBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/social/connections/{id}/instagram-login/{login_id}/input",
        "/v1/social/connections/s%201/instagram-login/s%201/input",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .send_connection_instagram_login_input(
                        "s 1",
                        "s 1",
                        &harness::sample("SendInstagramLoginInputBody"),
                    )
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/social/instagram-session/login/{id}/input",
        "/v1/social/instagram-session/login/s%201/input",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .send_instagram_login_input(
                        "s 1",
                        &harness::sample("SendInstagramLoginInputBody"),
                    )
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/social/conversations/{id}/messages",
        "/v1/social/conversations/s%201/messages",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .send_message("s 1", &harness::sample("SendMessageBody"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/social/assignment-policies/{scope_kind}/{scope_id}",
        "/v1/social/assignment-policies/s%201/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .set_assignment_policy(
                        "s 1",
                        "s 1",
                        &harness::sample("SocialSetAssignmentPolicyBody"),
                    )
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/social/connections/{id}/caps",
        "/v1/social/connections/s%201/caps",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .set_connection_caps("s 1", &harness::sample("SetConnectionCapsBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/social/connections/{id}/service",
        "/v1/social/connections/s%201/service",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .set_connection_service("s 1", &harness::sample("SetConnectionServiceBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/social/connections/{id}/usages",
        "/v1/social/connections/s%201/usages",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .set_connection_usages("s 1", &harness::sample("SetConnectionUsagesBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/social/conversations/{id}/labels",
        "/v1/social/conversations/s%201/labels",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .set_conversation_labels("s 1", &harness::sample("SetConversationLabelsBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/social/conversations/{id}/status",
        "/v1/social/conversations/s%201/status",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .set_conversation_status("s 1", &harness::sample("SetConversationStatusBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/social/live-sessions/{id}/current",
        "/v1/social/live-sessions/s%201/current",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .set_current_live_item("s 1", &harness::sample("SocialSetCurrentLiveItemBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/social/assignment-policies/organization",
        "/v1/social/assignment-policies/organization",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .set_organization_assignment_policy(&harness::sample(
                        "SocialSetAssignmentPolicyBody",
                    ))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/social/connections/{id}/warmup/paused",
        "/v1/social/connections/s%201/warmup/paused",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .set_warmup_paused("s 1", &harness::sample("WarmupPausedBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/social/connections/{id}/warmup/target",
        "/v1/social/connections/s%201/warmup/target",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .set_warmup_target("s 1", &harness::sample("WarmupTargetBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/social/connections/{id}/warmup/window",
        "/v1/social/connections/s%201/warmup/window",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .set_warmup_window("s 1", &harness::sample("WarmupWindowBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/social/connections/{id}/instagram-login",
        "/v1/social/connections/s%201/instagram-login",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .start_connection_instagram_login(
                        "s 1",
                        &harness::sample("StartConnectionInstagramLoginBody"),
                    )
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/social/instagram-session/login",
        "/v1/social/instagram-session/login",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .start_instagram_login(&harness::sample("StartInstagramLoginBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/social/connections/{id}/link",
        "/v1/social/connections/s%201/link",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .start_link("s 1", &harness::sample("StartLinkBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/social/connections/{id}/live-sessions",
        "/v1/social/connections/s%201/live-sessions",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .start_live_session("s 1", &harness::sample("SocialStartLiveBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/social/inbox/stream",
        "/v1/social/inbox/stream",
        &[],
        &["last-event-id"],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .stream()
                    .last_event_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/social/templates/{id}/submit",
        "/v1/social/templates/s%201/submit",
        &[],
        &[],
        |fz| Box::pin(async move { fz.social().submit_template("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/social/suppressions",
        "/v1/social/suppressions",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .suppress_recipient(&harness::sample("SuppressRecipientBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/social/conversations/{id}/contact-owner",
        "/v1/social/conversations/s%201/contact-owner",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .transfer_contact_owner(
                        "s 1",
                        &harness::sample("SocialTransferContactOwnerBody"),
                    )
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/social/contact-owners/transfer",
        "/v1/social/contact-owners/transfer",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .transfer_contact_portfolio(&harness::sample(
                        "SocialTransferContactPortfolioBody",
                    ))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/social/conversations/{id}/archive",
        "/v1/social/conversations/s%201/archive",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .unarchive_conversation("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/social/conversations/{id}/ignore",
        "/v1/social/conversations/s%201/ignore",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .unignore_conversation("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/social/connections/{id}/unlink",
        "/v1/social/connections/s%201/unlink",
        &[],
        &[],
        |fz| Box::pin(async move { fz.social().unlink_connection("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "DELETE",
        "/v1/social/conversations/{id}/person",
        "/v1/social/conversations/s%201/person",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .unlink_contact_person("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/social/conversations/{id}/mute",
        "/v1/social/conversations/s%201/mute",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .unmute_conversation("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/social/ai/agents/{id}/activate",
        "/v1/social/ai/agents/s%201/activate",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .ai()
                    .agents()
                    .activate_agent("s 1")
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
async fn calls_3() {
    let mut t = Contract::calls().await;
    t.call(
        "POST",
        "/v1/social/ai/agents",
        "/v1/social/ai/agents",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .ai()
                    .agents()
                    .create_agent(&harness::sample("AgentDraft"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/social/ai/agents/{id}",
        "/v1/social/ai/agents/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .ai()
                    .agents()
                    .delete_agent("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/social/ai/agents/{id}",
        "/v1/social/ai/agents/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .ai()
                    .agents()
                    .get_agent("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/social/ai/usage",
        "/v1/social/ai/usage",
        &[
            "from=2026-01-02",
            "to=2026-01-02",
            "timezone=s 1",
            "cycle=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .ai()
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
        "/v1/social/ai/profile",
        "/v1/social/ai/profile",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .ai()
                    .agents()
                    .get_profile()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/social/ai/settings",
        "/v1/social/ai/settings",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .ai()
                    .agents()
                    .get_settings()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/social/ai/agents",
        "/v1/social/ai/agents",
        &["page_size=7", "page_token=s 1", "archived=true"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .ai()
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
        "PUT",
        "/v1/social/ai/agents/{id}/model",
        "/v1/social/ai/agents/s%201/model",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .ai()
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
        "/v1/social/ai/profile",
        "/v1/social/ai/profile",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .ai()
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
        "/v1/social/ai/settings",
        "/v1/social/ai/settings",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .ai()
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
        "/v1/social/ai/agents/{id}/status",
        "/v1/social/ai/agents/s%201/status",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .ai()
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
        "PUT",
        "/v1/social/ai/agents/{id}",
        "/v1/social/ai/agents/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .ai()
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
        "GET",
        "/v1/social/ai/agents/{id}/turns",
        "/v1/social/ai/agents/s%201/turns",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .ai()
                    .conversations()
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
        "POST",
        "/v1/social/ai/agents/{id}/simulate",
        "/v1/social/ai/agents/s%201/simulate",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .ai()
                    .conversations()
                    .simulate("s 1", &harness::sample("AgentSimulateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/social/ai/agents/{id}/documents",
        "/v1/social/ai/agents/s%201/documents",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .ai()
                    .knowledge()
                    .add_document("s 1", &harness::sample("AgentAddDocumentBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/social/ai/documents/{id}",
        "/v1/social/ai/documents/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .ai()
                    .knowledge()
                    .delete_document("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/social/ai/agents/{id}/documents/{doc_id}/markdown",
        "/v1/social/ai/agents/s%201/documents/s%201/markdown",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .ai()
                    .knowledge()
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
        "/v1/social/ai/agents/{id}/documents/{doc_id}/original",
        "/v1/social/ai/agents/s%201/documents/s%201/original",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .ai()
                    .knowledge()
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
        "/v1/social/ai/agents/{id}/documents",
        "/v1/social/ai/agents/s%201/documents",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .ai()
                    .knowledge()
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
        "PUT",
        "/v1/social/ai/agents/{id}/documents/{doc_id}/markdown",
        "/v1/social/ai/agents/s%201/documents/s%201/markdown",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .ai()
                    .knowledge()
                    .put_document_markdown("s 1", "s 1", &harness::sample("UpdateDocumentMarkdown"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/social/ai/agents/{id}/documents/{doc_id}/release",
        "/v1/social/ai/agents/s%201/documents/s%201/release",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .ai()
                    .knowledge()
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
        "/v1/social/ai/agents/{id}/search",
        "/v1/social/ai/agents/s%201/search",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .ai()
                    .knowledge()
                    .search_knowledge("s 1", &harness::sample("AgentSearchBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/social/connections/{id}/ai-agent",
        "/v1/social/connections/s%201/ai-agent",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .ai_agents()
                    .get_connection_agent("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/social/ai-agents/assignments",
        "/v1/social/ai-agents/assignments",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .ai_agents()
                    .list_agent_assignments()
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
        "/v1/social/connections/{id}/ai-agent",
        "/v1/social/connections/s%201/ai-agent",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .ai_agents()
                    .put_connection_agent("s 1", &harness::sample("ConnectionAgentBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/social/bot/rules",
        "/v1/social/bot/rules",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .bot()
                    .rules()
                    .create_bot_rule(&harness::sample("BotRuleDraft"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/social/bot/rules/{id}",
        "/v1/social/bot/rules/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .bot()
                    .rules()
                    .delete_bot_rule("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/social/bot/rules/{id}",
        "/v1/social/bot/rules/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .bot()
                    .rules()
                    .get_bot_rule("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/social/bot/rules/{id}/firings",
        "/v1/social/bot/rules/s%201/firings",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .bot()
                    .rules()
                    .list_bot_rule_firings("s 1")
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
        "/v1/social/bot/rules",
        "/v1/social/bot/rules",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .bot()
                    .rules()
                    .list_bot_rules()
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
        "/v1/social/bot/test",
        "/v1/social/bot/test",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .bot()
                    .rules()
                    .test_bot_rules(&harness::sample("BotTestBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/social/bot/rules/{id}",
        "/v1/social/bot/rules/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .bot()
                    .rules()
                    .update_bot_rule("s 1", &harness::sample("BotRuleDraft"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/social/helpdesk/tickets/{id}/entries",
        "/v1/social/helpdesk/tickets/s%201/entries",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .helpdesk()
                    .add_entry("s 1", &harness::sample("EntryBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/social/helpdesk/articles",
        "/v1/social/helpdesk/articles",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .helpdesk()
                    .create_article(&harness::sample("ArticleBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/social/helpdesk/categories",
        "/v1/social/helpdesk/categories",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .helpdesk()
                    .create_category(&harness::sample("HelpdeskCategoryBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/social/helpdesk/articles/{id}",
        "/v1/social/helpdesk/articles/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .helpdesk()
                    .delete_article("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/social/helpdesk/articles/{id}",
        "/v1/social/helpdesk/articles/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .helpdesk()
                    .get_article("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/social/helpdesk/tickets/{id}",
        "/v1/social/helpdesk/tickets/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .helpdesk()
                    .get_ticket("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/social/helpdesk/tickets/by-protocol/{protocol}",
        "/v1/social/helpdesk/tickets/by-protocol/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .helpdesk()
                    .get_ticket_by_protocol("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/social/helpdesk/articles",
        "/v1/social/helpdesk/articles",
        &[
            "status=s 1",
            "category_id=s 1",
            "q=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .helpdesk()
                    .list_articles()
                    .status("s 1")
                    .category_id("s 1")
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
    t.finish();
}

#[tokio::test]
async fn calls_4() {
    let mut t = Contract::calls().await;
    t.call(
        "GET",
        "/v1/social/helpdesk/categories",
        "/v1/social/helpdesk/categories",
        &["include_inactive=true"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .helpdesk()
                    .list_categories()
                    .include_inactive(true)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/social/helpdesk/tickets/{id}/entries",
        "/v1/social/helpdesk/tickets/s%201/entries",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .helpdesk()
                    .list_entries("s 1")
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
        "/v1/social/helpdesk/tickets",
        "/v1/social/helpdesk/tickets",
        &[
            "status=s 1",
            "priority=s 1",
            "category_id=s 1",
            "assigned_member_id=s 1",
            "conversation_id=s 1",
            "search=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .helpdesk()
                    .list_tickets()
                    .status("s 1")
                    .priority("s 1")
                    .category_id("s 1")
                    .assigned_member_id("s 1")
                    .conversation_id("s 1")
                    .search("s 1")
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
        "/v1/social/helpdesk/tickets",
        "/v1/social/helpdesk/tickets",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .helpdesk()
                    .open_ticket(&harness::sample("OpenTicketBody"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/social/helpdesk/tickets/{id}/rating",
        "/v1/social/helpdesk/tickets/s%201/rating",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .helpdesk()
                    .rate_ticket("s 1", &harness::sample("RatingBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/social/helpdesk/articles/{id}",
        "/v1/social/helpdesk/articles/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .helpdesk()
                    .update_article("s 1", &harness::sample("ArticleBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/social/helpdesk/categories/{id}",
        "/v1/social/helpdesk/categories/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .helpdesk()
                    .update_category("s 1", &harness::sample("HelpdeskCategoryBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/social/helpdesk/tickets/{id}",
        "/v1/social/helpdesk/tickets/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .helpdesk()
                    .update_ticket("s 1", &harness::sample("UpdateTicketBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/social/public/connection-link",
        "/v1/social/public/connection-link",
        &[],
        &["x-social-link"],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .public()
                    .get_public_connection_link("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/social/public/live",
        "/v1/social/public/live",
        &[],
        &["x-social-live"],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .public()
                    .get_public_live("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/social/public/connection-link/start",
        "/v1/social/public/connection-link/start",
        &[],
        &["x-social-link"],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .public()
                    .start_public_connection_link(
                        &harness::sample("SocialStartPublicLinkBody"),
                        "s 1",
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
        "/v1/social/public/live/stream",
        "/v1/social/public/live/stream",
        &[],
        &["x-social-live"],
        |fz| {
            Box::pin(async move {
                fz.social()
                    .public()
                    .watch_public_live("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}
