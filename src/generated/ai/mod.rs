//! Módulo `ai`: tipos aqui, rotas em [`resources`].
// Gerado por scripts/generate.ts. Não edite.

pub mod ops;
pub mod resources;
mod types;

pub use super::shared::{
    Agent, AgentAddDocumentBody, AgentBusinessDay, AgentCatalogItem, AgentCatalogSettings,
    AgentCompanyProfile, AgentConsumerKind, AgentDailyLimits, AgentDocument, AgentDocumentMarkdown,
    AgentDocumentsPage, AgentDraft, AgentFaq, AgentForbiddenTopicAction, AgentHeardAudio,
    AgentKnowledgeHit, AgentLimitAction, AgentLink, AgentLinksPage, AgentModelAttempt,
    AgentModelBody, AgentOpeningRange, AgentSchedule, AgentSearchBody, AgentSearchResult,
    AgentSeenImage, AgentSensitiveTopic, AgentSetStatusBody, AgentSettingsBody, AgentSettingsDto,
    AgentSimulateBody, AgentSimulatedMessage, AgentSimulation, AgentSpeakerRole, AgentStatusValue,
    AgentTopicScope, AgentTurn, AgentTurnsPage, AgentsPage, AiChainDto, AiChainSavedStepDto,
    AiChainStepDto, AiGuideExecutePlanBody, AiGuidePlanField, AiGuidePlanNeeds, AiGuidePlanStatus,
    AiGuidePlanStep, AiGuidePlanStepStatus, AiModelOptionDto, AiPurposeDto, AiTokenPriceDto,
    AiUsageAgentDto, AiUsageDayDto, AiUsageDto, AiUsageTotalsDto, UpdateDocumentMarkdown,
};
pub use types::*;
