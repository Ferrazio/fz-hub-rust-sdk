// Gerado por scripts/generate.ts. Não edite.

use crate::harness::{self, Contract};

#[test]
fn types() {
    let mut t = Contract::shapes();
    t.shape::<ferrazio::marketing::MarketingActivityChannel>("MarketingActivityChannel");
    t.shape::<ferrazio::marketing::MarketingActivityLeadStatus>("MarketingActivityLeadStatus");
    t.shape::<ferrazio::marketing::MarketingAd>("MarketingAd");
    t.shape::<ferrazio::marketing::MarketingAdDestinationKind>("MarketingAdDestinationKind");
    t.shape::<ferrazio::marketing::MarketingAdMedia>("MarketingAdMedia");
    t.shape::<ferrazio::marketing::MarketingAdMediaKind>("MarketingAdMediaKind");
    t.shape::<ferrazio::marketing::MarketingAddToBlocklistBody>("MarketingAddToBlocklistBody");
    t.shape::<ferrazio::marketing::MarketingAddToBlocklistResult>("MarketingAddToBlocklistResult");
    t.shape::<ferrazio::marketing::MarketingAdsPage>("MarketingAdsPage");
    t.shape::<ferrazio::marketing::MarketingAdvertiser>("MarketingAdvertiser");
    t.shape::<ferrazio::marketing::MarketingAdvertiserDetail>("MarketingAdvertiserDetail");
    t.shape::<ferrazio::marketing::MarketingAdvertiserMarkClass>("MarketingAdvertiserMarkClass");
    t.shape::<ferrazio::marketing::MarketingAdvertisersPage>("MarketingAdvertisersPage");
    t.shape::<ferrazio::marketing::MarketingAngleRow>("MarketingAngleRow");
    t.shape::<ferrazio::marketing::MarketingAngleUse>("MarketingAngleUse");
    t.shape::<ferrazio::marketing::MarketingBlockEntry>("MarketingBlockEntry");
    t.shape::<ferrazio::marketing::MarketingBlockLeads>("MarketingBlockLeads");
    t.shape::<ferrazio::marketing::MarketingBlockReason>("MarketingBlockReason");
    t.shape::<ferrazio::marketing::MarketingBlocklistPage>("MarketingBlocklistPage");
    t.shape::<ferrazio::marketing::MarketingBulkUpdateLeads>("MarketingBulkUpdateLeads");
    t.shape::<ferrazio::marketing::MarketingBulkUpdateLeadsResult>(
        "MarketingBulkUpdateLeadsResult",
    );
    t.shape::<ferrazio::marketing::MarketingCampaign>("MarketingCampaign");
    t.shape::<ferrazio::marketing::MarketingCampaignCandidate>("MarketingCampaignCandidate");
    t.shape::<ferrazio::marketing::MarketingCampaignChannel>("MarketingCampaignChannel");
    t.shape::<ferrazio::marketing::MarketingCampaignClassifier>("MarketingCampaignClassifier");
    t.shape::<ferrazio::marketing::MarketingCampaignConfig>("MarketingCampaignConfig");
    t.shape::<ferrazio::marketing::MarketingCampaignCost>("MarketingCampaignCost");
    t.shape::<ferrazio::marketing::MarketingCampaignCostBody>("MarketingCampaignCostBody");
    t.shape::<ferrazio::marketing::MarketingCampaignCostImportBody>(
        "MarketingCampaignCostImportBody",
    );
    t.shape::<ferrazio::marketing::MarketingCampaignCostImportResult>(
        "MarketingCampaignCostImportResult",
    );
    t.shape::<ferrazio::marketing::MarketingCampaignCostPage>("MarketingCampaignCostPage");
    t.shape::<ferrazio::marketing::MarketingCampaignStats>("MarketingCampaignStats");
    t.shape::<ferrazio::marketing::MarketingCampaignStatus>("MarketingCampaignStatus");
    t.shape::<ferrazio::marketing::MarketingCampaignStep>("MarketingCampaignStep");
    t.shape::<ferrazio::marketing::MarketingCampaignsPage>("MarketingCampaignsPage");
    t.shape::<ferrazio::marketing::MarketingCandidateStatus>("MarketingCandidateStatus");
    t.shape::<ferrazio::marketing::MarketingCandidatesPage>("MarketingCandidatesPage");
    t.shape::<ferrazio::marketing::MarketingClassCount>("MarketingClassCount");
    t.shape::<ferrazio::marketing::MarketingClassificationEstimate>(
        "MarketingClassificationEstimate",
    );
    t.shape::<ferrazio::marketing::MarketingClassificationEstimateBody>(
        "MarketingClassificationEstimateBody",
    );
    t.shape::<ferrazio::marketing::MarketingClassificationRun>("MarketingClassificationRun");
    t.shape::<ferrazio::marketing::MarketingClassificationRunBody>(
        "MarketingClassificationRunBody",
    );
    t.shape::<ferrazio::marketing::MarketingClassificationRunStatus>(
        "MarketingClassificationRunStatus",
    );
    t.shape::<ferrazio::marketing::MarketingClassificationRunsPage>(
        "MarketingClassificationRunsPage",
    );
    t.shape::<ferrazio::marketing::MarketingClassifierBody>("MarketingClassifierBody");
    t.shape::<ferrazio::marketing::MarketingCollectionJob>("MarketingCollectionJob");
    t.shape::<ferrazio::marketing::MarketingCollectionJobStatus>("MarketingCollectionJobStatus");
    t.shape::<ferrazio::marketing::MarketingCollectionProgress>("MarketingCollectionProgress");
    t.shape::<ferrazio::marketing::MarketingConnectionReplies>("MarketingConnectionReplies");
    t.shape::<ferrazio::marketing::MarketingCostLine>("MarketingCostLine");
    t.shape::<ferrazio::marketing::MarketingCostMetrics>("MarketingCostMetrics");
    t.shape::<ferrazio::marketing::MarketingCountBucket>("MarketingCountBucket");
    t.shape::<ferrazio::marketing::MarketingCreateIntelTerm>("MarketingCreateIntelTerm");
    t.shape::<ferrazio::marketing::MarketingDataSubjectBody>("MarketingDataSubjectBody");
    t.shape::<ferrazio::marketing::MarketingDataSubjectSummary>("MarketingDataSubjectSummary");
    t.shape::<ferrazio::marketing::MarketingDecideCandidatesBody>("MarketingDecideCandidatesBody");
    t.shape::<ferrazio::marketing::MarketingDecideCandidatesResult>(
        "MarketingDecideCandidatesResult",
    );
    t.shape::<ferrazio::marketing::MarketingDistribution>("MarketingDistribution");
    t.shape::<ferrazio::marketing::MarketingDistributionInput>("MarketingDistributionInput");
    t.shape::<ferrazio::marketing::MarketingDistributionMember>("MarketingDistributionMember");
    t.shape::<ferrazio::marketing::MarketingDistributionMemberInput>(
        "MarketingDistributionMemberInput",
    );
    t.shape::<ferrazio::marketing::MarketingDuplicateList>("MarketingDuplicateList");
    t.shape::<ferrazio::marketing::MarketingDuplicatePair>("MarketingDuplicatePair");
    t.shape::<ferrazio::marketing::MarketingDuplicateSide>("MarketingDuplicateSide");
    t.shape::<ferrazio::marketing::MarketingEnrollLeadsBody>("MarketingEnrollLeadsBody");
    t.shape::<ferrazio::marketing::MarketingEnrollResult>("MarketingEnrollResult");
    t.shape::<ferrazio::marketing::MarketingEnrollment>("MarketingEnrollment");
    t.shape::<ferrazio::marketing::MarketingEnrollmentStatus>("MarketingEnrollmentStatus");
    t.shape::<ferrazio::marketing::MarketingEnrollmentsPage>("MarketingEnrollmentsPage");
    t.shape::<ferrazio::marketing::MarketingEraseDataSubjectBody>("MarketingEraseDataSubjectBody");
    t.shape::<ferrazio::marketing::MarketingEraseDataSubjectResult>(
        "MarketingEraseDataSubjectResult",
    );
    t.shape::<ferrazio::marketing::MarketingFacet>("MarketingFacet");
    t.shape::<ferrazio::marketing::MarketingFormSubmissionEntry>("MarketingFormSubmissionEntry");
    t.shape::<ferrazio::marketing::MarketingFormSubmissionPage>("MarketingFormSubmissionPage");
    t.shape::<ferrazio::marketing::MarketingFunnel>("MarketingFunnel");
    t.shape::<ferrazio::marketing::MarketingFunnelCard>("MarketingFunnelCard");
    t.shape::<ferrazio::marketing::MarketingFunnelCards>("MarketingFunnelCards");
    t.shape::<ferrazio::marketing::MarketingFunnelInfo>("MarketingFunnelInfo");
    t.shape::<ferrazio::marketing::MarketingFunnelInput>("MarketingFunnelInput");
    t.shape::<ferrazio::marketing::MarketingFunnelMetrics>("MarketingFunnelMetrics");
    t.shape::<ferrazio::marketing::MarketingFunnelRename>("MarketingFunnelRename");
    t.shape::<ferrazio::marketing::MarketingFunnelStageMetrics>("MarketingFunnelStageMetrics");
    t.shape::<ferrazio::marketing::MarketingFunnels>("MarketingFunnels");
    t.shape::<ferrazio::marketing::MarketingIdentifierKind>("MarketingIdentifierKind");
    t.shape::<ferrazio::marketing::MarketingImportLeadsBody>("MarketingImportLeadsBody");
    t.shape::<ferrazio::marketing::MarketingImportRejection>("MarketingImportRejection");
    t.shape::<ferrazio::marketing::MarketingImportReport>("MarketingImportReport");
    t.shape::<ferrazio::marketing::MarketingInstagramActivity>("MarketingInstagramActivity");
    t.shape::<ferrazio::marketing::MarketingInstagramAreaChoice>("MarketingInstagramAreaChoice");
    t.shape::<ferrazio::marketing::MarketingInstagramAreaCount>("MarketingInstagramAreaCount");
    t.shape::<ferrazio::marketing::MarketingInstagramAreaGroup>("MarketingInstagramAreaGroup");
    t.shape::<ferrazio::marketing::MarketingInstagramAreas>("MarketingInstagramAreas");
    t.shape::<ferrazio::marketing::MarketingInstagramCapture>("MarketingInstagramCapture");
    t.shape::<ferrazio::marketing::MarketingInstagramCaptureActions>(
        "MarketingInstagramCaptureActions",
    );
    t.shape::<ferrazio::marketing::MarketingInstagramCaptureCount>(
        "MarketingInstagramCaptureCount",
    );
    t.shape::<ferrazio::marketing::MarketingInstagramCaptureCustomTerms>(
        "MarketingInstagramCaptureCustomTerms",
    );
    t.shape::<ferrazio::marketing::MarketingInstagramCaptureDepth>(
        "MarketingInstagramCaptureDepth",
    );
    t.shape::<ferrazio::marketing::MarketingInstagramCaptureDetail>(
        "MarketingInstagramCaptureDetail",
    );
    t.shape::<ferrazio::marketing::MarketingInstagramCaptureFunnelKey>(
        "MarketingInstagramCaptureFunnelKey",
    );
    t.shape::<ferrazio::marketing::MarketingInstagramCaptureFunnelStep>(
        "MarketingInstagramCaptureFunnelStep",
    );
    t.shape::<ferrazio::marketing::MarketingInstagramCaptureLead>("MarketingInstagramCaptureLead");
    t.shape::<ferrazio::marketing::MarketingInstagramCaptureMemberStatus>(
        "MarketingInstagramCaptureMemberStatus",
    );
    t.shape::<ferrazio::marketing::MarketingInstagramCaptureOutcome>(
        "MarketingInstagramCaptureOutcome",
    );
    t.shape::<ferrazio::marketing::MarketingInstagramCapturePack>("MarketingInstagramCapturePack");
    t.shape::<ferrazio::marketing::MarketingInstagramCapturePackKey>(
        "MarketingInstagramCapturePackKey",
    );
    t.shape::<ferrazio::marketing::MarketingInstagramCaptureRequest>(
        "MarketingInstagramCaptureRequest",
    );
    t.shape::<ferrazio::marketing::MarketingInstagramCaptureSeed>("MarketingInstagramCaptureSeed");
    t.shape::<ferrazio::marketing::MarketingInstagramCaptureSeedsRequest>(
        "MarketingInstagramCaptureSeedsRequest",
    );
    t.shape::<ferrazio::marketing::MarketingInstagramCaptureSeedsResult>(
        "MarketingInstagramCaptureSeedsResult",
    );
    t.shape::<ferrazio::marketing::MarketingInstagramCaptureStage>(
        "MarketingInstagramCaptureStage",
    );
    t.shape::<ferrazio::marketing::MarketingInstagramCaptureStageCard>(
        "MarketingInstagramCaptureStageCard",
    );
    t.shape::<ferrazio::marketing::MarketingInstagramCaptureStageKey>(
        "MarketingInstagramCaptureStageKey",
    );
    t.shape::<ferrazio::marketing::MarketingInstagramCaptureStageReason>(
        "MarketingInstagramCaptureStageReason",
    );
    t.shape::<ferrazio::marketing::MarketingInstagramCaptureStatus>(
        "MarketingInstagramCaptureStatus",
    );
    t.shape::<ferrazio::marketing::MarketingInstagramCaptureStopReason>(
        "MarketingInstagramCaptureStopReason",
    );
    t.shape::<ferrazio::marketing::MarketingInstagramCaptureSummary>(
        "MarketingInstagramCaptureSummary",
    );
    t.shape::<ferrazio::marketing::MarketingInstagramCaptureTerms>(
        "MarketingInstagramCaptureTerms",
    );
    t.shape::<ferrazio::marketing::MarketingInstagramCapturesPage>(
        "MarketingInstagramCapturesPage",
    );
    t.shape::<ferrazio::marketing::MarketingInstagramDepthCount>("MarketingInstagramDepthCount");
    t.shape::<ferrazio::marketing::MarketingInstagramFollowCrawl>("MarketingInstagramFollowCrawl");
    t.shape::<ferrazio::marketing::MarketingInstagramFollowDirection>(
        "MarketingInstagramFollowDirection",
    );
    t.shape::<ferrazio::marketing::MarketingInstagramGrant>("MarketingInstagramGrant");
    t.shape::<ferrazio::marketing::MarketingInstagramGrantRequest>(
        "MarketingInstagramGrantRequest",
    );
    t.shape::<ferrazio::marketing::MarketingInstagramGrantStatus>("MarketingInstagramGrantStatus");
    t.shape::<ferrazio::marketing::MarketingInstagramGrantsPage>("MarketingInstagramGrantsPage");
    t.shape::<ferrazio::marketing::MarketingInstagramLineage>("MarketingInstagramLineage");
    t.shape::<ferrazio::marketing::MarketingInstagramLineageNode>("MarketingInstagramLineageNode");
    t.shape::<ferrazio::marketing::MarketingInstagramLinkKind>("MarketingInstagramLinkKind");
    t.shape::<ferrazio::marketing::MarketingInstagramOriginCount>("MarketingInstagramOriginCount");
    t.shape::<ferrazio::marketing::MarketingInstagramProfileSummary>(
        "MarketingInstagramProfileSummary",
    );
    t.shape::<ferrazio::marketing::MarketingInstagramPurchaseRequest>(
        "MarketingInstagramPurchaseRequest",
    );
    t.shape::<ferrazio::marketing::MarketingInstagramQueueStatus>("MarketingInstagramQueueStatus");
    t.shape::<ferrazio::marketing::MarketingInstagramRecentProfile>(
        "MarketingInstagramRecentProfile",
    );
    t.shape::<ferrazio::marketing::MarketingInstagramSearch>("MarketingInstagramSearch");
    t.shape::<ferrazio::marketing::MarketingInstagramSearchStatus>(
        "MarketingInstagramSearchStatus",
    );
    t.shape::<ferrazio::marketing::MarketingInstagramSearchesPage>(
        "MarketingInstagramSearchesPage",
    );
    t.shape::<ferrazio::marketing::MarketingInstagramSeed>("MarketingInstagramSeed");
    t.shape::<ferrazio::marketing::MarketingInstagramSeedStatus>("MarketingInstagramSeedStatus");
    t.shape::<ferrazio::marketing::MarketingInstagramSeeds>("MarketingInstagramSeeds");
    t.shape::<ferrazio::marketing::MarketingInstagramSeedsResult>("MarketingInstagramSeedsResult");
    t.shape::<ferrazio::marketing::MarketingInstagramStats>("MarketingInstagramStats");
    t.shape::<ferrazio::marketing::MarketingIntelAngle>("MarketingIntelAngle");
    t.shape::<ferrazio::marketing::MarketingIntelInsights>("MarketingIntelInsights");
    t.shape::<ferrazio::marketing::MarketingIntelProfile>("MarketingIntelProfile");
    t.shape::<ferrazio::marketing::MarketingIntelTerm>("MarketingIntelTerm");
    t.shape::<ferrazio::marketing::MarketingIntelTermGroup>("MarketingIntelTermGroup");
    t.shape::<ferrazio::marketing::MarketingIntelTerms>("MarketingIntelTerms");
    t.shape::<ferrazio::marketing::MarketingInteractionChannel>("MarketingInteractionChannel");
    t.shape::<ferrazio::marketing::MarketingLandingPage>("MarketingLandingPage");
    t.shape::<ferrazio::marketing::MarketingLandingPagesPage>("MarketingLandingPagesPage");
    t.shape::<ferrazio::marketing::MarketingLandingStatus>("MarketingLandingStatus");
    t.shape::<ferrazio::marketing::MarketingLead>("MarketingLead");
    t.shape::<ferrazio::marketing::MarketingLeadActivitiesPage>("MarketingLeadActivitiesPage");
    t.shape::<ferrazio::marketing::MarketingLeadActivity>("MarketingLeadActivity");
    t.shape::<ferrazio::marketing::MarketingLeadActivityKind>("MarketingLeadActivityKind");
    t.shape::<ferrazio::marketing::MarketingLeadCardInput>("MarketingLeadCardInput");
    t.shape::<ferrazio::marketing::MarketingLeadCount>("MarketingLeadCount");
    t.shape::<ferrazio::marketing::MarketingLeadFacets>("MarketingLeadFacets");
    t.shape::<ferrazio::marketing::MarketingLeadFilter>("MarketingLeadFilter");
    t.shape::<ferrazio::marketing::MarketingLeadForm>("MarketingLeadForm");
    t.shape::<ferrazio::marketing::MarketingLeadFormAnswer>("MarketingLeadFormAnswer");
    t.shape::<ferrazio::marketing::MarketingLeadFormAppearance>("MarketingLeadFormAppearance");
    t.shape::<ferrazio::marketing::MarketingLeadFormConfig>("MarketingLeadFormConfig");
    t.shape::<ferrazio::marketing::MarketingLeadFormField>("MarketingLeadFormField");
    t.shape::<ferrazio::marketing::MarketingLeadFormFieldKind>("MarketingLeadFormFieldKind");
    t.shape::<ferrazio::marketing::MarketingLeadFormOption>("MarketingLeadFormOption");
    t.shape::<ferrazio::marketing::MarketingLeadFormPage>("MarketingLeadFormPage");
    t.shape::<ferrazio::marketing::MarketingLeadFormSchema>("MarketingLeadFormSchema");
    t.shape::<ferrazio::marketing::MarketingLeadFormSection>("MarketingLeadFormSection");
    t.shape::<ferrazio::marketing::MarketingLeadFormStep>("MarketingLeadFormStep");
    t.shape::<ferrazio::marketing::MarketingLeadFormSubmission>("MarketingLeadFormSubmission");
    t.shape::<ferrazio::marketing::MarketingLeadFormSubmissions>("MarketingLeadFormSubmissions");
    t.shape::<ferrazio::marketing::MarketingLeadHandoffStatus>("MarketingLeadHandoffStatus");
    t.shape::<ferrazio::marketing::MarketingLeadInput>("MarketingLeadInput");
    t.shape::<ferrazio::marketing::MarketingLeadInteraction>("MarketingLeadInteraction");
    t.shape::<ferrazio::marketing::MarketingLeadNote>("MarketingLeadNote");
    t.shape::<ferrazio::marketing::MarketingLeadPack>("MarketingLeadPack");
    t.shape::<ferrazio::marketing::MarketingLeadPackCoverage>("MarketingLeadPackCoverage");
    t.shape::<ferrazio::marketing::MarketingLeadPackQueue>("MarketingLeadPackQueue");
    t.shape::<ferrazio::marketing::MarketingLeadPackStatus>("MarketingLeadPackStatus");
    t.shape::<ferrazio::marketing::MarketingLeadPacksPage>("MarketingLeadPacksPage");
    t.shape::<ferrazio::marketing::MarketingLeadPairBody>("MarketingLeadPairBody");
    t.shape::<ferrazio::marketing::MarketingLeadPriority>("MarketingLeadPriority");
    t.shape::<ferrazio::marketing::MarketingLeadSource>("MarketingLeadSource");
    t.shape::<ferrazio::marketing::MarketingLeadStatus>("MarketingLeadStatus");
    t.shape::<ferrazio::marketing::MarketingLeadVerdict>("MarketingLeadVerdict");
    t.shape::<ferrazio::marketing::MarketingLeadsPage>("MarketingLeadsPage");
    t.shape::<ferrazio::marketing::MarketingLegitimateInterest>("MarketingLegitimateInterest");
    t.shape::<ferrazio::marketing::MarketingLegitimateInterestInput>(
        "MarketingLegitimateInterestInput",
    );
    t.shape::<ferrazio::marketing::MarketingLegitimateInterestPage>(
        "MarketingLegitimateInterestPage",
    );
    t.shape::<ferrazio::marketing::MarketingLossReason>("MarketingLossReason");
    t.shape::<ferrazio::marketing::MarketingLossReasonCount>("MarketingLossReasonCount");
    t.shape::<ferrazio::marketing::MarketingLossReasonInput>("MarketingLossReasonInput");
    t.shape::<ferrazio::marketing::MarketingLossReasons>("MarketingLossReasons");
    t.shape::<ferrazio::marketing::MarketingLossReasonsInput>("MarketingLossReasonsInput");
    t.shape::<ferrazio::marketing::MarketingMarkAd>("MarketingMarkAd");
    t.shape::<ferrazio::marketing::MarketingMarkAdvertiser>("MarketingMarkAdvertiser");
    t.shape::<ferrazio::marketing::MarketingMergeReport>("MarketingMergeReport");
    t.shape::<ferrazio::marketing::MarketingModeCoverage>("MarketingModeCoverage");
    t.shape::<ferrazio::marketing::MarketingNiche>("MarketingNiche");
    t.shape::<ferrazio::marketing::MarketingNicheCohort>("MarketingNicheCohort");
    t.shape::<ferrazio::marketing::MarketingNiches>("MarketingNiches");
    t.shape::<ferrazio::marketing::MarketingPackCredits>("MarketingPackCredits");
    t.shape::<ferrazio::marketing::MarketingPairCoverage>("MarketingPairCoverage");
    t.shape::<ferrazio::marketing::MarketingPresence>("MarketingPresence");
    t.shape::<ferrazio::marketing::MarketingPreview>("MarketingPreview");
    t.shape::<ferrazio::marketing::MarketingPreviewBody>("MarketingPreviewBody");
    t.shape::<ferrazio::marketing::MarketingPrioritizeNiche>("MarketingPrioritizeNiche");
    t.shape::<ferrazio::marketing::MarketingPrivacy>("MarketingPrivacy");
    t.shape::<ferrazio::marketing::MarketingPrivacyInput>("MarketingPrivacyInput");
    t.shape::<ferrazio::marketing::MarketingPublicLeadForm>("MarketingPublicLeadForm");
    t.shape::<ferrazio::marketing::MarketingPublicLeadFormAnswer>("MarketingPublicLeadFormAnswer");
    t.shape::<ferrazio::marketing::MarketingPublicLeadFormSubmission>(
        "MarketingPublicLeadFormSubmission",
    );
    t.shape::<ferrazio::marketing::MarketingQueuedNiche>("MarketingQueuedNiche");
    t.shape::<ferrazio::marketing::MarketingRankedAdvertiser>("MarketingRankedAdvertiser");
    t.shape::<ferrazio::marketing::MarketingRedeemPackCredits>("MarketingRedeemPackCredits");
    t.shape::<ferrazio::marketing::MarketingRedeemPair>("MarketingRedeemPair");
    t.shape::<ferrazio::marketing::MarketingRedeemedPacks>("MarketingRedeemedPacks");
    t.shape::<ferrazio::marketing::MarketingResolveNiche>("MarketingResolveNiche");
    t.shape::<ferrazio::marketing::MarketingResolvedNiche>("MarketingResolvedNiche");
    t.shape::<ferrazio::marketing::MarketingScoreBand>("MarketingScoreBand");
    t.shape::<ferrazio::marketing::MarketingScoreReason>("MarketingScoreReason");
    t.shape::<ferrazio::marketing::MarketingScoringAttribute>("MarketingScoringAttribute");
    t.shape::<ferrazio::marketing::MarketingScoringAttributeKind>("MarketingScoringAttributeKind");
    t.shape::<ferrazio::marketing::MarketingScoringChoice>("MarketingScoringChoice");
    t.shape::<ferrazio::marketing::MarketingScoringModel>("MarketingScoringModel");
    t.shape::<ferrazio::marketing::MarketingScoringModelInput>("MarketingScoringModelInput");
    t.shape::<ferrazio::marketing::MarketingScoringRule>("MarketingScoringRule");
    t.shape::<ferrazio::marketing::MarketingStage>("MarketingStage");
    t.shape::<ferrazio::marketing::MarketingStageColor>("MarketingStageColor");
    t.shape::<ferrazio::marketing::MarketingStageInput>("MarketingStageInput");
    t.shape::<ferrazio::marketing::MarketingStageKind>("MarketingStageKind");
    t.shape::<ferrazio::marketing::MarketingStageOrder>("MarketingStageOrder");
    t.shape::<ferrazio::marketing::MarketingStageRef>("MarketingStageRef");
    t.shape::<ferrazio::marketing::MarketingStageTrigger>("MarketingStageTrigger");
    t.shape::<ferrazio::marketing::MarketingTouch>("MarketingTouch");
    t.shape::<ferrazio::marketing::MarketingTouchStatus>("MarketingTouchStatus");
    t.shape::<ferrazio::marketing::MarketingTouchesPage>("MarketingTouchesPage");
    t.shape::<ferrazio::marketing::MarketingTransparencyPreview>("MarketingTransparencyPreview");
    t.shape::<ferrazio::marketing::MarketingUpdateIntelTerm>("MarketingUpdateIntelTerm");
    t.shape::<ferrazio::marketing::MarketingVariantReplies>("MarketingVariantReplies");
    t.shape::<ferrazio::marketing::BillingPersonType>("BillingPersonType");
    t.shape::<ferrazio::marketing::BillingPurchaseMethod>("BillingPurchaseMethod");
    t.shape::<ferrazio::marketing::BillingPurchaseStatus>("BillingPurchaseStatus");
    t.shape::<ferrazio::marketing::LeadPackPairDto>("LeadPackPairDto");
    t.shape::<ferrazio::marketing::LeadPackPurchaseDto>("LeadPackPurchaseDto");
    t.shape::<ferrazio::marketing::LeadPackPurchaseResponseDto>("LeadPackPurchaseResponseDto");
    t.shape::<ferrazio::marketing::PayerAddressBody>("PayerAddressBody");
    t.shape::<ferrazio::marketing::PurchasePayerBody>("PurchasePayerBody");
    t.shape::<ferrazio::marketing::WorkTaskKind>("WorkTaskKind");
    t.finish();
}

#[tokio::test]
async fn calls_0() {
    let mut t = Contract::calls().await;
    t.call(
        "POST",
        "/v1/marketing/blocklist",
        "/v1/marketing/blocklist",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .blocklist()
                    .add_to_blocklist(&harness::sample("MarketingAddToBlocklistBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketing/blocklist",
        "/v1/marketing/blocklist",
        &["query=s 1", "kind=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .blocklist()
                    .list_blocklist()
                    .query("s 1")
                    .kind("s 1")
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
        "DELETE",
        "/v1/marketing/blocklist/{id}",
        "/v1/marketing/blocklist/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .blocklist()
                    .remove_from_blocklist("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketing/campaigns/{id}/classification-runs/{run_id}/cancel",
        "/v1/marketing/campaigns/s%201/classification-runs/s%201/cancel",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .campaigns()
                    .cancel_classification_run("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketing/campaigns",
        "/v1/marketing/campaigns",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .campaigns()
                    .create_campaign(&harness::sample("MarketingCampaignConfig"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketing/campaigns/{id}/candidates/decide",
        "/v1/marketing/campaigns/s%201/candidates/decide",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .campaigns()
                    .decide_candidates("s 1", &harness::sample("MarketingDecideCandidatesBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/marketing/campaigns/{id}",
        "/v1/marketing/campaigns/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .campaigns()
                    .delete_campaign("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/marketing/campaigns/{id}/classifier",
        "/v1/marketing/campaigns/s%201/classifier",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .campaigns()
                    .delete_campaign_classifier("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketing/campaigns/{id}/enroll",
        "/v1/marketing/campaigns/s%201/enroll",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .campaigns()
                    .enroll_leads("s 1", &harness::sample("MarketingEnrollLeadsBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketing/campaigns/{id}/classification-runs/estimate",
        "/v1/marketing/campaigns/s%201/classification-runs/estimate",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .campaigns()
                    .estimate_classification(
                        "s 1",
                        &harness::sample("MarketingClassificationEstimateBody"),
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
        "/v1/marketing/campaigns/{id}/finish",
        "/v1/marketing/campaigns/s%201/finish",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .campaigns()
                    .finish_campaign("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketing/campaigns/{id}",
        "/v1/marketing/campaigns/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .campaigns()
                    .get_campaign("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketing/campaigns/{id}/classifier",
        "/v1/marketing/campaigns/s%201/classifier",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .campaigns()
                    .get_campaign_classifier("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketing/campaigns/{id}/classification-runs/{run_id}",
        "/v1/marketing/campaigns/s%201/classification-runs/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .campaigns()
                    .get_classification_run("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketing/campaigns",
        "/v1/marketing/campaigns",
        &["status=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .campaigns()
                    .list_campaigns()
                    .status(["s 1"])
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
        "/v1/marketing/campaigns/{id}/candidates",
        "/v1/marketing/campaigns/s%201/candidates",
        &[
            "status=s 1",
            "temperature=s 1",
            "min_fit=7",
            "max_fit=7",
            "area=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .campaigns()
                    .list_candidates("s 1")
                    .status(["s 1"])
                    .temperature(["s 1"])
                    .min_fit(7)
                    .max_fit(7)
                    .area(["s 1"])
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
        "/v1/marketing/campaigns/{id}/classification-runs",
        "/v1/marketing/campaigns/s%201/classification-runs",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .campaigns()
                    .list_classification_runs("s 1")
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
        "/v1/marketing/campaigns/{id}/enrollments",
        "/v1/marketing/campaigns/s%201/enrollments",
        &["status=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .campaigns()
                    .list_enrollments("s 1")
                    .status(["s 1"])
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
        "/v1/marketing/campaigns/{id}/touches",
        "/v1/marketing/campaigns/s%201/touches",
        &["status=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .campaigns()
                    .list_touches("s 1")
                    .status(["s 1"])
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
        "/v1/marketing/campaigns/{id}/pause",
        "/v1/marketing/campaigns/s%201/pause",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .campaigns()
                    .pause_campaign("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketing/preview",
        "/v1/marketing/preview",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .campaigns()
                    .preview_message(&harness::sample("MarketingPreviewBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/marketing/campaigns/{id}/classifier",
        "/v1/marketing/campaigns/s%201/classifier",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .campaigns()
                    .put_campaign_classifier("s 1", &harness::sample("MarketingClassifierBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketing/campaigns/{id}/classification-runs/{run_id}/resume",
        "/v1/marketing/campaigns/s%201/classification-runs/s%201/resume",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .campaigns()
                    .resume_classification_run("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketing/campaigns/{id}/start",
        "/v1/marketing/campaigns/s%201/start",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .campaigns()
                    .start_campaign("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketing/campaigns/{id}/classification-runs",
        "/v1/marketing/campaigns/s%201/classification-runs",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .campaigns()
                    .start_classification_run(
                        "s 1",
                        &harness::sample("MarketingClassificationRunBody"),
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
        "/v1/marketing/campaigns/{id}/enrollments/{enrollment_id}/stop",
        "/v1/marketing/campaigns/s%201/enrollments/s%201/stop",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .campaigns()
                    .stop_enrollment("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/marketing/campaigns/{id}",
        "/v1/marketing/campaigns/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .campaigns()
                    .update_campaign("s 1", &harness::sample("MarketingCampaignConfig"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketing/instagram/captures/{id}/seeds",
        "/v1/marketing/instagram/captures/s%201/seeds",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .instagram()
                    .add_instagram_capture_seeds(
                        "s 1",
                        &harness::sample("MarketingInstagramCaptureSeedsRequest"),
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
        "/v1/marketing/instagram/seeds",
        "/v1/marketing/instagram/seeds",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .instagram()
                    .add_instagram_seeds(&harness::sample("MarketingInstagramSeeds"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketing/instagram/captures/{id}/cancel",
        "/v1/marketing/instagram/captures/s%201/cancel",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .instagram()
                    .cancel_instagram_capture("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketing/instagram/captures",
        "/v1/marketing/instagram/captures",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .instagram()
                    .create_instagram_capture(&harness::sample("MarketingInstagramCaptureRequest"))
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
        "/v1/marketing/instagram/activity",
        "/v1/marketing/instagram/activity",
        &["seeds=7", "recent=7"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .instagram()
                    .get_instagram_activity()
                    .seeds(7)
                    .recent(7)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketing/instagram/captures/{id}",
        "/v1/marketing/instagram/captures/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .instagram()
                    .get_instagram_capture("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketing/instagram/captures/terms",
        "/v1/marketing/instagram/captures/terms",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .instagram()
                    .get_instagram_capture_terms()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketing/instagram/profiles/{username}",
        "/v1/marketing/instagram/profiles/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .instagram()
                    .get_instagram_lineage("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketing/instagram/purchases/{purchase_id}",
        "/v1/marketing/instagram/purchases/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .instagram()
                    .get_instagram_purchase("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketing/instagram/stats",
        "/v1/marketing/instagram/stats",
        &["area=s 1", "top=7"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .instagram()
                    .get_instagram_stats()
                    .area("s 1")
                    .top(7)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketing/instagram/grants",
        "/v1/marketing/instagram/grants",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .instagram()
                    .grant_instagram_profiles(&harness::sample("MarketingInstagramGrantRequest"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketing/instagram/areas",
        "/v1/marketing/instagram/areas",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .instagram()
                    .list_instagram_areas()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketing/instagram/captures",
        "/v1/marketing/instagram/captures",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .instagram()
                    .list_instagram_captures()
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
async fn calls_1() {
    let mut t = Contract::calls().await;
    t.call(
        "GET",
        "/v1/marketing/instagram/grants",
        "/v1/marketing/instagram/grants",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .instagram()
                    .list_instagram_grants()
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
        "/v1/marketing/instagram/searches",
        "/v1/marketing/instagram/searches",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .instagram()
                    .list_instagram_searches()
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
        "/v1/marketing/instagram/purchases",
        "/v1/marketing/instagram/purchases",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .instagram()
                    .purchase_instagram_blocks(&harness::sample(
                        "MarketingInstagramPurchaseRequest",
                    ))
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
        "/v1/marketing/instagram/grants/{id}/stop",
        "/v1/marketing/instagram/grants/s%201/stop",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .instagram()
                    .stop_instagram_grant("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketing/intel/terms",
        "/v1/marketing/intel/terms",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .intel()
                    .create_intel_term(&harness::sample("MarketingCreateIntelTerm"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/marketing/intel/terms/{id}",
        "/v1/marketing/intel/terms/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .intel()
                    .delete_intel_term("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketing/intel/media/{id}",
        "/v1/marketing/intel/media/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .intel()
                    .get_ad_media("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketing/intel/advertisers/{id}",
        "/v1/marketing/intel/advertisers/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .intel()
                    .get_advertiser("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketing/intel/profile",
        "/v1/marketing/intel/profile",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .intel()
                    .get_intel_profile()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketing/intel/landing-pages/{id}/screenshot",
        "/v1/marketing/intel/landing-pages/s%201/screenshot",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .intel()
                    .get_landing_screenshot("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketing/intel/insights",
        "/v1/marketing/intel/insights",
        &["scope=s 1", "group=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .intel()
                    .intel_insights()
                    .scope("s 1")
                    .group("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketing/intel/ads",
        "/v1/marketing/intel/ads",
        &[
            "query=s 1",
            "term_id=s 1",
            "group=s 1",
            "advertiser_id=s 1",
            "class=s 1",
            "scope=s 1",
            "min_days=7",
            "max_days=7",
            "min_threat=7",
            "only_favorites=true",
            "sort=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .intel()
                    .list_ads()
                    .query("s 1")
                    .term_id("s 1")
                    .group("s 1")
                    .advertiser_id("s 1")
                    .class("s 1")
                    .scope("s 1")
                    .min_days(7)
                    .max_days(7)
                    .min_threat(7)
                    .only_favorites(true)
                    .sort("s 1")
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
        "/v1/marketing/intel/advertisers",
        "/v1/marketing/intel/advertisers",
        &[
            "query=s 1",
            "term_id=s 1",
            "group=s 1",
            "class=s 1",
            "scope=s 1",
            "min_threat=7",
            "sort=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .intel()
                    .list_advertisers()
                    .query("s 1")
                    .term_id("s 1")
                    .group("s 1")
                    .class("s 1")
                    .scope("s 1")
                    .min_threat(7)
                    .sort("s 1")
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
        "/v1/marketing/intel/terms",
        "/v1/marketing/intel/terms",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .intel()
                    .list_intel_terms()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketing/intel/landing-pages",
        "/v1/marketing/intel/landing-pages",
        &[
            "query=s 1",
            "status=s 1",
            "advertiser_id=s 1",
            "tracker=s 1",
            "id=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .intel()
                    .list_landing_pages()
                    .query("s 1")
                    .status("s 1")
                    .advertiser_id("s 1")
                    .tracker("s 1")
                    .id("s 1")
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
        "/v1/marketing/intel/ads/{id}/mark",
        "/v1/marketing/intel/ads/s%201/mark",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .intel()
                    .mark_ad("s 1", &harness::sample("MarketingMarkAd"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketing/intel/advertisers/{id}/mark",
        "/v1/marketing/intel/advertisers/s%201/mark",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .intel()
                    .mark_advertiser("s 1", &harness::sample("MarketingMarkAdvertiser"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketing/intel/landing-pages/{id}/retry",
        "/v1/marketing/intel/landing-pages/s%201/retry",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .intel()
                    .retry_landing_page("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketing/intel/terms/{id}/run",
        "/v1/marketing/intel/terms/s%201/run",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .intel()
                    .run_intel_term("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/marketing/intel/profile",
        "/v1/marketing/intel/profile",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .intel()
                    .update_intel_profile(&harness::sample("MarketingIntelProfile"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/marketing/intel/terms/{id}",
        "/v1/marketing/intel/terms/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .intel()
                    .update_intel_term("s 1", &harness::sample("MarketingUpdateIntelTerm"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/marketing/niches/{slug}",
        "/v1/marketing/niches/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .lead_packs()
                    .forget_niche("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketing/lead-packs/{id}",
        "/v1/marketing/lead-packs/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .lead_packs()
                    .get_lead_pack("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketing/lead-packs/coverage",
        "/v1/marketing/lead-packs/coverage",
        &["pair=s 1", "campaign_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .lead_packs()
                    .lead_pack_coverage(["s 1"])
                    .campaign_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketing/lead-packs/queue",
        "/v1/marketing/lead-packs/queue",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .lead_packs()
                    .lead_pack_queue()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketing/lead-packs",
        "/v1/marketing/lead-packs",
        &["status=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .lead_packs()
                    .list_lead_packs()
                    .status(["s 1"])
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
        "/v1/marketing/niches",
        "/v1/marketing/niches",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .lead_packs()
                    .list_niches()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketing/lead-packs/credits",
        "/v1/marketing/lead-packs/credits",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .lead_packs()
                    .pack_credits()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/marketing/lead-packs/queue/{slug}",
        "/v1/marketing/lead-packs/queue/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .lead_packs()
                    .prioritize_niche("s 1", &harness::sample("MarketingPrioritizeNiche"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketing/lead-packs/redeem",
        "/v1/marketing/lead-packs/redeem",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .lead_packs()
                    .redeem_pack_credits(&harness::sample("MarketingRedeemPackCredits"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketing/niches/resolve",
        "/v1/marketing/niches/resolve",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .lead_packs()
                    .resolve_niche(&harness::sample("MarketingResolveNiche"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketing/leads/{id}/cards",
        "/v1/marketing/leads/s%201/cards",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .add_lead_card("s 1", &harness::sample("MarketingLeadCardInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketing/leads/{id}/interactions",
        "/v1/marketing/leads/s%201/interactions",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .add_lead_interaction("s 1", &harness::sample("MarketingLeadInteraction"))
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
        "/v1/marketing/leads/{id}/notes",
        "/v1/marketing/leads/s%201/notes",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .add_lead_note("s 1", &harness::sample("MarketingLeadNote"))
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
        "/v1/marketing/leads/block",
        "/v1/marketing/leads/block",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .block_leads(&harness::sample("MarketingBlockLeads"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketing/leads/bulk",
        "/v1/marketing/leads/bulk",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .bulk_update_leads(&harness::sample("MarketingBulkUpdateLeads"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketing/leads/count",
        "/v1/marketing/leads/count",
        &[
            "query=s 1",
            "city=s 1",
            "state=s 1",
            "niche=s 1",
            "source=s 1",
            "status=s 1",
            "stage_id=s 1",
            "tag=s 1",
            "has_phone=s 1",
            "has_email=s 1",
            "has_instagram=s 1",
            "has_website=s 1",
            "min_rating=s 1",
            "max_rating=s 1",
            "min_reviews=7",
            "max_reviews=7",
            "only_blocked=true",
            "priority=s 1",
            "advertises_meta=s 1",
            "owner=s 1",
            "funnel_id=s 1",
            "lead_pack_id=s 1",
            "only_mobile=true",
            "only_forgotten=true",
            "only_stale=true",
            "only_entering=true",
            "score_band=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .count_leads()
                    .query("s 1")
                    .city(["s 1"])
                    .state(["s 1"])
                    .niche(["s 1"])
                    .source(["s 1"])
                    .status(["s 1"])
                    .stage_id(["s 1"])
                    .tag(["s 1"])
                    .has_phone("s 1")
                    .has_email("s 1")
                    .has_instagram("s 1")
                    .has_website("s 1")
                    .min_rating("s 1")
                    .max_rating("s 1")
                    .min_reviews(7)
                    .max_reviews(7)
                    .only_blocked(true)
                    .priority(["s 1"])
                    .advertises_meta("s 1")
                    .owner(["s 1"])
                    .funnel_id("s 1")
                    .lead_pack_id("s 1")
                    .only_mobile(true)
                    .only_forgotten(true)
                    .only_stale(true)
                    .only_entering(true)
                    .score_band(["s 1"])
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketing/costs",
        "/v1/marketing/costs",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .create_campaign_cost(&harness::sample("MarketingCampaignCostBody"))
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
        "/v1/marketing/funnels",
        "/v1/marketing/funnels",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .create_funnel(&harness::sample("MarketingFunnelInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketing/leads",
        "/v1/marketing/leads",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .create_lead(&harness::sample("MarketingLeadInput"))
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
        "/v1/marketing/forms",
        "/v1/marketing/forms",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .create_lead_form(&harness::sample("MarketingLeadFormConfig"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketing/stages",
        "/v1/marketing/stages",
        &["funnel_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .create_stage(&harness::sample("MarketingStageInput"))
                    .funnel_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/marketing/costs/{id}",
        "/v1/marketing/costs/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .delete_campaign_cost("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/marketing/funnels/{id}",
        "/v1/marketing/funnels/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .delete_funnel("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/marketing/leads/{id}",
        "/v1/marketing/leads/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .delete_lead("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/marketing/forms/{id}",
        "/v1/marketing/forms/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .delete_lead_form("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/marketing/stages/{id}",
        "/v1/marketing/stages/s%201",
        &["move_to=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .delete_stage("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketing/leads/duplicates/dismiss",
        "/v1/marketing/leads/duplicates/dismiss",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .dismiss_duplicate_leads(&harness::sample("MarketingLeadPairBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketing/data-subjects/erase",
        "/v1/marketing/data-subjects/erase",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .erase_data_subject(&harness::sample("MarketingEraseDataSubjectBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketing/data-subjects/export",
        "/v1/marketing/data-subjects/export",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .export_data_subject(&harness::sample("MarketingDataSubjectBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketing/leads/export",
        "/v1/marketing/leads/export",
        &[
            "campaign_id=s 1",
            "query=s 1",
            "city=s 1",
            "state=s 1",
            "niche=s 1",
            "source=s 1",
            "status=s 1",
            "stage_id=s 1",
            "tag=s 1",
            "has_phone=s 1",
            "has_email=s 1",
            "has_instagram=s 1",
            "has_website=s 1",
            "min_rating=s 1",
            "max_rating=s 1",
            "min_reviews=7",
            "max_reviews=7",
            "only_blocked=true",
            "priority=s 1",
            "advertises_meta=s 1",
            "owner=s 1",
            "funnel_id=s 1",
            "lead_pack_id=s 1",
            "only_mobile=true",
            "only_forgotten=true",
            "only_stale=true",
            "only_entering=true",
            "score_band=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .export_leads()
                    .campaign_id("s 1")
                    .query("s 1")
                    .city(["s 1"])
                    .state(["s 1"])
                    .niche(["s 1"])
                    .source(["s 1"])
                    .status(["s 1"])
                    .stage_id(["s 1"])
                    .tag(["s 1"])
                    .has_phone("s 1")
                    .has_email("s 1")
                    .has_instagram("s 1")
                    .has_website("s 1")
                    .min_rating("s 1")
                    .max_rating("s 1")
                    .min_reviews(7)
                    .max_reviews(7)
                    .only_blocked(true)
                    .priority(["s 1"])
                    .advertises_meta("s 1")
                    .owner(["s 1"])
                    .funnel_id("s 1")
                    .lead_pack_id("s 1")
                    .only_mobile(true)
                    .only_forgotten(true)
                    .only_stale(true)
                    .only_entering(true)
                    .score_band(["s 1"])
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketing/metrics/costs",
        "/v1/marketing/metrics/costs",
        &["from=2026-01-02T03:04:05Z", "to=2026-01-02T03:04:05Z"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .get_cost_metrics(harness::instant(), harness::instant())
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketing/metrics/funnel",
        "/v1/marketing/metrics/funnel",
        &[
            "from=2026-01-02T03:04:05Z",
            "to=2026-01-02T03:04:05Z",
            "source=s 1",
            "owner_member_id=s 1",
            "funnel_id=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .get_funnel_metrics(harness::instant(), harness::instant())
                    .source("s 1")
                    .owner_member_id("s 1")
                    .funnel_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketing/leads/{id}",
        "/v1/marketing/leads/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .get_lead("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketing/distribution",
        "/v1/marketing/distribution",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .get_lead_distribution()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketing/forms/{id}",
        "/v1/marketing/forms/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .get_lead_form("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketing/privacy",
        "/v1/marketing/privacy",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .get_privacy_settings()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketing/public/forms/{token}",
        "/v1/marketing/public/forms/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .get_public_lead_form("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketing/scoring",
        "/v1/marketing/scoring",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .get_scoring_model()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketing/costs/import",
        "/v1/marketing/costs/import",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .import_campaign_costs(&harness::sample("MarketingCampaignCostImportBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketing/leads/import",
        "/v1/marketing/leads/import",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .import_leads(&harness::sample("MarketingImportLeadsBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketing/leads/facets",
        "/v1/marketing/leads/facets",
        &[],
        &[],
        |fz| Box::pin(async move { fz.marketing().leads().lead_facets().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/marketing/costs",
        "/v1/marketing/costs",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .list_campaign_costs()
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
        "/v1/marketing/leads/duplicates",
        "/v1/marketing/leads/duplicates",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .list_duplicate_leads()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketing/forms/{id}/submissions",
        "/v1/marketing/forms/s%201/submissions",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .list_form_submissions("s 1")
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
        "/v1/marketing/funnels",
        "/v1/marketing/funnels",
        &[],
        &[],
        |fz| Box::pin(async move { fz.marketing().leads().list_funnels().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/marketing/leads/{id}/activities",
        "/v1/marketing/leads/s%201/activities",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .list_lead_activities("s 1")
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
        "/v1/marketing/leads/{id}/cards",
        "/v1/marketing/leads/s%201/cards",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .list_lead_cards("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketing/forms",
        "/v1/marketing/forms",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .list_lead_forms()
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
        "/v1/marketing/leads/{id}/form-answers",
        "/v1/marketing/leads/s%201/form-answers",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .list_lead_form_submissions("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketing/leads",
        "/v1/marketing/leads",
        &[
            "query=s 1",
            "city=s 1",
            "state=s 1",
            "niche=s 1",
            "source=s 1",
            "status=s 1",
            "tag=s 1",
            "has_phone=s 1",
            "has_email=s 1",
            "has_instagram=s 1",
            "has_website=s 1",
            "min_rating=s 1",
            "max_rating=s 1",
            "min_reviews=7",
            "max_reviews=7",
            "only_blocked=true",
            "priority=s 1",
            "advertises_meta=s 1",
            "owner=s 1",
            "stage_id=s 1",
            "funnel_id=s 1",
            "lead_pack_id=s 1",
            "only_mobile=true",
            "only_forgotten=true",
            "only_stale=true",
            "only_entering=true",
            "score_band=s 1",
            "sort=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .list_leads()
                    .query("s 1")
                    .city(["s 1"])
                    .state(["s 1"])
                    .niche(["s 1"])
                    .source(["s 1"])
                    .status(["s 1"])
                    .tag(["s 1"])
                    .has_phone("s 1")
                    .has_email("s 1")
                    .has_instagram("s 1")
                    .has_website("s 1")
                    .min_rating("s 1")
                    .max_rating("s 1")
                    .min_reviews(7)
                    .max_reviews(7)
                    .only_blocked(true)
                    .priority(["s 1"])
                    .advertises_meta("s 1")
                    .owner(["s 1"])
                    .stage_id(["s 1"])
                    .funnel_id("s 1")
                    .lead_pack_id("s 1")
                    .only_mobile(true)
                    .only_forgotten(true)
                    .only_stale(true)
                    .only_entering(true)
                    .score_band(["s 1"])
                    .sort("s 1")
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
        "/v1/marketing/privacy/legitimate-interest",
        "/v1/marketing/privacy/legitimate-interest",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .list_legitimate_interest()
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
        "/v1/marketing/loss-reasons",
        "/v1/marketing/loss-reasons",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .list_loss_reasons()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketing/stages",
        "/v1/marketing/stages",
        &["funnel_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .list_stages()
                    .funnel_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketing/data-subjects/lookup",
        "/v1/marketing/data-subjects/lookup",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .lookup_data_subject(&harness::sample("MarketingDataSubjectBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketing/leads/merge",
        "/v1/marketing/leads/merge",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .merge_leads(&harness::sample("MarketingLeadPairBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketing/leads/{id}/quote",
        "/v1/marketing/leads/s%201/quote",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .open_lead_quote("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketing/privacy/legitimate-interest",
        "/v1/marketing/privacy/legitimate-interest",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .record_legitimate_interest(&harness::sample(
                        "MarketingLegitimateInterestInput",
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
        "/v1/marketing/leads/{id}/cards/{funnel_id}",
        "/v1/marketing/leads/s%201/cards/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .remove_lead_card("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/marketing/funnels/{id}",
        "/v1/marketing/funnels/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .rename_funnel("s 1", &harness::sample("MarketingFunnelRename"))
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
        "PUT",
        "/v1/marketing/stages/order",
        "/v1/marketing/stages/order",
        &["funnel_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .reorder_stages(&harness::sample("MarketingStageOrder"))
                    .funnel_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketing/leads/{id}/handoff/retry",
        "/v1/marketing/leads/s%201/handoff/retry",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .retry_lead_handoff("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketing/forms/{id}/rotate",
        "/v1/marketing/forms/s%201/rotate",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .rotate_lead_form_token("s 1")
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
        "/v1/marketing/distribution",
        "/v1/marketing/distribution",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .save_lead_distribution(&harness::sample("MarketingDistributionInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/marketing/loss-reasons",
        "/v1/marketing/loss-reasons",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .save_loss_reasons(&harness::sample("MarketingLossReasonsInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/marketing/privacy",
        "/v1/marketing/privacy",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .save_privacy_settings(&harness::sample("MarketingPrivacyInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/marketing/scoring",
        "/v1/marketing/scoring",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .save_scoring_model(&harness::sample("MarketingScoringModelInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketing/public/forms/{token}/submit",
        "/v1/marketing/public/forms/s%201/submit",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .submit_public_lead_form(
                        "s 1",
                        &harness::sample("MarketingPublicLeadFormSubmission"),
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
        "/v1/marketing/leads/{id}",
        "/v1/marketing/leads/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .update_lead("s 1", &harness::sample("MarketingLeadInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/marketing/forms/{id}",
        "/v1/marketing/forms/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .update_lead_form("s 1", &harness::sample("MarketingLeadFormConfig"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/marketing/stages/{id}",
        "/v1/marketing/stages/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketing()
                    .leads()
                    .update_stage("s 1", &harness::sample("MarketingStageInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}
