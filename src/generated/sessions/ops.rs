//! Chamadas com parâmetros opcionais do módulo `sessions`.
// Gerado por scripts/generate.ts. Não edite.

use super::RevokeAllSessionsResponse;
use crate::call::operation;

operation! {
    /// Chamada de `sessions().revoke_all_sessions`.
    RevokeAllSessions -> RevokeAllSessionsResponse
}
impl RevokeAllSessions {
    /// Se true, preserva a sessão chamadora
    #[inline]
    pub fn keep_current(mut self, keep_current: bool) -> Self {
        self.0.set_query("keep_current", &keep_current);
        self
    }
}
