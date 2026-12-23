//! Rotas do módulo `passkeys`.
// Gerado por scripts/generate.ts. Não edite.

use super::{
    BeginPasskeyRegistrationBody, FinishPasskeyAuthenticationBody, FinishPasskeyRegistrationBody,
    PasskeyAuthenticationBeginResponse, PasskeyRegistrationBeginResponse, SessionIssuedResponse,
};
use crate::{Call, Ferrazio};
use reqwest::Method;

/// Rotas de `passkeys`. Acesso: `fz.passkeys()`.
#[derive(Debug, Clone)]
pub struct Passkeys(pub(crate) Ferrazio);

impl Passkeys {
    /// `POST /v1/auth/passkeys/login/begin` - public route (no session required).
    ///
    /// Starts WebAuthn passkey login (discoverable/usernameless). Returns an `auth_id`
    /// and `options_json` (the `RequestChallengeResponse` as a JSON string). The client
    /// feeds `options_json` to `navigator.credentials.get`.
    ///
    /// Respostas:
    /// - `200 OK` - `{ auth_id, options_json }`
    /// - `503` - `iam` indisponível
    ///
    /// Rota: `POST /v1/auth/passkeys/login/begin` (pública)
    #[inline]
    pub fn begin_passkey_authentication(&self) -> Call<PasskeyAuthenticationBeginResponse> {
        Call::json(&self.0, Method::POST, "/v1/auth/passkeys/login/begin", &[]).public()
    }

    /// `POST /v1/auth/passkeys/register/begin` - authenticated route (Bearer token required).
    ///
    /// Starts WebAuthn passkey registration for the authenticated user. Returns a
    /// `registration_id` and `options_json` (the `CreationChallengeResponse` as a JSON
    /// string). The client feeds `options_json` to `navigator.credentials.create`.
    ///
    /// Respostas:
    /// - `200 OK` - `{ registration_id, options_json }`
    /// - `401` - sessão inválida ou expirada
    /// - `503` - `iam` indisponível
    ///
    /// Rota: `POST /v1/auth/passkeys/register/begin`
    #[inline]
    pub fn begin_passkey_registration(
        &self,
        body: &BeginPasskeyRegistrationBody,
    ) -> Call<PasskeyRegistrationBeginResponse> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/auth/passkeys/register/begin",
            &[],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/auth/passkeys/login/finish` - public route (no session required).
    ///
    /// Finishes WebAuthn passkey login: validates the browser's assertion against the
    /// pending challenge, identifies the user and issues a full session. The response
    /// shape matches `/v1/auth/login` so the frontend can set the session cookie.
    ///
    /// Respostas:
    /// - `200 OK` - `{ token, user_id, tenant_id, expires_in }`
    /// - `400` - credencial inválida
    /// - `401` - asserção inválida ou usuário sem passkey
    /// - `412` - desafio inexistente, vencido ou já usado, ou tenant só SSO
    /// - `503` - `iam` indisponível
    ///
    /// Rota: `POST /v1/auth/passkeys/login/finish` (pública)
    #[inline]
    pub fn finish_passkey_authentication(
        &self,
        body: &FinishPasskeyAuthenticationBody,
    ) -> Call<SessionIssuedResponse> {
        let mut call =
            Call::json(&self.0, Method::POST, "/v1/auth/passkeys/login/finish", &[]).public();
        call.set_json(body);
        call
    }

    /// `POST /v1/auth/passkeys/register/finish` - authenticated route (Bearer token required).
    ///
    /// Finishes WebAuthn passkey registration: validates the browser's credential
    /// against the pending state and persists the passkey. The `credential_json` is
    /// forwarded opaque to `iam`.
    ///
    /// Respostas:
    /// - `200 OK` - `{}`
    /// - `400` - credencial inválida
    /// - `401` - sessão inválida ou expirada
    /// - `412` - registro pendente inexistente, vencido ou já usado
    /// - `503` - `iam` indisponível
    ///
    /// Rota: `POST /v1/auth/passkeys/register/finish`
    #[inline]
    pub fn finish_passkey_registration(&self, body: &FinishPasskeyRegistrationBody) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::POST,
            "/v1/auth/passkeys/register/finish",
            &[],
        );
        call.set_json(body);
        call
    }
}
