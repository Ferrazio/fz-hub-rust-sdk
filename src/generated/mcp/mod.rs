//! Módulo `mcp`: tipos aqui, rotas em [`resources`].
// Gerado por scripts/generate.ts. Não edite.

pub mod ops;
pub mod resources;
mod types;

pub use super::shared::{
    AiGuideExecutePlanBody, AiGuidePlanField, AiGuidePlanNeeds, AiGuidePlanStatus, AiGuidePlanStep,
    AiGuidePlanStepStatus,
};
pub use types::*;
