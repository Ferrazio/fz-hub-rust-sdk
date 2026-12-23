//! Módulo `iam`: tipos aqui, rotas em [`resources`].
// Gerado por scripts/generate.ts. Não edite.

pub mod ops;
pub mod resources;
mod types;

pub use super::shared::{
    HookJwk, HookJwks, HooksSigningKeyRole, SheetImportBody, SheetImportKeyDto,
    SheetImportRejectionDto, SheetImportReportDto,
};
pub use types::*;
