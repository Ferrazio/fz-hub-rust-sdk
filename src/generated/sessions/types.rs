//! Tipos do módulo `sessions`.
// Gerado por scripts/generate.ts. Não edite.

use crate::types::Secret;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Request body for `POST /v1/auth/password`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChangePasswordBody {
    /// The password in force today. Required even though the session is valid:
    /// it is what stops whoever inherited an open session from taking the account.
    pub current_password: Secret,
    /// The new password. Minimum 8 characters, enforced again by `iam`.
    /// Max 1 024 chars to keep the hashing routine out of reach of huge payloads.
    pub new_password: Secret,
}

impl ChangePasswordBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(current_password: impl Into<Secret>, new_password: impl Into<Secret>) -> Self {
        Self {
            current_password: current_password.into(),
            new_password: new_password.into(),
        }
    }
}

/// Resposta de `GET /auth/sessions` - lista todas as sessões ativas do usuário autenticado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ListSessionsResponse {
    /// Todas as sessões ativas do usuário no momento da chamada.
    /// Uma sessão pode expirar entre a listagem e a revogação - o endpoint de
    /// revogação é idempotente e retorna sucesso mesmo se a sessão já expirou.
    pub sessions: Vec<SessionInfoSchema>,
}

/// Resposta de `POST /auth/session/remember`: a sessão foi salva.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RememberSessionResponse {
    /// Prazo de inatividade que passou a valer para a sessão, em segundos.
    ///
    /// É com ele que o cliente dimensiona o cookie: a sessão continua viva
    /// enquanto for usada dentro desse prazo, e cada uso o recomeça.
    #[serde(with = "crate::wire::exact")]
    pub expires_in: i64,
}

/// Resposta de `DELETE /auth/sessions` - revogação em massa de sessões.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RevokeAllSessionsResponse {
    /// Campo `revoked_count`.
    #[serde(with = "crate::wire::exact")]
    pub revoked_count: i64,
}

/// Informações de uma sessão ativa retornadas em `GET /auth/sessions`.
///
/// O `session_id` é derivado do token mas não permite reconstruí-lo -
/// é um identificador unidirecional para referenciar a sessão em operações de
/// revogação sem expor o token real.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SessionInfoSchema {
    /// IP de origem capturado na criação da sessão. Vazio quando não capturado.
    pub ip_address: String,
    /// `true` se esta entrada corresponde à sessão que está fazendo a chamada atual.
    /// Útil para o cliente destacar "sessão atual" na UI de gerenciamento.
    pub is_current: bool,
    /// Instante RFC 3339 UTC em que a sessão foi emitida.
    pub issued_at: DateTime<Utc>,
    /// Campo `last_seen_at`.
    pub last_seen_at: DateTime<Utc>,
    /// `true` se o usuário completou verificação MFA nesta sessão.
    /// Sessões sem MFA passado (`false`) podem ter acesso restrito a certas operações
    /// dependendo da política do tenant.
    pub mfa_passed: bool,
    /// Identificador opaco da sessão: `SHA-256(token)[..16 bytes]` em hex (32 chars).
    /// Usado em `DELETE /auth/sessions/{session_id}` para revogar sessão específica.
    /// Não pode ser usado para autenticar - é apenas um handle de gerenciamento.
    pub session_id: String,
    /// Identificador do dispositivo confiável associado a esta sessão, se configurado.
    /// String vazia quando nenhum dispositivo confiável foi registrado.
    pub trusted_device_id: String,
    /// User-Agent bruto capturado na criação da sessão. Vazio quando não capturado.
    pub user_agent: String,
}

/// Request body for `POST /v1/auth/session/organization`. The
/// tenant is never in the body - it comes from the session inside `iam`, so
/// no combination of inputs can point the switch at another tenant's org.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SwitchOrganizationBody {
    /// Target organization - Snowflake as a decimal string, same shape the rest
    /// of the API uses for ids. Must be one the caller is an active member of;
    /// anything else is a `404`.
    pub organization_id: String,
}

impl SwitchOrganizationBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(organization_id: impl Into<String>) -> Self {
        Self {
            organization_id: organization_id.into(),
        }
    }
}

/// Resposta de `POST /auth/session/organization` - troca da organização ativa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SwitchOrganizationResponse {
    /// Vínculo do usuário nessa organização, reresolvido durante a troca.
    ///
    /// É o dado que muda de fato: o `member_id` é o que o RBAC usa a jusante,
    /// então ecoá-lo permite ao cliente confirmar que a troca surtiu efeito na API, e não só na tela.
    pub member_id: String,
    /// Organização que passou a valer na sessão.
    pub organization_id: String,
}
