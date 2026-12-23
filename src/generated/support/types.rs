//! Tipos do módulo `support`.
// Gerado por scripts/generate.ts. Não edite.

use crate::types::string_enum;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// O relato da IA em nome da pessoa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OnBehalfReportBody {
    /// O relato (até 8000 caracteres).
    pub body: String,
    /// Só `divergencia_documentacao`.
    pub category: String,
    /// Objeto JSON livre (até 4000 bytes serializado), como a rota e o campo
    /// divergentes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Map<String, Value>>,
    /// A organização (Snowflake, em string).
    pub organization_id: String,
    /// Assunto (até 200 caracteres).
    pub subject: String,
    /// A pessoa (Snowflake, em string).
    pub user_id: String,
}

impl OnBehalfReportBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        body: impl Into<String>,
        category: impl Into<String>,
        organization_id: impl Into<String>,
        subject: impl Into<String>,
        user_id: impl Into<String>,
    ) -> Self {
        Self {
            body: body.into(),
            category: category.into(),
            organization_id: organization_id.into(),
            subject: subject.into(),
            user_id: user_id.into(),
            metadata: None,
        }
    }

    /// Preenche `metadata`.
    #[must_use]
    #[inline]
    pub fn metadata(mut self, metadata: Map<String, Value>) -> Self {
        self.metadata = Some(metadata);
        self
    }
}

/// O chamado aberto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OnBehalfTicketDto {
    /// Número de exibição (`CH-1042`).
    pub number: String,
    /// `open`, `answered` ou `resolved`.
    pub status: SupportTicketStatus,
    /// Id do chamado (Snowflake, em string).
    pub ticket_id: String,
}

/// Corpo da resposta da pessoa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReplyBody {
    /// O texto (1 a 8000 caracteres).
    pub body: String,
}

impl ReplyBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(body: impl Into<String>) -> Self {
        Self { body: body.into() }
    }
}

string_enum! {
    /// Quem escreveu a mensagem do chamado: só documenta os valores, o fio é texto.
    pub enum SupportMessageAuthor {
        Customer = "customer",
        Team = "team",
    }
}

string_enum! {
    /// Situação do chamado: só documenta os valores, o fio é texto.
    pub enum SupportTicketStatus {
        Open = "open",
        Answered = "answered",
        Resolved = "resolved",
    }
}

/// Um chamado, como a pessoa o vê.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TicketDto {
    /// Id do chamado (snowflake como string).
    pub id: String,
    /// O código do incidente que abriu o chamado (o `trace_id`, 32 hexadecimais).
    pub incident_code: String,
    /// A conversa, da mais antiga para a mais recente. Vazia na listagem.
    pub messages: Vec<TicketMessageDto>,
    /// Número de exibição (`CH-1000`).
    pub number: String,
    /// Abertura (RFC 3339, UTC).
    pub opened_at: DateTime<Utc>,
    /// Resolução (RFC 3339, UTC); `null` enquanto não resolvido.
    pub resolved_at: Option<DateTime<Utc>>,
    /// `open` (a vez é da equipe), `answered` (a vez é da pessoa) ou
    /// `resolved`.
    pub status: SupportTicketStatus,
    /// Última mudança (RFC 3339, UTC).
    pub updated_at: DateTime<Utc>,
}

/// Uma mensagem da conversa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TicketMessageDto {
    /// `customer` (a pessoa) ou `team` (a equipe Ferrazio).
    pub author: SupportMessageAuthor,
    /// Nome de quem respondeu pela equipe; vazio nas mensagens da pessoa.
    pub author_name: String,
    /// O texto.
    pub body: String,
    /// Quando (RFC 3339, UTC).
    pub created_at: DateTime<Utc>,
    /// Id da mensagem (snowflake como string).
    pub id: String,
}

/// Página de chamados + cursor (envelope keyset).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TicketPageDto {
    /// Chamados desta página, do mais recente para o mais antigo.
    pub items: Vec<TicketDto>,
    /// Cursor **opaco** da próxima página (vazio = última).
    pub next_page_token: String,
}

impl crate::Page for TicketPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for TicketPageDto {
    type Item = TicketDto;
    fn into_items(self) -> Vec<TicketDto> {
        self.items
    }
}
