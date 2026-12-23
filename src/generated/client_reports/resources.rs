//! Rotas do módulo `clientReports`.
// Gerado por scripts/generate.ts. Não edite.

use super::ClientReportsBody;
use crate::{Call, Ferrazio};
use reqwest::Method;

/// Rotas de `client_reports`. Acesso: `fz.client_reports()`.
#[derive(Debug, Clone)]
pub struct ClientReports(pub(crate) Ferrazio);

impl ClientReports {
    /// Recebe um lote de relatórios de falha do app nativo.
    ///
    /// O app conta as falhas que viu. **Sem sessão e sem
    /// cookie.** Nada é gravado.
    ///
    /// Rota: `POST /v1/client-reports` (pública)
    #[inline]
    pub fn submit_client_reports(&self, body: &ClientReportsBody) -> Call<()> {
        let mut call = Call::empty(&self.0, Method::POST, "/v1/client-reports", &[]).public();
        call.set_json(body);
        call
    }
}
