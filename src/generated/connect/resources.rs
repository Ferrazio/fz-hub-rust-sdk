//! Rotas do módulo `connect`.
// Gerado por scripts/generate.ts. Não edite.

use super::ops;
use super::{
    ConnectConnectionDto, FinishConnectionBody, StartConnectionBody, StartConnectionDto,
    VerifyConnectionDto,
};
use crate::{Call, Ferrazio};
use reqwest::Method;

/// Rotas de `connect`. Acesso: `fz.connect()`.
#[derive(Debug, Clone)]
pub struct Connect(pub(crate) Ferrazio);

impl Connect {
    /// Desconecta: apaga os tokens e marca a conexão como `revoked`.
    ///
    /// Desconectar de novo devolve a mesma conexão, sem erro. Para voltar a usar
    /// a conta, alguém começa uma conexão nova.
    ///
    /// - `id`: Id da conexão
    ///
    /// Rota: `DELETE /v1/connect/connections/{id}`
    #[inline]
    pub fn disconnect(&self, id: &str) -> Call<ConnectConnectionDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/connect/connections/{id}",
            &[&id],
        )
    }

    /// Termina a conexão com o bilhete da volta.
    ///
    /// Troca o código pelo token, lê o titular e cria a conexão da organização
    /// (ou reconecta a mesma conta). Só a pessoa que começou, na mesma
    /// organização, gasta o bilhete, e uma vez só: a sessão de outra pessoa
    /// recebe o mesmo `404` do bilhete vencido.
    ///
    /// Rota: `POST /v1/connect/connections/finish`
    #[inline]
    pub fn finish_connection(&self, body: &FinishConnectionBody) -> Call<ConnectConnectionDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/connect/connections/finish", &[]);
        call.set_json(body);
        call
    }

    /// Lê uma conexão da organização.
    ///
    /// Devolve o estado, o provedor e a conta ligada, sem token nenhum. Conexão de
    /// outra organização, ou que não existe, responde 404.
    ///
    /// - `id`: Id da conexão
    ///
    /// Rota: `GET /v1/connect/connections/{id}`
    #[inline]
    pub fn get_connection(&self, id: &str) -> Call<ConnectConnectionDto> {
        Call::json(&self.0, Method::GET, "/v1/connect/connections/{id}", &[&id])
    }

    /// Lista as organizações do Azure DevOps do titular da conexão.
    ///
    /// Consulta o provedor na hora, com o token da conexão, e pagina pelo cursor.
    /// Conexão parada responde 412; provedor fora do ar ou lento, 503.
    ///
    /// - `id`: Id da conexão
    ///
    /// Rota: `GET /v1/connect/connections/{id}/ado/organizations`
    #[inline]
    pub fn list_ado_organizations(&self, id: &str) -> ops::ListAdoOrganizations {
        ops::ListAdoOrganizations(Call::json(
            &self.0,
            Method::GET,
            "/v1/connect/connections/{id}/ado/organizations",
            &[&id],
        ))
    }

    /// Lista os projetos de uma organização do Azure DevOps pela conexão.
    ///
    /// Consulta o provedor na hora, com o token da conexão, e pagina pelo cursor.
    ///
    /// - `id`: Id da conexão
    /// - `org`: Nome da organização do Azure DevOps
    ///
    /// Rota: `GET /v1/connect/connections/{id}/ado/organizations/{org}/projects`
    #[inline]
    pub fn list_ado_projects(&self, id: &str, org: &str) -> ops::ListAdoProjects {
        ops::ListAdoProjects(Call::json(
            &self.0,
            Method::GET,
            "/v1/connect/connections/{id}/ado/organizations/{org}/projects",
            &[&id, &org],
        ))
    }

    /// Lista as conexões da organização, da mais recente para a mais antiga.
    ///
    /// As desconectadas ficam de fora, a não ser com `include_revoked=true`.
    ///
    /// Rota: `GET /v1/connect/connections`
    #[inline]
    pub fn list_connections(&self) -> ops::ListConnections {
        ops::ListConnections(Call::json(
            &self.0,
            Method::GET,
            "/v1/connect/connections",
            &[],
        ))
    }

    /// A volta do provedor. **Sem sessão.**
    ///
    /// Quem chega aqui é o navegador vindo do Microsoft Entra. O destino do `303` vem da configuração do
    /// serviço: esta rota não é redirecionador aberto. Ela só guarda o código e
    /// entrega o bilhete; quem troca é `finish_connection`, com a sessão de
    /// quem começou.
    ///
    /// Rota: `GET /v1/connect/oauth/callback` (pública)
    #[inline]
    pub fn oauth_callback(&self) -> ops::OauthCallback {
        ops::OauthCallback(
            Call::raw(&self.0, Method::GET, "/v1/connect/oauth/callback", &[]).public(),
        )
    }

    /// Começa uma conexão com uma conta de fora.
    ///
    /// Devolve a URL do provedor (Microsoft Entra, para o Azure DevOps). A tela
    /// manda a pessoa para lá; o provedor volta ao callback público, que devolve
    /// a pessoa à página de retorno das contas conectadas com o bilhete. Só a pessoa, num login dela.
    ///
    /// Rota: `POST /v1/connect/connections/start`
    #[inline]
    pub fn start_connection(&self, body: &StartConnectionBody) -> Call<StartConnectionDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/connect/connections/start", &[]);
        call.set_json(body);
        call
    }

    /// Confere a conexão com o provedor.
    ///
    /// Renova o token se preciso e lê o perfil. Autorização perdida vira
    /// `reauth_required` (com `ok=false` e o código do problema). O provedor
    /// recusando o pedido (como um 403) responde `ok=false` com
    /// `problem=provider_refused` e a conexão continua `active`. Falha passageira
    /// não muda a conexão.
    ///
    /// - `id`: Id da conexão
    ///
    /// Rota: `POST /v1/connect/connections/{id}/verify`
    #[inline]
    pub fn verify_connection(&self, id: &str) -> Call<VerifyConnectionDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/connect/connections/{id}/verify",
            &[&id],
        )
    }
}
