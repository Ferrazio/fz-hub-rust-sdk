//! Tipos do módulo `audit`.
// Gerado por scripts/generate.ts. Não edite.

use crate::types::string_enum;
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

string_enum! {
    /// Captura de acessos HTTP: só documenta os valores, o fio é texto.
    pub enum AuditAccessLogMode {
        All = "ALL",
        Mutations = "MUTATIONS",
        None = "NONE",
    }
}

string_enum! {
    /// Tipo de quem agiu: só documenta os valores, o fio é texto.
    pub enum AuditActorKind {
        User = "USER",
        ApiKey = "API_KEY",
        Service = "SERVICE",
        Webhook = "WEBHOOK",
        TokenBearer = "TOKEN_BEARER",
    }
}

string_enum! {
    /// Situação de um dia arquivado (a lista só traz o pronto): só documenta os valores, o fio é texto.
    pub enum AuditArchiveStatus {
        Done = "DONE",
    }
}

/// Catálogo do que pode entrar numa regra da política de captura.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AuditCaptureCatalogDto {
    /// Toda ação conhecida, inclusive as que nenhum tipo lista.
    pub actions: Vec<AuditCaptureCodeLabelDto>,
    /// Tipos de entidade com suas ações.
    pub kinds: Vec<AuditCaptureKindDto>,
    /// Módulos que agrupam os tipos.
    pub modules: Vec<AuditCaptureCodeLabelDto>,
}

/// Par código e rótulo (módulo ou ação) do catálogo de captura.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AuditCaptureCodeLabelDto {
    /// Código estável, o que vai na regra.
    pub code: String,
    /// Rótulo legível.
    pub label: String,
}

/// Tipo de entidade que a política de captura pode escolher.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AuditCaptureKindDto {
    /// Ações conhecidas do tipo. Vazio = o tipo é escolhido inteiro.
    pub actions: Vec<AuditCaptureCodeLabelDto>,
    /// O que o tipo grava, em uma ou duas frases.
    pub description: String,
    /// Tipo da entidade, o que vai na regra.
    pub entity_type: String,
    /// Rótulo legível.
    pub label: String,
    /// Código do módulo dono do tipo.
    pub module: String,
}

string_enum! {
    /// Modo da captura de alterações: só documenta os valores, o fio é texto.
    pub enum AuditCaptureMode {
        All = "ALL",
        Only = "ONLY",
        AllExcept = "ALL_EXCEPT",
    }
}

/// Política de captura da organização ativa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AuditCapturePolicy {
    /// `ALL`, `MUTATIONS` ou `NONE` (acessos HTTP).
    pub access_log: AuditAccessLogMode,
    /// Quem trocou por último: id do ator. Vazio na versão 0.
    pub changed_by_actor_id: String,
    /// Quem trocou por último: tipo do ator (`USER`). Vazio na versão 0.
    pub changed_by_actor_type: AuditPolicyAuthorKind,
    /// Desde quando a versão vale (RFC 3339). Vazio na versão 0.
    pub effective_from: String,
    /// `ALL`, `ONLY` ou `ALL_EXCEPT` (alterações de entidade).
    pub mode: AuditCaptureMode,
    /// Regras do modo (vazio em `ALL`).
    pub rules: Vec<AuditCaptureRule>,
    /// Versão em vigor. 0 = nunca trocada (grava tudo).
    pub version: i32,
}

/// Troca da política de captura.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AuditCapturePolicyUpdateBody {
    /// `ALL`, `MUTATIONS` ou `NONE`.
    pub access_log: AuditAccessLogMode,
    /// Versão que a tela leu (`version` do `GET`). Diferente da atual = `409`.
    pub expected_version: i32,
    /// `ALL`, `ONLY` ou `ALL_EXCEPT`.
    pub mode: AuditCaptureMode,
    /// Regras do modo. Ignoradas em `ALL`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rules: Option<Vec<AuditCaptureRule>>,
}

impl AuditCapturePolicyUpdateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        access_log: AuditAccessLogMode,
        expected_version: i32,
        mode: AuditCaptureMode,
    ) -> Self {
        Self {
            access_log,
            expected_version,
            mode,
            rules: None,
        }
    }

    /// Preenche `rules`.
    #[must_use]
    #[inline]
    pub fn rules(mut self, rules: impl IntoIterator<Item = impl Into<AuditCaptureRule>>) -> Self {
        self.rules = Some(rules.into_iter().map(Into::into).collect());
        self
    }
}

/// Uma regra da política: um tipo de entidade e, opcionalmente, ações dele.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AuditCaptureRule {
    /// Ações do tipo. Vazio = o tipo inteiro.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actions: Option<Vec<String>>,
    /// Tipo de entidade do catálogo (`GET /v1/audit/capture-catalog`).
    pub entity_type: String,
}

impl AuditCaptureRule {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(entity_type: impl Into<String>) -> Self {
        Self {
            entity_type: entity_type.into(),
            actions: None,
        }
    }

    /// Preenche `actions`.
    #[must_use]
    #[inline]
    pub fn actions(mut self, actions: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.actions = Some(actions.into_iter().map(Into::into).collect());
        self
    }
}

/// Resultado da verificação da cadeia de hashes de uma entidade.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AuditChainVerificationDto {
    /// Se inválida: id do primeiro evento cujo elo não bate. Vazio quando válida.
    pub broken_at_event_id: String,
    /// Motivo legível da quebra. Vazio quando válida.
    pub broken_reason: String,
    /// Quantos elos foram verificados.
    pub checked_count: i32,
    /// Quantos elos a retenção já expurgou do começo da cadeia.
    #[serde(with = "crate::wire::exact")]
    pub pruned_count: i64,
    /// `true` = a completude foi conferida contra uma cabeça com selo válido.
    pub sealed: bool,
    /// Quantos elos a cadeia já teve segundo a cabeça selada, contando os expurgados. Zero sem cabeça selada.
    #[serde(with = "crate::wire::exact")]
    pub total_count: i64,
    /// `true` = cadeia íntegra (todos os elos recomputados batem).
    pub valid: bool,
}

/// Dia da trilha já arquivado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AuditDailyArchiveDto {
    /// Quando o último arquivo do dia foi confirmado (RFC 3339).
    pub archived_at: DateTime<Utc>,
    /// Dia (`AAAA-MM-DD`) no fuso de `timezone`.
    pub day: NaiveDate,
    /// Quantos write-events o dia teve.
    #[serde(with = "crate::wire::exact")]
    pub event_count: i64,
    /// Partes do zip do dia (quase sempre uma).
    pub files: Vec<AuditDailyArchiveFileDto>,
    /// Quantos audits de requisição o dia teve.
    #[serde(with = "crate::wire::exact")]
    pub request_count: i64,
    /// `DONE`: a lista só traz arquivo pronto.
    pub status: AuditArchiveStatus,
}

/// Arquivo (zip) de um dia da trilha.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AuditDailyArchiveFileDto {
    /// Id do arquivo no Files.
    pub file_id: String,
    /// Nome do zip (`auditoria-AAAA-MM-DD-parte-N.zip`).
    pub name: String,
    /// SHA-256 do zip, em hex.
    pub sha256: String,
    /// Tamanho em bytes.
    #[serde(with = "crate::wire::exact")]
    pub size_bytes: i64,
}

/// Página de arquivos diários, com a retenção em vigor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AuditDailyArchivePageDto {
    /// Dias desta página, do mais novo para o mais antigo.
    pub items: Vec<AuditDailyArchiveDto>,
    /// Cursor da próxima página. Vazio = última página.
    pub next_page_token: String,
    /// Quantos dias inteiros a trilha fica no banco depois do dia corrente.
    pub retention_days: i32,
    /// Instante mais antigo que a busca ainda alcança (RFC 3339). `null` quando nada foi expurgado.
    pub searchable_from: Option<DateTime<Utc>>,
    /// Fuso dos dias e das horas dos arquivos (IANA).
    pub timezone: String,
}

impl crate::Page for AuditDailyArchivePageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for AuditDailyArchivePageDto {
    type Item = AuditDailyArchiveDto;
    fn into_items(self) -> Vec<AuditDailyArchiveDto> {
        self.items
    }
}

string_enum! {
    /// Quem trocou a política por último: só documenta os valores, o
    /// fio é texto. A troca só entra por sessão humana (`USER`); vazio na versão 0,
    /// que ninguém trocou.
    pub enum AuditPolicyAuthorKind {
        User = "USER",
        Empty = "",
    }
}

/// Audit de uma requisição HTTP.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AuditRequestDto {
    /// Id de quem fez a chamada.
    pub actor_id: String,
    /// `USER`, `API_KEY`, `SERVICE`, `WEBHOOK` ou `TOKEN_BEARER`.
    pub actor_type: AuditActorKind,
    /// Chave de API usada. Vazio em sessão humana.
    pub api_key_id: String,
    /// Canal da ação em nome da pessoa (`fia`, `mcp:<cliente>`). Vazio = a própria pessoa.
    pub channel: String,
    /// Liga aos write-events da mesma requisição.
    pub correlation_id: String,
    /// Id do registro.
    pub id: String,
    /// IP de origem.
    pub ip: String,
    /// Método HTTP.
    pub method: String,
    /// Instante da requisição (RFC 3339).
    pub occurred_at: DateTime<Utc>,
    /// Organização da requisição. Vazio = fato da conta (tenant).
    pub organization_id: String,
    /// Caminho chamado.
    pub path: String,
    /// Query string, com os valores sensíveis já mascarados.
    pub query: String,
    /// Id da requisição.
    pub request_id: String,
    /// Status HTTP da resposta.
    pub status_code: i32,
    /// User-Agent do cliente.
    pub user_agent: String,
}

/// Página de audits de requisição.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AuditRequestPageDto {
    /// Audits desta página.
    pub items: Vec<AuditRequestDto>,
    /// Cursor da próxima página. Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for AuditRequestPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for AuditRequestPageDto {
    type Item = AuditRequestDto;
    fn into_items(self) -> Vec<AuditRequestDto> {
        self.items
    }
}

/// Por quanto tempo a trilha da organização ativa fica no banco.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AuditRetentionPolicy {
    /// Quando foi trocada por último (RFC 3339). `null` na versão 0.
    pub changed_at: Option<DateTime<Utc>>,
    /// Quem trocou por último: id do ator. Vazio na versão 0.
    pub changed_by_actor_id: String,
    /// Quem trocou por último: tipo do ator (`USER`). Vazio na versão 0.
    pub changed_by_actor_type: AuditPolicyAuthorKind,
    /// Alterações no banco além dos dias incluídos (medidas, ainda não cobradas).
    #[serde(with = "crate::wire::exact")]
    pub events_beyond_included: i64,
    /// Dias incluídos no plano (o padrão e o mínimo).
    pub included_days: i32,
    /// O máximo que dá para escolher.
    pub max_days: i32,
    /// Acessos no banco além dos dias incluídos (medidos, ainda não cobrados).
    #[serde(with = "crate::wire::exact")]
    pub requests_beyond_included: i64,
    /// Dias inteiros que a trilha fica no banco depois do dia corrente.
    pub retention_days: i32,
    /// Instante mais antigo que a busca ainda alcança (RFC 3339). `null` quando nada foi expurgado.
    pub searchable_from: Option<DateTime<Utc>>,
    /// Versão em vigor. 0 = nunca trocada (o padrão).
    pub version: i32,
}

/// Troca da retenção no banco.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AuditRetentionPolicyUpdateBody {
    /// Versão que a tela leu (`version` do `GET`). Diferente da atual = `409`.
    pub expected_version: i32,
    /// Dias inteiros, de `included_days` a `max_days`.
    pub retention_days: i32,
}

impl AuditRetentionPolicyUpdateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(expected_version: i32, retention_days: i32) -> Self {
        Self {
            expected_version,
            retention_days,
        }
    }
}

/// Write-event da trilha, com os elos da cadeia de hashes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AuditWriteEventDto {
    /// `CREATED`, `UPDATED`, `DELETED` ou outra ação do catálogo.
    pub action: String,
    /// Id de quem fez a alteração.
    pub actor_id: String,
    /// `USER`, `API_KEY`, `SERVICE`, `WEBHOOK` ou `TOKEN_BEARER`.
    pub actor_type: AuditActorKind,
    /// Diff da alteração. `null` quando o evento não traz diff legível.
    pub changes: Option<Map<String, Value>>,
    /// Canal da ação em nome da pessoa (`fia`, `mcp:<cliente>`). Vazio = a própria pessoa.
    pub channel: String,
    /// Liga ao audit da requisição.
    pub correlation_id: String,
    /// Id da entidade alterada.
    pub entity_id: String,
    /// Tipo da entidade alterada.
    pub entity_type: String,
    /// Elo desta linha (hex).
    pub hash: String,
    /// Id do evento.
    pub id: String,
    /// Instante do evento (RFC 3339).
    pub occurred_at: DateTime<Utc>,
    /// Organização do evento.
    pub organization_id: String,
    /// Elo anterior da mesma entidade (hex). Vazio = âncora da cadeia.
    pub previous_hash: String,
    /// Id da requisição que gerou o evento.
    pub request_id: String,
}

/// Página de write-events.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AuditWriteEventPageDto {
    /// Eventos desta página.
    pub items: Vec<AuditWriteEventDto>,
    /// Cursor da próxima página. Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for AuditWriteEventPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for AuditWriteEventPageDto {
    type Item = AuditWriteEventDto;
    fn into_items(self) -> Vec<AuditWriteEventDto> {
        self.items
    }
}
