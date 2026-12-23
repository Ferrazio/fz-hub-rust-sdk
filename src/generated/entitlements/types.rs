//! Tipos do módulo `entitlements`.
// Gerado por scripts/generate.ts. Não edite.

use crate::types::string_enum;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

string_enum! {
    /// Nível de acesso a um módulo pago.
    pub enum EntitlementLevelDto {
        Full = "full",
        ReadOnly = "read_only",
    }
}

/// Módulo pago ativo para a sessão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EntitlementModuleDto {
    /// Nível de acesso agora.
    pub level: EntitlementLevelDto,
    /// Chave do módulo.
    pub module_key: String,
    /// Fim da janela de leitura (RFC 3339). `null` = não há janela.
    pub read_only_until: Option<DateTime<Utc>>,
    /// Fim do período pago (RFC 3339). `null` = sem fim agendado.
    pub valid_until: Option<DateTime<Utc>>,
}

/// Módulos pagos ativos do tenant/org da sessão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EntitlementModuleListDto {
    /// Bloqueio da conta do tenant: `trial_agreement` (o termo do
    /// teste empresarial ainda não foi assinado) ou `trial_ended` (o teste
    /// acabou sem compra). Ausente sem bloqueio. Com bloqueio, só sessão e
    /// cobrança respondem; o resto é 402 com o header `x-fz-account-hold`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account_hold: Option<String>,
    /// Módulos ativos.
    pub modules: Vec<EntitlementModuleDto>,
}
