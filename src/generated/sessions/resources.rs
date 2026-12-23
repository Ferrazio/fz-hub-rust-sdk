//! Rotas do módulo `sessions`.
// Gerado por scripts/generate.ts. Não edite.

use super::ops;
use super::{
    ChangePasswordBody, ListSessionsResponse, RememberSessionResponse, SwitchOrganizationBody,
    SwitchOrganizationResponse,
};
use crate::{Call, Ferrazio};
use reqwest::Method;

/// Rotas de `sessions`. Acesso: `fz.sessions()`.
#[derive(Debug, Clone)]
pub struct Sessions(pub(crate) Ferrazio);

impl Sessions {
    /// `POST /v1/auth/password` - rota autenticada; troca a senha do próprio usuário.
    ///
    /// Confere a senha atual no `iam` e grava a nova. A sessão em uso continua
    /// valendo. Senha atual errada volta `422`, e não `401`: a sessão está boa, e
    /// um `401` faria o cliente mandar o usuário para o login por um erro de digitação.
    ///
    /// Rota: `POST /v1/auth/password`
    #[inline]
    pub fn change_password(&self, body: &ChangePasswordBody) -> Call<()> {
        let mut call = Call::empty(&self.0, Method::POST, "/v1/auth/password", &[]);
        call.set_json(body);
        call
    }

    /// `GET /v1/auth/sessions` - requer sessão autenticada.
    ///
    /// Lista todas as sessões ativas do usuário. A sessão chamadora é marcada
    /// com `is_current=true`.
    ///
    /// Rota: `GET /v1/auth/sessions`
    #[inline]
    pub fn list_sessions(&self) -> Call<ListSessionsResponse> {
        Call::json(&self.0, Method::GET, "/v1/auth/sessions", &[])
    }

    /// `POST /v1/auth/session/remember`: authenticated route.
    ///
    /// Saves the caller's session ("stay signed in"). A regular session expires
    /// after `session.ttl_seconds` without use (12 hours by default); a saved one
    /// expires after `session.remember_ttl_seconds` (30 days by default), and every
    /// request restarts that clock. The client calls this right after signing in,
    /// when the person asked to stay signed in on that device.
    ///
    /// Only the idle timeout changes: the token, `mfa_passed`, the organization and
    /// the membership stay as they were. Calling it again is harmless. Signing out
    /// or revoking the session ends it at once, saved or not.
    ///
    /// Rota: `POST /v1/auth/session/remember`
    #[inline]
    pub fn remember_session(&self) -> Call<RememberSessionResponse> {
        Call::json(&self.0, Method::POST, "/v1/auth/session/remember", &[])
    }

    /// `DELETE /v1/auth/sessions` - requer sessão autenticada.
    ///
    /// Revoga todas as sessões do usuário. Se `?keep_current=true`, preserva a
    /// sessão chamadora (logout de todos os outros dispositivos).
    ///
    /// Rota: `DELETE /v1/auth/sessions`
    #[inline]
    pub fn revoke_all_sessions(&self) -> ops::RevokeAllSessions {
        ops::RevokeAllSessions(Call::json(
            &self.0,
            Method::DELETE,
            "/v1/auth/sessions",
            &[],
        ))
    }

    /// `DELETE /v1/auth/sessions/{session_id}` - requer sessão autenticada.
    ///
    /// Revoga a sessão identificada por `session_id`. Tentar revogar a própria
    /// sessão retorna `400` - use `POST /v1/auth/logout` para isso. Revogar sessão
    /// inexistente ou expirada é idempotente.
    ///
    /// - `session_id`: Identificador opaco da sessão a revogar
    ///
    /// Rota: `DELETE /v1/auth/sessions/{session_id}`
    #[inline]
    pub fn revoke_session(&self, session_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/auth/sessions/{session_id}",
            &[&session_id],
        )
    }

    /// `POST /v1/auth/session/organization` - authenticated route.
    ///
    /// Changes the active organization of the caller's session, re-resolving the
    /// user's `member_id` in the target organization. Without this route the
    /// organization was pinned at login and the sidebar selector was decorative:
    /// the user could see one organization on screen while the API still
    /// authorized, wrote and filtered as a member of another.
    ///
    /// The switch preserves the session's remaining TTL - repeating it is not a way
    /// to keep a session alive past its expiry - and does not touch `mfa_passed`.
    ///
    /// Rota: `POST /v1/auth/session/organization`
    #[inline]
    pub fn switch_organization(
        &self,
        body: &SwitchOrganizationBody,
    ) -> Call<SwitchOrganizationResponse> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/auth/session/organization", &[]);
        call.set_json(body);
        call
    }
}
