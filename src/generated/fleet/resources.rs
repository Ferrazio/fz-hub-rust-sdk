//! Rotas do módulo `fleet`.
// Gerado por scripts/generate.ts. Não edite.

use super::ops;
use super::{FleetHandshakeAcceptDto, FleetJoinAcceptDto, RunnerAgentDto, RunnerHostDto};
use crate::{Call, Ferrazio, RawResponse, Upload};
use reqwest::Method;

/// Rotas de `fleet`. Acesso: `fz.fleet()`.
#[derive(Debug, Clone)]
pub struct Fleet(pub(crate) Ferrazio);

impl Fleet {
    /// `POST /v1/fleet/agent/call` - repasse de um método da fila do domínio.
    ///
    /// A frota só deixa passar os métodos do tipo do agente e decodifica o
    /// conteúdo binário antes de repassar.
    ///
    /// Rota: `POST /v1/fleet/agent/call` (pública)
    #[inline]
    pub fn call(&self, content: impl Into<Upload>, x_fz_session: &str) -> Call<RawResponse> {
        let mut call = Call::raw(&self.0, Method::POST, "/v1/fleet/agent/call", &[]).public();
        call.set_upload(content.into());
        call.set_header("x-fz-session", x_fz_session);
        call
    }

    /// `POST /v1/fleet/agent/handshake` - o agente abre a sessão cifrada.
    ///
    /// Sem sessão (é o que a cria). Autenticação mútua pelas chaves do servidor
    /// e da frota.
    ///
    /// Rota: `POST /v1/fleet/agent/handshake` (pública)
    #[inline]
    pub fn handshake(&self, body: &str) -> Call<FleetHandshakeAcceptDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/fleet/agent/handshake", &[]).public();
        call.set_json(body);
        call
    }

    /// `POST /v1/fleet/join` - um servidor entra na frota com um convite de uso único.
    ///
    /// Sem sessão.
    ///
    /// Rota: `POST /v1/fleet/join` (pública)
    #[inline]
    pub fn join(&self, body: &str) -> Call<FleetJoinAcceptDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/fleet/join", &[]).public();
        call.set_json(body);
        call
    }

    /// Lista os servidores da empresa da organização.
    ///
    /// Cada servidor vem com os agentes vivos (versão, último sinal, se está
    /// ocupado); na primeira página vêm também os que o suporte preparou e ainda
    /// não entraram, sem o convite.
    ///
    /// Rota: `GET /v1/fleet/runners`
    #[inline]
    pub fn list_fleet_runners(&self) -> ops::ListFleetRunners {
        ops::ListFleetRunners(Call::json(&self.0, Method::GET, "/v1/fleet/runners", &[]))
    }

    /// `POST /v1/fleet/agent/pending` - o semáforo: "tem trabalho aí?".
    ///
    /// Rota: `POST /v1/fleet/agent/pending` (pública)
    #[inline]
    pub fn pending(&self, content: impl Into<Upload>, x_fz_session: &str) -> Call<RawResponse> {
        let mut call = Call::raw(&self.0, Method::POST, "/v1/fleet/agent/pending", &[]).public();
        call.set_upload(content.into());
        call.set_header("x-fz-session", x_fz_session);
        call
    }

    /// Revoga um servidor da empresa.
    ///
    /// As sessões dele param na próxima chamada e os agentes saem junto. Para
    /// voltar, o suporte instala de novo com outro convite.
    ///
    /// - `id`: Id do servidor
    ///
    /// Rota: `POST /v1/fleet/runners/{id}/revoke`
    #[inline]
    pub fn revoke_fleet_runner(&self, id: &str) -> Call<RunnerHostDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/fleet/runners/{id}/revoke",
            &[&id],
        )
    }

    /// Revoga um agente de servidor da empresa.
    ///
    /// A sessão dele para na próxima pergunta, e a máquina apaga a unit no
    /// próximo `sync`. A execução que ele tinha em mãos volta para a fila quando
    /// o arrendamento vence.
    ///
    /// - `id`: Id do agente
    ///
    /// Rota: `POST /v1/fleet/runners/agents/{id}/revoke`
    #[inline]
    pub fn revoke_fleet_runner_agent(&self, id: &str) -> Call<RunnerAgentDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/fleet/runners/agents/{id}/revoke",
            &[&id],
        )
    }
}
