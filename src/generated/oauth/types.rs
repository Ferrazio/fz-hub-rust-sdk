//! Tipos do módulo `oauth`.
// Gerado por scripts/generate.ts. Não edite.

use crate::generated::shared::MfaRequiredResponse;
use crate::types::{Secret, tagged_union};
use serde::{Deserialize, Serialize};

/// Request body for `POST /v1/auth/oauth/callback`.
///
/// Carries the authorization code and CSRF state returned by the provider in the callback
/// redirect URL query parameters. The client is responsible for extracting these values
/// from the redirect URL and posting them here.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OAuthCallbackBody {
    /// Single-use authorization code returned by the provider in the callback redirect.
    /// `auth` exchanges this for access/refresh tokens using the provider's token
    /// endpoint. Codes are typically valid for only 60 seconds.
    pub code: String,
    /// Canonical provider name - must match the value used in the preceding `initiate`
    /// call. Used by `auth` to select the correct provider configuration for token
    /// exchange.
    pub provider: String,
    /// Campo `state`.
    pub state: String,
}

impl OAuthCallbackBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        code: impl Into<String>,
        provider: impl Into<String>,
        state: impl Into<String>,
    ) -> Self {
        Self {
            code: code.into(),
            provider: provider.into(),
            state: state.into(),
        }
    }
}

tagged_union! {
    /// As duas formas do `200` do callback OAuth.
    ///
    /// Mesmo desenho da `LoginResponse`, com a variante de sessão própria do
    /// callback (sem `otp_required`).
    pub enum OAuthCallbackResponse by "step" {
        Session(OAuthLoginOkResponse) = "session",
        Mfa(MfaRequiredResponse) = "mfa",
        Handoff(OAuthHandoffResponse) = "handoff",
    }
}

/// Corpo de `POST /v1/auth/oauth/handoff`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OAuthHandoffBody {
    /// Código de uso único devolvido pelo callback no hub (vida de um minuto).
    pub code: String,
}

impl OAuthHandoffBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(code: impl Into<String>) -> Self {
        Self { code: code.into() }
    }
}

/// Login social começado num domínio próprio: o callback
/// no hub não emite sessão nem cookie, devolve o código de uso único que o
/// cliente leva ao domínio e troca em `POST /v1/auth/oauth/handoff`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OAuthHandoffResponse {
    /// Código de uso único, vida de um minuto.
    pub handoff_code: String,
    /// Domínio próprio onde o login começou (sem esquema).
    pub handoff_host: String,
    /// Sempre `false` nesta variante.
    pub mfa_required: bool,
    /// Discriminador da forma: sempre `handoff` nesta variante.
    pub step: String,
}

/// Request body for `POST /v1/auth/oauth/initiate`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OAuthInitiateBody {
    /// Canonical provider name registered in `auth` configuration.
    /// Examples: `"github"`, `"google"`, `"microsoft"`. Case-sensitive.
    /// Unknown providers cause a `404` response (`OAuthProviderNotFound`).
    /// Free text on purpose: the set is deployment configuration plus each
    /// tenant's own identity providers, not a closed list.
    pub provider: String,
    /// Redirect URI registered in the provider's OAuth App settings. `auth` validates
    /// this against its configured allowlist before building the authorization URL - an
    /// unregistered URI causes a `400` response. Max 2048 chars (standard URL length limit).
    pub redirect_uri: String,
    /// Snowflake ID of the tenant (decimal string). Required so that `auth` can scope
    /// the state token and the eventual callback to the correct tenant. Multi-tenant
    /// invariant: the `tenant_id` here is the authoritative context for the entire OAuth
    /// flow - it is embedded in the CSRF state and re-validated on callback.
    pub tenant_id: String,
}

impl OAuthInitiateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        provider: impl Into<String>,
        redirect_uri: impl Into<String>,
        tenant_id: impl Into<String>,
    ) -> Self {
        Self {
            provider: provider.into(),
            redirect_uri: redirect_uri.into(),
            tenant_id: tenant_id.into(),
        }
    }
}

/// Resposta da iniciação do fluxo OAuth (`POST /auth/oauth/initiate`).
///
/// O cliente deve redirecionar o usuário para `authorization_url` e preservar
/// `state` na sessão do browser (cookie ou sessionStorage). O `state` é
/// reenviado ao callback pelo provider e validado contra o valor preservado -
/// isso previne CSRF no fluxo OAuth (RFC 6749 §10.12).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OAuthInitiateResponse {
    /// URL de autorização do provider OAuth (Google, GitHub, etc.).
    /// Contém `client_id`, `redirect_uri`, `scope`, `state` e `response_type=code`.
    /// O cliente deve redirecionar o usuário para esta URL imediatamente.
    pub authorization_url: String,
    /// Deve ser preservado no cliente
    /// (cookie `SameSite=Strict` ou sessionStorage) e repassado ao `POST /auth/oauth/callback`.
    pub state: String,
}

/// Request body for `POST /v1/auth/oauth/link/callback`.
///
/// Carries the authorization code and CSRF state from the provider's callback redirect,
/// specific to the account-linking flow. The state token embeds `action:"link"` and the
/// `linking_user_id` - `auth` verifies these match the initiating session before
/// linking the identity.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OAuthLinkCallbackBody {
    /// Single-use authorization code returned by the provider. Exchanged for tokens by
    /// `auth` to retrieve the provider identity that will be linked to the account.
    pub code: String,
    /// Canonical provider name - must match the value used in the preceding
    /// `oauth/link/initiate` call.
    pub provider: String,
    /// CSRF state token for the link flow, returned by the provider in the callback
    /// redirect. Must correspond to the value emitted by `oauth/link/initiate`. The
    /// embedded `action:"link"` field prevents this state from being used in a login
    /// callback, mitigating cross-flow CSRF attacks.
    pub state: String,
}

impl OAuthLinkCallbackBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        code: impl Into<String>,
        provider: impl Into<String>,
        state: impl Into<String>,
    ) -> Self {
        Self {
            code: code.into(),
            provider: provider.into(),
            state: state.into(),
        }
    }
}

/// Request body for `POST /v1/auth/oauth/link/initiate`.
///
/// Starts the OAuth 2.0 flow for linking a provider identity to an *existing*
/// authenticated account (as opposed to `oauth/initiate` which is for login).
/// The `tenant_id` and `user_id` are taken from the validated session, not the body,
/// so the client cannot escalate to a different user's account.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OAuthLinkInitiateBody {
    /// Canonical provider name registered in `auth` configuration.
    /// Examples: `"github"`, `"google"`. Unknown providers cause `404`.
    pub provider: String,
    /// Redirect URI registered in the provider's OAuth App settings. Validated against
    /// the `auth` allowlist. The link state token embeds `action:"link"` and the
    /// authenticated `user_id` to prevent the callback from being replayed as a login.
    pub redirect_uri: String,
}

impl OAuthLinkInitiateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(provider: impl Into<String>, redirect_uri: impl Into<String>) -> Self {
        Self {
            provider: provider.into(),
            redirect_uri: redirect_uri.into(),
        }
    }
}

/// Resposta de sessão emitida pelo callback OAuth.
///
/// Igual à `SessionIssuedResponse` mais o discriminador `mfa_required`, que o
/// callback emite porque a MESMA rota pode responder com o desafio de MFA. Não
/// traz `otp_required`: o provedor externo não informa se a conta tem OTP.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OAuthLoginOkResponse {
    /// TTL restante da sessão, em segundos.
    #[serde(with = "crate::wire::exact")]
    pub expires_in: i64,
    /// Sempre `false` nesta variante: discrimina da `MfaRequiredResponse`.
    pub mfa_required: bool,
    /// Discriminador da forma: sempre `session` nesta variante.
    pub step: String,
    /// Snowflake do tenant do usuário, em texto decimal.
    pub tenant_id: String,
    /// Token opaco de sessão (base64url, 44 chars).
    pub token: Secret,
    /// Snowflake do usuário autenticado, em texto decimal.
    pub user_id: String,
}
