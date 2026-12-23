//! Tipos usados por mais de um módulo.
// Gerado por scripts/generate.ts. Não edite.

use crate::types::{Nullable, Secret, string_enum};
use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Um agente, como volta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Agent {
    /// Última vez que o agente foi ligado (RFC3339). `null`: nunca, desde
    /// que o registro existe.
    pub activated_at: Option<DateTime<Utc>>,
    /// O membro que ligou da última vez (Snowflake em texto). `null` junto
    /// com `activated_at`.
    pub activated_by_member_id: Option<String>,
    /// Domínios liberados para link, normalizados.
    pub allowed_domains: Vec<String>,
    /// Quando foi arquivado (RFC3339). `null` fora do arquivo.
    pub archived_at: Option<DateTime<Utc>>,
    /// Produtos e preços do Catálogo como fonte.
    pub catalog: AgentCatalogSettings,
    /// Mensagem de encerramento. Vazio = a padrão.
    pub close_message: String,
    /// Conexões do Social em que o agente atende.
    pub connection_ids: Vec<String>,
    /// Quando nasceu (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Quantos documentos há na base de conhecimento.
    pub document_count: i32,
    /// Fatos fixos autorizados.
    pub facts: String,
    /// Apresentação na primeira resposta. Vazio = nenhuma frase pronta.
    pub greeting: String,
    /// O que o cliente ouve na passagem para humano. Vazio = a padrão.
    pub handoff_message: String,
    /// Frases de passagem editadas pela empresa, por tipo de motivo. Tipo ausente usa a padrão.
    pub handoff_phrases: BTreeMap<String, String>,
    /// Identidade (Snowflake em texto).
    pub id: String,
    /// O que o agente faz e não faz.
    pub instructions: String,
    /// Tetos diários do freio de abuso, sempre preenchidos.
    pub limits: AgentDailyLimits,
    /// Respostas seguidas antes da ação do limite.
    pub max_replies: i32,
    /// Nome interno.
    pub name: String,
    /// O que fazer ao atingir `max_replies`.
    pub on_limit: AgentLimitAction,
    /// Tom e jeito de falar.
    pub persona: String,
    /// Em que dias e faixas o agente atua.
    pub schedule: AgentSchedule,
    /// Assuntos permitidos e proibidos.
    pub scope: AgentTopicScope,
    /// O agente manda ao cliente o número de protocolo do atendimento.
    pub send_protocol: bool,
    /// Assuntos sensíveis desligados: o agente trata deles com o modelo.
    /// Vazio = todos passam para humano.
    pub sensitive_topics_off: Vec<AgentSensitiveTopic>,
    /// Intervalo médio do ritmo lento, em minutos.
    pub slow_interval_minutes: i32,
    /// `paused` (estado de nascimento), `active` ou `archived`.
    pub status: String,
    /// Última alteração (RFC3339).
    pub updated_at: DateTime<Utc>,
}

/// Subida de um documento para a base de conhecimento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentAddDocumentBody {
    /// O arquivo em base64 padrão (RFC 4648, com padding). Até 10 MiB depois
    /// de decodificado.
    pub content_base64: String,
    /// Nome do arquivo, COM extensão: é pela extensão que o serviço escolhe o
    /// leitor (`.md`, `.txt`, `.pdf`, `.docx`, `.pptx`).
    pub name: String,
}

impl AgentAddDocumentBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(content_base64: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            content_base64: content_base64.into(),
            name: name.into(),
        }
    }
}

/// O horário de um dia da semana.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentBusinessDay {
    /// Fechado o dia inteiro (sem faixas).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closed: Option<bool>,
    /// Até 3 faixas sem sobreposição (ex.: manhã e tarde).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ranges: Option<Vec<AgentOpeningRange>>,
    /// `monday`, `tuesday`, `wednesday`, `thursday`, `friday`, `saturday` ou
    /// `sunday`. Um por dia; dia ausente = não informado.
    pub weekday: String,
}

impl AgentBusinessDay {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(weekday: impl Into<String>) -> Self {
        Self {
            weekday: weekday.into(),
            closed: None,
            ranges: None,
        }
    }

    /// Preenche `closed`.
    #[must_use]
    #[inline]
    pub fn closed(mut self, closed: bool) -> Self {
        self.closed = Some(closed);
        self
    }

    /// Preenche `ranges`.
    #[must_use]
    #[inline]
    pub fn ranges(
        mut self,
        ranges: impl IntoIterator<Item = impl Into<AgentOpeningRange>>,
    ) -> Self {
        self.ranges = Some(ranges.into_iter().map(Into::into).collect());
        self
    }
}

/// Um produto do Catálogo que o turno mandou ao modelo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentCatalogItem {
    /// ISO 4217. Vazio quando não há preço.
    pub currency: String,
    /// O nome da variante.
    pub name: String,
    /// O produto.
    pub product_id: String,
    /// O SKU.
    pub sku: String,
    /// Preço de venda vigente, decimal em texto normalizado (`"75"`, `"12.5"`). Vazio = sem preço.
    pub unit_price: String,
    /// A variante (SKU) no Catálogo.
    pub variant_id: String,
}

/// Como o agente usa o Catálogo da organização. Entra no corpo do
/// agente e volta igual.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct AgentCatalogSettings {
    /// Só produtos destas categorias do Catálogo (ids). Vazio = todas. Até 10.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category_ids: Option<Vec<String>>,
    /// Só os produtos desta coleção do Catálogo (id). Não combina
    /// com `category_ids` (`422`); os dois vazios = o catálogo inteiro.
    /// Coleção apagada: o agente não cita produto nenhum.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub collection_id: Option<String>,
    /// Ligado: a cada mensagem o agente procura no Catálogo (nome ou SKU) os
    /// produtos citados e manda nome, preço e disponibilidade ao modelo. Sem
    /// produto citado e com o cliente pedindo a lista ("o que vocês
    /// vendem?"), manda alguns produtos do recorte.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// A tabela de preço (id). Vazio = a tabela padrão vigente.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price_list_id: Option<String>,
}

impl AgentCatalogSettings {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            category_ids: None,
            collection_id: None,
            enabled: None,
            price_list_id: None,
        }
    }

    /// Preenche `category_ids`.
    #[must_use]
    #[inline]
    pub fn category_ids(
        mut self,
        category_ids: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.category_ids = Some(category_ids.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `collection_id`.
    #[must_use]
    #[inline]
    pub fn collection_id(mut self, collection_id: impl Into<String>) -> Self {
        self.collection_id = Some(collection_id.into());
        self
    }

    /// Preenche `enabled`.
    #[must_use]
    #[inline]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = Some(enabled);
        self
    }

    /// Preenche `price_list_id`.
    #[must_use]
    #[inline]
    pub fn price_list_id(mut self, price_list_id: impl Into<String>) -> Self {
        self.price_list_id = Some(price_list_id.into());
        self
    }
}

/// O perfil da empresa: o corpo do `PUT /v1/social/ai/profile` e
/// o que volta no `GET`. O `PUT` substitui tudo: campo ausente vale vazio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct AgentCompanyProfile {
    /// Endereço (até 300).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    /// Nome da empresa (até 120).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub company_name: Option<String>,
    /// Descrição curta (até 500).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Perguntas frequentes (até 100).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub faqs: Option<Vec<AgentFaq>>,
    /// Horário por dia da semana.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hours: Option<Vec<AgentBusinessDay>>,
    /// Redes sociais e outros links (até 10, 200 cada, sem espaço).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<String>>,
    /// Formas de pagamento (até 15, 60 cada).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payment_methods: Option<Vec<String>>,
    /// Telefone de contato (até 40).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    /// Área de entrega e atendimento (até 500).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub service_area: Option<String>,
    /// Site (até 200, sem espaço).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,
}

impl AgentCompanyProfile {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            address: None,
            company_name: None,
            description: None,
            faqs: None,
            hours: None,
            links: None,
            payment_methods: None,
            phone: None,
            service_area: None,
            website: None,
        }
    }

    /// Preenche `address`.
    #[must_use]
    #[inline]
    pub fn address(mut self, address: impl Into<String>) -> Self {
        self.address = Some(address.into());
        self
    }

    /// Preenche `company_name`.
    #[must_use]
    #[inline]
    pub fn company_name(mut self, company_name: impl Into<String>) -> Self {
        self.company_name = Some(company_name.into());
        self
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Preenche `faqs`.
    #[must_use]
    #[inline]
    pub fn faqs(mut self, faqs: impl IntoIterator<Item = impl Into<AgentFaq>>) -> Self {
        self.faqs = Some(faqs.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `hours`.
    #[must_use]
    #[inline]
    pub fn hours(mut self, hours: impl IntoIterator<Item = impl Into<AgentBusinessDay>>) -> Self {
        self.hours = Some(hours.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `links`.
    #[must_use]
    #[inline]
    pub fn links(mut self, links: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.links = Some(links.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `payment_methods`.
    #[must_use]
    #[inline]
    pub fn payment_methods(
        mut self,
        payment_methods: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.payment_methods = Some(payment_methods.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `phone`.
    #[must_use]
    #[inline]
    pub fn phone(mut self, phone: impl Into<String>) -> Self {
        self.phone = Some(phone.into());
        self
    }

    /// Preenche `service_area`.
    #[must_use]
    #[inline]
    pub fn service_area(mut self, service_area: impl Into<String>) -> Self {
        self.service_area = Some(service_area.into());
        self
    }

    /// Preenche `website`.
    #[must_use]
    #[inline]
    pub fn website(mut self, website: impl Into<String>) -> Self {
        self.website = Some(website.into());
        self
    }
}

string_enum! {
    /// Que tipo de coisa usa o agente. Na Fase 1 só a conexão do Social
    /// (WhatsApp, Instagram, Messenger); tipo novo entra aqui e no `ia`
    /// ("Registrar um tipo novo de consumidor", e a ).
    pub enum AgentConsumerKind {
        SocialConnection = "social_connection",
    }
}

/// Tetos diários do freio de abuso, contados no dia do fuso da grade
/// do agente. Alcançado um deles, a conversa passa para humano sem chamar o
/// modelo, com o motivo `daily_limit:<teto>` no turno. No corpo, 0 = o
/// padrão; fora da faixa é 422.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct AgentDailyLimits {
    /// Respostas do agente por dia, somando os contatos (1 a 100.000, padrão
    /// 2.000).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent_daily_replies: Option<i32>,
    /// Tokens do agente por dia, somando os contatos (50.000 a 500.000.000,
    /// padrão 5.000.000).
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub agent_daily_tokens: Option<i64>,
    /// Respostas a um mesmo contato por dia (1 a 500, padrão 40).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contact_daily_replies: Option<i32>,
    /// Tokens com um mesmo contato por dia (5.000 a 5.000.000, padrão
    /// 200.000).
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub contact_daily_tokens: Option<i64>,
}

impl AgentDailyLimits {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            agent_daily_replies: None,
            agent_daily_tokens: None,
            contact_daily_replies: None,
            contact_daily_tokens: None,
        }
    }

    /// Preenche `agent_daily_replies`.
    #[must_use]
    #[inline]
    pub fn agent_daily_replies(mut self, agent_daily_replies: i32) -> Self {
        self.agent_daily_replies = Some(agent_daily_replies);
        self
    }

    /// Preenche `agent_daily_tokens`.
    #[must_use]
    #[inline]
    pub fn agent_daily_tokens(mut self, agent_daily_tokens: i64) -> Self {
        self.agent_daily_tokens = Some(agent_daily_tokens);
        self
    }

    /// Preenche `contact_daily_replies`.
    #[must_use]
    #[inline]
    pub fn contact_daily_replies(mut self, contact_daily_replies: i32) -> Self {
        self.contact_daily_replies = Some(contact_daily_replies);
        self
    }

    /// Preenche `contact_daily_tokens`.
    #[must_use]
    #[inline]
    pub fn contact_daily_tokens(mut self, contact_daily_tokens: i64) -> Self {
        self.contact_daily_tokens = Some(contact_daily_tokens);
        self
    }
}

/// Um documento da base de conhecimento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentDocument {
    /// O agente dono da base.
    pub agent_id: String,
    /// Caracteres do Markdown.
    #[serde(with = "crate::wire::exact")]
    pub chars: i64,
    /// Em quantos trechos o Markdown foi cortado.
    pub chunk_count: i32,
    /// Quando subiu (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Por que a leitura desistiu (`failed`), o último tropeço
    /// (`processing`) ou por que o documento espera conferência (`review`).
    /// Vazio quando nada deu errado.
    pub failure_reason: String,
    /// O original está guardado e pode ser baixado (`.../original`).
    pub has_original: bool,
    /// Identidade (Snowflake em texto).
    pub id: String,
    /// `text`, `markdown`, `pdf`, `docx`, `pptx` ou `image`.
    pub kind: String,
    /// Quando a organização editou o Markdown pela última vez (RFC3339).
    /// `null`: nunca.
    pub markdown_edited_at: Option<DateTime<Utc>>,
    /// Nome do arquivo, com extensão.
    pub name: String,
    /// Páginas lidas pelo modelo de visão (0 para documento com texto).
    pub page_count: i32,
    /// Quando alguém liberou o documento que estava em revisão (RFC3339).
    /// `null`: nunca esteve em revisão, ou voltou a ela depois.
    pub released_at: Option<DateTime<Utc>>,
    /// O membro que liberou (Snowflake em texto). `null` junto com
    /// `released_at`.
    pub released_by_member_id: Option<String>,
    /// Os trechos já têm vetor: a busca por significado alcança o documento.
    pub semantic_ready: bool,
    /// Tamanho do arquivo, em bytes.
    #[serde(with = "crate::wire::exact")]
    pub size_bytes: i64,
    /// `processing` (o modelo de visão ainda lê as páginas), `ready` (a busca
    /// alcança), `failed` (a leitura desistiu; ver `failure_reason`) ou
    /// `review` (o texto traz frase que manda no agente ou marca de prompt e
    /// fica fora da busca até alguém liberar em `.../release`).
    pub status: String,
    /// Última alteração (RFC3339).
    pub updated_at: DateTime<Utc>,
}

/// Um documento com o Markdown que o agente lê.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentDocumentMarkdown {
    /// O documento.
    pub document: AgentDocument,
    /// O Markdown inteiro. Vazio enquanto o documento está `processing`.
    pub markdown: String,
}

/// Página de documentos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentDocumentsPage {
    /// Os documentos do agente.
    pub items: Vec<AgentDocument>,
    /// Cursor opaco da página seguinte. Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for AgentDocumentsPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for AgentDocumentsPage {
    type Item = AgentDocument;
    fn into_items(self) -> Vec<AgentDocument> {
        self.items
    }
}

/// Os campos editáveis de um agente: o corpo do `POST` e do `PUT`.
///
/// O `PUT` substitui TODOS os campos: campo ausente vale vazio (ou o padrão do
/// serviço, onde o contrato diz que vazio é o padrão).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct AgentDraft {
    /// Domínios que o agente pode mandar em link além dos que estão nas
    /// fontes, até 20. Aceita URL ou domínio e guarda só o domínio,
    /// sem `www.`; subdomínio vale. Domínio inválido é 422.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allowed_domains: Option<Vec<String>>,
    /// Produtos e preços do Catálogo como fonte. Ausente =
    /// catálogo desligado.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub catalog: Nullable<AgentCatalogSettings>,
    /// Mensagem de encerramento do limite `close`. Vazio = a padrão, que diz
    /// que o cliente pode pedir um novo atendimento.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub close_message: Option<String>,
    /// Conexões do Social (ids) em que o agente atende. Uma conexão atende por
    /// no máximo um agente. Descontinuado: atribua o agente pelo
    /// número, em `PUT /v1/social/connections/{id}/ai-agent`. Segue aceito;
    /// a conexão nova só atende quando quem grava pode autorizar
    /// (`ai.agents.grant` com o segundo fator), senão vira pedido pendente.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub connection_ids: Option<Vec<String>>,
    /// Fatos fixos: horário, endereço, preços autorizados. É daqui e dos
    /// documentos que a conferência de números tira o que pode ser dito.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub facts: Option<String>,
    /// Apresentação na primeira resposta da conversa, como a empresa escreveu.
    /// Vazio = nenhuma frase pronta: o agente segue as instruções.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub greeting: Option<String>,
    /// O que o cliente ouve quando a conversa passa para um humano. Vazio = a
    /// padrão.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub handoff_message: Option<String>,
    /// Frases cordiais da passagem para a equipe, por tipo de motivo
    /// (`customer_asked_human`, `sensitive_topic`, `media_only`...; o
    /// vocabulário é o `reason_kind` do `agent.conversation.handed_off`), até
    /// 500 caracteres cada. O cliente nunca lê o motivo, só a frase. Ausente =
    /// manter as gravadas; presente, substitui todas; frase vazia volta à
    /// padrão do tipo. Tipo desconhecido é 422.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub handoff_phrases: Nullable<BTreeMap<String, String>>,
    /// O que o agente faz e não faz, em texto livre da organização.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
    /// Tetos diários do freio de abuso. Ausente, ou campo 0 = o
    /// padrão daquele teto; não existe agente sem teto.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub limits: Nullable<AgentDailyLimits>,
    /// Respostas seguidas numa conversa antes da ação do limite (1 a 50).
    /// 0 = o padrão (8).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_replies: Option<i32>,
    /// Nome interno do agente.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// O que fazer ao atingir `max_replies`: `handoff` (padrão), `close` ou
    /// `slow`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_limit: Option<AgentLimitAction>,
    /// Tom e jeito de falar (ex.: "cordial, direto, trata por você").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub persona: Option<String>,
    /// Em que dias e faixas o agente atua. Ausente = grade
    /// desligada (atende a qualquer hora).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub schedule: Nullable<AgentSchedule>,
    /// Assuntos permitidos e proibidos. Ausente = sem restrição.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub scope: Nullable<AgentTopicScope>,
    /// Mandar ao cliente o número de protocolo do atendimento, na primeira
    /// fala do agente e no encerramento. Ausente = manter o gravado (na
    /// criação, não manda).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub send_protocol: Nullable<bool>,
    /// Assuntos sensíveis que o agente trata sozinho, com o modelo, em vez de
    /// passar para humano. Vazio ou ausente = todos passam. Pedir
    /// uma pessoa passa sempre.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sensitive_topics_off: Option<Vec<AgentSensitiveTopic>>,
    /// Intervalo médio, em minutos, do ritmo lento (1 a 1440), com variação
    /// de 20% para cada lado. 0 = o padrão (10).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slow_interval_minutes: Option<i32>,
}

impl AgentDraft {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            allowed_domains: None,
            catalog: Nullable::Absent,
            close_message: None,
            connection_ids: None,
            facts: None,
            greeting: None,
            handoff_message: None,
            handoff_phrases: Nullable::Absent,
            instructions: None,
            limits: Nullable::Absent,
            max_replies: None,
            name: None,
            on_limit: None,
            persona: None,
            schedule: Nullable::Absent,
            scope: Nullable::Absent,
            send_protocol: Nullable::Absent,
            sensitive_topics_off: None,
            slow_interval_minutes: None,
        }
    }

    /// Preenche `allowed_domains`.
    #[must_use]
    #[inline]
    pub fn allowed_domains(
        mut self,
        allowed_domains: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.allowed_domains = Some(allowed_domains.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `catalog`.
    #[must_use]
    #[inline]
    pub fn catalog(mut self, catalog: impl Into<Nullable<AgentCatalogSettings>>) -> Self {
        self.catalog = catalog.into();
        self
    }

    /// Preenche `close_message`.
    #[must_use]
    #[inline]
    pub fn close_message(mut self, close_message: impl Into<String>) -> Self {
        self.close_message = Some(close_message.into());
        self
    }

    /// Preenche `connection_ids`.
    #[must_use]
    #[inline]
    pub fn connection_ids(
        mut self,
        connection_ids: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.connection_ids = Some(connection_ids.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `facts`.
    #[must_use]
    #[inline]
    pub fn facts(mut self, facts: impl Into<String>) -> Self {
        self.facts = Some(facts.into());
        self
    }

    /// Preenche `greeting`.
    #[must_use]
    #[inline]
    pub fn greeting(mut self, greeting: impl Into<String>) -> Self {
        self.greeting = Some(greeting.into());
        self
    }

    /// Preenche `handoff_message`.
    #[must_use]
    #[inline]
    pub fn handoff_message(mut self, handoff_message: impl Into<String>) -> Self {
        self.handoff_message = Some(handoff_message.into());
        self
    }

    /// Preenche `handoff_phrases`.
    #[must_use]
    #[inline]
    pub fn handoff_phrases(
        mut self,
        handoff_phrases: impl Into<Nullable<BTreeMap<String, String>>>,
    ) -> Self {
        self.handoff_phrases = handoff_phrases.into();
        self
    }

    /// Preenche `instructions`.
    #[must_use]
    #[inline]
    pub fn instructions(mut self, instructions: impl Into<String>) -> Self {
        self.instructions = Some(instructions.into());
        self
    }

    /// Preenche `limits`.
    #[must_use]
    #[inline]
    pub fn limits(mut self, limits: impl Into<Nullable<AgentDailyLimits>>) -> Self {
        self.limits = limits.into();
        self
    }

    /// Preenche `max_replies`.
    #[must_use]
    #[inline]
    pub fn max_replies(mut self, max_replies: i32) -> Self {
        self.max_replies = Some(max_replies);
        self
    }

    /// Preenche `name`.
    #[must_use]
    #[inline]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Preenche `on_limit`.
    #[must_use]
    #[inline]
    pub fn on_limit(mut self, on_limit: AgentLimitAction) -> Self {
        self.on_limit = Some(on_limit);
        self
    }

    /// Preenche `persona`.
    #[must_use]
    #[inline]
    pub fn persona(mut self, persona: impl Into<String>) -> Self {
        self.persona = Some(persona.into());
        self
    }

    /// Preenche `schedule`.
    #[must_use]
    #[inline]
    pub fn schedule(mut self, schedule: impl Into<Nullable<AgentSchedule>>) -> Self {
        self.schedule = schedule.into();
        self
    }

    /// Preenche `scope`.
    #[must_use]
    #[inline]
    pub fn scope(mut self, scope: impl Into<Nullable<AgentTopicScope>>) -> Self {
        self.scope = scope.into();
        self
    }

    /// Preenche `send_protocol`.
    #[must_use]
    #[inline]
    pub fn send_protocol(mut self, send_protocol: impl Into<Nullable<bool>>) -> Self {
        self.send_protocol = send_protocol.into();
        self
    }

    /// Preenche `sensitive_topics_off`.
    #[must_use]
    #[inline]
    pub fn sensitive_topics_off(
        mut self,
        sensitive_topics_off: impl IntoIterator<Item = impl Into<AgentSensitiveTopic>>,
    ) -> Self {
        self.sensitive_topics_off =
            Some(sensitive_topics_off.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `slow_interval_minutes`.
    #[must_use]
    #[inline]
    pub fn slow_interval_minutes(mut self, slow_interval_minutes: i32) -> Self {
        self.slow_interval_minutes = Some(slow_interval_minutes);
        self
    }
}

/// Uma pergunta frequente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentFaq {
    /// A resposta (até 1.000 caracteres).
    pub answer: String,
    /// A pergunta (até 300 caracteres).
    pub question: String,
}

impl AgentFaq {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(answer: impl Into<String>, question: impl Into<String>) -> Self {
        Self {
            answer: answer.into(),
            question: question.into(),
        }
    }
}

string_enum! {
    /// O que o agente faz diante de um assunto proibido.
    pub enum AgentForbiddenTopicAction {
        Refuse = "refuse",
        Handoff = "handoff",
    }
}

/// Um áudio do cliente ouvido pelo atendente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentHeardAudio {
    /// Duração do áudio em milissegundos; 0 quando o formato não diz.
    pub duration_ms: i32,
    /// Quanto a transcrição levou, em milissegundos.
    pub latency_ms: i32,
    /// A mensagem no Social (Snowflake em texto).
    pub message_id: String,
    /// O modelo de transcrição.
    pub model: String,
    /// `transcribed`, ou por que não foi ouvido: `too_long`, `too_large`,
    /// `empty`, `unreadable`, `media_gone`, `unavailable`.
    pub outcome: String,
    /// A transcrição. Vazia quando não foi ouvido.
    pub text: String,
}

/// Um trecho da base encontrado pela busca.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentKnowledgeHit {
    /// O texto do trecho.
    pub content: String,
    /// O documento de onde saiu o trecho.
    pub document_id: String,
    /// O nome do documento.
    pub document_name: String,
    /// Os títulos acima do trecho ("Pet Shop > Preços"). Vazio: o trecho vem
    /// antes do primeiro título.
    pub heading_path: String,
    /// A posição do trecho dentro do documento (0 = o primeiro).
    pub ordinal: i32,
    /// Relevância relativa (maior é melhor), decimal em texto.
    pub score: String,
}

string_enum! {
    /// O que o agente faz ao atingir o teto de respostas seguidas.
    pub enum AgentLimitAction {
        Handoff = "handoff",
        Close = "close",
        Slow = "slow",
    }
}

/// Onde um agente é usado: a ligação de um consumidor (uma conexão do Social)
/// ao agente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentLink {
    /// O agente ligado.
    pub agent_id: String,
    /// O nome do agente, para a lista não precisar buscar cada um.
    pub agent_name: String,
    /// `true` = o agente atende este consumidor; `false` = pedido.
    pub authorized: bool,
    /// ID do consumidor (a conexão do Social).
    pub consumer_id: String,
    /// O tipo de consumidor (hoje, só `social_connection`).
    pub consumer_kind: AgentConsumerKind,
    /// A autorização viva; `null` = pedido esperando a Central.
    pub grant_id: Option<String>,
    /// ID da ligação (Snowflake). É o id do pedido quando `authorized` é
    /// `false`.
    pub id: String,
    /// Quando ligou (RFC 3339, UTC).
    pub linked_at: String,
    /// Quem ligou; `null` quando veio da migração.
    pub linked_by_member_id: Option<String>,
    /// `central`, `link`, `migration` ou `lazy`.
    pub linked_via: String,
    /// A grade do número; `null` = vale a do agente.
    pub schedule: Option<AgentSchedule>,
}

/// Página de ligações.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentLinksPage {
    /// As ligações da organização.
    pub items: Vec<AgentLink>,
    /// Cursor opaco da página seguinte. Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for AgentLinksPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for AgentLinksPage {
    type Item = AgentLink;
    fn into_items(self) -> Vec<AgentLink> {
        self.items
    }
}

/// Uma tentativa da cadeia de modelos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentModelAttempt {
    /// Quanto a tentativa levou, em milissegundos.
    pub latency_ms: i32,
    /// O modelo tentado (`provedor:modelo`, ou o nome do modelo proprietário).
    pub model: String,
    /// `ok`, `unavailable` ou `timeout`. Nunca o texto do provedor.
    pub outcome: String,
    /// O resultado fino: `ok`, `unavailable`, `timeout`,
    /// `invalid`, `capped` ou `skipped_open`. Valor desconhecido = leia como
    /// `unavailable`.
    pub outcome_code: String,
    /// O prazo aplicado ao degrau; 0 = sem prazo próprio.
    pub timeout_ms: i32,
}

/// O corpo do `PUT /v1/social/ai/agents/{id}/model`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentModelBody {
    /// Até 3 modelos do uso `attendance`, em ordem, sem repetir. Vazia
    /// apaga e o agente volta à cadeia da organização.
    pub model_ids: Vec<String>,
}

impl AgentModelBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(model_ids: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            model_ids: model_ids.into_iter().map(Into::into).collect(),
        }
    }
}

/// Uma faixa de horário, `HH:MM` (de `00:00` a `24:00`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentOpeningRange {
    /// Fecha (depois de abrir).
    pub closes: String,
    /// Abre.
    pub opens: String,
}

impl AgentOpeningRange {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(closes: impl Into<String>, opens: impl Into<String>) -> Self {
        Self {
            closes: closes.into(),
            opens: opens.into(),
        }
    }
}

/// A grade de atendimento do agente. Fora dela o agente não chama o
/// modelo: manda `off_hours_message` uma vez por conversa e por período
/// fechado, ou fica calado com a mensagem vazia. Quando a faixa abre, volta a
/// responder sozinho. Entra no corpo do agente e volta igual.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct AgentSchedule {
    /// O formato do horário do perfil. Dia ausente ou fechado = sem
    /// atendimento. Ligada, precisa de ao menos uma faixa.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub days: Option<Vec<AgentBusinessDay>>,
    /// Desligada = atende a qualquer hora.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// Até 500 caracteres. Vazio = calado fora do horário.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub off_hours_message: Option<String>,
    /// Fuso IANA (ex.: `America/Sao_Paulo`). Vazio = `America/Sao_Paulo`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
}

impl AgentSchedule {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            days: None,
            enabled: None,
            off_hours_message: None,
            timezone: None,
        }
    }

    /// Preenche `days`.
    #[must_use]
    #[inline]
    pub fn days(mut self, days: impl IntoIterator<Item = impl Into<AgentBusinessDay>>) -> Self {
        self.days = Some(days.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `enabled`.
    #[must_use]
    #[inline]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = Some(enabled);
        self
    }

    /// Preenche `off_hours_message`.
    #[must_use]
    #[inline]
    pub fn off_hours_message(mut self, off_hours_message: impl Into<String>) -> Self {
        self.off_hours_message = Some(off_hours_message.into());
        self
    }

    /// Preenche `timezone`.
    #[must_use]
    #[inline]
    pub fn timezone(mut self, timezone: impl Into<String>) -> Self {
        self.timezone = Some(timezone.into());
        self
    }
}

/// Busca na base de conhecimento de um agente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentSearchBody {
    /// Quantos trechos devolver. Ausente ou 0 = o padrão (5); teto 20.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub limit: Nullable<i32>,
    /// O texto procurado, como o cliente escreveria.
    pub query: String,
}

impl AgentSearchBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(query: impl Into<String>) -> Self {
        Self {
            query: query.into(),
            limit: Nullable::Absent,
        }
    }

    /// Preenche `limit`.
    #[must_use]
    #[inline]
    pub fn limit(mut self, limit: impl Into<Nullable<i32>>) -> Self {
        self.limit = limit.into();
        self
    }
}

/// O que a busca encontrou.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentSearchResult {
    /// As perguntas frequentes do perfil que casam com o texto (até 3), que o
    /// atendimento manda ao modelo antes dos trechos.
    pub faqs: Vec<AgentFaq>,
    /// Os trechos, do mais relevante para o menos.
    pub hits: Vec<AgentKnowledgeHit>,
}

/// Uma imagem do cliente vista pelo atendente. A imagem fica no
/// Files; aqui só o tipo e a descrição do modelo de visão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentSeenImage {
    /// A descrição. Vazia quando não foi vista.
    pub description: String,
    /// Quanto a leitura levou, em milissegundos.
    pub latency_ms: i32,
    /// A mensagem no Social (Snowflake em texto).
    pub message_id: String,
    /// O modelo de visão.
    pub model: String,
    /// O tipo, quando vista: `payment_receipt` (passa para humano),
    /// `product`, `document`, `other`. Ou por que não foi vista:
    /// `too_large`, `unreadable`, `media_gone`, `unavailable`.
    pub outcome: String,
}

string_enum! {
    /// Assunto sensível. Ligado, a mensagem do cliente que fala dele
    /// passa para humano sem chamar o modelo.
    pub enum AgentSensitiveTopic {
        Complaint = "complaint",
        Legal = "legal",
        Cancellation = "cancellation",
        Refund = "refund",
        PaymentIssue = "payment_issue",
        Fraud = "fraud",
        Emergency = "emergency",
    }
}

/// Liga ou pausa um agente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentSetStatusBody {
    /// `paused` ou `archived`. Ligar é `.../activate`.
    pub status: AgentStatusValue,
}

impl AgentSetStatusBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(status: AgentStatusValue) -> Self {
        Self { status }
    }
}

/// O corpo do `PUT /v1/social/ai/settings`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentSettingsBody {
    /// De 7 a 1825 dias.
    pub trail_retention_days: i32,
}

impl AgentSettingsBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(trail_retention_days: i32) -> Self {
        Self {
            trail_retention_days,
        }
    }
}

/// Os ajustes do Chat I.A. da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentSettingsDto {
    /// `false`: nunca gravado, valem os padrões da casa.
    pub customized: bool,
    /// O padrão da casa, para a tela mostrar.
    pub default_trail_retention_days: i32,
    /// Dias que o texto da trilha (resposta do agente, áudio transcrito e
    /// imagem descrita) fica guardado. Vencido, o texto é apagado e a linha
    /// fica (status, motivo, tokens).
    pub trail_retention_days: i32,
}

/// Uma rodada do simulador.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentSimulateBody {
    /// A conversa até aqui, mais antiga primeiro. Vazia = conversa nova.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub history: Option<Vec<AgentSimulatedMessage>>,
    /// A mensagem nova do cliente.
    pub message: String,
}

impl AgentSimulateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            history: None,
        }
    }

    /// Preenche `history`.
    #[must_use]
    #[inline]
    pub fn history(
        mut self,
        history: impl IntoIterator<Item = impl Into<AgentSimulatedMessage>>,
    ) -> Self {
        self.history = Some(history.into_iter().map(Into::into).collect());
        self
    }
}

/// Uma mensagem da conversa simulada até aqui.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentSimulatedMessage {
    /// `customer` ou `agent`.
    pub role: AgentSpeakerRole,
    /// O texto da mensagem.
    pub text: String,
}

impl AgentSimulatedMessage {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(role: AgentSpeakerRole, text: impl Into<String>) -> Self {
        Self {
            role,
            text: text.into(),
        }
    }
}

/// O desfecho de uma rodada do simulador.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentSimulation {
    /// `reply` (respondeu), `handoff` (passou para humano) ou `skip` (não fez
    /// nada).
    pub action: String,
    /// Os produtos do Catálogo mandados ao modelo (agente com catálogo).
    pub catalog_items: Vec<AgentCatalogItem>,
    /// O agente usa o Catálogo e ele não respondeu no prazo: a rodada seguiu
    /// sem preços.
    pub catalog_unavailable: bool,
    /// As perguntas frequentes do perfil que casaram com a mensagem.
    pub faqs: Vec<AgentFaq>,
    /// Quanto a rodada levou, em milissegundos.
    pub latency_ms: i32,
    /// O que o cliente leria.
    pub message: String,
    /// O modelo de linguagem que respondeu.
    pub model: String,
    /// O perfil da empresa entrou na rodada.
    pub profile_used: bool,
    /// Por que passou para humano ou por que a resposta foi barrada. Vazio em
    /// resposta normal.
    pub reason: String,
    /// Os trechos da base usados na resposta.
    pub sources: Vec<AgentKnowledgeHit>,
}

string_enum! {
    /// Quem falou uma mensagem da conversa simulada.
    pub enum AgentSpeakerRole {
        Customer = "customer",
        Agent = "agent",
    }
}

string_enum! {
    /// Situação pedida para o agente por `.../status`. Ligar não está aqui: é
    /// `.../activate`, com segundo fator.
    pub enum AgentStatusValue {
        Paused = "paused",
        Archived = "archived",
    }
}

/// O escopo do agente. Entra no corpo do agente e volta igual.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct AgentTopicScope {
    /// Só fala destes assuntos (até 10). Vazio = sem restrição. Pergunta fora
    /// deles recebe a recusa, com motivo `out_of_scope`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allowed_topics: Option<Vec<String>>,
    /// `refuse` (padrão) ou `handoff`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forbidden_action: Option<AgentForbiddenTopicAction>,
    /// Nunca fala disto (palavra ou expressão, até 30). Na mensagem do
    /// cliente, decide sem chamar o modelo, com motivo `forbidden_topic:<termo>`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forbidden_topics: Option<Vec<String>>,
    /// O que o cliente lê na recusa. Vazio = a padrão.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refusal_message: Option<String>,
}

impl AgentTopicScope {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            allowed_topics: None,
            forbidden_action: None,
            forbidden_topics: None,
            refusal_message: None,
        }
    }

    /// Preenche `allowed_topics`.
    #[must_use]
    #[inline]
    pub fn allowed_topics(
        mut self,
        allowed_topics: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.allowed_topics = Some(allowed_topics.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `forbidden_action`.
    #[must_use]
    #[inline]
    pub fn forbidden_action(mut self, forbidden_action: AgentForbiddenTopicAction) -> Self {
        self.forbidden_action = Some(forbidden_action);
        self
    }

    /// Preenche `forbidden_topics`.
    #[must_use]
    #[inline]
    pub fn forbidden_topics(
        mut self,
        forbidden_topics: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.forbidden_topics = Some(forbidden_topics.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `refusal_message`.
    #[must_use]
    #[inline]
    pub fn refusal_message(mut self, refusal_message: impl Into<String>) -> Self {
        self.refusal_message = Some(refusal_message.into());
        self
    }
}

/// Um turno do atendimento real.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentTurn {
    /// O agente que atendeu.
    pub agent_id: String,
    /// A conexão do Social por onde a conversa chegou.
    pub connection_id: String,
    /// A conversa do Social.
    pub conversation_id: String,
    /// Quando o turno nasceu (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Quando terminou (RFC3339). `null` = ainda na fila.
    pub finished_at: Option<DateTime<Utc>>,
    /// Os áudios do cliente que o turno ouviu: o texto que o
    /// agente leu veio de áudio transcrito, ou o áudio não foi ouvido.
    pub heard: Vec<AgentHeardAudio>,
    /// Identidade (Snowflake em texto).
    pub id: String,
    /// Quanto a resposta levou, em milissegundos.
    pub latency_ms: i32,
    /// O modelo de linguagem que respondeu.
    pub model: String,
    /// As tentativas da cadeia de modelos no turno, na ordem:
    /// por que o turno saiu no segundo modelo. Vazia em turno antigo.
    pub model_attempts: Vec<AgentModelAttempt>,
    /// Por que passou para humano, não respondeu ou falhou.
    pub reason: String,
    /// O que foi enviado (resposta ou mensagem de passagem).
    pub reply: String,
    /// As imagens do cliente que o turno viu: o tipo e a descrição
    /// que o agente leu no lugar da foto, ou por que não foi vista.
    pub seen: Vec<AgentSeenImage>,
    /// Nomes dos documentos dos trechos usados.
    pub sources: Vec<String>,
    /// `queued`, `replied`, `handed_off`, `skipped` ou `failed`.
    pub status: String,
    /// A última mensagem do cliente que o turno respondeu.
    pub trigger_message_id: String,
}

/// Página de turnos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentTurnsPage {
    /// Os turnos, mais novos primeiro.
    pub items: Vec<AgentTurn>,
    /// Cursor opaco da página seguinte. Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for AgentTurnsPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for AgentTurnsPage {
    type Item = AgentTurn;
    fn into_items(self) -> Vec<AgentTurn> {
        self.items
    }
}

/// Página de agentes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentsPage {
    /// Os agentes da organização.
    pub items: Vec<Agent>,
    /// Cursor opaco da página seguinte. Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for AgentsPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for AgentsPage {
    type Item = Agent;
    fn into_items(self) -> Vec<Agent> {
        self.items
    }
}

/// A cadeia de um uso.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiChainDto {
    /// O agente, na cadeia do agente.
    pub agent_id: Option<String>,
    /// A cadeia que vale agora, terminando no padrão proprietário: o modelo
    /// externo sem o aceite único já sai daqui.
    pub effective: Vec<AiChainStepDto>,
    /// A cadeia gravada para este dono, em ordem. Vazia = herda a de cima.
    pub model_ids: Vec<String>,
    /// O uso.
    pub purpose: AiPurposeDto,
    /// Quando gravou (RFC 3339). `null` sem cadeia gravada.
    pub set_at: Option<DateTime<Utc>>,
    /// Quem gravou (membro). `null` sem cadeia gravada.
    pub set_by_member_id: Option<String>,
    /// A cadeia gravada com o prazo de cada degrau, na ordem de
    /// `model_ids`.
    pub steps: Vec<AiChainSavedStepDto>,
}

/// Um degrau da cadeia gravada, com o prazo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiChainSavedStepDto {
    /// Id do modelo (snowflake em texto).
    pub model_id: String,
    /// O prazo do degrau em milissegundos. `null` = sem prazo próprio.
    pub timeout_ms: Option<i32>,
}

/// Um degrau da cadeia que vale agora.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiChainStepDto {
    /// O dado sai da Ferrazio.
    pub external: bool,
    /// Id do modelo (snowflake em texto).
    pub model_id: String,
    /// O nome na tela.
    pub name: String,
    /// Reais a cada 100 mil tokens (decimal em texto, duas casas). `null` =
    /// sem preço.
    pub price_per_100k_brl: Option<String>,
    /// O provedor.
    pub provider_name: String,
    /// De onde o degrau veio: `agent`, `organization`, `choice` (a escolha
    /// antiga), `default` (o padrão proprietário da Ferrazio: o último da cadeia
    /// gravada; sem cadeia, logo depois da escolha antiga) ou `automatic` (a
    /// reserva automática, do mais barato ao mais caro).
    pub source: String,
    /// O prazo do degrau em milissegundos. `null` = sem prazo
    /// próprio.
    pub timeout_ms: Option<i32>,
    /// O preço por tipo de token. `null` = cobra pelo por 100 mil.
    pub token_price: Option<AiTokenPriceDto>,
}

/// O corpo do `POST /v1/ai/guide/plans/{id}/execute`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiGuideExecutePlanBody {
    /// A prova devolvida por `POST /v1/auth/plan-proofs`.
    pub proof: String,
    /// Os passos a rodar agora, dos que a prova cobre. Sem a lista, todos.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub steps: Nullable<Vec<i32>>,
}

impl AiGuideExecutePlanBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(proof: impl Into<String>) -> Self {
        Self {
            proof: proof.into(),
            steps: Nullable::Absent,
        }
    }

    /// Preenche `steps`.
    #[must_use]
    #[inline]
    pub fn steps(mut self, steps: impl Into<Nullable<Vec<i32>>>) -> Self {
        self.steps = steps.into();
        self
    }
}

/// Um dado que o passo vai mandar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiGuidePlanField {
    /// O passo que vai criar o registro que entra aqui; o título dele está em
    /// `steps`. Ausente quando o valor já é conhecido.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_step: Option<i32>,
    /// O nome do campo, tirado do contrato da rota.
    pub label: String,
    /// O nome do registro, quando o valor é o id dele: lido agora, com a sessão
    /// da pessoa. Mostre os dois. Ausente quando não é id ou não há nome.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// `true`: o valor é um id e não deu para ler o nome. Mostre o id e avise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name_missing: Option<bool>,
    /// O valor.
    pub value: String,
}

string_enum! {
    /// O que a pessoa precisa fazer para o passo rodar.
    pub enum AiGuidePlanNeeds {
        None = "none",
        Approval = "approval",
        Otp = "otp",
    }
}

string_enum! {
    /// O estado do plano. `unknown`: um passo pode ou não ter valido; confira
    /// antes de pedir de novo.
    pub enum AiGuidePlanStatus {
        Proposed = "proposed",
        Running = "running",
        Done = "done",
        Failed = "failed",
        Refused = "refused",
        Expired = "expired",
        Unknown = "unknown",
    }
}

/// Um passo do plano.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiGuidePlanStep {
    /// Por que não deu, em frase pronta. `null` sem erro.
    pub error: Option<String>,
    /// Tudo o que ele manda, para a pessoa conferir.
    pub fields: Vec<AiGuidePlanField>,
    /// O nível de risco: 1 leitura, 2 escrita simples, 3 sensível, 4 crítico.
    pub level: i32,
    /// O que ele exige da pessoa.
    pub needs: AiGuidePlanNeeds,
    /// A ordem, a partir de 1.
    pub number: i32,
    /// Em que pé está.
    pub status: AiGuidePlanStepStatus,
    /// O que o passo faz, do mapa de risco.
    pub title: String,
}

string_enum! {
    /// O estado de um passo.
    pub enum AiGuidePlanStepStatus {
        Pending = "pending",
        Running = "running",
        Done = "done",
        Failed = "failed",
        Skipped = "skipped",
        Unknown = "unknown",
    }
}

/// Um modelo que a organização pode escolher num uso.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiModelOptionDto {
    /// A organização permite o modelo neste uso. Sem lista gravada, todos
    /// são permitidos.
    pub allowed: bool,
    /// A qualidade em texto, escrita pela Ferrazio.
    pub description: String,
    /// O dado do uso sai da Ferrazio: escolher exige o aceite.
    pub external: bool,
    /// Quando a organização deu o aceite único, no modelo externo (RFC 3339).
    /// `null` = sem aceite, ou modelo da casa.
    pub external_accepted_at: Option<String>,
    /// É o padrão do uso.
    pub is_default: bool,
    /// Id do modelo (snowflake em texto).
    pub model_id: String,
    /// O nome na tela.
    pub name: String,
    /// Reais a cada 100 mil tokens (decimal em texto, duas casas).
    pub price_per_100k_brl: String,
    /// O provedor, que o aceite do externo mostra.
    pub provider_name: String,
    /// É o que vale agora.
    pub selected: bool,
    /// O preço por tipo de token. `null` = cobra pelo por 100 mil
    /// (o câmbio do ciclo desligado ou fora).
    pub token_price: Option<AiTokenPriceDto>,
}

string_enum! {
    /// Onde o modelo entra.
    pub enum AiPurposeDto {
        Attendance = "attendance",
        Assistant = "assistant",
        LeadClassification = "lead_classification",
        Chat = "chat",
        Help = "help",
    }
}

/// O preço novo por tipo de token: reais por 1 milhão, com o
/// câmbio do ciclo do billing, a margem de segurança e a de lucro. O
/// `price_per_100k_brl` ao lado continua, derivado dele (a saída / 10).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiTokenPriceDto {
    /// Reais por 1M de tokens de entrada lidos do cache.
    pub cached_input_brl_per_million: String,
    /// O ciclo do câmbio.
    pub fx_cycle: NaiveDate,
    /// Reais por 1M de tokens de entrada fora do cache (decimal em texto).
    pub input_brl_per_million: String,
    /// Reais por 1M de tokens de saída.
    pub output_brl_per_million: String,
    /// O câmbio do ciclo ainda é provisório: o fechamento do mês acerta a
    /// diferença no saldo.
    pub provisional: bool,
}

/// O gasto de um agente no atendimento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiUsageAgentDto {
    /// ID do agente (Snowflake).
    pub agent_id: String,
    /// Nome; vazio quando o agente não existe mais.
    pub name: String,
    /// O gasto.
    pub totals: AiUsageTotalsDto,
}

/// Um dia de uma finalidade.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiUsageDayDto {
    /// `AAAA-MM-DD`, no fuso pedido.
    pub day: NaiveDate,
    /// `attendance` (Chat I.A.) ou `lead_classification` (Marketing).
    pub purpose: String,
    /// O gasto.
    pub totals: AiUsageTotalsDto,
}

/// O consumo de token da organização numa janela.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiUsageDto {
    /// Só o atendimento, quem gastou mais primeiro.
    pub agents: Vec<AiUsageAgentDto>,
    /// Por dia e finalidade, em ordem de dia; dia sem uso não aparece.
    pub days: Vec<AiUsageDayDto>,
    /// Primeiro dia lido.
    pub from: NaiveDate,
    /// O fuso resolvido.
    pub timezone: String,
    /// Último dia lido.
    pub to: NaiveDate,
    /// A janela inteira.
    pub totals: AiUsageTotalsDto,
}

/// Um gasto somado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiUsageTotalsDto {
    /// Chamadas ao modelo (turnos do atendimento, lotes de classificação).
    #[serde(with = "crate::wire::exact")]
    pub calls: i64,
    /// Tokens de entrada.
    #[serde(with = "crate::wire::exact")]
    pub input_tokens: i64,
    /// Tokens de saída.
    #[serde(with = "crate::wire::exact")]
    pub output_tokens: i64,
}

string_enum! {
    /// Tipo de pessoa do pagador: só documenta os valores, o fio é texto.
    pub enum BillingPersonType {
        Natural = "natural",
        Legal = "legal",
    }
}

string_enum! {
    /// Meio de uma compra que aceita o saldo pré-pago: só documenta os valores, o fio é texto.
    /// Boleto só a partir de R$ 100 e com endereço do pagador.
    pub enum BillingPurchaseMethod {
        Pix = "pix",
        Boleto = "boleto",
        Card = "card",
        Wallet = "wallet",
    }
}

string_enum! {
    /// Estado de uma compra, recarga ou licença: só documenta os valores, o fio é texto.
    pub enum BillingPurchaseStatus {
        Pending = "pending",
        Paid = "paid",
        Expired = "expired",
        Failed = "failed",
    }
}

/// O desafio 3-D Secure devolvido pelo pagamento.
///
/// ⚠️ Só aparece na resposta do pagamento que o criou. A leitura da cesta nunca
/// o traz: é credencial de uso único, não é gravada e a retentativa não a
/// reemite.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CardChallengeDto {
    /// Segredo com que o SDK abre o desafio no navegador.
    pub client_secret: Secret,
    /// Conta conectada em que o desafio vive (vazio = plataforma).
    pub connected_account: String,
}

/// A chave de tokenização publicada pela cesta.
///
/// ⚠️ Nada aqui é dado pessoal nem identificador NOSSO: a conta conectada é
/// identificador do **adquirente**, e o SDK do navegador precisa dela para
/// nascer no contexto certo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CheckoutCardKeyDto {
    /// Conta conectada em que a cobrança vai nascer (vazio = plataforma).
    ///
    /// 🚨 Sem ela o SDK inicializa no contexto errado e o token criado é
    /// recusado dentro da conta conectada com `Invalid token id`: a tela
    /// mostraria recusa do emissor num cartão bom.
    pub connected_account: String,
    /// Provedor roteado: o front escolhe por ele qual SDK carregar.
    pub provider_code: String,
    /// Chave publicável do adquirente.
    pub public_key: String,
    /// O ambiente tem sandbox ? Quando `true`, a página desenha
    /// campos de cartão próprios e tokeniza por
    /// `POST.../sandbox-card-token`: o cartão canônico do sandbox, cujo CVV
    /// escolhe o desfecho. Em produção é sempre `false`.
    pub sandbox: bool,
}

/// Uma coluna de dataset, com o que o montador pode fazer com ela.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DatasetColumnDto {
    /// Agregações aceitas (`sum`, `count`, `min`, `max`, `avg`).
    pub aggregations: Vec<ReportsAggregation>,
    /// `date`, `timestamp`, `decimal`, `int`, `bool`, `text` ou `enum`.
    pub column_type: ReportsColumnType,
    /// Valores aceitos quando o tipo é `enum`.
    pub enum_values: Vec<String>,
    /// Pode ser filtrada.
    pub filterable: bool,
    /// Pode agrupar.
    pub groupable: bool,
    /// Nome lógico da coluna.
    pub name: String,
    /// Pode aparecer como coluna do relatório.
    pub selectable: bool,
    /// Pode ordenar.
    pub sortable: bool,
}

/// Um dataset do montador.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DatasetDto {
    /// `true` quando um alerta por limite pode vigiar um salvo sobre este
    /// dataset (só dado de relatório; o de módulo é recusado com `422`).
    pub alertable: bool,
    /// Colunas.
    pub columns: Vec<DatasetColumnDto>,
    /// Nome do dataset (o `dataset` da especificação).
    pub name: String,
    /// Serviço de origem.
    pub source: String,
}

/// Datasets disponíveis (coleção pequena e fechada).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DatasetListDto {
    /// Datasets.
    pub items: Vec<DatasetDto>,
}

string_enum! {
    /// Tipo de uma conexão de banco anunciada pelo servidor: só documenta os valores, o fio é texto.
    pub enum FleetConnectionEngine {
        Postgres = "postgres",
        Mysql = "mysql",
        Mariadb = "mariadb",
        Sqlserver = "sqlserver",
        Oracle = "oracle",
    }
}

/// Uma chave pública Ed25519 no formato JWK/OKP (RFC 8037).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HookJwk {
    /// Algoritmo: sempre `EdDSA`.
    pub alg: String,
    /// Curva: sempre `Ed25519`.
    pub crv: String,
    /// Papel na janela: `future`, `current` ou `previous`. Apenas informativo.
    pub fz_role: HooksSigningKeyRole,
    /// Identificador da chave. É o valor do header `X-Ferrazio-Key-Id` das entregas
    /// que ela assina: case a chave por ele.
    pub kid: String,
    /// Tipo da chave: sempre `OKP`.
    pub kty: String,
    /// Uso: sempre `sig`.
    pub r#use: String,
    /// Chave pública (32 bytes) em base64url sem padding.
    pub x: String,
}

/// JSON Web Key Set com as chaves públicas de assinatura dos webhooks.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HookJwks {
    /// Até três chaves, da mais nova para a mais velha.
    pub keys: Vec<HookJwk>,
}

string_enum! {
    /// Papel de uma chave na janela de assinatura: só documenta os valores, o fio é texto.
    pub enum HooksSigningKeyRole {
        Future = "future",
        Current = "current",
        Previous = "previous",
    }
}

/// Corpo de `POST /v1/pay/sandbox/card-tokens`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IssueSandboxCardTokenBody {
    /// Código de segurança - é ELE que escolhe o desfecho.
    pub cvv: Secret,
    /// Mês de validade (1-12).
    pub expiry_month: i32,
    /// Ano de validade com quatro dígitos.
    pub expiry_year: i32,
    /// PAN do catálogo. Separadores são aceitos (é assim que se digita).
    pub pan: String,
}

impl IssueSandboxCardTokenBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        cvv: impl Into<Secret>,
        expiry_month: i32,
        expiry_year: i32,
        pan: impl Into<String>,
    ) -> Self {
        Self {
            cvv: cvv.into(),
            expiry_month,
            expiry_year,
            pan: pan.into(),
        }
    }
}

/// Um par da compra, como foi cobrado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LeadPackPairDto {
    /// Código IBGE do município.
    pub city_ibge: String,
    /// `quick`, `medium` ou `deep`.
    pub mode: String,
    /// Slug do nicho.
    pub niche_slug: String,
    /// Preço deste par, congelado na compra, decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub unit_price: Decimal,
}

/// Uma compra de pacotes de leads.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LeadPackPurchaseDto {
    /// Total cobrado (a soma dos pares), decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Linha digitável do boleto (47 dígitos). Vazio fora do boleto.
    pub boleto_line: String,
    /// PDF do boleto. Vazio fora do boleto.
    pub boleto_url: String,
    /// A campanha em que a captação roda. Vazio só nas compras
    /// de antes dela.
    pub campaign_id: String,
    /// Quando a compra foi aberta (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Moeda ISO 4217.
    pub currency: String,
    /// Quando a cobrança deixa de valer (RFC 3339). `null` = sem prazo conhecido.
    pub expires_at: Option<DateTime<Utc>>,
    /// Quando os pacotes chegaram à base de leads (RFC 3339). `null` = ainda
    /// não chegaram: pago e `null` significa entrega em andamento.
    pub fulfilled_at: Option<DateTime<Utc>>,
    /// Id da compra (Snowflake em texto).
    pub id: String,
    /// Só no `instagram`: o filtro de área da busca nova. Vazio = sem filtro.
    pub ig_area: String,
    /// Só no `instagram`: quantos blocos de 200 perfis. Zero no `business_search`.
    pub ig_blocks: i32,
    /// Só no `instagram`: a compra abriu a busca.
    pub ig_new_search: bool,
    /// Só no `instagram`: a busca salva que a compra continua ou abriu.
    pub ig_search_id: String,
    /// `pix`, `boleto`, `card` ou `wallet`.
    pub method: BillingPurchaseMethod,
    /// Pares cobrados, sem repetição, na ordem do pedido.
    pub pairs: Vec<LeadPackPairDto>,
    /// Valor do código vivo: o da recarga do que falta quando
    /// a compra por Pix ou boleto vai pelo saldo (`method = wallet` com
    /// `top_up_id`), senão o `amount`. A tela mostra este valor ao lado do
    /// Pix ou do boleto.
    #[serde(with = "crate::wire::exact")]
    pub payment_amount: Decimal,
    /// `business_search` (pares nicho x município) | `instagram` (blocos de 200 perfis; `pairs` vazio e `unit_price` o preço do bloco).
    pub product: String,
    /// Copia e cola do Pix. Vazio fora do Pix.
    pub qr_code: String,
    /// `pending` | `paid` | `expired` | `failed`.
    pub status: BillingPurchaseStatus,
    /// Recarga do saldo aberta pelo "pagar e rodar" (`auto_top_up`). Vazio sem
    /// recarga.
    pub top_up_id: String,
    /// Preço comum de um par, congelado na compra, decimal em texto. Vazio
    /// quando o carrinho mistura modos de preços diferentes (o preço de cada
    /// par está em `pairs[].unit_price`).
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub unit_price: Option<Decimal>,
}

/// Resposta das duas rotas de compra de pacotes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LeadPackPurchaseResponseDto {
    /// Segredo do desafio 3-D Secure, quando o emissor exigiu. Uso único.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card_authentication: Option<String>,
    /// A compra.
    pub purchase: LeadPackPurchaseDto,
}

/// Resposta quando MFA é necessário após login com credenciais válidas.
///
/// O login foi aceito mas a sessão completa não foi emitida ainda. O cliente
/// deve usar `mfa_challenge_token` para chamar `POST /auth/mfa/verify` com o
/// código TOTP. O `token` de sessão completo só é emitido após a verificação MFA.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MfaRequiredResponse {
    /// Token de challenge MFA (base64url, 44 chars). TTL: 5 minutos.
    /// Usado exclusivamente em `POST /auth/mfa/verify`. Não é um token de sessão -
    /// não pode ser usado para acessar rotas autenticadas.
    pub mfa_challenge_token: Secret,
    /// Sempre `true` nesta variante - discrimina da `LoginOkResponse`.
    pub mfa_required: bool,
    /// Discriminador da forma: sempre `mfa` nesta variante.
    pub step: String,
}

/// Início do login por passkey (`POST /v1/auth/passkeys/login/begin`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PasskeyAuthenticationBeginResponse {
    /// Snowflake (string decimal) do desafio pendente; reenviar no finish.
    pub auth_id: String,
    /// `RequestChallengeResponse` serializado em JSON, a entregar a
    /// `navigator.credentials.get`.
    pub options_json: String,
}

string_enum! {
    /// Estado do título a pagar: só documenta os valores, o fio é texto.
    pub enum PayPayableStatus {
        Open = "open",
        Partial = "partial",
        Paid = "paid",
        Overdue = "overdue",
        Canceled = "canceled",
        PendingApproval = "pending_approval",
        Rejected = "rejected",
    }
}

string_enum! {
    /// Cenário de teste do sandbox de cartão: só documenta os valores, o fio é texto.
    pub enum PaySandboxScenario {
        Approve = "approve",
        InsufficientFunds = "insufficient_funds",
        CardBlocked = "card_blocked",
        ExpiredCard = "expired_card",
        IncorrectCvc = "incorrect_cvc",
        Fraudulent = "fraudulent",
        ProcessingError = "processing_error",
        AcquirerUnavailable = "acquirer_unavailable",
        AuthenticationRequired = "authentication_required",
        DeclinesOnCharge = "declines_on_charge",
    }
}

/// Endereço do pagador, exigido pelo registro do boleto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PayerAddressBody {
    /// Cidade.
    pub city: String,
    /// Complemento. Opcional.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub complement: Option<String>,
    /// Bairro.
    pub neighborhood: String,
    /// Número (`S/N` quando não há).
    pub number: String,
    /// UF, duas letras.
    pub state: String,
    /// Logradouro.
    pub street: String,
    /// CEP, com ou sem hífen.
    pub zip_code: String,
}

impl PayerAddressBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(required: PayerAddressBodyRequired) -> Self {
        Self {
            city: required.city,
            neighborhood: required.neighborhood,
            number: required.number,
            state: required.state,
            street: required.street,
            zip_code: required.zip_code,
            complement: None,
        }
    }

    /// Preenche `complement`.
    #[must_use]
    #[inline]
    pub fn complement(mut self, complement: impl Into<String>) -> Self {
        self.complement = Some(complement.into());
        self
    }
}

/// Campos obrigatórios de [`PayerAddressBody`].
#[derive(Debug, Clone, PartialEq)]
pub struct PayerAddressBodyRequired {
    /// Cidade.
    pub city: String,
    /// Bairro.
    pub neighborhood: String,
    /// Número (`S/N` quando não há).
    pub number: String,
    /// UF, duas letras.
    pub state: String,
    /// Logradouro.
    pub street: String,
    /// CEP, com ou sem hífen.
    pub zip_code: String,
}

/// O desafio de prova de trabalho emitido.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PowChallengeDto {
    /// Quantos bits zero o digest precisa ter no começo.
    ///
    /// A conta é `SHA-256(seed + ":" + nonce)`, e o navegador incrementa o
    /// nonce até acertar.
    pub difficulty: i32,
    /// Quando o desafio deixa de servir (RFC 3339).
    pub expires_at: DateTime<Utc>,
    /// Identificador do desafio, para voltar junto com o nonce.
    pub id: String,
    /// A semente sorteada, 32 caracteres hexadecimais.
    pub seed: String,
}

/// 🚨 **É obrigatória, e a ausência recusa igual à prova errada** (`code`:
/// `bot_check_failed`). Se "sem prova" tivesse resposta própria, o robô saberia
/// exatamente qual campo omitir para descobrir o resto.
///
/// O par sai de `POST /v1/checkout/public/challenge` e serve **uma vez**: a
/// página resolve um desafio novo por escrita.
///
/// ⚠️ **O campo é opcional no SCHEMA de propósito**, e não porque a prova seja
/// dispensável: corpo sem `pow` precisa chegar ao serviço e voltar com a MESMA
/// recusa da prova errada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PowSolutionBody {
    /// O identificador do desafio, como ele saiu na emissão.
    pub challenge_id: String,
    /// O nonce que resolve a semente na dificuldade pedida.
    pub nonce: String,
}

impl PowSolutionBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(challenge_id: impl Into<String>, nonce: impl Into<String>) -> Self {
        Self {
            challenge_id: challenge_id.into(),
            nonce: nonce.into(),
        }
    }
}

/// Identificação do pagador.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PurchasePayerBody {
    /// Endereço de cobrança. Obrigatório no boleto, ignorado
    /// pelos outros meios.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub address: Nullable<PayerAddressBody>,
    /// CPF/CNPJ. Obrigatório: nenhum adquirente registra cobrança sem ele.
    pub document: String,
    /// Obrigatório: é por onde o instrumento e o recibo chegam.
    pub email: String,
    /// Nome como o pagador digitou.
    pub name: String,
    /// `natural` (CPF) ou `legal` (CNPJ).
    pub person_type: BillingPersonType,
    /// Telefone com DDD, com ou sem o +55. Obrigatório: o adquirente do Pix
    /// da plataforma recusa cobrança sem telefone do pagador.
    pub phone: String,
}

impl PurchasePayerBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        document: impl Into<String>,
        email: impl Into<String>,
        name: impl Into<String>,
        person_type: BillingPersonType,
        phone: impl Into<String>,
    ) -> Self {
        Self {
            document: document.into(),
            email: email.into(),
            name: name.into(),
            person_type,
            phone: phone.into(),
            address: Nullable::Absent,
        }
    }

    /// Preenche `address`.
    #[must_use]
    #[inline]
    pub fn address(mut self, address: impl Into<Nullable<PayerAddressBody>>) -> Self {
        self.address = address.into();
        self
    }
}

string_enum! {
    /// Agregação de uma coluna: só documenta os valores, o fio é texto.
    pub enum ReportsAggregation {
        Sum = "sum",
        Count = "count",
        Min = "min",
        Max = "max",
        Avg = "avg",
    }
}

string_enum! {
    /// Tipo lógico de uma coluna: só documenta os valores, o fio é texto.
    pub enum ReportsColumnType {
        Date = "date",
        Timestamp = "timestamp",
        Decimal = "decimal",
        Int = "int",
        Bool = "bool",
        Text = "text",
        Enum = "enum",
    }
}

/// Token de sandbox emitido.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SandboxCardTokenDto {
    /// Explicação do cenário em português.
    pub description: String,
    /// Cenário que este token vai produzir.
    pub scenario: PaySandboxScenario,
    /// Token opaco (prefixo `fzsbx_`). Vai em `card_token` na emissão da
    /// cobrança, exatamente como um token de adquirente.
    pub token: Secret,
}

/// Resposta de emissão de sessão sem campo de segundo fator.
///
/// É o corpo real de `POST /v1/auth/passkeys/authenticate/finish` e de
/// `POST /v1/auth/mfa/verify`: nos dois o segundo fator já foi resolvido antes
/// da chamada, então não há `mfa_required` nem `otp_required` para informar. A
/// `LoginOkResponse` não serve aqui, e declará-la faria a spec prometer dois
/// campos que nunca chegam.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SessionIssuedResponse {
    /// TTL restante da sessão, em segundos a partir desta resposta.
    #[serde(with = "crate::wire::exact")]
    pub expires_in: i64,
    /// Snowflake do tenant do usuário, em texto decimal.
    pub tenant_id: String,
    /// Campo `token`.
    pub token: Secret,
    /// Snowflake do usuário autenticado, em texto decimal.
    pub user_id: String,
}

/// Corpo de toda rota de importação de planilha.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SheetImportBody {
    /// O texto do arquivo CSV (`,` `;` ou TAB; a primeira linha preenchida é o
    /// cabeçalho). Até 5 MiB e 5 mil linhas.
    pub csv: String,
    /// `true` = só confere: valida cada linha e diz o que criaria, sem gravar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
}

impl SheetImportBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(csv: impl Into<String>) -> Self {
        Self {
            csv: csv.into(),
            dry_run: None,
        }
    }

    /// Preenche `dry_run`.
    #[must_use]
    #[inline]
    pub fn dry_run(mut self, dry_run: bool) -> Self {
        self.dry_run = Some(dry_run);
        self
    }
}

/// A chave que uma linha ganhou ou já tinha.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SheetImportKeyDto {
    /// A chave (o SKU, no catálogo).
    pub key: String,
    /// Linha no arquivo, contando o cabeçalho como 1.
    pub line: i32,
}

/// Uma linha recusada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SheetImportRejectionDto {
    /// Detalhe em texto.
    pub detail: String,
    /// Linha no arquivo, contando o cabeçalho como 1.
    pub line: i32,
    /// Motivo em código (`document_invalid`, `sku_not_found`...).
    pub reason: String,
}

/// O relatório de uma importação (ou da conferência, com `dry_run`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SheetImportReportDto {
    /// Linhas que criaram registro (na conferência: que criariam).
    pub created: i32,
    /// `true` quando nada foi gravado.
    pub dry_run: bool,
    /// Cabeçalhos que não são do modelo e foram ignorados.
    pub ignored_columns: Vec<String>,
    /// A chave natural de cada linha gravada ou já existente, quando o dono do
    /// dado a cria (o SKU que o catálogo deu a uma linha sem SKU). Vazio na
    /// conferência. Serve para encadear o saldo inicial sobre a planilha de
    /// produtos.
    pub keys: Vec<SheetImportKeyDto>,
    /// Linhas recusadas (total).
    pub rejected: i32,
    /// As primeiras 200 recusas, na ordem do arquivo.
    pub rejections: Vec<SheetImportRejectionDto>,
    /// Linhas de dado lidas.
    pub rows: i32,
    /// Linhas que já existiam e ficaram como estavam.
    pub unchanged: i32,
}

/// Corpo da edição do Markdown de um documento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UpdateDocumentMarkdown {
    /// O Markdown inteiro, que substitui o atual. O serviço normaliza e
    /// confere: até 1.000.000 de caracteres e pelo menos 20 de texto.
    pub markdown: String,
}

impl UpdateDocumentMarkdown {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(markdown: impl Into<String>) -> Self {
        Self {
            markdown: markdown.into(),
        }
    }
}

string_enum! {
    /// O tipo da tarefa.
    pub enum WorkTaskKind {
        Todo = "todo",
        Call = "call",
        Message = "message",
        Email = "email",
        Meeting = "meeting",
        Visit = "visit",
    }
}
