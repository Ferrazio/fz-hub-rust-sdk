//! Rotas do módulo `mcp`.
// Gerado por scripts/generate.ts. Não edite.

use super::ops;
use super::{AiGuideExecutePlanBody, McpPlanDto, ProtectedResourceDto};
use crate::{Call, Ferrazio};
use reqwest::Method;
use serde_json::{Map, Value};

/// Rotas de `mcp`. Acesso: `fz.mcp()`.
#[derive(Debug, Clone)]
pub struct Mcp(pub(crate) Ferrazio);

impl Mcp {
    /// `POST /v1/mcp/plans/{id}/execute` - roda os passos aprovados.
    ///
    /// A prova vem de `POST /v1/auth/plan-proofs`, com o código do autenticador
    /// quando o plano exige. Um passo por vez, parando no primeiro erro; o que
    /// ficou sem resposta certa vira `unknown` e não é repetido. A execução segue
    /// mesmo que a tela feche.
    ///
    /// - `id`: Id do plano
    ///
    /// Rota: `POST /v1/mcp/plans/{id}/execute`
    #[inline]
    pub fn execute_plan(&self, id: &str, body: &AiGuideExecutePlanBody) -> Call<McpPlanDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/mcp/plans/{id}/execute", &[&id]);
        call.set_json(body);
        call
    }

    /// `GET /v1/mcp/plans/{id}` - o plano proposto por uma I.A. de fora.
    ///
    /// Só a pessoa em nome de quem ela agiu enxerga, na organização da conexão.
    ///
    /// - `id`: Id do plano
    ///
    /// Rota: `GET /v1/mcp/plans/{id}`
    #[inline]
    pub fn get_plan(&self, id: &str) -> Call<McpPlanDto> {
        Call::json(&self.0, Method::GET, "/v1/mcp/plans/{id}", &[&id])
    }

    /// `POST /mcp` - o servidor MCP da plataforma (Streamable HTTP, sem sessão).
    ///
    /// Uma I.A. de fora busca, consulta e age em nome da pessoa que a conectou. O
    /// que o mapa de risco põe nos níveis 3 e 4 volta como link: a pessoa aprova na
    /// Ferrazio.
    ///
    /// Rota: `POST /mcp`
    #[inline]
    pub fn handle(&self, body: &Map<String, Value>) -> ops::Handle {
        let mut call = Call::json_or_empty(&self.0, Method::POST, "/mcp", &[]);
        call.set_json(body);
        ops::Handle(call)
    }

    /// `POST /v1/mcp/plans/{id}/opened` - registra que a pessoa abriu o plano.
    ///
    /// Vale para a tela "Ver plano de alterações". Repetir não registra de novo.
    ///
    /// - `id`: Id do plano
    ///
    /// Rota: `POST /v1/mcp/plans/{id}/opened`
    #[inline]
    pub fn open_plan(&self, id: &str) -> Call<()> {
        Call::empty(&self.0, Method::POST, "/v1/mcp/plans/{id}/opened", &[&id])
    }

    /// `POST /v1/mcp/plans/{id}/refuse` - recusa o que falta do plano.
    ///
    /// O passo que já rodou não se desfaz. Plano recusado não volta a valer.
    ///
    /// - `id`: Id do plano
    ///
    /// Rota: `POST /v1/mcp/plans/{id}/refuse`
    #[inline]
    pub fn refuse_plan(&self, id: &str) -> Call<McpPlanDto> {
        Call::json(&self.0, Method::POST, "/v1/mcp/plans/{id}/refuse", &[&id])
    }

    /// Metadados do servidor MCP.
    ///
    /// Diz onde pedir o token e quais escopos existem (RFC 9728). É o endereço
    /// citado no `WWW-Authenticate` da recusa de `/mcp`.
    ///
    /// Rota: `GET /.well-known/oauth-protected-resource/mcp` (pública)
    #[inline]
    pub fn resource_metadata(&self) -> Call<ProtectedResourceDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/.well-known/oauth-protected-resource/mcp",
            &[],
        )
        .public()
    }

    /// Metadados do servidor MCP, na raiz.
    ///
    /// O mesmo documento de `/.well-known/oauth-protected-resource/mcp`, para o
    /// cliente que não segue o caminho do recurso.
    ///
    /// Rota: `GET /.well-known/oauth-protected-resource` (pública)
    #[inline]
    pub fn root_resource_metadata(&self) -> Call<ProtectedResourceDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/.well-known/oauth-protected-resource",
            &[],
        )
        .public()
    }
}
