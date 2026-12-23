//! Tipos do módulo `fleet`.
// Gerado por scripts/generate.ts. Não edite.

use crate::generated::shared::FleetConnectionEngine;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Resposta de `POST /v1/fleet/agent/handshake`, como o `fleet` a escreve.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FleetHandshakeAcceptDto {
    /// Pública X25519 efêmera da frota (base64url).
    pub eph: String,
    /// Fim da sessão, segundos Unix.
    #[serde(with = "crate::wire::exact")]
    pub expires_at: i64,
    /// Id da sessão, que vai no cabeçalho `X-Fz-Session` de cada chamada (base64url).
    pub session_id: String,
    /// Assinatura Ed25519 da frota sobre o transcrito (base64url).
    pub sig: String,
}

/// Resposta de `POST /v1/fleet/join`, como o `fleet` a escreve.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FleetJoinAcceptDto {
    /// Id, nome e camada do servidor, assinados pela frota e cifrados para a efêmera do agente (base64url).
    pub ct: String,
}

/// Servidor que o suporte preparou e ainda não entrou.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PendingRunnerDto {
    /// Os agentes que ele recebe ao entrar.
    pub agents: Vec<RunnerAgentDto>,
    /// Quando o suporte preparou (RFC 3339, UTC).
    pub created_at: DateTime<Utc>,
    /// Servidor dedicado, preparado pela Ferrazio.
    pub dedicated: bool,
    /// Validade do convite (RFC 3339, UTC): depois disso o suporte gera outro.
    pub expires_at: DateTime<Utc>,
    /// Nome que o servidor terá.
    pub name: String,
}

/// Um agente de servidor da empresa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RunnerAgentDto {
    /// Desde quando está com uma execução em mãos (RFC 3339, UTC); ausente
    /// parado.
    pub busy_since: Option<DateTime<Utc>>,
    /// Teto de CPU em milésimos de núcleo (1500 = 1,5 núcleo).
    pub cpu_milli: i32,
    /// Criação, pelo suporte (RFC 3339, UTC).
    pub created_at: DateTime<Utc>,
    /// Id do agente (snowflake como string).
    pub id: String,
    /// Tipos que ele executa (só `etl` por enquanto).
    pub kinds: Vec<String>,
    /// Último sinal (RFC 3339, UTC); ausente enquanto nunca falou.
    pub last_seen_at: Option<DateTime<Utc>>,
    /// Nome, único entre os agentes vivos da organização.
    pub name: String,
    /// Abaixo da versão mínima: não pega trabalho até o `update`.
    pub outdated: bool,
    /// Teto de RAM em MiB.
    pub ram_mib: i32,
    /// Versão que o agente anunciou; vazia enquanto nunca falou.
    pub version: String,
}

/// Uma conexão de banco de dados que o servidor anunciou: o
/// nome e o tipo, nunca o endereço.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RunnerConnectionDto {
    /// Último anúncio (RFC 3339, UTC).
    pub announced_at: DateTime<Utc>,
    /// Campo `engine`.
    pub engine: FleetConnectionEngine,
    /// Nome que o desenho cita (`erp`, `crm-leitura`).
    pub name: String,
}

/// Um servidor da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RunnerHostDto {
    /// Os agentes vivos, por nome.
    pub agents: Vec<RunnerAgentDto>,
    /// As conexões de banco de dados que ele anunciou, por nome.
    pub connections: Vec<RunnerConnectionDto>,
    /// Entrada (RFC 3339, UTC).
    pub created_at: DateTime<Utc>,
    /// Servidor dedicado: roda na Ferrazio, por contrato. Daqui só
    /// se vê; quem encerra é o suporte.
    pub dedicated: bool,
    /// Começo da impressão digital da chave, para conferir com o que aparece na máquina.
    pub fingerprint: String,
    /// Id do servidor (snowflake como string).
    pub id: String,
    /// Último handshake (RFC 3339, UTC); ausente enquanto não houve.
    pub last_seen_at: Option<DateTime<Utc>>,
    /// Nome.
    pub name: String,
    /// Revogação (RFC 3339, UTC); ausente enquanto vale.
    pub revoked_at: Option<DateTime<Utc>>,
    /// Versão do último agente que falou em nome dele.
    pub version: String,
}

/// Página dos servidores da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RunnerPageDto {
    /// Os servidores, do mais novo para o mais antigo (inclusive revogados).
    pub items: Vec<RunnerHostDto>,
    /// Cursor da próxima página; vazio na última.
    pub next_page_token: String,
    /// Só na primeira página: os que ainda não entraram.
    pub pending: Vec<PendingRunnerDto>,
}

impl crate::Page for RunnerPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for RunnerPageDto {
    type Item = RunnerHostDto;
    fn into_items(self) -> Vec<RunnerHostDto> {
        self.items
    }
}
