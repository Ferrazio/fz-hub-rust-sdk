//! Tipos do módulo `mcp`.
// Gerado por scripts/generate.ts. Não edite.

use crate::generated::shared::{AiGuidePlanNeeds, AiGuidePlanStatus, AiGuidePlanStep};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// O plano como a pessoa o lê, conferido com o registrado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct McpPlanDto {
    /// O nome que a I.A. declarou ao se conectar. É dado de fora: mostre como
    /// texto, nunca como selo da Ferrazio.
    pub client_name: String,
    /// Até quando pode ser aprovado (RFC 3339).
    pub expires_at: DateTime<Utc>,
    /// Id do plano (snowflake em texto).
    pub id: String,
    /// O maior nível entre os passos.
    pub level: i32,
    /// A maior exigência entre os passos.
    pub needs: AiGuidePlanNeeds,
    /// O hash a mandar em `POST /v1/auth/plan-proofs`.
    pub plan_hash: String,
    /// Em que pé está. Entre um passo e outro volta a `proposed`.
    pub status: AiGuidePlanStatus,
    /// Os passos, em ordem.
    pub steps: Vec<AiGuidePlanStep>,
    /// O resumo escrito pela I.A. É o único texto dela no cartão.
    pub summary: String,
}

/// Metadados do recurso protegido (RFC 9728).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProtectedResourceDto {
    /// Quem emite o token.
    pub authorization_servers: Vec<String>,
    /// Sempre `header`.
    pub bearer_methods_supported: Vec<String>,
    /// O valor de `resource` ao pedir o token.
    pub resource: String,
    /// O nome para mostrar à pessoa.
    pub resource_name: String,
    /// Os escopos aceitos.
    pub scopes_supported: Vec<String>,
}
