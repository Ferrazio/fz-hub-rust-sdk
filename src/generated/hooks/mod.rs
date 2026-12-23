//! Módulo `hooks`: tipos aqui, rotas em [`resources`].
// Gerado por scripts/generate.ts. Não edite.

pub mod ops;
pub mod resources;
mod types;

pub use super::shared::{HookJwk, HookJwks, HooksSigningKeyRole};
pub use types::*;
