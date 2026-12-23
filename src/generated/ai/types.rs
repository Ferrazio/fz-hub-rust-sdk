//! Tipos do módulo `ai`.
// Gerado por scripts/generate.ts. Não edite.

use crate::generated::shared::{
    Agent, AgentConsumerKind, AiGuidePlanNeeds, AiGuidePlanStatus, AiGuidePlanStep,
    AiModelOptionDto,
};
use crate::types::{Nullable, string_enum};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// O agente criado a partir de um modelo e o que ainda falta na organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentCreatedFromTemplate {
    /// O agente: um rascunho normal, PAUSADO e sem conexão, editável como
    /// qualquer outro.
    pub agent: Agent,
    /// Os requisitos do modelo conferidos na organização. O que falta não
    /// barrou a criação.
    pub requirements: Vec<AgentTemplateRequirement>,
}

/// Quem está autorizado a usar o agente. Nunca se apaga: revogar grava quando,
/// quem, por onde e o motivo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentGrant {
    /// O agente.
    pub agent_id: String,
    /// ID do consumidor.
    pub consumer_id: String,
    /// O tipo de consumidor (hoje, só `social_connection`).
    pub consumer_kind: AgentConsumerKind,
    /// Quando autorizou (RFC 3339, UTC).
    pub granted_at: String,
    /// Quem autorizou; `null` quando veio da migração.
    pub granted_by_member_id: Option<String>,
    /// `central`, `link`, `migration` ou `lazy`.
    pub granted_via: String,
    /// ID da autorização (Snowflake).
    pub id: String,
    /// O motivo, quando dado.
    pub revoke_reason: Option<String>,
    /// `true` = revogada; o agente não atende mais este consumidor.
    pub revoked: bool,
    /// Quando revogou.
    pub revoked_at: Option<String>,
    /// Quem revogou.
    pub revoked_by_member_id: Option<String>,
    /// `central`, `link` ou `agent_deleted`.
    pub revoked_via: Option<String>,
}

/// O corpo de `POST /v1/ai/agents/{id}/grants`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentGrantBody {
    /// O consumidor (a conexão do Social, Snowflake).
    pub consumer_id: String,
    /// O tipo do consumidor.
    pub consumer_kind: AgentConsumerKind,
}

impl AgentGrantBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(consumer_id: impl Into<String>, consumer_kind: AgentConsumerKind) -> Self {
        Self {
            consumer_id: consumer_id.into(),
            consumer_kind,
        }
    }
}

/// Página de autorizações.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentGrantsPage {
    /// As autorizações do agente.
    pub items: Vec<AgentGrant>,
    /// Cursor opaco da página seguinte. Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for AgentGrantsPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for AgentGrantsPage {
    type Item = AgentGrant;
    fn into_items(self) -> Vec<AgentGrant> {
        self.items
    }
}

/// Um modelo pronto de agente, com o que ele pede e como a organização está.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentTemplate {
    /// O nome que o agente recebe ao ser criado (a empresa edita depois).
    pub agent_name: String,
    /// O agente nasce com o Catálogo como fonte.
    pub catalog_enabled: bool,
    /// A apresentação já com o nome desta empresa; `null` sem nome (vale a
    /// padrão do agente).
    pub greeting: Option<String>,
    /// `support`, `sales`, `technical`, `reception` ou `scheduling`.
    pub id: String,
    /// As instruções que o agente recebe.
    pub instructions: String,
    /// O nome do modelo para a tela.
    pub label: String,
    /// O tom de voz que o agente recebe.
    pub persona: String,
    /// O que o modelo pede, já conferido na organização.
    pub requirements: Vec<AgentTemplateRequirement>,
    /// Atribuição sugerida: `per_conversation`, `portfolio`,
    /// `window_24h` ou `window_end_of_day`. Só sugestão, não é aplicada.
    pub suggested_assignment: String,
    /// O nome da atribuição sugerida, para a tela.
    pub suggested_assignment_label: String,
    /// Para que serve, numa frase.
    pub summary: String,
    /// Os gatilhos de passagem para humano.
    pub triggers: Vec<AgentTemplateTrigger>,
    /// A versão do modelo; o agente criado guarda a dele.
    pub version: i32,
}

/// Os modelos prontos de agente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentTemplateList {
    /// Os cinco modelos, na ordem da tela.
    pub items: Vec<AgentTemplate>,
}

/// Um requisito do modelo, conferido na organização de quem chama.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentTemplateRequirement {
    /// `true` = o modelo precisa disso para atender bem; `false` =
    /// recomendado. Nenhum dos dois barra a criação.
    pub blocking: bool,
    /// `company_name`, `business_hours`, `faq_or_document`,
    /// `catalog_product`, `payment_method`, `knowledge_document`,
    /// `routing_topics`, `service_with_duration` ou `calendar_linked`.
    pub code: String,
    /// O que é pedido, para a tela.
    pub label: String,
    /// `met`, `missing`, `after_creation`, `not_supported` ou `unverified`.
    pub state: AgentTemplateRequirementState,
}

string_enum! {
    /// Como um requisito do modelo está na organização.
    pub enum AgentTemplateRequirementState {
        Met = "met",
        Missing = "missing",
        AfterCreation = "after_creation",
        NotSupported = "not_supported",
        Unverified = "unverified",
    }
}

/// Um gatilho de passagem para humano que o modelo usa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentTemplateTrigger {
    /// O gatilho: `customer_asked_human`, `sensitive_topic:complaint`,
    /// `out_of_catalog`...
    pub code: String,
    /// O motivo gravado quando passa (os códigos de `handoff_kind`); `null`
    /// no pendente.
    pub handoff_kind: Option<String>,
    /// O nome do gatilho para a tela.
    pub label: String,
    /// `always`, `configured`, `model` ou `pending`.
    pub mode: AgentTemplateTriggerMode,
    /// O que falta para o gatilho ter detector próprio; `null` quando já
    /// funciona por inteiro.
    pub pending: Option<String>,
}

string_enum! {
    /// Como um gatilho de passagem para humano funciona hoje.
    pub enum AgentTemplateTriggerMode {
        Always = "always",
        Configured = "configured",
        Model = "model",
        Pending = "pending",
    }
}

/// Um aumento do teto só até o fechamento do ciclo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiCapBoost {
    /// O valor vivo do aumento, em reais.
    pub amount_brl: String,
    /// O aumento.
    pub boost_id: String,
    /// Cancelado: valor 0, sem mudança possível.
    pub cancelled: bool,
    /// `AAAA-MM-DD`: o fechamento do ciclo, quando o aumento acaba. `null`
    /// quando não se sabe.
    pub closes_on: Option<String>,
    /// Quando nasceu (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Quem criou.
    pub created_by_member_id: String,
    /// `AAAA-MM-DD`: o início do ciclo em que o aumento vale.
    pub cycle_start: String,
    /// O teto efetivo do alvo agora: o de sempre + os aumentos vivos do
    /// ciclo. `null` = sem teto.
    pub effective_cap_brl: Option<String>,
    /// O membro. `null` = o teto da organização.
    pub member_id: Option<String>,
    /// `chat` ou `guide`.
    pub surface: String,
    /// Quando a versão viva foi gravada (RFC 3339).
    pub updated_at: DateTime<Utc>,
    /// Quem gravou a versão viva.
    pub updated_by_member_id: String,
    /// A versão viva (cada mudança grava a seguinte, com o antes e o depois).
    pub version: i32,
}

/// O corpo do `POST.../caps/boosts`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiCapBoostCreateBody {
    /// Quanto somar ao teto só até o fechamento do ciclo, em reais (maior
    /// que 0, até 1000000).
    pub amount_brl: String,
    /// O membro cujo teto aumenta. `null` ou ausente = o teto da organização.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub member_id: Nullable<String>,
}

impl AiCapBoostCreateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(amount_brl: impl Into<String>) -> Self {
        Self {
            amount_brl: amount_brl.into(),
            member_id: Nullable::Absent,
        }
    }

    /// Preenche `member_id`.
    #[must_use]
    #[inline]
    pub fn member_id(mut self, member_id: impl Into<Nullable<String>>) -> Self {
        self.member_id = member_id.into();
        self
    }
}

/// Os aumentos do ciclo aberto, os cancelados inclusive.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiCapBoostList {
    /// Do mais novo ao mais antigo.
    pub items: Vec<AiCapBoost>,
}

/// O corpo do `PATCH.../caps/boosts/{id}`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiCapBoostUpdateBody {
    /// O valor novo do aumento, em reais. `"0"` vale: o aumento fica
    /// reduzido a zero. O gasto nunca muda.
    pub amount_brl: String,
}

impl AiCapBoostUpdateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(amount_brl: impl Into<String>) -> Self {
        Self {
            amount_brl: amount_brl.into(),
        }
    }
}

/// O corpo do anexo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiChatAttachBody {
    /// O arquivo em base64 padrão (RFC 4648, com padding). Até 10 MiB
    /// depois de decodificado.
    pub content_base64: String,
    /// Nome do arquivo, COM extensão (`.txt`, `.md`, `.pdf`, `.docx`,
    /// `.pptx`, `.png`, `.jpg`, `.webp`): é pela extensão que o serviço lê.
    pub name: String,
}

impl AiChatAttachBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(content_base64: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            content_base64: content_base64.into(),
            name: name.into(),
        }
    }
}

/// Um anexo da conversa: o texto lido entra no contexto das respostas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiChatAttachment {
    /// Id do anexo (snowflake em texto).
    pub attachment_id: String,
    /// Caracteres do texto lido que entram no contexto.
    pub chars: i32,
    /// A conversa.
    pub conversation_id: String,
    /// Quando foi anexado (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// `text`, `markdown`, `pdf`, `docx`, `pptx` ou `image`.
    pub kind: AiChatAttachmentKind,
    /// O nome do arquivo.
    pub name: String,
    /// Tamanho do arquivo, em bytes.
    #[serde(with = "crate::wire::exact")]
    pub size_bytes: i64,
    /// O texto lido passou do teto e foi cortado.
    pub truncated: bool,
}

string_enum! {
    /// O tipo do anexo, lido pelo conteúdo.
    pub enum AiChatAttachmentKind {
        Text = "text",
        Markdown = "markdown",
        Pdf = "pdf",
        Docx = "docx",
        Pptx = "pptx",
        Image = "image",
    }
}

/// Uma conversa (sem as mensagens).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiChatConversation {
    /// Arquivada.
    pub archived: bool,
    /// Id da conversa (snowflake em texto).
    pub conversation_id: String,
    /// Criação (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// A última mensagem (RFC 3339). `null` = conversa vazia.
    pub last_message_at: Option<DateTime<Utc>>,
    /// Quantas mensagens a conversa tem.
    pub message_count: i32,
    /// O modo.
    pub mode: AiChatMode,
    /// O modelo fixado. `null` = a cadeia da organização.
    pub model_id: Option<String>,
    /// O título.
    pub title: String,
    /// O título ainda é o automático (troca depois da primeira resposta).
    pub title_auto: bool,
    /// Última alteração (RFC 3339).
    pub updated_at: DateTime<Utc>,
}

/// A conversa com os anexos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiChatConversationDetail {
    /// Os anexos, do mais antigo ao mais novo.
    pub attachments: Vec<AiChatAttachment>,
    /// A conversa.
    pub conversation: AiChatConversation,
}

/// Página de conversas, da mais recente para a mais antiga.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiChatConversationsPage {
    /// As conversas do membro.
    pub items: Vec<AiChatConversation>,
    /// Cursor opaco da página seguinte. Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for AiChatConversationsPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for AiChatConversationsPage {
    type Item = AiChatConversation;
    fn into_items(self) -> Vec<AiChatConversation> {
        self.items
    }
}

/// O corpo do `POST /v1/ai/chat/conversations`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct AiChatCreateConversationBody {
    /// O modo. Ausente = `chat`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<AiChatMode>,
    /// O modelo fixado na conversa (de `GET /v1/ai/chat/models`). Ausente =
    /// a cadeia da organização.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub model_id: Nullable<String>,
    /// O título. Ausente ou vazio = "Nova conversa", trocado pelo título
    /// automático depois da primeira resposta.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub title: Nullable<String>,
}

impl AiChatCreateConversationBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            mode: None,
            model_id: Nullable::Absent,
            title: Nullable::Absent,
        }
    }

    /// Preenche `mode`.
    #[must_use]
    #[inline]
    pub fn mode(mut self, mode: AiChatMode) -> Self {
        self.mode = Some(mode);
        self
    }

    /// Preenche `model_id`.
    #[must_use]
    #[inline]
    pub fn model_id(mut self, model_id: impl Into<Nullable<String>>) -> Self {
        self.model_id = model_id.into();
        self
    }

    /// Preenche `title`.
    #[must_use]
    #[inline]
    pub fn title(mut self, title: impl Into<Nullable<String>>) -> Self {
        self.title = title.into();
        self
    }
}

/// Os tetos do mês do chat.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiChatLimits {
    /// Os avisos do teto da organização (% do teto efetivo; o de 100% sai
    /// sempre e não entra aqui). Sem configuração, `[80]`.
    pub alerts: Vec<i32>,
    /// Os avisos de cada membro sem lista própria.
    pub member_default_alerts: Vec<i32>,
    /// Teto mensal padrão de cada membro em reais. `null` = sem teto.
    pub member_default_cap_brl: Option<String>,
    /// Teto mensal da organização em reais. `null` = sem teto.
    pub org_monthly_cap_brl: Option<String>,
}

/// O corpo do `PUT /v1/ai/chat/limits`: substitui os dois tetos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct AiChatLimitsBody {
    /// Os avisos do teto da organização, em % do teto efetivo (o de sempre + o
    /// aumento do ciclo): de 60 a 99, até 5, sem repetir. O de 100% sai
    /// sempre e não entra aqui. Ausente = mantém; `[]` = só o de 100%.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub alerts: Nullable<Vec<i32>>,
    /// Os avisos do teto de cada membro sem lista própria, em % do teto efetivo (o de sempre + o
    /// aumento do ciclo): de 60 a 99, até 5, sem repetir. O de 100% sai
    /// sempre e não entra aqui. Ausente = mantém; `[]` = só o de 100%.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub member_default_alerts: Nullable<Vec<i32>>,
    /// Teto mensal padrão de cada membro em reais. `null` ou ausente = sem
    /// teto.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub member_default_cap_brl: Nullable<String>,
    /// Teto mensal da organização em reais (`"500.00"`). `null` ou ausente =
    /// sem teto.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub org_monthly_cap_brl: Nullable<String>,
    /// `true` volta a lista de avisos da organização ao padrão de fábrica (80%), apagando a lista
    /// gravada. Ignora o campo da lista.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reset_alerts: Option<bool>,
    /// `true` volta a lista padrão de avisos dos membros ao padrão de fábrica (80%), apagando a lista
    /// gravada. Ignora o campo da lista.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reset_member_default_alerts: Option<bool>,
}

impl AiChatLimitsBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            alerts: Nullable::Absent,
            member_default_alerts: Nullable::Absent,
            member_default_cap_brl: Nullable::Absent,
            org_monthly_cap_brl: Nullable::Absent,
            reset_alerts: None,
            reset_member_default_alerts: None,
        }
    }

    /// Preenche `alerts`.
    #[must_use]
    #[inline]
    pub fn alerts(mut self, alerts: impl Into<Nullable<Vec<i32>>>) -> Self {
        self.alerts = alerts.into();
        self
    }

    /// Preenche `member_default_alerts`.
    #[must_use]
    #[inline]
    pub fn member_default_alerts(
        mut self,
        member_default_alerts: impl Into<Nullable<Vec<i32>>>,
    ) -> Self {
        self.member_default_alerts = member_default_alerts.into();
        self
    }

    /// Preenche `member_default_cap_brl`.
    #[must_use]
    #[inline]
    pub fn member_default_cap_brl(
        mut self,
        member_default_cap_brl: impl Into<Nullable<String>>,
    ) -> Self {
        self.member_default_cap_brl = member_default_cap_brl.into();
        self
    }

    /// Preenche `org_monthly_cap_brl`.
    #[must_use]
    #[inline]
    pub fn org_monthly_cap_brl(mut self, org_monthly_cap_brl: impl Into<Nullable<String>>) -> Self {
        self.org_monthly_cap_brl = org_monthly_cap_brl.into();
        self
    }

    /// Preenche `reset_alerts`.
    #[must_use]
    #[inline]
    pub fn reset_alerts(mut self, reset_alerts: bool) -> Self {
        self.reset_alerts = Some(reset_alerts);
        self
    }

    /// Preenche `reset_member_default_alerts`.
    #[must_use]
    #[inline]
    pub fn reset_member_default_alerts(mut self, reset_member_default_alerts: bool) -> Self {
        self.reset_member_default_alerts = Some(reset_member_default_alerts);
        self
    }
}

/// O corpo do `PUT /v1/ai/chat/limits/members/{member_id}`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct AiChatMemberLimitBody {
    /// Os avisos do teto próprio do membro, em % do teto efetivo (o de sempre + o
    /// aumento do ciclo): de 60 a 99, até 5, sem repetir. O de 100% sai
    /// sempre e não entra aqui. Ausente = mantém; `[]` = só o de 100%.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub alerts: Nullable<Vec<i32>>,
    /// Teto mensal próprio do membro em reais. `null` ou ausente = sem teto
    /// (o membro só para no teto da organização). Ignorado com
    /// `use_default: true`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cap_brl: Nullable<String>,
    /// `true` apaga o teto próprio e a lista própria de avisos: volta a
    /// valer o padrão da organização.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub use_default: Option<bool>,
}

impl AiChatMemberLimitBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            alerts: Nullable::Absent,
            cap_brl: Nullable::Absent,
            use_default: None,
        }
    }

    /// Preenche `alerts`.
    #[must_use]
    #[inline]
    pub fn alerts(mut self, alerts: impl Into<Nullable<Vec<i32>>>) -> Self {
        self.alerts = alerts.into();
        self
    }

    /// Preenche `cap_brl`.
    #[must_use]
    #[inline]
    pub fn cap_brl(mut self, cap_brl: impl Into<Nullable<String>>) -> Self {
        self.cap_brl = cap_brl.into();
        self
    }

    /// Preenche `use_default`.
    #[must_use]
    #[inline]
    pub fn use_default(mut self, use_default: bool) -> Self {
        self.use_default = Some(use_default);
        self
    }
}

/// Uma mensagem da conversa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiChatMessage {
    /// O que o Assistente de uso fez direto nesta resposta. Vazio no chat.
    pub actions: Vec<AiGuideAction>,
    /// Tokens de entrada lidos do cache do provedor.
    #[serde(with = "crate::wire::exact")]
    pub cached_input_tokens: i64,
    /// O texto (na resposta em curso, o que já chegou).
    pub content: String,
    /// A conversa.
    pub conversation_id: String,
    /// O custo em reais (decimal em texto, duas casas). `"0.00"` na mensagem
    /// do membro e na resposta que falhou.
    pub cost_brl: String,
    /// Criação (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Por que falhou: `ai_model_unavailable`, `ai_stream_interrupted` ou
    /// `ai_chat_abandoned`. `null` fora de `failed`.
    pub error_code: Option<String>,
    /// Os arquivos mandados com esta pergunta ao Assistente de uso, na ordem do
    /// envio. Vazio no chat e nas respostas.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub files: Option<Vec<AiChatMessageFile>>,
    /// Fim da resposta (RFC 3339). `null` enquanto `streaming`.
    pub finished_at: Option<DateTime<Utc>>,
    /// Tokens de entrada cobrados.
    #[serde(with = "crate::wire::exact")]
    pub input_tokens: i64,
    /// Id da mensagem (snowflake em texto).
    pub message_id: String,
    /// O modelo que respondeu (`provedor:modelo`). `null` na mensagem do
    /// membro.
    pub model: Option<String>,
    /// Tokens de saída cobrados.
    #[serde(with = "crate::wire::exact")]
    pub output_tokens: i64,
    /// O plano que a resposta propôs, só no Assistente de uso: leia em
    /// `GET /v1/ai/guide/plans/{id}`. `null` sem plano.
    pub plan_id: Option<String>,
    /// `user` ou `assistant`.
    pub role: AiChatMessageRole,
    /// `streaming`, `done`, `stopped` ou `failed`.
    pub status: AiChatMessageStatus,
}

/// Um arquivo mandado com a pergunta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiChatMessageFile {
    /// O tipo.
    pub content_type: String,
    /// O id no Files (snowflake em texto).
    pub id: String,
    /// O nome atual. `null` quando a pessoa não abre mais o arquivo, ou quando
    /// o Files não respondeu a tempo.
    pub name: Option<String>,
    /// O tamanho em bytes.
    #[serde(with = "crate::wire::exact")]
    pub size_bytes: i64,
}

string_enum! {
    /// Quem escreveu a mensagem.
    pub enum AiChatMessageRole {
        User = "user",
        Assistant = "assistant",
    }
}

string_enum! {
    /// O estado da mensagem: `streaming` enquanto a resposta chega.
    pub enum AiChatMessageStatus {
        Streaming = "streaming",
        Done = "done",
        Stopped = "stopped",
        Failed = "failed",
    }
}

/// Página de mensagens, da mais recente para a mais antiga.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiChatMessagesPage {
    /// As mensagens.
    pub items: Vec<AiChatMessage>,
    /// Cursor opaco da página seguinte (mais antigas). Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for AiChatMessagesPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for AiChatMessagesPage {
    type Item = AiChatMessage;
    fn into_items(self) -> Vec<AiChatMessage> {
        self.items
    }
}

string_enum! {
    /// O modo da conversa.
    pub enum AiChatMode {
        Chat = "chat",
        Help = "help",
    }
}

/// Os modelos que o membro pode escolher num modo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiChatModels {
    /// Os modelos habilitados, com preço, mais baratos primeiro. `selected`
    /// marca o primeiro degrau da cadeia da organização.
    pub items: Vec<AiModelOptionDto>,
}

/// O corpo do regerar a última resposta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiChatRegenerateBody {
    /// O mesmo de `AiChatSendBody.accepts_restart`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accepts_restart: Option<bool>,
    /// Modelo só deste regerar. Ausente = o da conversa ou a cadeia.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub model_id: Nullable<String>,
    /// Chave de idempotência do regerar (`[A-Za-z0-9_-]`, até 64).
    pub request_key: String,
    /// O mesmo de `AiChatSendBody.tool_events`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_events: Option<bool>,
}

impl AiChatRegenerateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(request_key: impl Into<String>) -> Self {
        Self {
            request_key: request_key.into(),
            accepts_restart: None,
            model_id: Nullable::Absent,
            tool_events: None,
        }
    }

    /// Preenche `accepts_restart`.
    #[must_use]
    #[inline]
    pub fn accepts_restart(mut self, accepts_restart: bool) -> Self {
        self.accepts_restart = Some(accepts_restart);
        self
    }

    /// Preenche `model_id`.
    #[must_use]
    #[inline]
    pub fn model_id(mut self, model_id: impl Into<Nullable<String>>) -> Self {
        self.model_id = model_id.into();
        self
    }

    /// Preenche `tool_events`.
    #[must_use]
    #[inline]
    pub fn tool_events(mut self, tool_events: bool) -> Self {
        self.tool_events = Some(tool_events);
        self
    }
}

/// O corpo do envio de mensagem.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiChatSendBody {
    /// Retomada: `true` diz que a tela trata o evento `restart`.
    /// Se o modelo cair no meio da resposta e houver outro na cadeia, a
    /// resposta recomeça do zero nele: descarte o texto já recebido e siga
    /// com os `delta` novos. Ausente ou `false` = como antes (o texto parcial
    /// fica e a mensagem fecha `stopped` com `ai_stream_interrupted`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accepts_restart: Option<bool>,
    /// Modelo só deste envio. Ausente = o da conversa ou a cadeia.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub model_id: Nullable<String>,
    /// Chave de idempotência gerada pela tela a cada envio (`[A-Za-z0-9_-]`,
    /// até 64): repetir a mesma chave não cobra de novo nem duplica a
    /// mensagem.
    pub request_key: String,
    /// O texto do membro. Até 32.000 caracteres.
    pub text: String,
    /// Modo Dúvidas: `true` liga os eventos `tool_call` e
    /// `tool_result` no SSE (a tela mostra "Consultando vendas..."). Ausente
    /// ou `false` = o fluxo de sempre; as ferramentas rodam do mesmo jeito.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_events: Option<bool>,
}

impl AiChatSendBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(request_key: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            request_key: request_key.into(),
            text: text.into(),
            accepts_restart: None,
            model_id: Nullable::Absent,
            tool_events: None,
        }
    }

    /// Preenche `accepts_restart`.
    #[must_use]
    #[inline]
    pub fn accepts_restart(mut self, accepts_restart: bool) -> Self {
        self.accepts_restart = Some(accepts_restart);
        self
    }

    /// Preenche `model_id`.
    #[must_use]
    #[inline]
    pub fn model_id(mut self, model_id: impl Into<Nullable<String>>) -> Self {
        self.model_id = model_id.into();
        self
    }

    /// Preenche `tool_events`.
    #[must_use]
    #[inline]
    pub fn tool_events(mut self, tool_events: bool) -> Self {
        self.tool_events = Some(tool_events);
        self
    }
}

/// O consumo de um mês: do membro, ou da organização inteira.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiChatSpend {
    /// Os avisos que valem para o membro. `null` fora da resposta do
    /// `PUT.../limits/members/{member_id}`.
    pub alerts: Option<Vec<i32>>,
    /// Quanto de `cap_brl` é aumento só até o fechamento.
    pub boost_brl: String,
    /// O teto que vale para a linha no ciclo: o efetivo, já com o aumento
    /// só até o fechamento. `null` = sem teto.
    pub cap_brl: Option<String>,
    /// `AAAA-MM-DD`: o fechamento do ciclo aberto, quando o gasto zera.
    /// `null` no ciclo fechado ou quando não se sabe.
    pub closes_on: Option<String>,
    /// `AAAA-MM-DD`: o início do ciclo de cobrança do gasto (dia 1 nos meses
    /// de antes do ciclo).
    pub cycle_start: String,
    /// Tokens de entrada no mês.
    #[serde(with = "crate::wire::exact")]
    pub input_tokens: i64,
    /// O membro. `null` na linha da organização.
    pub member_id: Option<String>,
    /// Respostas cobradas no mês.
    pub messages: i32,
    /// `AAAA-MM`: o mês em que o ciclo de cobrança da organização começou.
    pub month: String,
    /// Tokens de saída no mês.
    #[serde(with = "crate::wire::exact")]
    pub output_tokens: i64,
    /// Gasto no mês em reais (decimal em texto, duas casas).
    pub spent_brl: String,
}

/// A resposta do `POST.../stop`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiChatStop {
    /// `true` = o pedido de parar foi aceito (a resposta fecha como
    /// `stopped` no `done` do fluxo); `false` = a resposta já tinha acabado.
    pub stopping: bool,
}

/// O corpo do `PATCH /v1/ai/chat/conversations/{id}`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct AiChatUpdateConversationBody {
    /// Arquivar (`true`) ou desarquivar (`false`). Ausente mantém.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub archived: Nullable<bool>,
    /// O modelo fixado. Ausente mantém; `null` volta para a cadeia da
    /// organização.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub model_id: Nullable<String>,
    /// Novo título. Ausente mantém; o título escrito à mão não é mais trocado
    /// pelo automático.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub title: Nullable<String>,
}

impl AiChatUpdateConversationBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            archived: Nullable::Absent,
            model_id: Nullable::Absent,
            title: Nullable::Absent,
        }
    }

    /// Preenche `archived`.
    #[must_use]
    #[inline]
    pub fn archived(mut self, archived: impl Into<Nullable<bool>>) -> Self {
        self.archived = archived.into();
        self
    }

    /// Preenche `model_id`.
    #[must_use]
    #[inline]
    pub fn model_id(mut self, model_id: impl Into<Nullable<String>>) -> Self {
        self.model_id = model_id.into();
        self
    }

    /// Preenche `title`.
    #[must_use]
    #[inline]
    pub fn title(mut self, title: impl Into<Nullable<String>>) -> Self {
        self.title = title.into();
        self
    }
}

/// O consumo do mês da organização, por membro. Sem texto de conversa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiChatUsage {
    /// Os membros que gastaram no mês, do maior gasto ao menor.
    pub items: Vec<AiChatSpend>,
    /// Cursor opaco da página seguinte. Vazio = última página.
    pub next_page_token: String,
    /// O total da organização no mês.
    pub organization: Option<AiChatSpend>,
}

impl crate::Page for AiChatUsage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for AiChatUsage {
    type Item = AiChatSpend;
    fn into_items(self) -> Vec<AiChatSpend> {
        self.items
    }
}

/// Um uso de I.A. sem agente na organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiConsumer {
    /// O uso funciona: autorização viva, ou a organização nunca decidiu
    /// (ligado por padrão). `false` só quando desligado.
    pub authorized: bool,
    /// A autorização viva (Snowflake); `null` sem ela, inclusive no padrão.
    pub grant_id: Option<String>,
    /// Quando foi autorizado (RFC 3339); `null` sem autorização.
    pub granted_at: Option<String>,
    /// Quem autorizou; `null` sem autorização ou na da migração.
    pub granted_by_member_id: Option<String>,
    /// `central` (ligado na Central) ou `migration` (já usava no dia da
    /// mudança); `null` sem autorização.
    pub granted_via: Option<String>,
    /// O tipo: `ai_chat`, `community_assist`, `community_meeting` ou
    /// `marketing_campaign`.
    pub kind: AiConsumerKind,
    /// O nome para a tela, em português.
    pub label: String,
}

/// Ligar ou desligar um uso.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiConsumerBody {
    /// `true` liga (autoriza); `false` desliga (revoga na hora).
    pub authorized: bool,
}

impl AiConsumerBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(authorized: bool) -> Self {
        Self { authorized }
    }
}

string_enum! {
    /// O tipo de uso de I.A. sem agente.
    pub enum AiConsumerKind {
        AiChat = "ai_chat",
        CommunityAssist = "community_assist",
        CommunityMeeting = "community_meeting",
        MarketingCampaign = "marketing_campaign",
    }
}

/// A lista dos usos: um item por tipo, sempre todos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiConsumerList {
    /// Os usos, na ordem fixa dos tipos.
    pub items: Vec<AiConsumer>,
}

/// O que a FIA fez direto numa resposta: consulta ou escrita simples.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiGuideAction {
    /// Por que não deu, em frase pronta. `null` sem erro.
    pub error: Option<String>,
    /// 1 leitura, 2 escrita simples.
    pub level: i32,
    /// Em que pé está.
    pub status: AiGuideActionStatus,
    /// O que é, do mapa de risco.
    pub title: String,
}

string_enum! {
    /// O estado de uma ação direta.
    pub enum AiGuideActionStatus {
        Running = "running",
        Done = "done",
        Failed = "failed",
        Unknown = "unknown",
    }
}

/// O corpo do `POST /v1/ai/guide/conversations`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct AiGuideCreateConversationBody {
    /// O título. Ausente ou vazio = sai da primeira pergunta.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub title: Nullable<String>,
}

impl AiGuideCreateConversationBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            title: Nullable::Absent,
        }
    }

    /// Preenche `title`.
    #[must_use]
    #[inline]
    pub fn title(mut self, title: impl Into<Nullable<String>>) -> Self {
        self.title = title.into();
        self
    }
}

string_enum! {
    /// O tipo do conteúdo citado (só para o schema: o fio leva o texto).
    pub enum AiGuideDocKind {
        Tutorial = "tutorial",
        Flow = "flow",
        Faq = "faq",
    }
}

/// Um link de ajuda (tutorial, fluxo ou pergunta frequente).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiGuideLink {
    /// Caminho relativo no Training (`/tutoriais/<slug>#<ancora>`).
    pub href: String,
    /// `tutorial`, `flow` ou `faq`.
    pub kind: AiGuideDocKind,
    /// O título.
    pub title: String,
}

/// O plano como a pessoa o lê, conferido com o registrado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiGuidePlan {
    /// A conversa.
    pub conversation_id: String,
    /// Até quando pode ser aprovado (RFC 3339).
    pub expires_at: DateTime<Utc>,
    /// Id do plano (snowflake em texto).
    pub id: String,
    /// O maior nível entre os passos.
    pub level: i32,
    /// A resposta que o propôs.
    pub message_id: String,
    /// A maior exigência entre os passos.
    pub needs: AiGuidePlanNeeds,
    /// O hash a mandar em `POST /v1/auth/plan-proofs`.
    pub plan_hash: String,
    /// Em que pé está. Entre um passo e outro volta a `proposed`.
    pub status: AiGuidePlanStatus,
    /// Os passos, em ordem.
    pub steps: Vec<AiGuidePlanStep>,
    /// O resumo escrito pela FIA. É o único texto do modelo no cartão.
    pub summary: String,
}

/// A tela em que a pessoa está, como o app a registrou. É contexto, nunca
/// ordem: o assistente lê como dado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct AiGuideScreen {
    /// O número da tela no manual (`32.1`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub n: Nullable<String>,
    /// O PADRÃO da rota (`/stock/products/[id]`), nunca o caminho com ids.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub route: Nullable<String>,
    /// O título visível da tela.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub title: Nullable<String>,
}

impl AiGuideScreen {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            n: Nullable::Absent,
            route: Nullable::Absent,
            title: Nullable::Absent,
        }
    }

    /// Preenche `n`.
    #[must_use]
    #[inline]
    pub fn n(mut self, n: impl Into<Nullable<String>>) -> Self {
        self.n = n.into();
        self
    }

    /// Preenche `route`.
    #[must_use]
    #[inline]
    pub fn route(mut self, route: impl Into<Nullable<String>>) -> Self {
        self.route = route.into();
        self
    }

    /// Preenche `title`.
    #[must_use]
    #[inline]
    pub fn title(mut self, title: impl Into<Nullable<String>>) -> Self {
        self.title = title.into();
        self
    }
}

/// O que a documentação diz da tela atual (custo zero, sem modelo).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiGuideScreenDoc {
    /// A tela é conhecida da documentação. Com `false`, o resto vem vazio.
    pub found: bool,
    /// O número da tela no manual. `null` quando desconhecida.
    pub n: Option<String>,
    /// O nome da tela.
    pub name: Option<String>,
    /// O que aparece na tela, em texto.
    pub on_screen: Option<String>,
    /// O link da seção "O que aparece na tela".
    pub on_screen_href: Option<String>,
    /// Ajuda relacionada.
    pub related: Vec<AiGuideLink>,
    /// O padrão da rota.
    pub route: Option<String>,
    /// Perguntas sugeridas para a tela.
    pub suggestions: Vec<String>,
    /// Um resumo do que a tela faz.
    pub summary: Option<String>,
    /// O tutorial da tela.
    pub tutorial: Option<AiGuideLink>,
}

/// O corpo do envio de pergunta ao assistente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiGuideSendBody {
    /// `true` diz que a tela mostra os eventos `plan` e `action`.
    /// Sem ele, o assistente só responde dúvidas: não consulta dado da
    /// organização, não propõe plano e não executa nada.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accepts_plans: Option<bool>,
    /// Retomada, o mesmo de `AiChatSendBody.accepts_restart`:
    /// `true` diz que a tela trata o evento `restart`. As fontes e o título
    /// não se repetem na retomada.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accepts_restart: Option<bool>,
    /// Ids dos arquivos do Files que a pessoa anexou, até 10. Pede
    /// `accepts_plans`. O assistente recebe o nome, nunca o conteúdo, e pode
    /// usar o arquivo num plano (importar a planilha, anexar o documento).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub files: Option<Vec<String>>,
    /// Chave de idempotência gerada pela tela a cada envio (`[A-Za-z0-9_-]`,
    /// até 64): repetir a mesma chave não cobra de novo.
    pub request_key: String,
    /// A tela atual. Ausente = pergunta sem tela.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub screen: Nullable<AiGuideScreen>,
    /// A pergunta. Até 2.000 caracteres.
    pub text: String,
}

impl AiGuideSendBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(request_key: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            request_key: request_key.into(),
            text: text.into(),
            accepts_plans: None,
            accepts_restart: None,
            files: None,
            screen: Nullable::Absent,
        }
    }

    /// Preenche `accepts_plans`.
    #[must_use]
    #[inline]
    pub fn accepts_plans(mut self, accepts_plans: bool) -> Self {
        self.accepts_plans = Some(accepts_plans);
        self
    }

    /// Preenche `accepts_restart`.
    #[must_use]
    #[inline]
    pub fn accepts_restart(mut self, accepts_restart: bool) -> Self {
        self.accepts_restart = Some(accepts_restart);
        self
    }

    /// Preenche `files`.
    #[must_use]
    #[inline]
    pub fn files(mut self, files: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.files = Some(files.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `screen`.
    #[must_use]
    #[inline]
    pub fn screen(mut self, screen: impl Into<Nullable<AiGuideScreen>>) -> Self {
        self.screen = screen.into();
        self
    }
}

/// A configuração do assistente na organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiGuideSettings {
    /// Os avisos do teto da organização (% do teto efetivo; o de 100% sai
    /// sempre). Sem configuração, `[80]`.
    pub alerts: Vec<i32>,
    /// Ligado pela organização.
    pub enabled: bool,
    /// A franquia gratuita do mês dada pela plataforma, em reais.
    pub franchise_brl: String,
    /// Há autorização de uso viva na Central de I.A. (`enabled` sem
    /// `granted` = alguém revogou na Central; as perguntas são recusadas).
    pub granted: bool,
    /// Os avisos do teto de cada membro.
    pub member_alerts: Vec<i32>,
    /// Obsoleto: sempre `null`.
    pub member_cap_brl: Option<String>,
    /// Obsoleto: sempre `null` (o assistente não tem teto).
    pub monthly_cap_brl: Option<String>,
    /// Última alteração (RFC 3339). `null` = nunca configurado.
    pub updated_at: Option<DateTime<Utc>>,
}

/// O corpo do `PUT /v1/ai/guide/settings`: substitui a configuração.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiGuideSettingsBody {
    /// Os avisos do teto da organização, em % do teto efetivo (o de sempre + o
    /// aumento do ciclo): de 60 a 99, até 5, sem repetir. O de 100% sai
    /// sempre e não entra aqui. Ausente = mantém; `[]` = só o de 100%.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub alerts: Nullable<Vec<i32>>,
    /// Liga (`true`) ou desliga (`false`) o assistente na organização.
    /// Desligar revoga a autorização de uso na hora: a próxima pergunta já é
    /// recusada.
    pub enabled: bool,
    /// Os avisos do teto de cada membro, em % do teto efetivo (o de sempre + o
    /// aumento do ciclo): de 60 a 99, até 5, sem repetir. O de 100% sai
    /// sempre e não entra aqui. Ausente = mantém; `[]` = só o de 100%.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub member_alerts: Nullable<Vec<i32>>,
    /// Obsoleto: aceito e ignorado, como `monthly_cap_brl`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub member_cap_brl: Nullable<String>,
    /// Obsoleto: o assistente é grátis e não tem teto. Aceito e ignorado.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub monthly_cap_brl: Nullable<String>,
    /// `true` volta a lista de avisos da organização ao padrão de fábrica (80%), apagando a lista
    /// gravada. Ignora o campo da lista.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reset_alerts: Option<bool>,
    /// `true` volta a lista de avisos dos membros ao padrão de fábrica (80%), apagando a lista
    /// gravada. Ignora o campo da lista.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reset_member_alerts: Option<bool>,
}

impl AiGuideSettingsBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(enabled: bool) -> Self {
        Self {
            enabled,
            alerts: Nullable::Absent,
            member_alerts: Nullable::Absent,
            member_cap_brl: Nullable::Absent,
            monthly_cap_brl: Nullable::Absent,
            reset_alerts: None,
            reset_member_alerts: None,
        }
    }

    /// Preenche `alerts`.
    #[must_use]
    #[inline]
    pub fn alerts(mut self, alerts: impl Into<Nullable<Vec<i32>>>) -> Self {
        self.alerts = alerts.into();
        self
    }

    /// Preenche `member_alerts`.
    #[must_use]
    #[inline]
    pub fn member_alerts(mut self, member_alerts: impl Into<Nullable<Vec<i32>>>) -> Self {
        self.member_alerts = member_alerts.into();
        self
    }

    /// Preenche `member_cap_brl`.
    #[must_use]
    #[inline]
    pub fn member_cap_brl(mut self, member_cap_brl: impl Into<Nullable<String>>) -> Self {
        self.member_cap_brl = member_cap_brl.into();
        self
    }

    /// Preenche `monthly_cap_brl`.
    #[must_use]
    #[inline]
    pub fn monthly_cap_brl(mut self, monthly_cap_brl: impl Into<Nullable<String>>) -> Self {
        self.monthly_cap_brl = monthly_cap_brl.into();
        self
    }

    /// Preenche `reset_alerts`.
    #[must_use]
    #[inline]
    pub fn reset_alerts(mut self, reset_alerts: bool) -> Self {
        self.reset_alerts = Some(reset_alerts);
        self
    }

    /// Preenche `reset_member_alerts`.
    #[must_use]
    #[inline]
    pub fn reset_member_alerts(mut self, reset_member_alerts: bool) -> Self {
        self.reset_member_alerts = Some(reset_member_alerts);
        self
    }
}

/// O consumo do assistente num mês: do membro ou da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiGuideSpend {
    /// Quanto de `cap_brl` é aumento só até o fechamento.
    pub boost_brl: String,
    /// O teto que vale para a linha no ciclo: o efetivo, já com o aumento
    /// só até o fechamento. `null` = sem teto.
    pub cap_brl: Option<String>,
    /// `AAAA-MM-DD`: o fechamento do ciclo aberto, quando o gasto zera.
    /// `null` no ciclo fechado ou quando não se sabe.
    pub closes_on: Option<String>,
    /// `AAAA-MM-DD`: o início do ciclo de cobrança do gasto (dia 1 nos meses
    /// de antes do ciclo).
    pub cycle_start: String,
    /// Obsoleto: sempre `0.00`.
    pub free_brl: String,
    /// Tokens de entrada no mês.
    #[serde(with = "crate::wire::exact")]
    pub input_tokens: i64,
    /// O membro. `null` na linha da organização.
    pub member_id: Option<String>,
    /// Respostas no mês.
    pub messages: i32,
    /// `AAAA-MM`: o mês em que o ciclo de cobrança da organização começou.
    pub month: String,
    /// Tokens de saída no mês.
    #[serde(with = "crate::wire::exact")]
    pub output_tokens: i64,
    /// Obsoleto: sempre `0.00`. O assistente é grátis, e o que ele custa é
    /// dado interno da Ferrazio.
    pub spent_brl: String,
}

/// O estado do assistente para o membro: se aparece e quanto já usou.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiGuideStatus {
    /// O assistente está ligado na organização e autorizado na Central. Com
    /// `false`, o app esconde o botão.
    pub enabled: bool,
    /// Quanto ainda resta da franquia gratuita da organização no mês, em
    /// reais. `"0.00"` = sem franquia.
    pub franchise_left_brl: String,
    /// O consumo do membro no mês corrente.
    pub spend: Option<AiGuideSpend>,
}

/// O consumo do assistente na organização, por membro. Sem texto de
/// conversa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiGuideUsage {
    /// Os membros que usaram no mês, do maior gasto ao menor.
    pub items: Vec<AiGuideSpend>,
    /// Cursor opaco da página seguinte. Vazio = última página.
    pub next_page_token: String,
    /// O total da organização no mês.
    pub organization: Option<AiGuideSpend>,
}

impl crate::Page for AiGuideUsage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for AiGuideUsage {
    type Item = AiGuideSpend;
    fn into_items(self) -> Vec<AiGuideSpend> {
        self.items
    }
}

/// O teto do mês da I.A. dos agentes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AttendanceLimits {
    /// O teto do mês em reais (`"150.00"`); `null` é sem teto.
    pub monthly_cap_brl: Option<String>,
    /// O que os agentes já gastaram no mês corrente (UTC), em reais.
    pub spent_brl: String,
}

/// Gravar o teto do mês dos agentes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct AttendanceLimitsBody {
    /// Em reais, até dois decimais (`"150.00"`); `null` tira o teto.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub monthly_cap_brl: Nullable<String>,
}

impl AttendanceLimitsBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            monthly_cap_brl: Nullable::Absent,
        }
    }

    /// Preenche `monthly_cap_brl`.
    #[must_use]
    #[inline]
    pub fn monthly_cap_brl(mut self, monthly_cap_brl: impl Into<Nullable<String>>) -> Self {
        self.monthly_cap_brl = monthly_cap_brl.into();
        self
    }
}

/// O corpo de `POST /v1/ai/agents/templates/{template_id}/agents`.
///
/// Só o nome: a organização vem da sessão, nunca do corpo (campo a mais é
/// 422).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct CreateAgentFromTemplateBody {
    /// O nome do agente; ausente ou vazio = o nome sugerido do modelo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl CreateAgentFromTemplateBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self { name: None }
    }

    /// Preenche `name`.
    #[must_use]
    #[inline]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }
}

/// O corpo de `POST /v1/ai/agents/{id}/grants/{grant_id}/revoke`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct RevokeBody {
    /// O motivo, até 500 caracteres. Fica na trilha.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

impl RevokeBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self { reason: None }
    }

    /// Preenche `reason`.
    #[must_use]
    #[inline]
    pub fn reason(mut self, reason: impl Into<String>) -> Self {
        self.reason = Some(reason.into());
        self
    }
}
