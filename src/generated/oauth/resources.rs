//! Rotas do módulo `oauth`.
// Gerado por scripts/generate.ts. Não edite.

use super::{
    OAuthCallbackBody, OAuthCallbackResponse, OAuthHandoffBody, OAuthInitiateBody,
    OAuthInitiateResponse, OAuthLinkCallbackBody, OAuthLinkInitiateBody,
};
use crate::{Call, Ferrazio};
use reqwest::Method;

/// Rotas de `oauth`. Acesso: `fz.oauth()`.
#[derive(Debug, Clone)]
pub struct Oauth(pub(crate) Ferrazio);

impl Oauth {
    /// `POST /v1/auth/oauth/callback` - public route; processes the OAuth 2.0 callback.
    ///
    /// Validates the CSRF state, exchanges the authorization `code` for provider tokens,
    /// and creates or updates the user identity in `auth`. The first OAuth login for a
    /// new user automatically provisions the account with `status='active'` (just-in-time
    /// provisioning): no separate registration step is required.
    ///
    /// # Why 200 for MFA-required?
    ///
    /// Same reasoning as in the password login: the OAuth credentials were accepted; the server
    /// is asking for a second factor. Returning `401` would be semantically wrong because
    /// the user authenticated successfully with the provider.
    ///
    /// Respostas:
    /// - `200 OK`: `{ token, user_id, tenant_id, expires_in, mfa_required: false }` (login direto)
    /// - `200 OK`: `{ mfa_required: true, mfa_challenge_token }` (MFA exigido pelo provider)
    /// - `400`: JSON malformado
    /// - `403`: usuário bloqueado/inativo
    /// - `404`: provider não configurado (removido entre o initiate e o callback)
    /// - `422`: campo ausente ou state CSRF inválido/expirado
    /// - `502`: provider OAuth externo indisponível
    /// - `503`: `auth` indisponível
    ///
    /// Rota: `POST /v1/auth/oauth/callback` (pública)
    #[inline]
    pub fn callback(&self, body: &OAuthCallbackBody) -> Call<OAuthCallbackResponse> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/auth/oauth/callback", &[]).public();
        call.set_json(body);
        call
    }

    /// `POST /v1/auth/oauth/handoff`: rota pública; troca, no domínio próprio, o
    /// código de uso único do login social pela sessão.
    ///
    /// O login social começado em `https://entrar.loja.com.br` volta do provedor
    /// pelo hub, que não emite sessão: devolve um código. O domínio troca o código
    /// aqui, e o `iam` só aceita a troca vinda do mesmo domínio e tenant onde o
    /// login começou. A sessão e o cookie nascem no domínio, nunca no hub.
    ///
    /// Respostas:
    /// - `200 OK`: `{ token, user_id, tenant_id, expires_in, mfa_required: false }`
    /// - `200 OK`: `{ mfa_required: true, mfa_challenge_token }`
    /// - `400`: body inválido, código inexistente, expirado, já usado ou de outro domínio
    /// - `503`: `iam` indisponível
    ///
    /// Rota: `POST /v1/auth/oauth/handoff` (pública)
    #[inline]
    pub fn handoff(&self, body: &OAuthHandoffBody) -> Call<OAuthCallbackResponse> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/auth/oauth/handoff", &[]).public();
        call.set_json(body);
        call
    }

    /// `POST /v1/auth/oauth/initiate` - public route; starts the OAuth 2.0 authorization flow.
    ///
    /// # redirect_uri validation
    ///
    /// The `redirect_uri` is validated by `auth` against a per-provider allowlist before
    /// the authorization URL is constructed. Unregistered URIs are rejected at this stage,
    /// not at callback, to fail early and avoid open-redirect risks.
    ///
    /// Respostas:
    /// - `200 OK`: `{ authorization_url, state }`
    /// - `400`: JSON malformado
    /// - `404`: provider não configurado no `iam`
    /// - `422`: campo ausente ou inválido
    /// - `502`: provider OAuth externo indisponível
    /// - `503`: `auth` indisponível
    ///
    /// Rota: `POST /v1/auth/oauth/initiate` (pública)
    #[inline]
    pub fn initiate(&self, body: &OAuthInitiateBody) -> Call<OAuthInitiateResponse> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/auth/oauth/initiate", &[]).public();
        call.set_json(body);
        call
    }

    /// `POST /v1/auth/oauth/link/callback` - authenticated route; completes OAuth account linking.
    ///
    /// Validates the link-specific CSRF state, exchanges the authorization `code` for provider
    /// tokens, retrieves the provider identity, and links it to the user identified in the state
    /// token. Does not issue a new session: the existing session remains active.
    ///
    /// Rota: `POST /v1/auth/oauth/link/callback`
    #[inline]
    pub fn link_callback(&self, body: &OAuthLinkCallbackBody) -> Call<()> {
        let mut call = Call::empty(&self.0, Method::POST, "/v1/auth/oauth/link/callback", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/auth/oauth/link/initiate` - authenticated route; starts OAuth account linking.
    ///
    /// Generates a CSRF state token that embeds `action:"link"` and the `linking_user_id`
    /// extracted from the authenticated session. The client must redirect the user to
    /// `authorization_url` and preserve `state` to pass to `oauth/link/callback`.
    ///
    /// Rota: `POST /v1/auth/oauth/link/initiate`
    #[inline]
    pub fn link_initiate(&self, body: &OAuthLinkInitiateBody) -> Call<OAuthInitiateResponse> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/auth/oauth/link/initiate", &[]);
        call.set_json(body);
        call
    }

    /// `DELETE /v1/auth/oauth/identities/{identity_id}` - rota autenticada; desvincula
    /// uma conta de terceiro (Google, GitHub, Microsoft) do próprio usuário.
    ///
    /// Só a conta externa do próprio dono sai, nunca a credencial local. A conta nunca fica sem forma de entrar: sem senha
    /// local, sem outra conta vinculada e sem passkey, o desvínculo é recusado.
    ///
    /// - `identity_id`: ID da conta de terceiro (campo `id` de `oauth_identities` em GET /v1/auth/mfa)
    ///
    /// Rota: `DELETE /v1/auth/oauth/identities/{identity_id}`
    #[inline]
    pub fn unlink_oauth_identity(&self, identity_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/auth/oauth/identities/{identity_id}",
            &[&identity_id],
        )
    }
}
