//! Módulo `passkeys`: tipos aqui, rotas em [`resources`].
// Gerado por scripts/generate.ts. Não edite.

pub mod resources;
mod types;

pub use super::shared::{PasskeyAuthenticationBeginResponse, SessionIssuedResponse};
pub use types::*;
