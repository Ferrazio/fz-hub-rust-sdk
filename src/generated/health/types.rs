//! Tipos do módulo `health`.
// Gerado por scripts/generate.ts. Não edite.

use serde::{Deserialize, Serialize};

/// Resposta do health check agregado (`GET /v1/healthz/all`).
///
/// Consolida a saúde de todos os subsistemas em uma única chamada, útil para
/// dashboards e probes de readiness que precisam verificar a pilha completa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AllHealthResponse {
    /// Campo `archive`.
    pub archive: bool,
    /// Campo `audit`.
    pub audit: bool,
    /// Campo `billing`.
    pub billing: bool,
    /// Campo `catalog`.
    pub catalog: bool,
    /// Campo `checkout`.
    pub checkout: bool,
    /// Campo `fiscal`.
    pub fiscal: bool,
    /// Campo `flow`.
    pub flow: bool,
    /// API sempre `true` quando esta resposta é entregue - se o processo
    /// API está morto, o cliente não recebe resposta alguma.
    pub gateway: bool,
    /// Campo `hooks`.
    pub hooks: bool,
    /// Campo `iam`.
    pub iam: bool,
    /// Campo `mailer`.
    pub mailer: bool,
    /// Campo `marketplace`.
    pub marketplace: bool,
    /// Campo `notify`.
    pub notify: bool,
    /// Campo `pay`.
    pub pay: bool,
    /// Campo `reports`.
    pub reports: bool,
    /// Campo `scheduler`.
    pub scheduler: bool,
    /// Campo `session_store`.
    pub session_store: bool,
    /// Campo `shipping`.
    pub shipping: bool,
    /// Campo `social`.
    pub social: bool,
    /// Campo `stock`.
    pub stock: bool,
}

/// O status HTTP acompanha o campo `status`: `200 OK` com `true` e
/// `503 Service Unavailable` com `false`. O corpo vem nos dois,
/// para o probe que só olha o código e para o painel que lê o nome da API.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HealthResponse {
    /// Nome da API verificado (`"API"`, `"auth"`, `"register"`, `"pay"`).
    pub backend: String,
    /// Campo `status`.
    pub status: bool,
}
