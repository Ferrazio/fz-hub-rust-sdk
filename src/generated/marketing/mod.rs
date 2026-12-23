//! Módulo `marketing`: tipos aqui, rotas em [`resources`].
// Gerado por scripts/generate.ts. Não edite.

pub mod ops;
pub mod resources;
mod types;

pub use super::shared::{
    BillingPersonType, BillingPurchaseMethod, BillingPurchaseStatus, LeadPackPairDto,
    LeadPackPurchaseDto, LeadPackPurchaseResponseDto, PayerAddressBody, PurchasePayerBody,
    WorkTaskKind,
};
pub use types::*;
