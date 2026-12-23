//! Tipos do módulo `hooks`.
// Gerado por scripts/generate.ts. Não edite.

use crate::types::{Nullable, string_enum};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Uma tentativa de POST (histórico).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AttemptDto {
    /// Identificador da tentativa.
    pub attempt_id: String,
    /// Número da tentativa, começando em 1.
    pub attempt_no: i32,
    /// Quando a tentativa foi feita (RFC3339).
    pub attempted_at: DateTime<Utc>,
    /// Quanto a tentativa demorou, em milissegundos.
    pub duration_ms: i32,
    /// Erro da tentativa, quando houve.
    pub error: String,
    /// `succeeded|retry_scheduled|failed`.
    pub outcome: HooksAttemptOutcome,
    /// Código HTTP devolvido pelo destino. Zero quando não houve resposta.
    pub response_code: i32,
}

/// Um campo do `data` de um evento do catálogo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EventFieldDto {
    /// O que o campo significa.
    pub description: String,
    /// Um valor real, na forma exata em que o evento o entrega.
    pub example: String,
    /// Caminho do campo no `data` (ex.: `member.person_id`).
    pub name: String,
}

/// Um evento assinável (catálogo).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EventTypeDto {
    /// O que o evento significa no domínio.
    pub description: String,
    /// Nome do evento no catálogo, que é a fonte única da verdade: evento não declarado
    /// lá não existe para nenhum canal.
    pub event_type: String,
    /// Os campos do `data` do evento, com um valor real de exemplo de cada um.
    pub fields: Vec<EventFieldDto>,
    /// Nome de exibição do catálogo (ex.: `Pix recebido`); vazio quando o evento não está nele.
    pub label: String,
    /// Um corpo `data` de exemplo, montado com os exemplos dos campos (o mesmo que a
    /// simulação do Flow usa); `null` quando o evento não está no catálogo.
    pub sample: Map<String, Value>,
    /// Versão do formato do evento.
    pub schema_version: i32,
    /// Serviço que produz o evento.
    pub source: String,
}

/// Body do re-disparo. `idempotency_key` (Snowflake do cliente) torna o pedido
/// idempotente: repetir com a mesma chave NÃO re-dispara.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HookDeliveryReplayBody {
    /// Snowflake gerado pelo cliente. Repetir a mesma chave **não** re-dispara: é o que
    /// impede que um clique duplo na tela mande o mesmo evento duas vezes ao sistema do
    /// cliente.
    pub idempotency_key: String,
}

impl HookDeliveryReplayBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(idempotency_key: impl Into<String>) -> Self {
        Self {
            idempotency_key: idempotency_key.into(),
        }
    }
}

/// Header secreto que o destino manda em toda chamada (credencial do sistema
/// de quem recebe). Só entra: nenhuma leitura devolve o valor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HookDestinationHeaderBody {
    /// Nome do header, como vai no fio (ex.: `Authorization`).
    pub name: String,
    /// Valor (segredo). Cifrado em repouso.
    pub value: String,
}

impl HookDestinationHeaderBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            value: value.into(),
        }
    }
}

/// Body de criação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HookSubscriptionCreateBody {
    /// Headers secretos que o destino manda em toda chamada (opcional).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub headers: Option<Vec<HookDestinationHeaderBody>>,
    /// Nome do destino, como aparece na lista do desenho do fluxo.
    pub name: String,
    /// Escopo org (opcional; vazio = tenant-wide).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// Endpoint HTTPS de destino.
    pub url: String,
}

impl HookSubscriptionCreateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>, url: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            url: url.into(),
            headers: None,
            organization_id: Nullable::Absent,
        }
    }

    /// Preenche `headers`.
    #[must_use]
    #[inline]
    pub fn headers(
        mut self,
        headers: impl IntoIterator<Item = impl Into<HookDestinationHeaderBody>>,
    ) -> Self {
        self.headers = Some(headers.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }
}

/// Um destino de webhook do tenant.
///
/// O nome do schema no `openapi.json` é `HookSubscriptionDto`, e não
/// `SubscriptionDto`: o `pay` tem o próprio `SubscriptionDto` (assinatura de
/// recorrência, outro domínio e outra forma). Nomes iguais colidem em
/// `components/schemas` e o último registrado sobrescreve o primeiro em
/// silêncio: a rota de recorrência chegou a apontar para ESTA forma, com `url`
/// obrigatório, num corpo que nunca o teve.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HookSubscriptionDto {
    /// RFC3339.
    pub created_at: DateTime<Utc>,
    /// Ativo/pausado.
    pub enabled: bool,
    /// Nomes dos headers secretos gravados no destino. Os valores nunca saem.
    pub header_names: Vec<String>,
    /// Nome do destino, como aparece na lista do desenho do fluxo.
    pub name: String,
    /// Escopo org (vazio = tenant-wide).
    pub organization_id: String,
    /// Snowflake (string).
    pub subscription_id: String,
    /// RFC3339.
    pub updated_at: DateTime<Utc>,
    /// Endpoint HTTPS de destino.
    pub url: String,
}

/// Body de atualização parcial (campos ausentes não alteram).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct HookSubscriptionUpdateBody {
    /// Pausar/reativar (opcional).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub enabled: Nullable<bool>,
    /// Nova lista de headers secretos, que SUBSTITUI a anterior inteira
    /// (`[]` remove todos). Ausente = os gravados ficam como estão.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub headers: Nullable<Vec<HookDestinationHeaderBody>>,
    /// Novo nome (opcional).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub name: Nullable<String>,
    /// Novo endpoint (opcional).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub url: Nullable<String>,
}

impl HookSubscriptionUpdateBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            enabled: Nullable::Absent,
            headers: Nullable::Absent,
            name: Nullable::Absent,
            url: Nullable::Absent,
        }
    }

    /// Preenche `enabled`.
    #[must_use]
    #[inline]
    pub fn enabled(mut self, enabled: impl Into<Nullable<bool>>) -> Self {
        self.enabled = enabled.into();
        self
    }

    /// Preenche `headers`.
    #[must_use]
    #[inline]
    pub fn headers(mut self, headers: impl Into<Nullable<Vec<HookDestinationHeaderBody>>>) -> Self {
        self.headers = headers.into();
        self
    }

    /// Preenche `name`.
    #[must_use]
    #[inline]
    pub fn name(mut self, name: impl Into<Nullable<String>>) -> Self {
        self.name = name.into();
        self
    }

    /// Preenche `url`.
    #[must_use]
    #[inline]
    pub fn url(mut self, url: impl Into<Nullable<String>>) -> Self {
        self.url = url.into();
        self
    }
}

/// Lista paginada.
///
/// Renomeada no schema pelo mesmo motivo de `SubscriptionDto`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HookSubscriptionsListDto {
    /// As assinaturas desta página.
    pub items: Vec<HookSubscriptionDto>,
    /// Cursor da próxima página (vazio = fim).
    pub next_page_token: String,
}

impl crate::Page for HookSubscriptionsListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for HookSubscriptionsListDto {
    type Item = HookSubscriptionDto;
    fn into_items(self) -> Vec<HookSubscriptionDto> {
        self.items
    }
}

string_enum! {
    /// Desfecho de uma tentativa de entrega: só documenta os valores, o fio é texto.
    pub enum HooksAttemptOutcome {
        Succeeded = "succeeded",
        RetryScheduled = "retry_scheduled",
        Failed = "failed",
    }
}

string_enum! {
    /// Método HTTP da chamada de uma entrega: só documenta os valores,
    /// o fio é texto. `GET` só no bloco "Chamar API" do Flow.
    pub enum HooksDeliveryMethod {
        Get = "GET",
        Post = "POST",
        Put = "PUT",
        Patch = "PATCH",
        Delete = "DELETE",
    }
}

string_enum! {
    /// Situação de uma entrega de webhook: só documenta os valores, o fio é texto.
    pub enum HooksDeliveryStatus {
        Pending = "pending",
        Delivering = "delivering",
        Succeeded = "succeeded",
        Failed = "failed",
    }
}

/// Página de entregas de webhook.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WebhookDeliveriesListDto {
    /// As entregas desta página.
    pub items: Vec<WebhookDeliveryDto>,
    /// Cursor da próxima página (vazio = fim).
    pub next_page_token: String,
}

impl crate::Page for WebhookDeliveriesListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for WebhookDeliveriesListDto {
    type Item = WebhookDeliveryDto;
    fn into_items(self) -> Vec<WebhookDeliveryDto> {
        self.items
    }
}

/// Uma entrega (evento × subscription).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WebhookDeliveryDto {
    /// Quantas tentativas de POST já foram feitas.
    pub attempts: i32,
    /// Quando a entrega foi enfileirada (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Identificador da entrega.
    pub delivery_id: String,
    /// Evento entregue.
    pub event_id: String,
    /// Tipo do evento, no vocabulário do catálogo.
    pub event_type: String,
    /// Fluxo que pediu a chamada. Vazio nas entregas anteriores ao vínculo.
    pub flow_id: String,
    /// Erro da última tentativa, quando houve.
    pub last_error: String,
    /// Código HTTP da última tentativa. Zero quando não houve resposta, como em recusa
    /// de conexão ou tempo esgotado.
    pub last_response_code: i32,
    /// Método HTTP da chamada (`POST`, `PUT`, `PATCH` ou `DELETE`; `GET` só
    /// no bloco "Chamar API" do Flow).
    pub method: HooksDeliveryMethod,
    /// Quando a próxima tentativa está agendada (RFC3339). `null` quando não há
    /// próxima.
    pub next_attempt_at: Option<DateTime<Utc>>,
    /// Bloco do fluxo que pediu a chamada. É o que liga a entrega ao passo da
    /// execução do fluxo. Vazio quando não há.
    pub node_id: String,
    /// Caminho acrescentado à URL do destino. Vazio quando é a URL pura.
    pub path: String,
    /// `pending|delivering|succeeded|failed`.
    pub status: HooksDeliveryStatus,
    /// Assinatura que pediu esta entrega. O mesmo evento gera uma entrega por
    /// assinatura que casa com ele.
    pub subscription_id: String,
    /// Última alteração da entrega (RFC3339).
    pub updated_at: DateTime<Utc>,
}
