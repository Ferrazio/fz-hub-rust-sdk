//! Tipos do módulo `marketing`.
// Gerado por scripts/generate.ts. Não edite.

use crate::generated::shared::{BillingPurchaseMethod, PurchasePayerBody, WorkTaskKind};
use crate::types::{Nullable, Secret, string_enum};
use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

string_enum! {
    /// O canal de uma interação na linha do tempo: só documenta os
    /// valores, o fio é texto.
    pub enum MarketingActivityChannel {
        Call = "call",
        Meeting = "meeting",
        Visit = "visit",
        Email = "email",
        Whatsapp = "whatsapp",
        Other = "other",
        Empty = "",
    }
}

string_enum! {
    /// O fato de contato do lead num evento da linha do tempo: só
    /// documenta os valores, o fio é texto.
    pub enum MarketingActivityLeadStatus {
        New = "new",
        Contacted = "contacted",
        Replied = "replied",
        Invalid = "invalid",
        Empty = "",
    }
}

/// Um anúncio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingAd {
    /// Ainda no ar.
    pub active: bool,
    /// Anunciante.
    pub advertiser_id: String,
    /// Nome do anunciante.
    pub advertiser_name: String,
    /// Texto principal.
    pub body: String,
    /// Botão.
    pub cta: String,
    /// Dias no ar.
    pub days_running: i32,
    /// Descrição.
    pub description: String,
    /// `site`, `whatsapp`, `instagram`, `messenger`, `link-na-bio`,
    /// `formulario`, `telefone`, `facebook`, `nenhum`.
    pub destination_kind: MarketingAdDestinationKind,
    /// Destino do clique.
    pub destination_url: String,
    /// Domínio.
    pub domain: String,
    /// Favorito.
    pub favorite: bool,
    /// Primeira vez visto.
    pub first_seen_at: DateTime<Utc>,
    /// Identidade.
    pub id: String,
    /// A página de destino lida pelo Intel (`GET
    /// /v1/marketing/intel/landing-pages?id=`). Vazio = destino que não é site.
    pub landing_page_id: String,
    /// Última vez visto.
    pub last_seen_at: DateTime<Utc>,
    /// Id público na Biblioteca.
    pub library_id: String,
    /// Mídias guardadas.
    pub media: Vec<MarketingAdMedia>,
    /// Classe do modelo local. Vazio = não houve leitura.
    pub model_class: String,
    /// Por que o modelo decidiu.
    pub model_reason: String,
    /// Anotação.
    pub note: String,
    /// Produtos do perfil que o texto cita.
    pub products: Vec<String>,
    /// Classe da regra.
    pub rule_class: String,
    /// Quando começou (AAAA-MM-DD). `null` = a Biblioteca não informou.
    pub started_on: Option<NaiveDate>,
    /// Termos em que apareceu.
    pub terms: Vec<String>,
    /// Ameaça 1 a 5. 0 = sem nota.
    pub threat: i32,
    /// Título.
    pub title: String,
    /// Variações.
    pub variations: i32,
}

string_enum! {
    /// Para onde o anúncio manda o clique: só documenta os valores, o
    /// fio é texto.
    pub enum MarketingAdDestinationKind {
        Site = "site",
        Whatsapp = "whatsapp",
        Instagram = "instagram",
        Messenger = "messenger",
        LinkNaBio = "link-na-bio",
        Formulario = "formulario",
        Telefone = "telefone",
        Facebook = "facebook",
        Nenhum = "nenhum",
    }
}

/// Uma mídia de anúncio (sem os bytes).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingAdMedia {
    /// Identidade: é o `{id}` de `GET /v1/marketing/intel/media/{id}`.
    pub id: String,
    /// `image` ou `video_cover`.
    pub kind: MarketingAdMediaKind,
    /// Posição no cartão.
    pub position: i32,
}

string_enum! {
    /// O tipo de uma mídia de anúncio: só documenta os valores, o fio é
    /// texto.
    pub enum MarketingAdMediaKind {
        Image = "image",
        VideoCover = "video_cover",
    }
}

/// Inclusão no bloqueio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingAddToBlocklistBody {
    /// Um por item: telefone em qualquer formatação, `@perfil` ou e-mail.
    pub identifiers: Vec<String>,
    /// Anotação livre.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub note: Nullable<String>,
    /// Motivo.
    pub reason: MarketingBlockReason,
}

impl MarketingAddToBlocklistBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        identifiers: impl IntoIterator<Item = impl Into<String>>,
        reason: MarketingBlockReason,
    ) -> Self {
        Self {
            identifiers: identifiers.into_iter().map(Into::into).collect(),
            reason,
            note: Nullable::Absent,
        }
    }

    /// Preenche `note`.
    #[must_use]
    #[inline]
    pub fn note(mut self, note: impl Into<Nullable<String>>) -> Self {
        self.note = note.into();
        self
    }
}

/// Desfecho de uma inclusão no bloqueio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingAddToBlocklistResult {
    /// Identificadores novos no bloqueio.
    pub added: i32,
    /// Já estavam bloqueados.
    pub already_blocked: i32,
    /// Inscrições em curso encerradas pelo bloqueio.
    pub enrollments_stopped: i32,
    /// Itens que não viraram identificador válido, como vieram.
    pub invalid: Vec<String>,
}

/// Página de anúncios.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingAdsPage {
    /// Quantos favoritos a organização tem.
    pub favorites: i32,
    /// Os anúncios.
    pub items: Vec<MarketingAd>,
    /// Cursor opaco da página seguinte. Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for MarketingAdsPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for MarketingAdsPage {
    type Item = MarketingAd;
    fn into_items(self) -> Vec<MarketingAd> {
        self.items
    }
}

/// Um anunciante.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingAdvertiser {
    /// Anúncios vistos.
    pub ads: i32,
    /// Classe efetiva: `competitor`, `platform`, `course`, `software`,
    /// `blocked`, `no_offer`, `product_store`, `no_product`.
    pub class: String,
    /// Uma mídia para o cartão.
    pub cover: Option<MarketingAdMedia>,
    /// Identidade.
    pub id: String,
    /// Instagram achado nos anúncios.
    pub instagram: String,
    /// A classe veio de marcação manual.
    pub manual: bool,
    /// Nome da Página.
    pub name: String,
    /// Anotação.
    pub note: String,
    /// O que oferece, em poucas palavras.
    pub offer: String,
    /// URL da Página no Facebook.
    pub page_url: String,
    /// Preços citados.
    pub prices: Vec<String>,
    /// Anúncio mais antigo no ar (AAAA-MM-DD).
    pub since: String,
    /// Termos em que apareceu.
    pub terms: Vec<String>,
    /// Ameaça 1 a 5. 0 = sem nota.
    pub threat: i32,
    /// WhatsApp achado nos anúncios.
    pub whatsapp: String,
}

/// Um anunciante com os anúncios.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingAdvertiserDetail {
    /// Do mais novo para o mais antigo.
    pub ads: Vec<MarketingAd>,
    /// O anunciante.
    pub advertiser: MarketingAdvertiser,
}

string_enum! {
    /// Classe que a marcação manual aceita.
    pub enum MarketingAdvertiserMarkClass {
        Competitor = "competitor",
        Platform = "platform",
        Course = "course",
        Software = "software",
        Blocked = "blocked",
    }
}

/// Página de anunciantes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingAdvertisersPage {
    /// Contagem por classe (com o mesmo filtro, sem a classe).
    pub counts: Vec<MarketingClassCount>,
    /// Os anunciantes.
    pub items: Vec<MarketingAdvertiser>,
    /// Cursor opaco da página seguinte. Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for MarketingAdvertisersPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for MarketingAdvertisersPage {
    type Item = MarketingAdvertiser;
    fn into_items(self) -> Vec<MarketingAdvertiser> {
        self.items
    }
}

/// Uma linha da matriz de espaço livre.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingAngleRow {
    /// O anunciante (Snowflake string).
    pub advertiser_id: String,
    /// Anúncios dele em cada ângulo, na ordem de `angles`.
    pub counts: Vec<i32>,
    /// Nome.
    pub name: String,
}

/// Quanto um ângulo aparece no recorte.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingAngleUse {
    /// Anúncios que usam.
    pub ads: i32,
    /// Anunciantes com ao menos um anúncio no ângulo.
    pub advertisers: i32,
    /// Espaço livre: menos de 10% dos anunciantes do recorte usam.
    pub free: bool,
    /// O nome do ângulo.
    pub label: String,
}

/// Uma entrada do bloqueio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingBlockEntry {
    /// Quando entrou.
    pub created_at: DateTime<Utc>,
    /// Identidade.
    pub id: String,
    /// Normalizado: E.164, @ sem `@` minúsculo, ou e-mail minúsculo.
    pub identifier: String,
    /// `phone`, `instagram` ou `email`.
    pub kind: MarketingIdentifierKind,
    /// Anotação.
    pub note: String,
    /// `opt_out`, `manual`, `customer`, `complaint` ou `invalid`.
    pub reason: String,
}

/// Bloqueio de leads pela linha ou pelo lote.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingBlockLeads {
    /// O público. Exclusivo com `ids`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub filter: Nullable<MarketingLeadFilter>,
    /// Ids explícitos (até 5000). Exclusivo com `filter`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ids: Option<Vec<String>>,
    /// Anotação.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Motivo.
    pub reason: MarketingBlockReason,
}

impl MarketingBlockLeads {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(reason: MarketingBlockReason) -> Self {
        Self {
            reason,
            filter: Nullable::Absent,
            ids: None,
            note: None,
        }
    }

    /// Preenche `filter`.
    #[must_use]
    #[inline]
    pub fn filter(mut self, filter: impl Into<Nullable<MarketingLeadFilter>>) -> Self {
        self.filter = filter.into();
        self
    }

    /// Preenche `ids`.
    #[must_use]
    #[inline]
    pub fn ids(mut self, ids: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.ids = Some(ids.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `note`.
    #[must_use]
    #[inline]
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }
}

string_enum! {
    /// Motivo do bloqueio.
    pub enum MarketingBlockReason {
        OptOut = "opt_out",
        Manual = "manual",
        Customer = "customer",
        Complaint = "complaint",
        Invalid = "invalid",
    }
}

/// Página do bloqueio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingBlocklistPage {
    /// As entradas.
    pub items: Vec<MarketingBlockEntry>,
    /// Cursor opaco da página seguinte. Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for MarketingBlocklistPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for MarketingBlocklistPage {
    type Item = MarketingBlockEntry;
    fn into_items(self) -> Vec<MarketingBlockEntry> {
        self.items
    }
}

/// Mudança em lote de leads: pelos ids OU pelo filtro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct MarketingBulkUpdateLeads {
    /// Etiquetas a acrescentar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub add_tags: Option<Vec<String>>,
    /// O público. Exclusivo com `ids`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub filter: Nullable<MarketingLeadFilter>,
    /// Ids explícitos (até 5000). Exclusivo com `filter`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ids: Option<Vec<String>>,
    /// Texto do motivo de perda: só na opção que pede texto (o "Outro"),
    /// recusado em outra etapa.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lost_reason: Option<String>,
    /// O motivo da lista da organização (`GET /v1/marketing/loss-reasons`):
    /// obrigatório quando a etapa é de perda, recusado nas outras.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lost_reason_id: Option<String>,
    /// Anotação na linha do tempo de cada lead que mudou.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Novo responsável.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner_member_id: Option<String>,
    /// Nova prioridade. Ausente = não muda.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub priority: Nullable<MarketingLeadPriority>,
    /// Etiquetas a tirar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remove_tags: Option<Vec<String>>,
    /// `true` troca o responsável por `owner_member_id` (vazio = tira).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub set_owner: Option<bool>,
    /// Nova etapa do funil. Vazio = não muda.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stage_id: Option<String>,
    /// Novo status. Ausente = não muda.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub status: Nullable<MarketingLeadStatus>,
}

impl MarketingBulkUpdateLeads {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            add_tags: None,
            filter: Nullable::Absent,
            ids: None,
            lost_reason: None,
            lost_reason_id: None,
            note: None,
            owner_member_id: None,
            priority: Nullable::Absent,
            remove_tags: None,
            set_owner: None,
            stage_id: None,
            status: Nullable::Absent,
        }
    }

    /// Preenche `add_tags`.
    #[must_use]
    #[inline]
    pub fn add_tags(mut self, add_tags: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.add_tags = Some(add_tags.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `filter`.
    #[must_use]
    #[inline]
    pub fn filter(mut self, filter: impl Into<Nullable<MarketingLeadFilter>>) -> Self {
        self.filter = filter.into();
        self
    }

    /// Preenche `ids`.
    #[must_use]
    #[inline]
    pub fn ids(mut self, ids: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.ids = Some(ids.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `lost_reason`.
    #[must_use]
    #[inline]
    pub fn lost_reason(mut self, lost_reason: impl Into<String>) -> Self {
        self.lost_reason = Some(lost_reason.into());
        self
    }

    /// Preenche `lost_reason_id`.
    #[must_use]
    #[inline]
    pub fn lost_reason_id(mut self, lost_reason_id: impl Into<String>) -> Self {
        self.lost_reason_id = Some(lost_reason_id.into());
        self
    }

    /// Preenche `note`.
    #[must_use]
    #[inline]
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// Preenche `owner_member_id`.
    #[must_use]
    #[inline]
    pub fn owner_member_id(mut self, owner_member_id: impl Into<String>) -> Self {
        self.owner_member_id = Some(owner_member_id.into());
        self
    }

    /// Preenche `priority`.
    #[must_use]
    #[inline]
    pub fn priority(mut self, priority: impl Into<Nullable<MarketingLeadPriority>>) -> Self {
        self.priority = priority.into();
        self
    }

    /// Preenche `remove_tags`.
    #[must_use]
    #[inline]
    pub fn remove_tags(mut self, remove_tags: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.remove_tags = Some(remove_tags.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `set_owner`.
    #[must_use]
    #[inline]
    pub fn set_owner(mut self, set_owner: bool) -> Self {
        self.set_owner = Some(set_owner);
        self
    }

    /// Preenche `stage_id`.
    #[must_use]
    #[inline]
    pub fn stage_id(mut self, stage_id: impl Into<String>) -> Self {
        self.stage_id = Some(stage_id.into());
        self
    }

    /// Preenche `status`.
    #[must_use]
    #[inline]
    pub fn status(mut self, status: impl Into<Nullable<MarketingLeadStatus>>) -> Self {
        self.status = status.into();
        self
    }
}

/// Desfecho de um lote.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingBulkUpdateLeadsResult {
    /// Leads que casaram.
    pub matched: i32,
    /// Leads que de fato mudaram.
    pub updated: i32,
}

/// Uma campanha.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingCampaign {
    /// A configuração.
    pub config: MarketingCampaignConfig,
    /// Quando nasceu.
    pub created_at: DateTime<Utc>,
    /// Quando foi encerrada (RFC 3339). `null` = não foi.
    pub finished_at: Option<DateTime<Utc>>,
    /// Identidade.
    pub id: String,
    /// A etiqueta da lista própria da campanha (`campanha-<nome em slug>`),
    /// calculada pelo serviço: é a que a importação para a campanha aplica.
    pub list_tag: String,
    /// Quando começou a rodar (RFC 3339). `null` = nunca.
    pub started_at: Option<DateTime<Utc>>,
    /// Os números.
    pub stats: MarketingCampaignStats,
    /// `draft`, `running`, `paused` ou `finished`.
    pub status: MarketingCampaignStatus,
    /// Última alteração.
    pub updated_at: DateTime<Utc>,
}

/// Um candidato da campanha.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingCampaignCandidate {
    /// A campanha.
    pub campaign_id: String,
    /// Entrada na campanha, RFC 3339.
    pub created_at: DateTime<Utc>,
    /// `ai` ou `person`; vazio em `pending`.
    pub decided_by: String,
    /// O lead.
    pub lead_id: String,
    /// Nome do lead.
    pub lead_name: String,
    /// Telefone E.164; vazio quando não tem.
    pub lead_phone: String,
    /// Por que ficou fora (`blocked`, `no_phone`, `triage_rejected`,
    /// `below_min_fit`); vazio fora de `rejected`.
    pub reason: String,
    /// `pending`, `accepted`, `rejected` ou `error`.
    pub status: MarketingCandidateStatus,
    /// Última mudança, RFC 3339.
    pub updated_at: DateTime<Utc>,
    /// O veredito corrente da I.A.; ausente quando ainda não houve.
    pub verdict: Option<MarketingLeadVerdict>,
}

string_enum! {
    /// Por onde a campanha fala com o lead.
    pub enum MarketingCampaignChannel {
        Whatsapp = "whatsapp",
        Instagram = "instagram",
        WhatsappThenInstagram = "whatsapp_then_instagram",
    }
}

/// O classificador da campanha.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingCampaignClassifier {
    /// A campanha.
    pub campaign_id: String,
    /// Criação, RFC 3339.
    pub created_at: DateTime<Utc>,
    /// O corte pelo encaixe (0 a 100). Ausente = sem corte.
    pub min_fit: Option<i32>,
    /// As saídas pedidas: `temperature`, `area`, `fit`, `next_action`.
    pub outputs: Vec<String>,
    /// O que é um lead bom para a organização.
    pub prompt: String,
    /// Última mudança, RFC 3339.
    pub updated_at: DateTime<Utc>,
    /// Sobe a cada mudança. Vai de volta em `expected_version` no `PUT`.
    pub version: i32,
}

/// A configuração de uma campanha: o corpo do `POST`/`PUT` e o `config` da
/// resposta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct MarketingCampaignConfig {
    /// Canal da campanha. Ausente = `whatsapp`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub channel: Option<MarketingCampaignChannel>,
    /// Conexões de WhatsApp do Social em rodízio.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub connection_ids: Option<Vec<String>>,
    /// Teto de envios por dia da campanha inteira. 0 = só a cota das conexões.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub daily_cap: Option<i32>,
    /// Os funis em que o inscrito ganha cartão, em paralelo
    /// (`GET /v1/marketing/funnels`), de 1 a 5. Vazio = o funil padrão.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub funnel_ids: Option<Vec<String>>,
    /// Contas dedicadas de envio do Instagram (provedor `instagram_session`)
    /// em rodízio. Obrigatória quando o canal usa Instagram.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instagram_connection_ids: Option<Vec<String>>,
    /// Espaçamento máximo entre dois envios da mesma conexão, em segundos.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_interval_secs: Option<i32>,
    /// Espaçamento mínimo entre dois envios da mesma conexão, em segundos.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_interval_secs: Option<i32>,
    /// Nome interno.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Os passos da cadência.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub steps: Option<Vec<MarketingCampaignStep>>,
    /// Fuso IANA (`America/Sao_Paulo`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    /// Dias da semana ISO (1 = segunda.. 7 = domingo). Vazio = todos.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weekdays: Option<Vec<i32>>,
    /// Fim da janela, `HH:MM` (exclusivo).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window_end: Option<String>,
    /// Início da janela, `HH:MM`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window_start: Option<String>,
}

impl MarketingCampaignConfig {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            channel: None,
            connection_ids: None,
            daily_cap: None,
            funnel_ids: None,
            instagram_connection_ids: None,
            max_interval_secs: None,
            min_interval_secs: None,
            name: None,
            steps: None,
            timezone: None,
            weekdays: None,
            window_end: None,
            window_start: None,
        }
    }

    /// Preenche `channel`.
    #[must_use]
    #[inline]
    pub fn channel(mut self, channel: MarketingCampaignChannel) -> Self {
        self.channel = Some(channel);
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

    /// Preenche `daily_cap`.
    #[must_use]
    #[inline]
    pub fn daily_cap(mut self, daily_cap: i32) -> Self {
        self.daily_cap = Some(daily_cap);
        self
    }

    /// Preenche `funnel_ids`.
    #[must_use]
    #[inline]
    pub fn funnel_ids(mut self, funnel_ids: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.funnel_ids = Some(funnel_ids.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `instagram_connection_ids`.
    #[must_use]
    #[inline]
    pub fn instagram_connection_ids(
        mut self,
        instagram_connection_ids: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.instagram_connection_ids = Some(
            instagram_connection_ids
                .into_iter()
                .map(Into::into)
                .collect(),
        );
        self
    }

    /// Preenche `max_interval_secs`.
    #[must_use]
    #[inline]
    pub fn max_interval_secs(mut self, max_interval_secs: i32) -> Self {
        self.max_interval_secs = Some(max_interval_secs);
        self
    }

    /// Preenche `min_interval_secs`.
    #[must_use]
    #[inline]
    pub fn min_interval_secs(mut self, min_interval_secs: i32) -> Self {
        self.min_interval_secs = Some(min_interval_secs);
        self
    }

    /// Preenche `name`.
    #[must_use]
    #[inline]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Preenche `steps`.
    #[must_use]
    #[inline]
    pub fn steps(
        mut self,
        steps: impl IntoIterator<Item = impl Into<MarketingCampaignStep>>,
    ) -> Self {
        self.steps = Some(steps.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `timezone`.
    #[must_use]
    #[inline]
    pub fn timezone(mut self, timezone: impl Into<String>) -> Self {
        self.timezone = Some(timezone.into());
        self
    }

    /// Preenche `weekdays`.
    #[must_use]
    #[inline]
    pub fn weekdays(mut self, weekdays: impl IntoIterator<Item = impl Into<i32>>) -> Self {
        self.weekdays = Some(weekdays.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `window_end`.
    #[must_use]
    #[inline]
    pub fn window_end(mut self, window_end: impl Into<String>) -> Self {
        self.window_end = Some(window_end.into());
        self
    }

    /// Preenche `window_start`.
    #[must_use]
    #[inline]
    pub fn window_start(mut self, window_start: impl Into<String>) -> Self {
        self.window_start = Some(window_start.into());
        self
    }
}

/// Um gasto de marketing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingCampaignCost {
    /// Reais, decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Quando foi gravado (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Id.
    pub id: String,
    /// A campanha paga, como a organização a chama.
    pub name: String,
    /// Observação.
    pub notes: String,
    /// `manual` ou `ads_manager`.
    pub origin: String,
    /// Último dia, inclusivo (`AAAA-MM-DD`).
    pub period_end: NaiveDate,
    /// Primeiro dia, inclusivo (`AAAA-MM-DD`).
    pub period_start: NaiveDate,
    /// A origem de lead que o gasto traz (`meta_ads`, `business_search`...).
    pub source: String,
}

/// Um gasto digitado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingCampaignCostBody {
    /// Reais, decimal em texto com ponto (`"1500.50"`).
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// A campanha paga (até 200 caracteres).
    pub name: String,
    /// Observação (até 1000 caracteres).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// Último dia (`AAAA-MM-DD`), até 366 dias depois do primeiro.
    pub period_end: NaiveDate,
    /// Primeiro dia (`AAAA-MM-DD`).
    pub period_start: NaiveDate,
    /// A origem de lead (`manual`, `import`, `business_search`, `instagram`,
    /// `meta_ads`, `cnpj`, `referral`, `other`).
    pub source: String,
}

impl MarketingCampaignCostBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        amount: Decimal,
        name: impl Into<String>,
        period_end: NaiveDate,
        period_start: NaiveDate,
        source: impl Into<String>,
    ) -> Self {
        Self {
            amount,
            name: name.into(),
            period_end,
            period_start,
            source: source.into(),
            notes: None,
        }
    }

    /// Preenche `notes`.
    #[must_use]
    #[inline]
    pub fn notes(mut self, notes: impl Into<String>) -> Self {
        self.notes = Some(notes.into());
        self
    }
}

/// A exportação do Gerenciador de Anúncios.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingCampaignCostImportBody {
    /// O texto do CSV, até 2 MiB.
    pub csv: String,
}

impl MarketingCampaignCostImportBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(csv: impl Into<String>) -> Self {
        Self { csv: csv.into() }
    }
}

/// O resultado da importação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingCampaignCostImportResult {
    /// Gastos novos.
    pub created: i32,
    /// Linhas sem gasto, puladas.
    pub skipped: i32,
    /// Gastos que já existiam e tiveram o valor trocado.
    pub updated: i32,
}

/// Uma página de gastos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingCampaignCostPage {
    /// Do mais novo ao mais velho.
    pub items: Vec<MarketingCampaignCost>,
    /// Cursor opaco da página seguinte. Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for MarketingCampaignCostPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for MarketingCampaignCostPage {
    type Item = MarketingCampaignCost;
    fn into_items(self) -> Vec<MarketingCampaignCost> {
        self.items
    }
}

/// Os números de uma campanha.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingCampaignStats {
    /// Em cadência.
    #[serde(with = "crate::wire::exact")]
    pub active: i64,
    /// Bloqueados.
    #[serde(with = "crate::wire::exact")]
    pub blocked: i64,
    /// Receberam todos os passos.
    #[serde(with = "crate::wire::exact")]
    pub completed: i64,
    /// Inscritos.
    #[serde(with = "crate::wire::exact")]
    pub enrolled: i64,
    /// Falharam.
    #[serde(with = "crate::wire::exact")]
    pub failed: i64,
    /// Envios recusados, desde sempre.
    #[serde(with = "crate::wire::exact")]
    pub rejected_total: i64,
    /// Responderam.
    #[serde(with = "crate::wire::exact")]
    pub replied: i64,
    /// Envios aceitos hoje.
    #[serde(with = "crate::wire::exact")]
    pub sent_today: i64,
    /// Envios aceitos, desde sempre.
    #[serde(with = "crate::wire::exact")]
    pub sent_total: i64,
    /// Parados.
    #[serde(with = "crate::wire::exact")]
    pub stopped: i64,
}

string_enum! {
    /// A situação da campanha: só documenta os valores, o fio é texto.
    pub enum MarketingCampaignStatus {
        Draft = "draft",
        Running = "running",
        Paused = "paused",
        Finished = "finished",
    }
}

/// Um passo da cadência.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct MarketingCampaignStep {
    /// Espera, em horas, depois do passo anterior (no passo 1: da inscrição).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delay_hours: Option<i32>,
    /// Só sai depois que o lead responde; vem depois dos passos frios.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_reply: Option<bool>,
    /// Posição (1..20, sem buraco).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position: Option<i32>,
    /// Versões do texto; cada envio sorteia uma.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variants: Option<Vec<String>>,
}

impl MarketingCampaignStep {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            delay_hours: None,
            on_reply: None,
            position: None,
            variants: None,
        }
    }

    /// Preenche `delay_hours`.
    #[must_use]
    #[inline]
    pub fn delay_hours(mut self, delay_hours: i32) -> Self {
        self.delay_hours = Some(delay_hours);
        self
    }

    /// Preenche `on_reply`.
    #[must_use]
    #[inline]
    pub fn on_reply(mut self, on_reply: bool) -> Self {
        self.on_reply = Some(on_reply);
        self
    }

    /// Preenche `position`.
    #[must_use]
    #[inline]
    pub fn position(mut self, position: i32) -> Self {
        self.position = Some(position);
        self
    }

    /// Preenche `variants`.
    #[must_use]
    #[inline]
    pub fn variants(mut self, variants: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.variants = Some(variants.into_iter().map(Into::into).collect());
        self
    }
}

/// Página de campanhas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingCampaignsPage {
    /// As campanhas.
    pub items: Vec<MarketingCampaign>,
    /// Cursor opaco da página seguinte. Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for MarketingCampaignsPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for MarketingCampaignsPage {
    type Item = MarketingCampaign;
    fn into_items(self) -> Vec<MarketingCampaign> {
        self.items
    }
}

string_enum! {
    /// A situação de um candidato da campanha: só documenta os
    /// valores, o fio é texto.
    pub enum MarketingCandidateStatus {
        Pending = "pending",
        Accepted = "accepted",
        Rejected = "rejected",
        Error = "error",
    }
}

/// Página de candidatos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingCandidatesPage {
    /// Os candidatos, do lead mais novo para o mais velho.
    pub items: Vec<MarketingCampaignCandidate>,
    /// Cursor opaco da página seguinte. Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for MarketingCandidatesPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for MarketingCandidatesPage {
    type Item = MarketingCampaignCandidate;
    fn into_items(self) -> Vec<MarketingCampaignCandidate> {
        self.items
    }
}

/// Quantos anunciantes em cada classe.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingClassCount {
    /// A classe.
    pub class: String,
    /// Quantos.
    pub count: i32,
}

/// A conta antes de rodar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingClassificationEstimate {
    /// Valor estimado em reais, decimal em texto (vazio sem preço).
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub amount: Option<Decimal>,
    /// `true` quando os tokens por lead vêm da média das rodadas da
    /// organização; `false` quando é o teto.
    pub from_history: bool,
    /// Candidatos no escopo.
    pub leads: i32,
    /// Decididos por pessoa no escopo que a rodada deixa como estão sem
    /// `include_manual`.
    pub manual: i32,
    /// `false` enquanto o preço não existe: a rodada é recusada (412).
    pub price_defined: bool,
    /// Preço de 1.000 tokens em reais, decimal em texto (vazio sem preço).
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub price_per_1k: Option<Decimal>,
    /// Tokens estimados.
    #[serde(with = "crate::wire::exact")]
    pub tokens: i64,
    /// Tokens por lead usados na conta.
    pub tokens_per_lead: i32,
}

/// O pedido da estimativa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingClassificationEstimateBody {
    /// Julga também quem uma pessoa já decidiu.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include_manual: Option<bool>,
    /// Quais candidatos julgar: `all`, `pending`, `accepted`, `rejected` ou
    /// `error`.
    pub scope: String,
}

impl MarketingClassificationEstimateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(scope: impl Into<String>) -> Self {
        Self {
            scope: scope.into(),
            include_manual: None,
        }
    }

    /// Preenche `include_manual`.
    #[must_use]
    #[inline]
    pub fn include_manual(mut self, include_manual: bool) -> Self {
        self.include_manual = Some(include_manual);
        self
    }
}

/// Uma rodada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingClassificationRun {
    /// Ficaram aceitos.
    pub accepted: i32,
    /// Recarrega a falta no cartão guardado.
    pub auto_top_up: bool,
    /// Lotes concluídos.
    pub batches: i32,
    /// A campanha.
    pub campaign_id: String,
    /// A versão do classificador com que a rodada nasceu.
    pub classifier_version: i32,
    /// Criação, RFC 3339.
    pub created_at: DateTime<Utc>,
    /// Deram erro.
    pub errored: i32,
    /// O valor estimado mostrado antes do pedido.
    #[serde(with = "crate::wire::exact")]
    pub estimated_amount: Decimal,
    /// Candidatos no escopo quando a rodada nasceu.
    pub estimated_leads: i32,
    /// Fim, RFC 3339; `null` enquanto viva.
    pub finished_at: Option<DateTime<Utc>>,
    /// Id da rodada.
    pub id: String,
    /// Julga também quem uma pessoa já decidiu.
    pub include_manual: bool,
    /// Tokens de entrada.
    #[serde(with = "crate::wire::exact")]
    pub input_tokens: i64,
    /// Já decididos por pessoa que a rodada deixou como estavam.
    pub kept_manual: i32,
    /// Lotes em andamento.
    pub open_batches: i32,
    /// Tokens de saída.
    #[serde(with = "crate::wire::exact")]
    pub output_tokens: i64,
    /// Preço de 1.000 tokens congelado quando a rodada nasceu.
    #[serde(with = "crate::wire::exact")]
    pub price_per_1k: Decimal,
    /// Leads julgados.
    pub processed: i32,
    /// Ficaram recusados.
    pub rejected: i32,
    /// Quem pediu (id do usuário).
    pub requested_by: String,
    /// O escopo.
    pub scope: String,
    /// O que já foi cobrado, em reais.
    #[serde(with = "crate::wire::exact")]
    pub spent: Decimal,
    /// `queued`, `running`, `paused_no_balance`, `done`, `canceled` ou
    /// `failed`.
    pub status: MarketingClassificationRunStatus,
    /// Por que está como está (espera do modelo, saldo, falha).
    pub status_reason: String,
    /// Última mudança, RFC 3339.
    pub updated_at: DateTime<Utc>,
}

/// O pedido da rodada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingClassificationRunBody {
    /// Recarrega a falta no cartão guardado antes de pausar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_top_up: Option<bool>,
    /// A `version` do classificador que a tela leu.
    pub expected_version: i32,
    /// Julga também quem uma pessoa já decidiu.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include_manual: Option<bool>,
    /// Quais candidatos julgar: `all`, `pending`, `accepted`, `rejected` ou
    /// `error`.
    pub scope: String,
}

impl MarketingClassificationRunBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(expected_version: i32, scope: impl Into<String>) -> Self {
        Self {
            expected_version,
            scope: scope.into(),
            auto_top_up: None,
            include_manual: None,
        }
    }

    /// Preenche `auto_top_up`.
    #[must_use]
    #[inline]
    pub fn auto_top_up(mut self, auto_top_up: bool) -> Self {
        self.auto_top_up = Some(auto_top_up);
        self
    }

    /// Preenche `include_manual`.
    #[must_use]
    #[inline]
    pub fn include_manual(mut self, include_manual: bool) -> Self {
        self.include_manual = Some(include_manual);
        self
    }
}

string_enum! {
    /// A situação de uma rodada de classificação: só documenta os
    /// valores, o fio é texto.
    pub enum MarketingClassificationRunStatus {
        Queued = "queued",
        Running = "running",
        PausedNoBalance = "paused_no_balance",
        Done = "done",
        Canceled = "canceled",
        Failed = "failed",
    }
}

/// Página de rodadas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingClassificationRunsPage {
    /// As rodadas, da mais nova para a mais velha.
    pub items: Vec<MarketingClassificationRun>,
    /// Cursor opaco da página seguinte. Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for MarketingClassificationRunsPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for MarketingClassificationRunsPage {
    type Item = MarketingClassificationRun;
    fn into_items(self) -> Vec<MarketingClassificationRun> {
        self.items
    }
}

/// O classificador a gravar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingClassifierBody {
    /// A versão que a tela leu. Ausente ou 0 = a campanha não tinha.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub expected_version: Nullable<i32>,
    /// O corte pelo encaixe (0 a 100), só com a saída `fit`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub min_fit: Nullable<i32>,
    /// As saídas: `temperature`, `area`, `fit`, `next_action` (ao menos uma).
    pub outputs: Vec<String>,
    /// O que é um lead bom para a organização (1 a 4000 caracteres).
    pub prompt: String,
}

impl MarketingClassifierBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        outputs: impl IntoIterator<Item = impl Into<String>>,
        prompt: impl Into<String>,
    ) -> Self {
        Self {
            outputs: outputs.into_iter().map(Into::into).collect(),
            prompt: prompt.into(),
            expected_version: Nullable::Absent,
            min_fit: Nullable::Absent,
        }
    }

    /// Preenche `expected_version`.
    #[must_use]
    #[inline]
    pub fn expected_version(mut self, expected_version: impl Into<Nullable<i32>>) -> Self {
        self.expected_version = expected_version.into();
        self
    }

    /// Preenche `min_fit`.
    #[must_use]
    #[inline]
    pub fn min_fit(mut self, min_fit: impl Into<Nullable<i32>>) -> Self {
        self.min_fit = min_fit.into();
        self
    }
}

/// Uma coleta, como o cliente a vê.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingCollectionJob {
    /// Tentativas feitas.
    pub attempts: i32,
    /// Município (busca de empresas).
    pub city_ibge: String,
    /// Nome do município (busca de empresas).
    pub city_name: String,
    /// Quando entrou na fila.
    pub created_at: DateTime<Utc>,
    /// Quando terminou (RFC 3339). `null` = em curso.
    pub finished_at: Option<DateTime<Utc>>,
    /// Identidade.
    pub id: String,
    /// `deep` (todos os termos, grade, ficha), `medium` (primeiro termo, a
    /// lista da cidade e mais 4 pontos no teto) ou `quick` (a primeira lista
    /// só). Nos dois sem ficha cada lugar vai na sede mais próxima..
    pub mode: String,
    /// Nome do nicho (busca de empresas).
    pub niche_name: String,
    /// Nicho (busca de empresas).
    pub niche_slug: String,
    /// Andamento.
    pub progress: MarketingCollectionProgress,
    /// `business_search` ou `meta_ads`.
    pub source: String,
    /// Quando começou (RFC 3339). `null` = na fila.
    pub started_at: Option<DateTime<Utc>>,
    /// `queued`, `running`, `done`, `retrying`, `dead` ou `canceled`.
    pub status: MarketingCollectionJobStatus,
    /// Termo ou Página (anúncios).
    pub term: String,
    /// UF (busca de empresas).
    pub uf: String,
    /// Pacotes esperando esta coleta.
    pub waiting_packs: i32,
}

string_enum! {
    /// A situação de uma coleta: só documenta os valores, o fio é
    /// texto.
    pub enum MarketingCollectionJobStatus {
        Queued = "queued",
        Running = "running",
        Done = "done",
        Retrying = "retrying",
        Dead = "dead",
        Canceled = "canceled",
    }
}

/// O andamento de uma coleta, em contadores.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingCollectionProgress {
    /// Áreas da grade prontas.
    pub areas_done: i32,
    /// Áreas da grade no total (0 = sem grade).
    pub areas_total: i32,
    /// Termo em andamento.
    pub current_term: String,
    /// Fichas lidas até aqui.
    pub details_done: i32,
    /// Lugares (ou anúncios) encontrados até aqui.
    pub found: i32,
    /// Termos prontos.
    pub terms_done: i32,
    /// Termos no total.
    pub terms_total: i32,
}

/// A resposta aos toques de uma conexão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingConnectionReplies {
    /// A conexão (id do Social).
    pub connection_id: String,
    /// Desses, os que o lead respondeu.
    #[serde(with = "crate::wire::exact")]
    pub replied: i64,
    /// Toques enviados.
    #[serde(with = "crate::wire::exact")]
    pub sent: i64,
}

/// Uma linha da medição: uma origem, ou o total.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingCostLine {
    /// Custo por ganho (CAC); vazio sem base.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub cac: Option<Decimal>,
    /// Desses, os que receberam toque.
    #[serde(with = "crate::wire::exact")]
    pub contacted: i64,
    /// O gasto atribuído ao período, reais.
    #[serde(with = "crate::wire::exact")]
    pub cost: Decimal,
    /// Custo por conversa (lead que respondeu); vazio sem base.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub cost_per_conversation: Option<Decimal>,
    /// Custo por lead; vazio sem gasto ou sem lead.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub cpl: Option<Decimal>,
    /// Leads que entraram no período.
    #[serde(with = "crate::wire::exact")]
    pub leads: i64,
    /// Os que responderam alguma vez.
    #[serde(with = "crate::wire::exact")]
    pub replied: i64,
    /// A origem; vazio na linha do total.
    pub source: String,
    /// Os que chegaram alguma vez ao ganho.
    #[serde(with = "crate::wire::exact")]
    pub won: i64,
}

/// A medição do período.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingCostMetrics {
    /// Início do período (RFC 3339).
    pub from: DateTime<Utc>,
    /// Do nicho de mais leads ao de menos, até 50.
    pub niches: Vec<MarketingNicheCohort>,
    /// Da origem de mais gasto à de menos.
    pub sources: Vec<MarketingCostLine>,
    /// Fim do período (RFC 3339).
    pub to: DateTime<Utc>,
    /// Todas as origens.
    pub total: MarketingCostLine,
}

/// Uma faixa de contagem.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingCountBucket {
    /// Quantos.
    pub count: i32,
    /// Rótulo.
    pub label: String,
    /// Filtro de dias que a faixa representa (longevidade).
    pub max_days: Option<i32>,
    /// Filtro de dias que a faixa representa (longevidade).
    pub min_days: Option<i32>,
}

/// Termo novo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingCreateIntelTerm {
    /// Frase exata. Ausente = verdadeiro.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exact: Option<bool>,
    /// O grupo. Ausente: Página vira `brand`, o resto `direct`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub group: Nullable<MarketingIntelTermGroup>,
    /// É uma Página.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<bool>,
    /// Texto buscado, ou id numérico da Página quando `page` é verdadeiro.
    pub term: String,
}

impl MarketingCreateIntelTerm {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(term: impl Into<String>) -> Self {
        Self {
            term: term.into(),
            exact: None,
            group: Nullable::Absent,
            page: None,
        }
    }

    /// Preenche `exact`.
    #[must_use]
    #[inline]
    pub fn exact(mut self, exact: bool) -> Self {
        self.exact = Some(exact);
        self
    }

    /// Preenche `group`.
    #[must_use]
    #[inline]
    pub fn group(mut self, group: impl Into<Nullable<MarketingIntelTermGroup>>) -> Self {
        self.group = group.into();
        self
    }

    /// Preenche `page`.
    #[must_use]
    #[inline]
    pub fn page(mut self, page: bool) -> Self {
        self.page = Some(page);
        self
    }
}

/// O titular de um pedido.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct MarketingDataSubjectBody {
    /// Telefone em qualquer formatação, `@perfil` ou e-mail, um por item.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identifiers: Option<Vec<String>>,
    /// O lead de onde o pedido parte (os identificadores dele se somam).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub lead_id: Nullable<String>,
}

impl MarketingDataSubjectBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            identifiers: None,
            lead_id: Nullable::Absent,
        }
    }

    /// Preenche `identifiers`.
    #[must_use]
    #[inline]
    pub fn identifiers(mut self, identifiers: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.identifiers = Some(identifiers.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `lead_id`.
    #[must_use]
    #[inline]
    pub fn lead_id(mut self, lead_id: impl Into<Nullable<String>>) -> Self {
        self.lead_id = lead_id.into();
        self
    }
}

/// Quem o pedido alcança.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingDataSubjectSummary {
    /// Identificadores que já estão no bloqueio.
    pub blocked_identifiers: i32,
    /// Desses, os já apagados.
    pub deleted_leads: i32,
    /// Os identificadores do titular, normalizados (os dados, os do lead de
    /// partida e os dos leads alcançados).
    pub identifiers: Vec<String>,
    /// O que veio e não é telefone, e-mail nem @.
    pub invalid: Vec<String>,
    /// Leads da organização que casam, apagados inclusive.
    pub leads: i32,
}

/// A decisão à mão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingDecideCandidatesBody {
    /// `accept` ou `reject`.
    pub decision: String,
    /// Os leads (1 a 5000).
    pub lead_ids: Vec<String>,
}

impl MarketingDecideCandidatesBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        decision: impl Into<String>,
        lead_ids: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self {
            decision: decision.into(),
            lead_ids: lead_ids.into_iter().map(Into::into).collect(),
        }
    }
}

/// O que a decisão fez.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingDecideCandidatesResult {
    /// Candidatos que ficaram `accepted`.
    pub accepted: i32,
    /// Inscrições criadas ou reabertas.
    pub enrolled: i32,
    /// Leads pedidos que não são candidatos desta campanha.
    pub not_candidates: i32,
    /// Candidatos que ficaram `rejected` (pela decisão, bloqueio ou falta de
    /// telefone).
    pub rejected: i32,
    /// Aceitos que ficaram fora por bloqueio.
    pub skipped_blocked: i32,
    /// Aceitos que ficaram fora por falta de telefone.
    pub skipped_no_phone: i32,
    /// Inscrições ativas encerradas pela recusa.
    pub stopped: i32,
}

/// A roda da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingDistribution {
    /// Ligada.
    pub enabled: bool,
    /// Os lugares, na ordem da roda.
    pub members: Vec<MarketingDistributionMember>,
    /// RFC 3339; `null` = nunca gravada.
    pub updated_at: Option<DateTime<Utc>>,
    /// Quem gravou por último; vazio = nunca gravada.
    pub updated_by_member_id: String,
    /// Sobe a cada gravação; zero = nunca gravada.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

/// A roda inteira, com a versão lida.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingDistributionInput {
    /// Ligada: o lead novo sem responsável ganha um pela roda.
    pub enabled: bool,
    /// Os lugares, na ordem da roda (o primeiro ganha o empate), até 100.
    /// Ligada, precisa de pelo menos um que não esteja fora.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub members: Option<Vec<MarketingDistributionMemberInput>>,
    /// A `version` da leitura (zero = nunca gravada). Outra gravação depois
    /// dela = 409.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

impl MarketingDistributionInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(enabled: bool, version: i64) -> Self {
        Self {
            enabled,
            version,
            members: None,
        }
    }

    /// Preenche `members`.
    #[must_use]
    #[inline]
    pub fn members(
        mut self,
        members: impl IntoIterator<Item = impl Into<MarketingDistributionMemberInput>>,
    ) -> Self {
        self.members = Some(members.into_iter().map(Into::into).collect());
        self
    }
}

/// Um lugar da roda, com o que ele já recebeu.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingDistributionMember {
    /// Leads recebidos pela roda desde que entrou nela.
    #[serde(with = "crate::wire::exact")]
    pub assigned_count: i64,
    /// Fora agora.
    pub away: bool,
    /// RFC 3339; `null` = nunca recebeu.
    pub last_assigned_at: Option<DateTime<Utc>>,
    /// O membro.
    pub member_id: String,
    /// De 1 a 10.
    pub weight: i32,
}

/// Um lugar da roda, para gravar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingDistributionMemberInput {
    /// Fora agora (férias, pausa): não recebe. Ausente = não.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub away: Option<bool>,
    /// O membro (vínculo ativo na organização).
    pub member_id: String,
    /// De 1 a 10: a parte dele na volta. Ausente = 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weight: Option<i32>,
}

impl MarketingDistributionMemberInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(member_id: impl Into<String>) -> Self {
        Self {
            member_id: member_id.into(),
            away: None,
            weight: None,
        }
    }

    /// Preenche `away`.
    #[must_use]
    #[inline]
    pub fn away(mut self, away: bool) -> Self {
        self.away = Some(away);
        self
    }

    /// Preenche `weight`.
    #[must_use]
    #[inline]
    pub fn weight(mut self, weight: i32) -> Self {
        self.weight = Some(weight);
        self
    }
}

/// Os pares sugeridos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingDuplicateList {
    /// Até 50, do mais novo ao mais velho.
    pub items: Vec<MarketingDuplicatePair>,
}

/// Um par que parece o mesmo lead.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingDuplicatePair {
    /// A ficha mais antiga, que fica na mescla.
    pub keep: MarketingDuplicateSide,
    /// A que seria mesclada nela.
    pub merge: MarketingDuplicateSide,
    /// Os sinais: `name_city`, `email`, `website`.
    pub reasons: Vec<String>,
}

/// Um lado do par.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingDuplicateSide {
    /// Cidade.
    pub city: String,
    /// Quando entrou, RFC 3339.
    pub created_at: DateTime<Utc>,
    /// E-mail; vazio quando não tem.
    pub email: String,
    /// Id do lead.
    pub id: String,
    /// Nome (o da base quando a ficha não corrigiu).
    pub name: String,
    /// Telefone E.164; vazio quando não tem.
    pub phone: String,
    /// Origem (`manual`, `business_search`...).
    pub source: String,
    /// Nome da etapa de hoje.
    pub stage_name: String,
    /// UF.
    pub state: String,
    /// Site; vazio quando não tem.
    pub website: String,
}

/// Inscrição do público de um filtro numa campanha.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct MarketingEnrollLeadsBody {
    /// O público. Ausente = a base inteira (sem os bloqueados).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filter: Option<MarketingLeadFilter>,
    /// Teto desta inscrição. Ausente ou 0 = todos que casam.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub limit: Nullable<i32>,
}

impl MarketingEnrollLeadsBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            filter: None,
            limit: Nullable::Absent,
        }
    }

    /// Preenche `filter`.
    #[must_use]
    #[inline]
    pub fn filter(mut self, filter: MarketingLeadFilter) -> Self {
        self.filter = Some(filter);
        self
    }

    /// Preenche `limit`.
    #[must_use]
    #[inline]
    pub fn limit(mut self, limit: impl Into<Nullable<i32>>) -> Self {
        self.limit = limit.into();
        self
    }
}

/// Desfecho de uma inscrição de público.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingEnrollResult {
    /// Campanha com classificador: já eram candidatos.
    pub already_candidates: i32,
    /// Já estavam inscritos (não entram duas vezes).
    pub already_enrolled: i32,
    /// Campanha com classificador: entraram como candidatos
    /// `pending`, e não como inscrição. Só o aceito na triagem vira inscrição.
    pub candidates: i32,
    /// Inscritos agora.
    pub enrolled: i32,
    /// Fora por estar no bloqueio.
    pub skipped_blocked: i32,
    /// Fora por não ter telefone.
    pub skipped_no_phone: i32,
}

/// Um lead dentro de uma campanha.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingEnrollment {
    /// Campanha.
    pub campaign_id: String,
    /// Conexão fixada depois do primeiro envio.
    pub connection_id: String,
    /// Quando foi inscrito.
    pub enrolled_at: DateTime<Utc>,
    /// Quando terminou (RFC 3339). `null` = em curso.
    pub finished_at: Option<DateTime<Utc>>,
    /// Identidade.
    pub id: String,
    /// Último erro, quando houve.
    pub last_error: String,
    /// Lead.
    pub lead_id: String,
    /// Nome do lead.
    pub lead_name: String,
    /// Telefone do lead.
    pub lead_phone: String,
    /// Quando o próximo passo sai.
    pub next_run_at: DateTime<Utc>,
    /// Próximo passo a sair (1-based).
    pub next_step: i32,
    /// `active`, `completed`, `replied`, `stopped`, `blocked` ou `failed`.
    pub status: MarketingEnrollmentStatus,
}

string_enum! {
    /// A situação do lead na campanha: só documenta os valores, o fio
    /// é texto.
    pub enum MarketingEnrollmentStatus {
        Active = "active",
        Completed = "completed",
        Replied = "replied",
        Stopped = "stopped",
        Blocked = "blocked",
        Failed = "failed",
    }
}

/// Página de inscrições.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingEnrollmentsPage {
    /// As inscrições.
    pub items: Vec<MarketingEnrollment>,
    /// Cursor opaco da página seguinte. Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for MarketingEnrollmentsPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for MarketingEnrollmentsPage {
    type Item = MarketingEnrollment;
    fn into_items(self) -> Vec<MarketingEnrollment> {
        self.items
    }
}

/// O pedido de eliminação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct MarketingEraseDataSubjectBody {
    /// Bloqueia os identificadores na mesma transação (motivo `opt_out`).
    /// Ausente = `true`: sem o bloqueio, a próxima importação traz o titular
    /// de volta.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub block: Option<bool>,
    /// Telefone em qualquer formatação, `@perfil` ou e-mail, um por item.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identifiers: Option<Vec<String>>,
    /// O lead de onde o pedido parte.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub lead_id: Nullable<String>,
}

impl MarketingEraseDataSubjectBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            block: None,
            identifiers: None,
            lead_id: Nullable::Absent,
        }
    }

    /// Preenche `block`.
    #[must_use]
    #[inline]
    pub fn block(mut self, block: bool) -> Self {
        self.block = Some(block);
        self
    }

    /// Preenche `identifiers`.
    #[must_use]
    #[inline]
    pub fn identifiers(mut self, identifiers: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.identifiers = Some(identifiers.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `lead_id`.
    #[must_use]
    #[inline]
    pub fn lead_id(mut self, lead_id: impl Into<Nullable<String>>) -> Self {
        self.lead_id = lead_id.into();
        self
    }
}

/// O que a eliminação fez.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingEraseDataSubjectResult {
    /// Atividades da linha do tempo com o texto apagado.
    pub activities: i32,
    /// Identificadores que entraram no bloqueio agora.
    pub blocked: i32,
    /// Inscrições limpas.
    pub enrollments: i32,
    /// Leads anonimizados.
    pub leads: i32,
    /// Toques com o texto apagado.
    pub touches: i32,
}

/// Um valor distinto e quantos leads o têm.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingFacet {
    /// Quantos leads o têm.
    #[serde(with = "crate::wire::exact")]
    pub count: i64,
    /// O valor.
    pub value: String,
}

/// Um envio visto pelo formulário: quem mandou e o que mandou.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingFormSubmissionEntry {
    /// O envio (a atribuição que o guarda).
    pub id: String,
    /// O lead que o envio criou ou tocou.
    pub lead_id: String,
    /// O nome do lead hoje.
    pub lead_name: String,
    /// O envio, como a ficha do lead o mostra.
    pub submission: MarketingLeadFormSubmission,
}

/// Uma página dos envios de um formulário.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingFormSubmissionPage {
    /// Do mais novo ao mais velho; só leads vivos.
    pub items: Vec<MarketingFormSubmissionEntry>,
    /// Cursor da página seguinte; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for MarketingFormSubmissionPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for MarketingFormSubmissionPage {
    type Item = MarketingFormSubmissionEntry;
    fn into_items(self) -> Vec<MarketingFormSubmissionEntry> {
        self.items
    }
}

/// O funil da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingFunnel {
    /// De qual funil são as etapas.
    pub funnel_id: String,
    /// O nome dele.
    pub funnel_name: String,
    /// É o funil padrão.
    pub is_default: bool,
    /// A soma do valor das etapas em andamento, em reais (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub open_value: Decimal,
    /// As etapas, na ordem.
    pub stages: Vec<MarketingStage>,
    /// A soma de valor x probabilidade das etapas em andamento que têm
    /// probabilidade, arredondada ao centavo (metade ao par).
    #[serde(with = "crate::wire::exact")]
    pub weighted_value: Decimal,
}

/// O cartão de um lead num funil.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingFunnelCard {
    /// A campanha que trouxe o lead para este funil. `null` = nenhuma.
    pub campaign_id: Option<String>,
    /// Quando o cartão nasceu (RFC 3339).
    pub created_at: String,
    /// O funil.
    pub funnel_id: String,
    /// O nome do funil agora.
    pub funnel_name: String,
    /// Id do cartão (no funil padrão, o do lead).
    pub id: String,
    /// O funil é o padrão.
    pub is_default: bool,
    /// O lead.
    pub lead_id: String,
    /// O motivo da perda. `null` fora de etapa de perda.
    pub lost_reason: Option<String>,
    /// A opção da lista de motivos. `null` sem ela.
    pub lost_reason_id: Option<String>,
    /// Quando entrou na etapa (RFC 3339).
    pub stage_entered_at: String,
    /// A etapa.
    pub stage_id: String,
    /// `open`, `won` ou `lost`.
    pub stage_kind: MarketingStageKind,
    /// O nome da etapa agora.
    pub stage_name: String,
}

/// Os cartões de um lead.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingFunnelCards {
    /// Um por funil vivo, o padrão primeiro.
    pub items: Vec<MarketingFunnelCard>,
}

/// Um funil da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingFunnelInfo {
    /// Cartões de leads vivos.
    #[serde(with = "crate::wire::exact")]
    pub card_count: i64,
    /// Id (Snowflake).
    pub id: String,
    /// O "Funil da empresa": todo lead tem cartão nele, e ele não se remove.
    pub is_default: bool,
    /// Nome.
    pub name: String,
    /// Ordem na lista (o padrão primeiro).
    pub position: i32,
    /// Etapas.
    pub stage_count: i32,
}

/// Um funil novo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingFunnelInput {
    /// Funil cujas etapas o novo copia. Ausente = as etapas padrão.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copy_from: Option<String>,
    /// Nome, de 1 a 60 caracteres, único sem caixa entre os funis vivos.
    pub name: String,
}

impl MarketingFunnelInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            copy_from: None,
        }
    }

    /// Preenche `copy_from`.
    #[must_use]
    #[inline]
    pub fn copy_from(mut self, copy_from: impl Into<String>) -> Self {
        self.copy_from = Some(copy_from.into());
        self
    }
}

/// O painel do funil no recorte.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingFunnelMetrics {
    /// A resposta por conexão, da que mais enviou à que menos.
    pub connections: Vec<MarketingConnectionReplies>,
    /// A mediana, em segundos, da entrada até o primeiro ganho. Ausente sem
    /// ganho.
    #[serde(default, with = "crate::wire::exact")]
    pub cycle_median_seconds: Option<i64>,
    /// Quantos ganhos entraram na mediana.
    #[serde(with = "crate::wire::exact")]
    pub cycle_sample: i64,
    /// Leads que entraram no período.
    #[serde(with = "crate::wire::exact")]
    pub entered: i64,
    /// Leads do período que ainda estão entrando no funil (o funil está no
    /// quadro e o cartão deles não voltou): fora de todas as contas.
    #[serde(with = "crate::wire::exact")]
    pub entering: i64,
    /// Início do período (RFC 3339).
    pub from: DateTime<Utc>,
    /// Os motivos de perda, do mais frequente ao menos.
    pub losses: Vec<MarketingLossReasonCount>,
    /// Estão agora numa etapa de perda.
    #[serde(with = "crate::wire::exact")]
    pub lost: i64,
    /// Estão agora numa etapa em andamento.
    #[serde(with = "crate::wire::exact")]
    pub open: i64,
    /// As etapas de hoje, na ordem.
    pub stages: Vec<MarketingFunnelStageMetrics>,
    /// Fim do período (RFC 3339).
    pub to: DateTime<Utc>,
    /// A resposta por campanha, passo e variação.
    pub variants: Vec<MarketingVariantReplies>,
    /// Estão agora numa etapa de ganho.
    #[serde(with = "crate::wire::exact")]
    pub won: i64,
    /// Chegaram alguma vez ao ganho.
    #[serde(with = "crate::wire::exact")]
    pub won_ever: i64,
}

/// O nome novo de um funil.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingFunnelRename {
    /// Nome, de 1 a 60 caracteres.
    pub name: String,
}

impl MarketingFunnelRename {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }
}

/// Uma etapa de hoje no painel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingFunnelStageMetrics {
    /// Só em andamento: passaram dela (chegaram adiante ou ganharam). A
    /// conversão da etapa é `advanced / reached`.
    #[serde(with = "crate::wire::exact")]
    pub advanced: i64,
    /// A cor de hoje.
    pub color: String,
    /// Só em andamento: perdidos que pararam nela.
    #[serde(with = "crate::wire::exact")]
    pub dropped: i64,
    /// `open`, `won` ou `lost`.
    pub kind: MarketingStageKind,
    /// Só em andamento: a mediana, em segundos, do tempo na etapa das
    /// passagens que já saíram dela. Ausente sem passagem encerrada.
    #[serde(default, with = "crate::wire::exact")]
    pub median_seconds: Option<i64>,
    /// O nome de hoje.
    pub name: String,
    /// Leads da coorte nela agora.
    #[serde(with = "crate::wire::exact")]
    pub now_in: i64,
    /// A posição no funil.
    pub position: i32,
    /// Só em andamento: chegaram a ela ou além.
    #[serde(with = "crate::wire::exact")]
    pub reached: i64,
    /// A etapa.
    pub stage_id: String,
    /// Quantas passagens encerradas entraram na mediana.
    #[serde(with = "crate::wire::exact")]
    pub time_sample: i64,
}

/// Os funis da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingFunnels {
    /// O padrão primeiro, depois na ordem.
    pub items: Vec<MarketingFunnelInfo>,
}

string_enum! {
    /// O tipo do identificador bloqueado: só documenta os valores, o
    /// fio é texto.
    pub enum MarketingIdentifierKind {
        Phone = "phone",
        Instagram = "instagram",
        Email = "email",
    }
}

/// Importação de leads: uma planilha CSV **ou** uma lista JSON (um dos dois).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct MarketingImportLeadsBody {
    /// Importa direto para esta campanha (rascunho, pausada ou rodando): os
    /// leads ganham a etiqueta da lista da campanha e são inscritos. Exige
    /// também `marketing.campaigns.write`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub campaign_id: Nullable<String>,
    /// Coluna do arquivo → campo. Ausente = detecção pelo cabeçalho. Só no
    /// CSV.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub column_map: Option<BTreeMap<String, String>>,
    /// O texto do arquivo CSV (UTF-8, `,` `;` ou TAB). Até 5 MiB. Exclusivo
    /// com `leads`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub csv: Nullable<String>,
    /// Os leads já em campos, até 5000 por chamada. Exclusivo com `csv`;
    /// `status` é ignorado.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub leads: Nullable<Vec<MarketingLeadInput>>,
    /// Origem gravada em todo lead importado. Ausente = `import`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub source: Nullable<MarketingLeadSource>,
    /// Etiquetas aplicadas a todo lead importado (ex.: o nome da lista).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// Lead já existente tem os campos vazios completados.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub update_existing: Nullable<bool>,
}

impl MarketingImportLeadsBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            campaign_id: Nullable::Absent,
            column_map: None,
            csv: Nullable::Absent,
            leads: Nullable::Absent,
            source: Nullable::Absent,
            tags: None,
            update_existing: Nullable::Absent,
        }
    }

    /// Preenche `campaign_id`.
    #[must_use]
    #[inline]
    pub fn campaign_id(mut self, campaign_id: impl Into<Nullable<String>>) -> Self {
        self.campaign_id = campaign_id.into();
        self
    }

    /// Preenche `column_map`.
    #[must_use]
    #[inline]
    pub fn column_map(mut self, column_map: BTreeMap<String, String>) -> Self {
        self.column_map = Some(column_map);
        self
    }

    /// Preenche `csv`.
    #[must_use]
    #[inline]
    pub fn csv(mut self, csv: impl Into<Nullable<String>>) -> Self {
        self.csv = csv.into();
        self
    }

    /// Preenche `leads`.
    #[must_use]
    #[inline]
    pub fn leads(mut self, leads: impl Into<Nullable<Vec<MarketingLeadInput>>>) -> Self {
        self.leads = leads.into();
        self
    }

    /// Preenche `source`.
    #[must_use]
    #[inline]
    pub fn source(mut self, source: impl Into<Nullable<MarketingLeadSource>>) -> Self {
        self.source = source.into();
        self
    }

    /// Preenche `tags`.
    #[must_use]
    #[inline]
    pub fn tags(mut self, tags: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.tags = Some(tags.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `update_existing`.
    #[must_use]
    #[inline]
    pub fn update_existing(mut self, update_existing: impl Into<Nullable<bool>>) -> Self {
        self.update_existing = update_existing.into();
        self
    }
}

/// Uma linha recusada da importação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingImportRejection {
    /// Detalhe legível.
    pub detail: String,
    /// CSV: linha no arquivo, contando o cabeçalho como 1. JSON: posição na
    /// lista, a partir de 1.
    pub line: i32,
    /// Motivo em código (`phone_invalid`, `no_contact`, `blocked`,
    /// `duplicate_in_file`, `rating_invalid`, `external_id_invalid`,
    /// `consent_invalid`, `row_malformed`).
    pub reason: String,
}

/// Relatório da importação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingImportReport {
    /// Leads criados.
    pub created: i32,
    /// Cabeçalho → campo, como foi interpretado.
    pub detected_columns: BTreeMap<String, String>,
    /// A inscrição na campanha, só quando o pedido trouxe `campaign_id`.
    pub enrollment: Option<MarketingEnrollResult>,
    /// A etiqueta da lista da campanha aplicada, só com `campaign_id`.
    pub list_tag: Option<String>,
    /// Linhas recusadas (contagem total).
    pub rejected: i32,
    /// Motivos, no máximo 200.
    pub rejections: Vec<MarketingImportRejection>,
    /// Linhas de dados lidas.
    pub rows: i32,
    /// Leads existentes sem mudança.
    pub unchanged: i32,
    /// Leads existentes completados.
    pub updated: i32,
}

/// A captação andando.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingInstagramActivity {
    /// As listas sendo lidas agora.
    pub crawling: Vec<MarketingInstagramFollowCrawl>,
    /// A árvore por camada, da semente para baixo.
    pub depths: Vec<MarketingInstagramDepthCount>,
    /// Jobs que falharam nas últimas 24 horas.
    pub jobs_failed_day: i32,
    /// Jobs de leitura abertos agora.
    pub jobs_open: i32,
    /// Última leitura (RFC 3339; ausente = nenhuma).
    pub last_read_at: Option<DateTime<Utc>>,
    /// A fila a ler por origem.
    pub origins: Vec<MarketingInstagramOriginCount>,
    /// Qualificados nas últimas 24 horas.
    pub qualified_day: i32,
    /// Lidos nas últimas 24 horas.
    pub reads_day: i32,
    /// Lidos na última hora.
    pub reads_hour: i32,
    /// Perfis lidos por último.
    pub recent: Vec<MarketingInstagramRecentProfile>,
    /// Sementes, da mais nova para a mais velha.
    pub seeds: Vec<MarketingInstagramSeed>,
}

/// Uma área que o cliente escolhe na compra.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingInstagramAreaChoice {
    /// Nome para a tela.
    pub name: String,
    /// Slug da área (vai no campo `area` da compra).
    pub slug: String,
}

/// Uma área do catálogo e os números dela.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingInstagramAreaCount {
    /// Qualificados que ninguém recebeu.
    pub available: i32,
    /// Nome.
    pub name: String,
    /// Perfis na base.
    pub profiles: i32,
    /// Qualificados.
    pub qualified: i32,
    /// Slug.
    pub slug: String,
}

/// Um grupo de áreas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingInstagramAreaGroup {
    /// As áreas do grupo, na ordem da captação.
    pub areas: Vec<MarketingInstagramAreaChoice>,
    /// Nome para a tela.
    pub name: String,
    /// Slug do grupo (`grupo-...`): na compra, qualquer área dele.
    pub slug: String,
}

/// Os grupos de área.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingInstagramAreas {
    /// Na ordem da captação.
    pub groups: Vec<MarketingInstagramAreaGroup>,
}

/// Uma captação com o pacote e os números.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingInstagramCapture {
    /// O que vale fazer agora.
    pub actions: MarketingInstagramCaptureActions,
    /// A I.A. classifica (sempre nos fixos); `false` casa por palavra-chave.
    pub ai: bool,
    /// Avaliados sobre encontrados, de 0 a 100.
    pub analysis_pct: i32,
    /// Previsão do fim da análise em segundos, no ritmo das últimas 24
    /// horas; `null` sem espera ou sem ritmo medido.
    pub analysis_seconds_left: Option<i32>,
    /// Perfis encontrados já avaliados (ou que não deu para ler); com
    /// `pending`, o total encontrado.
    pub analyzed: i32,
    /// A campanha em que os leads entram.
    pub campaign_id: String,
    /// Nome da campanha.
    pub campaign_name: String,
    /// Criada em (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// O lead procurado, como a organização escreveu.
    pub criterion: String,
    /// Quando o tempo acaba (RFC 3339); `null` enquanto cobra.
    pub ends_at: Option<DateTime<Utc>>,
    /// Id (Snowflake em texto).
    pub id: String,
    /// Leads que entraram na campanha.
    pub in_campaign: i32,
    /// Leads novos entregues.
    pub leads: i32,
    /// Leads comprados.
    pub leads_target: i32,
    /// Profissionais que são o lead procurado.
    pub matched: i32,
    /// Tempo máximo, em minutos.
    pub minutes: i32,
    /// Nome.
    pub name: String,
    /// O pacote.
    pub pack: MarketingInstagramCapturePackKey,
    /// Desde quando o relógio está parado porque nenhum servidor lê as
    /// listas do Instagram (RFC 3339); `null` quando corre. Na volta, o
    /// `ends_at` anda o tempo parado.
    pub paused_at: Option<DateTime<Utc>>,
    /// Perfis encontrados esperando leitura ou rótulo.
    pub pending: i32,
    /// Preço pago (decimal em texto, BRL).
    pub price: String,
    /// Avaliados que são perfis profissionais.
    pub professional: i32,
    /// Leads sobre o pacote, de 0 a 100.
    pub progress_pct: i32,
    /// Perfis avaliados.
    pub reads: i32,
    /// Segundos até o fim do tempo (0 quando parou ou acabou). Não desce
    /// com o relógio parado.
    pub seconds_left: i32,
    /// Raízes.
    pub seeds: i32,
    /// Pula quem a organização já tem; `false` apresenta de novo.
    pub skip_known: bool,
    /// Quando o tempo começou a correr (RFC 3339); `null` enquanto cobra.
    pub started_at: Option<DateTime<Utc>>,
    /// Situação.
    pub status: MarketingInstagramCaptureStatus,
    /// Por que parou; `null` enquanto não parou. Com `analyzing`, `deadline`
    /// (o tempo da captação acabou, a análise não).
    pub stop_reason: Option<MarketingInstagramCaptureStopReason>,
    /// Parada em (RFC 3339); `null` enquanto não parou.
    pub stopped_at: Option<DateTime<Utc>>,
}

/// O que vale fazer com a captação agora.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingInstagramCaptureActions {
    /// Mandar raízes novas.
    pub add_seeds: bool,
    /// Encerrar.
    pub cancel: bool,
}

/// Uma contagem por chave.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingInstagramCaptureCount {
    /// Quantos.
    pub count: i32,
    /// A chave.
    pub key: String,
}

/// O personalizado: a pessoa escolhe só o tempo, e os leads são o tempo na
/// média de `leads_per_hour`. Paga o orçamento,
/// `leads * price_lead + horas * price_hour`, mais `leads * price_ai_lead`
/// quando a I.A. classifica (duas casas). Sem I.A. o critério casa por
/// palavra-chave no nome, no @ e na bio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingInstagramCaptureCustomTerms {
    /// A média de leads por hora: os leads do personalizado são
    /// `minutos * leads_per_hour / 60`, e o preço por lead conta por eles.
    pub leads_per_hour: i32,
    /// Minutos: máximo.
    pub minutes_max: i32,
    /// Minutos: mínimo.
    pub minutes_min: i32,
    /// O tempo anda de tantos em tantos minutos.
    pub minutes_step: i32,
    /// À venda; `false` enquanto o dono não definiu os três preços.
    pub on_sale: bool,
    /// O adicional da I.A., por lead (decimal em texto, BRL); `null` fora de
    /// venda.
    pub price_ai_lead: Option<String>,
    /// Por hora (decimal em texto, BRL); `null` fora de venda.
    pub price_hour: Option<String>,
    /// Por lead (decimal em texto, BRL); `null` fora de venda.
    pub price_lead: Option<String>,
}

/// Uma camada da árvore.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingInstagramCaptureDepth {
    /// 0 = raízes.
    pub depth: i32,
    /// Avaliados.
    pub done: i32,
    /// Leads novos.
    pub leads: i32,
    /// Que são o lead procurado.
    pub matched: i32,
    /// Perfis encontrados.
    pub total: i32,
}

/// A captação com os números da tela.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingInstagramCaptureDetail {
    /// A captação.
    pub capture: MarketingInstagramCapture,
    /// Camadas da árvore.
    pub depths: Vec<MarketingInstagramCaptureDepth>,
    /// O funil: avaliados, profissionais, o lead procurado e leads, cada um
    /// sobre os avaliados.
    pub funnel: Vec<MarketingInstagramCaptureFunnelStep>,
    /// Os tipos de perfil que casaram com o critério, do mais frequente ao
    /// menos.
    pub labels: Vec<MarketingInstagramCaptureCount>,
    /// Os últimos 30 leads.
    pub latest_leads: Vec<MarketingInstagramCaptureLead>,
    /// Perfis por resultado (`discarded`, `kept`, `matched`, `lead`, `known`,
    /// `pending`, `unread`).
    pub outcomes: Vec<MarketingInstagramCaptureCount>,
    /// Rendimento por raiz.
    pub seeds: Vec<MarketingInstagramCaptureSeed>,
    /// O quadro: leitura, filtro, qualificados e desqualificados, nesta
    /// ordem, com quantos @ estão em cada um e os primeiros cartões.
    pub stages: Vec<MarketingInstagramCaptureStage>,
}

string_enum! {
    /// Um degrau do funil.
    pub enum MarketingInstagramCaptureFunnelKey {
        Reads = "reads",
        Professional = "professional",
        Matched = "matched",
        Leads = "leads",
    }
}

/// Um degrau do funil.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingInstagramCaptureFunnelStep {
    /// Quantos.
    pub count: i32,
    /// O degrau.
    pub key: MarketingInstagramCaptureFunnelKey,
    /// Sobre os avaliados, em % com uma casa (decimal em texto); `null` sem
    /// leitura.
    pub pct: Option<String>,
}

/// Um lead novo da captação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingInstagramCaptureLead {
    /// Quando virou lead (RFC 3339).
    pub at: DateTime<Utc>,
    /// Camada em que apareceu.
    pub depth: i32,
    /// Seguidores; `null` sem o número.
    pub followers: Option<i32>,
    /// Nome do perfil.
    pub full_name: String,
    /// O tipo de perfil que casou com o critério.
    pub label: String,
    /// O lead na base; `null` se já não existe.
    pub lead_id: Option<String>,
    /// De quem veio; `null` na raiz.
    pub parent: Option<String>,
    /// O @.
    pub username: String,
}

string_enum! {
    /// Em que pé está um perfil da árvore.
    pub enum MarketingInstagramCaptureMemberStatus {
        Pending = "pending",
        Done = "done",
        Unread = "unread",
    }
}

string_enum! {
    /// O resultado de um perfil da árvore.
    pub enum MarketingInstagramCaptureOutcome {
        Discarded = "discarded",
        Kept = "kept",
        Matched = "matched",
        Lead = "lead",
        Known = "known",
        Again = "again",
        Influencer = "influencer",
    }
}

/// Um pacote pelo preço de agora.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingInstagramCapturePack {
    /// O saldo de agora cobre o pacote; `false` também quando o saldo não
    /// foi lido.
    pub covered: bool,
    /// O pacote.
    pub key: MarketingInstagramCapturePackKey,
    /// Leads do pacote.
    pub leads: i32,
    /// Tempo máximo, em minutos.
    pub minutes: i32,
    /// Preço (decimal em texto, BRL).
    pub price: String,
}

string_enum! {
    /// O pacote: só documenta os valores, o fio é texto.
    pub enum MarketingInstagramCapturePackKey {
        Leads100 = "leads_100",
        Leads250 = "leads_250",
        Leads500 = "leads_500",
        Custom = "custom",
    }
}

/// O que o cliente manda para criar uma captação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingInstagramCaptureRequest {
    /// Só com `custom`: a I.A. classifica (adicional por lead). Sem ela, o
    /// critério casa por palavra-chave.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ai: Option<bool>,
    /// A campanha aberta em que os leads entram.
    pub campaign_id: String,
    /// Chave de idempotência gerada pelo cliente a cada criação: repetir a
    /// mesma devolve a mesma captação, sem cobrar de novo. Vazia, vale o
    /// `Idempotency-Key`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capture_ref: Option<String>,
    /// O lead procurado, com as palavras da organização (3 a 300
    /// caracteres). Ex.: "design de unhas e alongamento em gel".
    pub criterion: String,
    /// Só com `custom` (os fixos ignoram): minutos, de 15 a 1440 em passos
    /// de 15. Os leads saem do tempo, na média de `leads_per_hour` dos
    /// termos.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub minutes: Option<i32>,
    /// Nome (1 a 80 caracteres).
    pub name: String,
    /// O pacote: `leads_100`, `leads_250`, `leads_500` (I.A. inclusa) ou
    /// `custom`.
    pub pack: MarketingInstagramCapturePackKey,
    /// As raízes: @ de perfis da área buscada (1 a 20; 3 ou mais rendem mais).
    pub seeds: Vec<String>,
    /// "Pular leads duplicados": `true` deixa de fora quem a
    /// organização já tem, venha de onde vier. Sem o campo (`false`), quem
    /// já está na base e casa com este critério entra de novo na campanha e
    /// conta no pacote. O bloqueado nunca volta.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skip_known: Option<bool>,
}

impl MarketingInstagramCaptureRequest {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        campaign_id: impl Into<String>,
        criterion: impl Into<String>,
        name: impl Into<String>,
        pack: MarketingInstagramCapturePackKey,
        seeds: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self {
            campaign_id: campaign_id.into(),
            criterion: criterion.into(),
            name: name.into(),
            pack,
            seeds: seeds.into_iter().map(Into::into).collect(),
            ai: None,
            capture_ref: None,
            minutes: None,
            skip_known: None,
        }
    }

    /// Preenche `ai`.
    #[must_use]
    #[inline]
    pub fn ai(mut self, ai: bool) -> Self {
        self.ai = Some(ai);
        self
    }

    /// Preenche `capture_ref`.
    #[must_use]
    #[inline]
    pub fn capture_ref(mut self, capture_ref: impl Into<String>) -> Self {
        self.capture_ref = Some(capture_ref.into());
        self
    }

    /// Preenche `minutes`.
    #[must_use]
    #[inline]
    pub fn minutes(mut self, minutes: i32) -> Self {
        self.minutes = Some(minutes);
        self
    }

    /// Preenche `skip_known`.
    #[must_use]
    #[inline]
    pub fn skip_known(mut self, skip_known: bool) -> Self {
        self.skip_known = Some(skip_known);
        self
    }
}

/// O rendimento de uma raiz.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingInstagramCaptureSeed {
    /// Perfis que vieram dela.
    pub children: i32,
    /// O tipo de perfil que a raiz é; `null` enquanto não tem.
    pub label: Option<String>,
    /// Leads da ramificação, ela inclusa.
    pub leads: i32,
    /// O resultado; `null` enquanto não avaliou.
    pub outcome: Option<MarketingInstagramCaptureOutcome>,
    /// Em que pé está.
    pub status: MarketingInstagramCaptureMemberStatus,
    /// O @.
    pub username: String,
}

/// Raízes novas para uma captação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingInstagramCaptureSeedsRequest {
    /// @ de perfis da área buscada (até 20 no total da captação).
    pub seeds: Vec<String>,
}

impl MarketingInstagramCaptureSeedsRequest {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(seeds: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            seeds: seeds.into_iter().map(Into::into).collect(),
        }
    }
}

/// O que as raízes novas fizeram.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingInstagramCaptureSeedsResult {
    /// Entraram.
    pub added: i32,
    /// A captação depois.
    pub capture: MarketingInstagramCapture,
    /// Não são @ válidos.
    pub invalid: i32,
    /// Já estavam na captação.
    pub known: i32,
}

/// Uma coluna do quadro da captação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingInstagramCaptureStage {
    /// Os primeiros 12: os próximos da fila enquanto esperam, os mais novos
    /// depois de avaliados.
    pub cards: Vec<MarketingInstagramCaptureStageCard>,
    /// Quantos @ estão nele.
    pub count: i32,
    /// O estágio.
    pub key: MarketingInstagramCaptureStageKey,
}

/// Um @ num estágio do quadro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingInstagramCaptureStageCard {
    /// Quando entrou no estágio (RFC 3339).
    pub at: DateTime<Utc>,
    /// Camada em que apareceu.
    pub depth: i32,
    /// Seguidores; `null` sem o número.
    pub followers: Option<i32>,
    /// Nome do perfil; `null` antes da leitura.
    pub full_name: Option<String>,
    /// O tipo de perfil que a I.A. deu; `null` enquanto não tem.
    pub label: Option<String>,
    /// De quem veio; `null` na raiz.
    pub parent: Option<String>,
    /// Por que está no estágio.
    pub reason: MarketingInstagramCaptureStageReason,
    /// O @.
    pub username: String,
}

string_enum! {
    /// O estágio de um @ no caminho até o lead.
    pub enum MarketingInstagramCaptureStageKey {
        Reading = "reading",
        Filtering = "filtering",
        Qualified = "qualified",
        Disqualified = "disqualified",
    }
}

string_enum! {
    /// Por que um @ está no estágio.
    pub enum MarketingInstagramCaptureStageReason {
        Queued = "queued",
        Waiting = "waiting",
        Filter = "filter",
        Lead = "lead",
        Again = "again",
        Known = "known",
        Matched = "matched",
        Influencer = "influencer",
        Discarded = "discarded",
        Kept = "kept",
        Unread = "unread",
    }
}

string_enum! {
    /// A situação da captação.
    pub enum MarketingInstagramCaptureStatus {
        Starting = "starting",
        Running = "running",
        Analyzing = "analyzing",
        Stopped = "stopped",
    }
}

string_enum! {
    /// Por que a captação parou.
    pub enum MarketingInstagramCaptureStopReason {
        Leads = "leads",
        Deadline = "deadline",
        Exhausted = "exhausted",
        Cancelled = "cancelled",
        NoBalance = "no_balance",
    }
}

/// Os totais de todas as captações da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingInstagramCaptureSummary {
    /// Captações.
    pub captures: i32,
    /// Custo médio do lead (decimal em texto, BRL); `null` sem lead.
    pub cost_per_lead: Option<String>,
    /// Leads novos.
    pub leads: i32,
    /// Cobrando ou procurando agora.
    pub running: i32,
    /// Pacotes pagos (decimal em texto, BRL).
    pub spent: String,
}

/// Os termos de agora para criar uma captação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingInstagramCaptureTerms {
    /// Saldo pré-pago de agora (decimal em texto, BRL); `null` para quem não
    /// pode ver a carteira ou quando não foi lido.
    pub balance: Option<String>,
    /// Caracteres do critério: máximo.
    pub criterion_max: i32,
    /// Caracteres do critério: mínimo.
    pub criterion_min: i32,
    /// O personalizado.
    pub custom: MarketingInstagramCaptureCustomTerms,
    /// O pacote sugerido na tela nova.
    pub default_pack: MarketingInstagramCapturePackKey,
    /// Caracteres do nome: máximo.
    pub name_max: i32,
    /// Os pacotes fixos (I.A. inclusa), do menor para o maior.
    pub packs: Vec<MarketingInstagramCapturePack>,
    /// Máximo de raízes.
    pub seeds_max: i32,
    /// Raízes por captação: mínimo, máximo e quantas a ajuda recomenda.
    pub seeds_min: i32,
    /// Raízes recomendadas (da área buscada).
    pub seeds_recommended: i32,
}

/// Uma página de captações.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingInstagramCapturesPage {
    /// Da mais nova para a mais velha.
    pub items: Vec<MarketingInstagramCapture>,
    /// Cursor da página seguinte; vazio = fim.
    pub next_page_token: String,
    /// Os totais de todas as captações da organização, não só desta página.
    pub summary: MarketingInstagramCaptureSummary,
}

impl crate::Page for MarketingInstagramCapturesPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for MarketingInstagramCapturesPage {
    type Item = MarketingInstagramCapture;
    fn into_items(self) -> Vec<MarketingInstagramCapture> {
        self.items
    }
}

/// Uma camada da árvore da captação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingInstagramDepthCount {
    /// 0 é semente.
    pub depth: i32,
    /// A ler.
    pub pending: i32,
    /// Qualificados.
    pub qualified: i32,
    /// Lidos.
    pub read: i32,
}

/// Uma lista (seguidos ou seguidores) de um perfil central.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingInstagramFollowCrawl {
    /// `following` ou `followers`.
    pub direction: MarketingInstagramFollowDirection,
    /// Fim (RFC 3339); ausente enquanto a lista está sendo lida.
    pub done_at: Option<DateTime<Utc>>,
    /// Páginas lidas.
    pub pages: i32,
    /// @ que passaram no pré-filtro e entraram na fila.
    pub queued: i32,
    /// Começo (RFC 3339).
    pub started_at: DateTime<Utc>,
    /// O perfil central.
    pub username: String,
}

string_enum! {
    /// Qual lista de um perfil central: só documenta os valores, o fio
    /// é texto.
    pub enum MarketingInstagramFollowDirection {
        Following = "following",
        Followers = "followers",
    }
}

/// Um pedido de perfis como leads.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingInstagramGrant {
    /// Área (ausente = qualquer área).
    pub area: Option<String>,
    /// Dá para parar agora (`POST.../grants/{id}/stop`): o pedido do operador
    /// que ainda entrega. A compra do cliente nunca.
    pub can_stop: bool,
    /// Criação (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Já entregues como lead.
    pub delivered: i32,
    /// Quando terminou (RFC 3339; ausente enquanto entrega).
    pub delivered_at: Option<DateTime<Utc>>,
    /// Chave de idempotência.
    pub grant_ref: String,
    /// Id.
    pub id: String,
    /// Nota livre.
    pub note: String,
    /// Perfis pedidos.
    pub quantity: i32,
    /// `delivering`, `delivered`, `expired` (compra do cliente que venceu
    /// com perfis faltando; o que faltou voltou ao saldo) ou `stopped`
    /// (parado pelo operador).
    pub status: MarketingInstagramGrantStatus,
}

/// Pedir perfis qualificados como leads da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingInstagramGrantRequest {
    /// Slug da área (vazio = qualquer área).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub area: Option<String>,
    /// Chave de idempotência gerada pelo cliente a cada pedido: repetir a
    /// mesma devolve o mesmo pedido.
    pub grant_ref: String,
    /// Nota livre.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Perfis pedidos (1 a 100.000).
    pub quantity: i32,
}

impl MarketingInstagramGrantRequest {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(grant_ref: impl Into<String>, quantity: i32) -> Self {
        Self {
            grant_ref: grant_ref.into(),
            quantity,
            area: None,
            note: None,
        }
    }

    /// Preenche `area`.
    #[must_use]
    #[inline]
    pub fn area(mut self, area: impl Into<String>) -> Self {
        self.area = Some(area.into());
        self
    }

    /// Preenche `note`.
    #[must_use]
    #[inline]
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }
}

string_enum! {
    /// A situação de um pedido de leads: só documenta os valores,
    /// o fio é texto.
    pub enum MarketingInstagramGrantStatus {
        Delivering = "delivering",
        Delivered = "delivered",
        Expired = "expired",
        Stopped = "stopped",
    }
}

/// Página de pedidos de leads.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingInstagramGrantsPage {
    /// Da mais nova para a mais velha.
    pub items: Vec<MarketingInstagramGrant>,
    /// Cursor da página seguinte (vazio = acabou).
    pub next_page_token: String,
}

impl crate::Page for MarketingInstagramGrantsPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for MarketingInstagramGrantsPage {
    type Item = MarketingInstagramGrant;
    fn into_items(self) -> Vec<MarketingInstagramGrant> {
        self.items
    }
}

/// De onde veio um perfil e o que ele trouxe.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingInstagramLineage {
    /// Da semente até o próprio perfil (o último).
    pub chain: Vec<MarketingInstagramLineageNode>,
    /// A cadeia parou num perfil sem pai que não é semente.
    pub chain_cut: bool,
    /// Os que ele trouxe, qualificados primeiro (até 50).
    pub children: Vec<MarketingInstagramLineageNode>,
    /// Dos que trouxe, os qualificados.
    pub children_qualified: i32,
    /// Dos que trouxe, os já lidos.
    pub children_read: i32,
    /// Quantos ele trouxe.
    pub children_total: i32,
}

/// Um perfil na árvore da captação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingInstagramLineageNode {
    /// Camada: 0 é semente.
    pub depth: i32,
    /// Nome (vazio enquanto não lido).
    pub full_name: String,
    /// Como entrou na fila; ausente fora dela.
    pub origin: Option<String>,
    /// Qualificou.
    pub qualified: bool,
    /// Já lido.
    pub read: bool,
    /// Nota (0 enquanto não lido).
    pub score: i32,
    /// `pending`, `done` ou `failed`; ausente fora da fila.
    pub status: Option<MarketingInstagramQueueStatus>,
    /// O @.
    pub username: String,
}

string_enum! {
    /// O tipo do link da bio de um perfil: só documenta os valores, o
    /// fio é texto.
    pub enum MarketingInstagramLinkKind {
        None = "none",
        Whatsapp = "whatsapp",
        LinkInBio = "link_in_bio",
        Social = "social",
        OwnSite = "own_site",
        Ferrazio = "ferrazio",
    }
}

/// Quantos @ a ler vieram de uma origem.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingInstagramOriginCount {
    /// Dos a ler, os no foco.
    pub focus: i32,
    /// `business_search`, `operator`, `mention` ou `follow`.
    pub origin: String,
    /// A ler.
    pub pending: i32,
}

/// Um perfil da base.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingInstagramProfileSummary {
    /// Áreas.
    pub areas: Vec<String>,
    /// Perfis que citam este.
    pub cited_by: i32,
    /// Seguidores (ausente quando a página não mostrou).
    pub followers: Option<i32>,
    /// Nome do perfil.
    pub full_name: String,
    /// Tipo do link da bio: `none`, `whatsapp`, `link_in_bio`, `social`,
    /// `own_site` ou `ferrazio`.
    pub link_kind: MarketingInstagramLinkKind,
    /// Nicho (vazio = sem nicho).
    pub niche_slug: String,
    /// `likely` ou `confirmed`.
    pub professional: String,
    /// Entra como lead.
    pub qualified: bool,
    /// Nota.
    pub score: i32,
    /// O @, sem a arroba.
    pub username: String,
}

/// O que o cliente manda para comprar blocos de 200 perfis.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingInstagramPurchaseRequest {
    /// Filtro da busca nova: slug da área ou do grupo (`grupo-...`, de
    /// `/v1/marketing/instagram/areas`); vazio = qualquer área. Recusado
    /// junto com `search_id`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub area: Option<String>,
    /// Só em `wallet`: o saldo que não basta é recarregado no cartão guardado
    /// antes do desconto. Falso (padrão) = saldo curto é 422.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_top_up: Option<bool>,
    /// Blocos de 200 perfis. O teto por compra está no catálogo
    /// (`unit_prices`, chave `ig_lead_block`).
    pub blocks: i32,
    /// A campanha aberta (rascunho, enviando ou pausada) em que a captação
    /// roda. Continuar uma busca é continuar na campanha dela.
    pub campaign_id: String,
    /// Token de uso único do cartão. Obrigatório em `card`,
    /// recusado em `pix`, `boleto` e `wallet`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub card_token: Nullable<Secret>,
    /// `pix`, `boleto` (a partir de R$ 100), `card` ou `wallet`
    /// (saldo pré-pago da conta).
    pub method: BillingPurchaseMethod,
    /// Quem paga. Obrigatório em `pix`, `boleto` (com endereço) e `card`;
    /// ignorado em `wallet`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub payer: Nullable<PurchasePayerBody>,
    /// Busca que continua ("continuar"). Ausente = busca nova.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub search_id: Option<String>,
}

impl MarketingInstagramPurchaseRequest {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(blocks: i32, campaign_id: impl Into<String>, method: BillingPurchaseMethod) -> Self {
        Self {
            blocks,
            campaign_id: campaign_id.into(),
            method,
            area: None,
            auto_top_up: None,
            card_token: Nullable::Absent,
            payer: Nullable::Absent,
            search_id: None,
        }
    }

    /// Preenche `area`.
    #[must_use]
    #[inline]
    pub fn area(mut self, area: impl Into<String>) -> Self {
        self.area = Some(area.into());
        self
    }

    /// Preenche `auto_top_up`.
    #[must_use]
    #[inline]
    pub fn auto_top_up(mut self, auto_top_up: bool) -> Self {
        self.auto_top_up = Some(auto_top_up);
        self
    }

    /// Preenche `card_token`.
    #[must_use]
    #[inline]
    pub fn card_token(mut self, card_token: impl Into<Nullable<Secret>>) -> Self {
        self.card_token = card_token.into();
        self
    }

    /// Preenche `payer`.
    #[must_use]
    #[inline]
    pub fn payer(mut self, payer: impl Into<Nullable<PurchasePayerBody>>) -> Self {
        self.payer = payer.into();
        self
    }

    /// Preenche `search_id`.
    #[must_use]
    #[inline]
    pub fn search_id(mut self, search_id: impl Into<String>) -> Self {
        self.search_id = Some(search_id.into());
        self
    }
}

string_enum! {
    /// A situação de um perfil na fila de leitura: só documenta os
    /// valores, o fio é texto.
    pub enum MarketingInstagramQueueStatus {
        Pending = "pending",
        Done = "done",
        Failed = "failed",
    }
}

/// Um perfil lido.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingInstagramRecentProfile {
    /// Áreas.
    pub areas: Vec<String>,
    /// Já entregue a alguma organização.
    pub delivered: bool,
    /// Camada da árvore: 0 é semente.
    pub depth: i32,
    /// Seguidores.
    pub followers: Option<i32>,
    /// Nome.
    pub full_name: String,
    /// Tem telefone (o número não sai do serviço).
    pub has_phone: bool,
    /// Tipo do link da bio: `none`, `whatsapp`, `link_in_bio`, `social`,
    /// `own_site` ou `ferrazio`.
    pub link_kind: MarketingInstagramLinkKind,
    /// Nicho (vazio = sem nicho).
    pub niche_slug: String,
    /// Como entrou na fila (`business_search`, `operator`, `mention`, `follow`); ausente
    /// quando já saiu dela.
    pub origin: Option<String>,
    /// O perfil que o citou ou cuja lista o trouxe. Ausente = semente,
    /// creditado por post ou achado antes de 05/10/2026.
    pub parent: Option<String>,
    /// `likely` ou `confirmed`.
    pub professional: String,
    /// Entra como lead.
    pub qualified: bool,
    /// Leitura (RFC 3339).
    pub read_at: DateTime<Utc>,
    /// Nota.
    pub score: i32,
    /// O @.
    pub username: String,
}

/// Uma busca salva do Instagram, com o progresso.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingInstagramSearch {
    /// Slug da área; vazio = qualquer área.
    pub area: String,
    /// Nome da área para a tela; vazio sem área.
    pub area_name: String,
    /// A campanha em que a busca roda: cada lote entra nela.
    /// Vazio só nas buscas de antes dela.
    pub campaign_id: String,
    /// Quando a busca nasceu (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Perfis entregues (leads novos na base).
    pub delivered: i32,
    /// Id da busca (Snowflake em texto).
    pub id: String,
    /// Última compra (RFC 3339).
    pub last_purchase_at: DateTime<Utc>,
    /// O prazo mais próximo das compras abertas (RFC 3339); `null` sem compra
    /// aberta.
    pub next_due_at: Option<DateTime<Utc>>,
    /// Compras ainda entregando.
    pub open_purchases: i32,
    /// Aceita mais blocos até aqui (RFC 3339).
    pub open_until: DateTime<Utc>,
    /// Soma dos blocos comprados, em perfis.
    pub purchased: i32,
    /// Perfis que voltaram ao saldo porque o prazo de uma compra venceu
    /// (R$ 0,25 cada).
    pub refunded: i32,
    /// `open` (aceita mais blocos) ou `closed` (6 meses sem compra).
    pub status: MarketingInstagramSearchStatus,
}

string_enum! {
    /// A situação de uma busca salva do Instagram: só documenta os
    /// valores, o fio é texto.
    pub enum MarketingInstagramSearchStatus {
        Open = "open",
        Closed = "closed",
    }
}

/// Uma página de buscas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingInstagramSearchesPage {
    /// Da mais nova para a mais velha.
    pub items: Vec<MarketingInstagramSearch>,
    /// Cursor da página seguinte; vazio = fim.
    pub next_page_token: String,
}

impl crate::Page for MarketingInstagramSearchesPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for MarketingInstagramSearchesPage {
    type Item = MarketingInstagramSearch;
    fn into_items(self) -> Vec<MarketingInstagramSearch> {
        self.items
    }
}

/// Uma semente posta pelo operador.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingInstagramSeed {
    /// Área pedida (ausente = sem área).
    pub area: Option<String>,
    /// Quando entrou (RFC 3339).
    pub enqueued_at: DateTime<Utc>,
    /// As listas dela, seguidos antes dos seguidores.
    pub lists: Vec<MarketingInstagramFollowCrawl>,
    /// Qualificou.
    pub qualified: bool,
    /// Já lida.
    pub read: bool,
    /// Nota (0 enquanto não lida).
    pub score: i32,
    /// `pending`, `reading`, `done` ou `failed`.
    pub status: MarketingInstagramSeedStatus,
    /// O @.
    pub username: String,
}

string_enum! {
    /// A situação de uma semente na fila: só documenta os valores, o
    /// fio é texto.
    pub enum MarketingInstagramSeedStatus {
        Pending = "pending",
        Reading = "reading",
        Done = "done",
        Failed = "failed",
    }
}

/// @ para a fila, como semente do operador.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingInstagramSeeds {
    /// Slug da área (vazio = sem área).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub area: Option<String>,
    /// Os @ (com ou sem arroba, ou o link do perfil).
    pub usernames: Vec<String>,
}

impl MarketingInstagramSeeds {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(usernames: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            usernames: usernames.into_iter().map(Into::into).collect(),
            area: None,
        }
    }

    /// Preenche `area`.
    #[must_use]
    #[inline]
    pub fn area(mut self, area: impl Into<String>) -> Self {
        self.area = Some(area.into());
        self
    }
}

/// O resultado das sementes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingInstagramSeedsResult {
    /// Entraram na fila (ou foram para o foco).
    pub added: i32,
    /// Não são um @ válido.
    pub invalid: i32,
    /// Já estavam na base ou descartados.
    pub known: i32,
}

/// Os números da base e da fila.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingInstagramStats {
    /// Ainda sem resposta da API.
    pub api_pending: i32,
    /// Todas as áreas, na ordem do catálogo.
    pub areas: Vec<MarketingInstagramAreaCount>,
    /// Qualificados que ninguém recebeu.
    pub available: i32,
    /// Confirmados pela API.
    pub confirmed: i32,
    /// Entregues a alguma organização.
    pub delivered: i32,
    /// Descartados.
    pub discarded: i32,
    /// Prováveis profissionais.
    pub likely: i32,
    /// Perfis na base.
    pub profiles: i32,
    /// Qualificados.
    pub qualified: i32,
    /// Fila lida.
    pub queue_done: i32,
    /// Fila que desistiu.
    pub queue_failed: i32,
    /// Da fila a ler, os no foco (lidos antes).
    pub queue_focus: i32,
    /// Fila a ler.
    pub queue_pending: i32,
    /// Os mais citados.
    pub top_cited: Vec<MarketingInstagramProfileSummary>,
}

/// Um ângulo de venda: o nome e as palavras que o denunciam no anúncio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingIntelAngle {
    /// As palavras; casam pelo começo de palavra, sem acento e sem caixa.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keywords: Option<Vec<String>>,
    /// O nome que a tela mostra.
    pub label: String,
}

impl MarketingIntelAngle {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            keywords: None,
        }
    }

    /// Preenche `keywords`.
    #[must_use]
    #[inline]
    pub fn keywords(mut self, keywords: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.keywords = Some(keywords.into_iter().map(Into::into).collect());
        self
    }
}

/// A visão geral do Intel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingIntelInsights {
    /// Anúncios.
    pub ads: i32,
    /// Anunciantes.
    pub advertisers: i32,
    /// A matriz de espaço livre: os primeiros do ranking e quantos anúncios de
    /// cada um usam cada ângulo (contagens na ordem de `angles`).
    pub angle_rows: Vec<MarketingAngleRow>,
    /// Os ângulos do perfil, na ordem do perfil.
    pub angles: Vec<MarketingAngleUse>,
    /// Botões mais usados.
    pub ctas: Vec<MarketingCountBucket>,
    /// Destinos do clique.
    pub destinations: Vec<MarketingCountBucket>,
    /// Anúncios há mais de 180 dias no ar.
    pub long_running: i32,
    /// Faixas de dias no ar.
    pub longevity: Vec<MarketingCountBucket>,
    /// Os anúncios que mais duram.
    pub oldest: Vec<MarketingAd>,
    /// Preços citados.
    pub prices: Vec<MarketingCountBucket>,
    /// Quem mais anuncia.
    pub ranking: Vec<MarketingRankedAdvertiser>,
}

/// O perfil que a regra usa para dizer quem é concorrente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct MarketingIntelProfile {
    /// Os ângulos de venda que a guia Insights procura. Na leitura, sem ângulo
    /// gravado vêm os padrões; na gravação, lista vazia volta a eles.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub angles: Option<Vec<MarketingIntelAngle>>,
    /// O que a organização vende, em uma frase.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offer: Option<String>,
    /// Palavras e expressões do produto.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub product_keywords: Option<Vec<String>>,
}

impl MarketingIntelProfile {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            angles: None,
            offer: None,
            product_keywords: None,
        }
    }

    /// Preenche `angles`.
    #[must_use]
    #[inline]
    pub fn angles(
        mut self,
        angles: impl IntoIterator<Item = impl Into<MarketingIntelAngle>>,
    ) -> Self {
        self.angles = Some(angles.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `offer`.
    #[must_use]
    #[inline]
    pub fn offer(mut self, offer: impl Into<String>) -> Self {
        self.offer = Some(offer.into());
        self
    }

    /// Preenche `product_keywords`.
    #[must_use]
    #[inline]
    pub fn product_keywords(
        mut self,
        product_keywords: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.product_keywords = Some(product_keywords.into_iter().map(Into::into).collect());
        self
    }
}

/// Um termo (ou Página) acompanhado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingIntelTerm {
    /// Quando passou a ser acompanhado.
    pub created_at: DateTime<Utc>,
    /// Frase exata.
    pub exact: bool,
    /// O grupo: `direct`, `adjacent`, `substitute`, `brand` ou `pain`.
    pub group: String,
    /// Identidade.
    pub id: String,
    /// A rodada na fila ou rodando agora.
    pub job: Option<MarketingCollectionJob>,
    /// Anúncios vistos na última rodada.
    pub last_round_ads: i32,
    /// Última rodada (RFC 3339). `null` = nunca.
    pub last_round_at: Option<DateTime<Utc>>,
    /// Anúncios da rodada concluída anterior que a última não viu mais. Zero
    /// quando a última rodada não concluiu.
    pub last_round_gone: i32,
    /// Anúncios da última rodada que o termo nunca tinha visto.
    pub last_round_new: i32,
    /// É uma Página.
    pub page: bool,
    /// Rodadas concluídas.
    pub rounds: i32,
    /// Texto buscado, ou id numérico da Página.
    pub term: String,
    /// Concorrentes por 100 anúncios lidos.
    pub yield_per_100: i32,
}

string_enum! {
    /// O grupo de um termo: que parte do mercado ele mede.
    pub enum MarketingIntelTermGroup {
        Direct = "direct",
        Adjacent = "adjacent",
        Substitute = "substitute",
        Brand = "brand",
        Pain = "pain",
    }
}

/// Os termos da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingIntelTerms {
    /// Os termos.
    pub items: Vec<MarketingIntelTerm>,
    /// Teto de termos da organização.
    pub max_terms: i32,
}

string_enum! {
    /// Por onde a interação aconteceu.
    pub enum MarketingInteractionChannel {
        Call = "call",
        Meeting = "meeting",
        Visit = "visit",
        Email = "email",
        Whatsapp = "whatsapp",
        Other = "other",
    }
}

/// Uma página de destino dos anúncios: o que mostra, pede e mede.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingLandingPage {
    /// Anúncios que levam à página.
    pub ads: i32,
    /// O anunciante com mais anúncios para a página.
    pub advertiser_id: String,
    /// Nome dele.
    pub advertiser_name: String,
    /// Jobs do coletor que pegaram a página desde o último pedido.
    pub attempts: i32,
    /// Chamadas da página, na ordem.
    pub ctas: Vec<String>,
    /// `meta description`.
    pub description: String,
    /// Domínio, sem `www.`.
    pub domain: String,
    /// Por que não abriu.
    pub error: String,
    /// Onde a navegação parou depois dos redirecionamentos.
    pub final_url: String,
    /// Primeira vez vista.
    pub first_seen_at: DateTime<Utc>,
    /// Campos visíveis de formulário.
    pub form_fields: i32,
    /// Há captura (`GET.../landing-pages/{id}/screenshot`).
    pub has_screenshot: bool,
    /// O primeiro `h1`.
    pub headline: String,
    /// Status HTTP da navegação. 0 = desconhecido.
    pub http_status: i32,
    /// Identidade.
    pub id: String,
    /// Última vez vista.
    pub last_seen_at: DateTime<Utc>,
    /// Preços citados (`R$ 497`).
    pub prices: Vec<String>,
    /// `pending` (na fila do coletor), `done` (lida) ou `failed` (não abriu).
    pub status: MarketingLandingStatus,
    /// `<title>`.
    pub title: String,
    /// Quando foi lida (RFC 3339). `null` = nunca.
    pub torn_down_at: Option<DateTime<Utc>>,
    /// Rastreadores: `gtm`, `ga4`, `google_ads`, `meta_pixel`,
    /// `tiktok_pixel`, `hotjar`, `clarity`, `linkedin_insight`.
    pub trackers: Vec<String>,
    /// URL sem consulta nem fragmento.
    pub url: String,
    /// WhatsApp (só dígitos). Vazio = nenhum link.
    pub whatsapp: String,
}

/// Página de páginas de destino.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingLandingPagesPage {
    /// As páginas, as mais novas primeiro.
    pub items: Vec<MarketingLandingPage>,
    /// Cursor opaco da página seguinte. Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for MarketingLandingPagesPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for MarketingLandingPagesPage {
    type Item = MarketingLandingPage;
    fn into_items(self) -> Vec<MarketingLandingPage> {
        self.items
    }
}

string_enum! {
    /// A situação da leitura de uma página de destino: só documenta os
    /// valores, o fio é texto.
    pub enum MarketingLandingStatus {
        Pending = "pending",
        Done = "done",
        Failed = "failed",
    }
}

/// Um lead, como volta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingLead {
    /// Para onde o anúncio manda o clique.
    pub ad_destination: String,
    /// Endereço completo.
    pub address: String,
    /// Anuncia na Biblioteca de Anúncios da Meta.
    pub advertises_meta: bool,
    /// Colunas livres.
    pub attributes: BTreeMap<String, String>,
    /// O telefone, o @ ou o e-mail está no bloqueio.
    pub blocked: bool,
    /// Categoria da empresa.
    pub category: String,
    /// Cidade.
    pub city: String,
    /// Empresa.
    pub company: String,
    /// Quando o titular consentiu (RFC 3339). `null` = sem consentimento.
    pub consent_at: Option<DateTime<Utc>>,
    /// Onde o consentimento foi dado.
    pub consent_source: String,
    /// O texto que o titular aceitou.
    pub consent_text: String,
    /// Quando entrou na base.
    pub created_at: DateTime<Utc>,
    /// Diagnóstico de presença digital, em código. Vazio = sem.
    pub diagnosis: String,
    /// E-mail.
    pub email: String,
    /// Valor esperado do negócio em reais (decimal em texto). Vazio = sem
    /// valor.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub expected_value: Option<Decimal>,
    /// Id no sistema de origem. Vazio = sem.
    pub external_id: String,
    /// O funil dessa etapa: o padrão, ou o do filtro `funnel_id` da
    /// listagem.
    pub funnel_id: String,
    /// A última passagem ao cadastro: `pending` (na fila), `done` ou `dead`
    /// (desistiu: `POST /v1/marketing/leads/{id}/handoff/retry`). Vazio = o
    /// lead nunca ganhou.
    pub handoff_status: MarketingLeadHandoffStatus,
    /// Identidade (Snowflake em texto).
    pub id: String,
    /// Instagram, sem `@`, minúsculo.
    pub instagram: String,
    /// Último toque enviado (RFC3339). `null` = nunca.
    pub last_contacted_at: Option<DateTime<Utc>>,
    /// Última resposta (RFC3339). `null` = nunca.
    pub last_replied_at: Option<DateTime<Utc>>,
    /// Latitude (decimal em texto). Vazio = sem.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub latitude: Option<Decimal>,
    /// A base legal do tratamento: `consent` (há consentimento gravado) ou
    /// `legitimate_interest`.
    pub legal_basis: String,
    /// Longitude (decimal em texto). Vazio = sem.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub longitude: Option<Decimal>,
    /// Por que foi perdido. Só numa etapa de perda: o nome do motivo
    /// escolhido, ou o texto livre da opção que pede texto.
    pub lost_reason: String,
    /// O motivo escolhido na lista da organização
    /// (`GET /v1/marketing/loss-reasons`). Vazio com `lost_reason` = motivo
    /// livre de antes da lista.
    pub lost_reason_id: String,
    /// Nome.
    pub name: String,
    /// Próxima ação (RFC 3339). `null` = nenhuma.
    pub next_action_at: Option<DateTime<Utc>>,
    /// Nicho.
    pub niche: String,
    /// Anotação.
    pub notes: String,
    /// Membro responsável. Vazio = ninguém.
    pub owner_member_id: String,
    /// A pessoa do cadastro que o ganho criou ou reencontrou
    /// (`/iam/persons/{id}`). Vazio enquanto o lead não ganhou ou o cadastro
    /// não respondeu.
    pub person_id: String,
    /// Telefone E.164. Vazio = sem telefone.
    pub phone: String,
    /// `high`, `medium`, `low`. Vazio = sem.
    pub priority: String,
    /// O orçamento aberto para o último ganho, no módulo de vendas
    /// (`POST /v1/marketing/leads/{id}/quote`). Vazio = ainda não abriu.
    pub quote_id: String,
    /// Nota pública da empresa (decimal em texto). Vazio = sem nota.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub rating: Option<Decimal>,
    /// Quantas avaliações públicas a empresa tem. `null` = desconhecido.
    pub reviews: Option<i32>,
    /// A nota, de 0 a 100 (`GET /v1/marketing/scoring`). Ausente = ainda não
    /// pontuado.
    pub score: Option<i32>,
    /// `cold`, `warm` ou `hot`, pelos limiares da organização. Vazio = sem
    /// nota.
    pub score_band: String,
    /// A soma do engajamento.
    pub score_engagement: i32,
    /// A soma do perfil (fit).
    pub score_fit: i32,
    /// As regras que casaram, com os pontos: a conta inteira da gaveta.
    pub score_reasons: Vec<MarketingScoreReason>,
    /// Origem (`manual`, `import`, `business_search`...).
    pub source: String,
    /// Quando entrou na etapa em que está (RFC 3339): a idade na coluna e o
    /// aviso de parado.
    pub stage_entered_at: DateTime<Utc>,
    /// Etapa do funil da organização (`GET /v1/marketing/stages`).
    pub stage_id: String,
    /// UF.
    pub state: String,
    /// Situação: `new`, `contacted`, `replied` ou `invalid`.
    pub status: MarketingLeadStatus,
    /// Etiquetas.
    pub tags: Vec<String>,
    /// Última alteração.
    pub updated_at: DateTime<Utc>,
    /// Site.
    pub website: String,
}

/// Página da linha do tempo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingLeadActivitiesPage {
    /// Da mais nova para a mais antiga.
    pub items: Vec<MarketingLeadActivity>,
    /// Cursor opaco da página seguinte. Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for MarketingLeadActivitiesPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for MarketingLeadActivitiesPage {
    type Item = MarketingLeadActivity;
    fn into_items(self) -> Vec<MarketingLeadActivity> {
        self.items
    }
}

/// Um evento da linha do tempo do lead.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingLeadActivity {
    /// `call`, `meeting`, `visit`, `email`, `whatsapp` ou `other` (só em
    /// `interaction`; vazio nos outros).
    pub channel: MarketingActivityChannel,
    /// Quando.
    pub created_at: DateTime<Utc>,
    /// Etapa antes (só em `stage_changed`).
    pub from_stage: Option<MarketingStageRef>,
    /// Status antes (só em `status_changed`; vazio nos outros).
    pub from_status: MarketingActivityLeadStatus,
    /// Identidade.
    pub id: String,
    /// `created`, `status_changed`, `stage_changed`, `note`, `owner_changed`,
    /// `blocked`, `delivered`, `contacted`, `replied`, `task_done`,
    /// `interaction`, `qualified` (subiu para quente; a nota em `note`),
    /// `handed_off`, `quote_opened`, `merged` ou `form_submitted`.
    pub kind: MarketingLeadActivityKind,
    /// Lead.
    pub lead_id: String,
    /// Quem fez. Vazio = o sistema.
    pub member_id: String,
    /// Anotação.
    pub note: String,
    /// Quando a interação aconteceu (RFC 3339; só em `interaction`, `null` nos
    /// outros; `created_at` é quando foi registrada).
    pub occurred_at: Option<DateTime<Utc>>,
    /// Etapa depois (só em `stage_changed`).
    pub to_stage: Option<MarketingStageRef>,
    /// Status depois (só em `status_changed`; vazio nos outros).
    pub to_status: MarketingActivityLeadStatus,
}

string_enum! {
    /// O tipo de um evento da linha do tempo do lead: só documenta os
    /// valores, o fio é texto.
    pub enum MarketingLeadActivityKind {
        Created = "created",
        StatusChanged = "status_changed",
        Note = "note",
        OwnerChanged = "owner_changed",
        Blocked = "blocked",
        Delivered = "delivered",
        Contacted = "contacted",
        Replied = "replied",
        StageChanged = "stage_changed",
        TaskDone = "task_done",
        Interaction = "interaction",
        Qualified = "qualified",
        HandedOff = "handed_off",
        QuoteOpened = "quote_opened",
        Merged = "merged",
        FormSubmitted = "form_submitted",
    }
}

/// O lead entrando num funil.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingLeadCardInput {
    /// O funil (Snowflake).
    pub funnel_id: String,
    /// A etapa do funil onde o cartão nasce. Ausente = a etapa de entrada.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stage_id: Option<String>,
}

impl MarketingLeadCardInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(funnel_id: impl Into<String>) -> Self {
        Self {
            funnel_id: funnel_id.into(),
            stage_id: None,
        }
    }

    /// Preenche `stage_id`.
    #[must_use]
    #[inline]
    pub fn stage_id(mut self, stage_id: impl Into<String>) -> Self {
        self.stage_id = Some(stage_id.into());
        self
    }
}

/// Quantos leads casam o filtro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingLeadCount {
    /// Total que casa.
    #[serde(with = "crate::wire::exact")]
    pub total: i64,
    /// Dos que casam, quantos têm telefone (os que uma campanha alcança).
    #[serde(with = "crate::wire::exact")]
    pub with_phone: i64,
}

/// Os valores distintos da base, para os filtros da tela.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingLeadFacets {
    /// Cidades.
    pub cities: Vec<MarketingFacet>,
    /// Nichos.
    pub niches: Vec<MarketingFacet>,
    /// UFs.
    pub states: Vec<MarketingFacet>,
    /// Etiquetas.
    pub tags: Vec<MarketingFacet>,
    /// Total de leads da base.
    #[serde(with = "crate::wire::exact")]
    pub total: i64,
}

/// O filtro de público em JSON (a inscrição numa campanha). Todos opcionais.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct MarketingLeadFilter {
    /// Anuncia na Meta? `null` = tanto faz.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub advertises_meta: Nullable<MarketingPresence>,
    /// Cidades (qualquer uma).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cities: Option<Vec<String>>,
    /// Só os leads com cartão neste funil (`GET /v1/marketing/funnels`); a
    /// etapa de cada lead, e `stage_ids`, passam a ser as do cartão dele lá.
    /// Ausente = o funil padrão.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub funnel_id: Nullable<String>,
    /// Tem e-mail? `null` = tanto faz.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub has_email: Nullable<MarketingPresence>,
    /// Tem Instagram? `null` = tanto faz.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub has_instagram: Nullable<MarketingPresence>,
    /// Tem telefone? `null` = tanto faz.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub has_phone: Nullable<MarketingPresence>,
    /// Tem site? `null` = tanto faz.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub has_website: Nullable<MarketingPresence>,
    /// Só os leads entregues por este pacote.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub lead_pack_id: Nullable<String>,
    /// Nota máxima da empresa (decimal em texto).
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub max_rating: Nullable<Decimal>,
    /// Máximo de avaliações.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub max_reviews: Nullable<i32>,
    /// Nota mínima da empresa (decimal em texto).
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub min_rating: Nullable<Decimal>,
    /// Mínimo de avaliações.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub min_reviews: Nullable<i32>,
    /// Nichos (qualquer um).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub niches: Option<Vec<String>>,
    /// `true` mostra SÓ os bloqueados; por padrão eles ficam fora.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub only_blocked: Nullable<bool>,
    /// Só os que estão entrando no funil: sem cartão ainda no quadro.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub only_entering: Nullable<bool>,
    /// Só os esquecidos: etapa em andamento e nenhuma tarefa aberta.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub only_forgotten: Nullable<bool>,
    /// Só celular (o que tem WhatsApp).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub only_mobile: Nullable<bool>,
    /// Só os parados: na etapa há mais dias que o limite dela.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub only_stale: Nullable<bool>,
    /// Responsáveis (qualquer um).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner_member_ids: Option<Vec<String>>,
    /// Prioridades (qualquer uma).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub priorities: Option<Vec<MarketingLeadPriority>>,
    /// Busca em nome, empresa, telefone, e-mail e @.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub query: Nullable<String>,
    /// Faixas da nota (qualquer uma). O lead ainda sem nota não casa.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub score_bands: Option<Vec<MarketingScoreBand>>,
    /// Origens (qualquer uma).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sources: Option<Vec<MarketingLeadSource>>,
    /// Etapas do funil (qualquer uma).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stage_ids: Option<Vec<String>>,
    /// UFs (qualquer uma).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub states: Option<Vec<String>>,
    /// Situações (qualquer uma).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub statuses: Option<Vec<MarketingLeadStatus>>,
    /// Etiquetas (qualquer uma).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
}

impl MarketingLeadFilter {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            advertises_meta: Nullable::Absent,
            cities: None,
            funnel_id: Nullable::Absent,
            has_email: Nullable::Absent,
            has_instagram: Nullable::Absent,
            has_phone: Nullable::Absent,
            has_website: Nullable::Absent,
            lead_pack_id: Nullable::Absent,
            max_rating: Nullable::Absent,
            max_reviews: Nullable::Absent,
            min_rating: Nullable::Absent,
            min_reviews: Nullable::Absent,
            niches: None,
            only_blocked: Nullable::Absent,
            only_entering: Nullable::Absent,
            only_forgotten: Nullable::Absent,
            only_mobile: Nullable::Absent,
            only_stale: Nullable::Absent,
            owner_member_ids: None,
            priorities: None,
            query: Nullable::Absent,
            score_bands: None,
            sources: None,
            stage_ids: None,
            states: None,
            statuses: None,
            tags: None,
        }
    }

    /// Preenche `advertises_meta`.
    #[must_use]
    #[inline]
    pub fn advertises_meta(
        mut self,
        advertises_meta: impl Into<Nullable<MarketingPresence>>,
    ) -> Self {
        self.advertises_meta = advertises_meta.into();
        self
    }

    /// Preenche `cities`.
    #[must_use]
    #[inline]
    pub fn cities(mut self, cities: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.cities = Some(cities.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `funnel_id`.
    #[must_use]
    #[inline]
    pub fn funnel_id(mut self, funnel_id: impl Into<Nullable<String>>) -> Self {
        self.funnel_id = funnel_id.into();
        self
    }

    /// Preenche `has_email`.
    #[must_use]
    #[inline]
    pub fn has_email(mut self, has_email: impl Into<Nullable<MarketingPresence>>) -> Self {
        self.has_email = has_email.into();
        self
    }

    /// Preenche `has_instagram`.
    #[must_use]
    #[inline]
    pub fn has_instagram(mut self, has_instagram: impl Into<Nullable<MarketingPresence>>) -> Self {
        self.has_instagram = has_instagram.into();
        self
    }

    /// Preenche `has_phone`.
    #[must_use]
    #[inline]
    pub fn has_phone(mut self, has_phone: impl Into<Nullable<MarketingPresence>>) -> Self {
        self.has_phone = has_phone.into();
        self
    }

    /// Preenche `has_website`.
    #[must_use]
    #[inline]
    pub fn has_website(mut self, has_website: impl Into<Nullable<MarketingPresence>>) -> Self {
        self.has_website = has_website.into();
        self
    }

    /// Preenche `lead_pack_id`.
    #[must_use]
    #[inline]
    pub fn lead_pack_id(mut self, lead_pack_id: impl Into<Nullable<String>>) -> Self {
        self.lead_pack_id = lead_pack_id.into();
        self
    }

    /// Preenche `max_rating`.
    #[must_use]
    #[inline]
    pub fn max_rating(mut self, max_rating: impl Into<Nullable<Decimal>>) -> Self {
        self.max_rating = max_rating.into();
        self
    }

    /// Preenche `max_reviews`.
    #[must_use]
    #[inline]
    pub fn max_reviews(mut self, max_reviews: impl Into<Nullable<i32>>) -> Self {
        self.max_reviews = max_reviews.into();
        self
    }

    /// Preenche `min_rating`.
    #[must_use]
    #[inline]
    pub fn min_rating(mut self, min_rating: impl Into<Nullable<Decimal>>) -> Self {
        self.min_rating = min_rating.into();
        self
    }

    /// Preenche `min_reviews`.
    #[must_use]
    #[inline]
    pub fn min_reviews(mut self, min_reviews: impl Into<Nullable<i32>>) -> Self {
        self.min_reviews = min_reviews.into();
        self
    }

    /// Preenche `niches`.
    #[must_use]
    #[inline]
    pub fn niches(mut self, niches: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.niches = Some(niches.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `only_blocked`.
    #[must_use]
    #[inline]
    pub fn only_blocked(mut self, only_blocked: impl Into<Nullable<bool>>) -> Self {
        self.only_blocked = only_blocked.into();
        self
    }

    /// Preenche `only_entering`.
    #[must_use]
    #[inline]
    pub fn only_entering(mut self, only_entering: impl Into<Nullable<bool>>) -> Self {
        self.only_entering = only_entering.into();
        self
    }

    /// Preenche `only_forgotten`.
    #[must_use]
    #[inline]
    pub fn only_forgotten(mut self, only_forgotten: impl Into<Nullable<bool>>) -> Self {
        self.only_forgotten = only_forgotten.into();
        self
    }

    /// Preenche `only_mobile`.
    #[must_use]
    #[inline]
    pub fn only_mobile(mut self, only_mobile: impl Into<Nullable<bool>>) -> Self {
        self.only_mobile = only_mobile.into();
        self
    }

    /// Preenche `only_stale`.
    #[must_use]
    #[inline]
    pub fn only_stale(mut self, only_stale: impl Into<Nullable<bool>>) -> Self {
        self.only_stale = only_stale.into();
        self
    }

    /// Preenche `owner_member_ids`.
    #[must_use]
    #[inline]
    pub fn owner_member_ids(
        mut self,
        owner_member_ids: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.owner_member_ids = Some(owner_member_ids.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `priorities`.
    #[must_use]
    #[inline]
    pub fn priorities(
        mut self,
        priorities: impl IntoIterator<Item = impl Into<MarketingLeadPriority>>,
    ) -> Self {
        self.priorities = Some(priorities.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `query`.
    #[must_use]
    #[inline]
    pub fn query(mut self, query: impl Into<Nullable<String>>) -> Self {
        self.query = query.into();
        self
    }

    /// Preenche `score_bands`.
    #[must_use]
    #[inline]
    pub fn score_bands(
        mut self,
        score_bands: impl IntoIterator<Item = impl Into<MarketingScoreBand>>,
    ) -> Self {
        self.score_bands = Some(score_bands.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `sources`.
    #[must_use]
    #[inline]
    pub fn sources(
        mut self,
        sources: impl IntoIterator<Item = impl Into<MarketingLeadSource>>,
    ) -> Self {
        self.sources = Some(sources.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `stage_ids`.
    #[must_use]
    #[inline]
    pub fn stage_ids(mut self, stage_ids: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.stage_ids = Some(stage_ids.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `states`.
    #[must_use]
    #[inline]
    pub fn states(mut self, states: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.states = Some(states.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `statuses`.
    #[must_use]
    #[inline]
    pub fn statuses(
        mut self,
        statuses: impl IntoIterator<Item = impl Into<MarketingLeadStatus>>,
    ) -> Self {
        self.statuses = Some(statuses.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `tags`.
    #[must_use]
    #[inline]
    pub fn tags(mut self, tags: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.tags = Some(tags.into_iter().map(Into::into).collect());
        self
    }
}

/// Um formulário da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingLeadForm {
    /// A configuração.
    pub config: MarketingLeadFormConfig,
    /// Criação, RFC 3339.
    pub created_at: DateTime<Utc>,
    /// Id do formulário.
    pub id: String,
    /// Último envio aceito, RFC 3339; `null` quando nunca houve.
    pub last_submission_at: Option<DateTime<Utc>>,
    /// Envios aceitos até hoje.
    #[serde(with = "crate::wire::exact")]
    pub submissions: i64,
    /// O endereço público: `/v1/marketing/public/forms/{token}`.
    pub token: Secret,
    /// Última edição, RFC 3339.
    pub updated_at: DateTime<Utc>,
}

/// Uma resposta gravada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingLeadFormAnswer {
    /// A chave do campo.
    pub key: String,
    /// O tipo do campo: `text`, `long_text`, `select`, `radio`,
    /// `checkboxes` ou `checkbox`.
    pub kind: MarketingLeadFormFieldKind,
    /// O rótulo do campo no momento do envio.
    pub label: String,
    /// O texto, o rótulo das opções escolhidas, ou "Sim" na caixa marcada.
    pub values: Vec<String>,
}

/// A aparência do formulário: estrutura escolhida e identidade com
/// trava de contraste. Campo vazio é o padrão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct MarketingLeadFormAppearance {
    /// Cor da marca `#rrggbb`; vazio usa a da plataforma. O tom aplicado é
    /// ajustado até ter contraste AA com o fundo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub brand_color: Option<String>,
    /// `retos`, `suaves` (padrão) ou `redondos`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub corners: Option<String>,
    /// `padrao`, `arredondada` ou `classica`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub font: Option<String>,
    /// Esconde a barra de etapas do formulário personalizado.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hide_progress: Option<bool>,
    /// Texto de abertura, abaixo do título.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intro: Option<String>,
    /// `cartao` (padrão) ou `duas_colunas`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layout: Option<String>,
    /// `auto` (segue o aparelho, padrão), `claro` ou `escuro`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    /// Texto da coluna ao lado (layout `duas_colunas`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub side_text: Option<String>,
    /// Título da coluna ao lado (layout `duas_colunas`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub side_title: Option<String>,
    /// Rótulo do botão de enviar; vazio é "Enviar".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub submit_label: Option<String>,
    /// Título da página; vazio usa o nome do formulário.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

impl MarketingLeadFormAppearance {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            brand_color: None,
            corners: None,
            font: None,
            hide_progress: None,
            intro: None,
            layout: None,
            mode: None,
            side_text: None,
            side_title: None,
            submit_label: None,
            title: None,
        }
    }

    /// Preenche `brand_color`.
    #[must_use]
    #[inline]
    pub fn brand_color(mut self, brand_color: impl Into<String>) -> Self {
        self.brand_color = Some(brand_color.into());
        self
    }

    /// Preenche `corners`.
    #[must_use]
    #[inline]
    pub fn corners(mut self, corners: impl Into<String>) -> Self {
        self.corners = Some(corners.into());
        self
    }

    /// Preenche `font`.
    #[must_use]
    #[inline]
    pub fn font(mut self, font: impl Into<String>) -> Self {
        self.font = Some(font.into());
        self
    }

    /// Preenche `hide_progress`.
    #[must_use]
    #[inline]
    pub fn hide_progress(mut self, hide_progress: bool) -> Self {
        self.hide_progress = Some(hide_progress);
        self
    }

    /// Preenche `intro`.
    #[must_use]
    #[inline]
    pub fn intro(mut self, intro: impl Into<String>) -> Self {
        self.intro = Some(intro.into());
        self
    }

    /// Preenche `layout`.
    #[must_use]
    #[inline]
    pub fn layout(mut self, layout: impl Into<String>) -> Self {
        self.layout = Some(layout.into());
        self
    }

    /// Preenche `mode`.
    #[must_use]
    #[inline]
    pub fn mode(mut self, mode: impl Into<String>) -> Self {
        self.mode = Some(mode.into());
        self
    }

    /// Preenche `side_text`.
    #[must_use]
    #[inline]
    pub fn side_text(mut self, side_text: impl Into<String>) -> Self {
        self.side_text = Some(side_text.into());
        self
    }

    /// Preenche `side_title`.
    #[must_use]
    #[inline]
    pub fn side_title(mut self, side_title: impl Into<String>) -> Self {
        self.side_title = Some(side_title.into());
        self
    }

    /// Preenche `submit_label`.
    #[must_use]
    #[inline]
    pub fn submit_label(mut self, submit_label: impl Into<String>) -> Self {
        self.submit_label = Some(submit_label.into());
        self
    }

    /// Preenche `title`.
    #[must_use]
    #[inline]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }
}

/// A configuração do formulário.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingLeadFormConfig {
    /// A aparência da página pública. Ausente na gravação: a
    /// padrão. Na leitura vem sempre, com os padrões preenchidos. O
    /// `marketing` valida e responde 422 em `appearance.<campo>`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub appearance: Nullable<MarketingLeadFormAppearance>,
    /// Pede cidade.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ask_city: Option<bool>,
    /// Pede empresa.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ask_company: Option<bool>,
    /// Pede e-mail.
    pub ask_email: bool,
    /// Pede mensagem livre.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ask_message: Option<bool>,
    /// Pede telefone (telefone ou e-mail, pelo menos um).
    pub ask_phone: bool,
    /// Campanha em que o lead novo é inscrito; vazio não inscreve.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub campaign_id: Option<String>,
    /// Pede o captcha (Cloudflare Turnstile) no envio. Só liga onde o ambiente
    /// tem as chaves; sem elas a criação responde 422 no campo `captcha`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub captcha: Option<bool>,
    /// Texto do consentimento que a pessoa marca, 10 a 2000 caracteres.
    pub consent_text: String,
    /// Recebendo envios.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// Nome interno, 1 a 120 caracteres.
    pub name: String,
    /// O formulário personalizado: etapas, seções e campos.
    /// Ausente: os campos fixos acima. Presente: os `ask_*` são ignorados na
    /// entrada e voltam derivados dos campos marcados. O `marketing`
    /// valida o esquema e responde 422 no campo `schema`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub schema: Nullable<MarketingLeadFormSchema>,
    /// Etapa do funil em que o lead novo entra; vazio deixa na primeira.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stage_id: Option<String>,
    /// Etiquetas do lead novo, até 10.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// Agradecimento depois do envio; vazio usa o padrão.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thank_you: Option<String>,
}

impl MarketingLeadFormConfig {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        ask_email: bool,
        ask_phone: bool,
        consent_text: impl Into<String>,
        name: impl Into<String>,
    ) -> Self {
        Self {
            ask_email,
            ask_phone,
            consent_text: consent_text.into(),
            name: name.into(),
            appearance: Nullable::Absent,
            ask_city: None,
            ask_company: None,
            ask_message: None,
            campaign_id: None,
            captcha: None,
            enabled: None,
            schema: Nullable::Absent,
            stage_id: None,
            tags: None,
            thank_you: None,
        }
    }

    /// Preenche `appearance`.
    #[must_use]
    #[inline]
    pub fn appearance(
        mut self,
        appearance: impl Into<Nullable<MarketingLeadFormAppearance>>,
    ) -> Self {
        self.appearance = appearance.into();
        self
    }

    /// Preenche `ask_city`.
    #[must_use]
    #[inline]
    pub fn ask_city(mut self, ask_city: bool) -> Self {
        self.ask_city = Some(ask_city);
        self
    }

    /// Preenche `ask_company`.
    #[must_use]
    #[inline]
    pub fn ask_company(mut self, ask_company: bool) -> Self {
        self.ask_company = Some(ask_company);
        self
    }

    /// Preenche `ask_message`.
    #[must_use]
    #[inline]
    pub fn ask_message(mut self, ask_message: bool) -> Self {
        self.ask_message = Some(ask_message);
        self
    }

    /// Preenche `campaign_id`.
    #[must_use]
    #[inline]
    pub fn campaign_id(mut self, campaign_id: impl Into<String>) -> Self {
        self.campaign_id = Some(campaign_id.into());
        self
    }

    /// Preenche `captcha`.
    #[must_use]
    #[inline]
    pub fn captcha(mut self, captcha: bool) -> Self {
        self.captcha = Some(captcha);
        self
    }

    /// Preenche `enabled`.
    #[must_use]
    #[inline]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = Some(enabled);
        self
    }

    /// Preenche `schema`.
    #[must_use]
    #[inline]
    pub fn schema(mut self, schema: impl Into<Nullable<MarketingLeadFormSchema>>) -> Self {
        self.schema = schema.into();
        self
    }

    /// Preenche `stage_id`.
    #[must_use]
    #[inline]
    pub fn stage_id(mut self, stage_id: impl Into<String>) -> Self {
        self.stage_id = Some(stage_id.into());
        self
    }

    /// Preenche `tags`.
    #[must_use]
    #[inline]
    pub fn tags(mut self, tags: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.tags = Some(tags.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `thank_you`.
    #[must_use]
    #[inline]
    pub fn thank_you(mut self, thank_you: impl Into<String>) -> Self {
        self.thank_you = Some(thank_you.into());
        self
    }
}

/// Um campo do formulário personalizado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingLeadFormField {
    /// Ajuda abaixo do rótulo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub help: Option<String>,
    /// Chave da resposta: `[a-z0-9_]`, 1 a 40, única no formulário.
    pub key: String,
    /// `text`, `long_text`, `select`, `radio`, `checkboxes` ou `checkbox`.
    pub kind: MarketingLeadFormFieldKind,
    /// Rótulo.
    pub label: String,
    /// O dado do lead que o campo preenche: `name`, `phone`, `email`,
    /// `company`, `city` ou `message`; vazio é nenhum. O nome é obrigatório
    /// e marcado; telefone ou e-mail, pelo menos um.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub maps_to: Option<String>,
    /// Opções de `select`, `radio` e `checkboxes` (1 a 40).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub options: Option<Vec<MarketingLeadFormOption>>,
    /// Texto de exemplo dentro do campo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub placeholder: Option<String>,
    /// Obrigatório.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
    /// `full` ou `half`; vazio é `full`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<String>,
}

impl MarketingLeadFormField {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        key: impl Into<String>,
        kind: MarketingLeadFormFieldKind,
        label: impl Into<String>,
    ) -> Self {
        Self {
            key: key.into(),
            kind,
            label: label.into(),
            help: None,
            maps_to: None,
            options: None,
            placeholder: None,
            required: None,
            width: None,
        }
    }

    /// Preenche `help`.
    #[must_use]
    #[inline]
    pub fn help(mut self, help: impl Into<String>) -> Self {
        self.help = Some(help.into());
        self
    }

    /// Preenche `maps_to`.
    #[must_use]
    #[inline]
    pub fn maps_to(mut self, maps_to: impl Into<String>) -> Self {
        self.maps_to = Some(maps_to.into());
        self
    }

    /// Preenche `options`.
    #[must_use]
    #[inline]
    pub fn options(
        mut self,
        options: impl IntoIterator<Item = impl Into<MarketingLeadFormOption>>,
    ) -> Self {
        self.options = Some(options.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `placeholder`.
    #[must_use]
    #[inline]
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Preenche `required`.
    #[must_use]
    #[inline]
    pub fn required(mut self, required: bool) -> Self {
        self.required = Some(required);
        self
    }

    /// Preenche `width`.
    #[must_use]
    #[inline]
    pub fn width(mut self, width: impl Into<String>) -> Self {
        self.width = Some(width.into());
        self
    }
}

string_enum! {
    /// O tipo de um campo do formulário personalizado: só documenta
    /// os valores, o fio é texto.
    pub enum MarketingLeadFormFieldKind {
        Text = "text",
        LongText = "long_text",
        Select = "select",
        Radio = "radio",
        Checkboxes = "checkboxes",
        Checkbox = "checkbox",
    }
}

/// Uma opção de um campo de opção.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingLeadFormOption {
    /// O que a pessoa lê; vazio é o próprio valor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// O valor que o envio manda, único no campo.
    pub value: String,
}

impl MarketingLeadFormOption {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(value: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: None,
        }
    }

    /// Preenche `label`.
    #[must_use]
    #[inline]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }
}

/// Uma página de formulários.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingLeadFormPage {
    /// Do mais novo ao mais velho.
    pub items: Vec<MarketingLeadForm>,
    /// Cursor da página seguinte; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for MarketingLeadFormPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for MarketingLeadFormPage {
    type Item = MarketingLeadForm;
    fn into_items(self) -> Vec<MarketingLeadForm> {
        self.items
    }
}

/// As etapas do formulário personalizado, na ordem (até 8).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingLeadFormSchema {
    /// As etapas.
    pub steps: Vec<MarketingLeadFormStep>,
}

impl MarketingLeadFormSchema {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(steps: impl IntoIterator<Item = impl Into<MarketingLeadFormStep>>) -> Self {
        Self {
            steps: steps.into_iter().map(Into::into).collect(),
        }
    }
}

/// Uma seção: agrupa campos, com título opcional.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingLeadFormSection {
    /// Os campos (até 80 no formulário inteiro).
    pub fields: Vec<MarketingLeadFormField>,
    /// Subtítulo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,
    /// Título; vazio só agrupa.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

impl MarketingLeadFormSection {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(fields: impl IntoIterator<Item = impl Into<MarketingLeadFormField>>) -> Self {
        Self {
            fields: fields.into_iter().map(Into::into).collect(),
            subtitle: None,
            title: None,
        }
    }

    /// Preenche `subtitle`.
    #[must_use]
    #[inline]
    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Preenche `title`.
    #[must_use]
    #[inline]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }
}

/// Uma etapa: título, subtítulo e seções (até 8).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingLeadFormStep {
    /// As seções.
    pub sections: Vec<MarketingLeadFormSection>,
    /// Subtítulo, até 500.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,
    /// Título, 1 a 200 caracteres.
    pub title: String,
}

impl MarketingLeadFormStep {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        sections: impl IntoIterator<Item = impl Into<MarketingLeadFormSection>>,
        title: impl Into<String>,
    ) -> Self {
        Self {
            sections: sections.into_iter().map(Into::into).collect(),
            title: title.into(),
            subtitle: None,
        }
    }

    /// Preenche `subtitle`.
    #[must_use]
    #[inline]
    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }
}

/// Um envio de formulário do lead, com as respostas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingLeadFormSubmission {
    /// As respostas, com o rótulo do momento do envio.
    pub answers: Vec<MarketingLeadFormAnswer>,
    /// O formulário.
    pub form_id: String,
    /// O nome do formulário hoje.
    pub form_name: String,
    /// A mensagem.
    pub message: String,
    /// A página de origem; vazia quando não veio.
    pub page_url: String,
    /// Quando chegou, RFC 3339.
    pub submitted_at: DateTime<Utc>,
    /// `utm_campaign`.
    pub utm_campaign: String,
    /// `utm_content`.
    pub utm_content: String,
    /// `utm_medium`.
    pub utm_medium: String,
    /// `utm_source`.
    pub utm_source: String,
    /// `utm_term`.
    pub utm_term: String,
}

/// Os envios de formulário do lead.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingLeadFormSubmissions {
    /// Do mais novo ao mais velho, até 50.
    pub items: Vec<MarketingLeadFormSubmission>,
}

string_enum! {
    /// A última passagem do lead ao cadastro: só documenta os valores,
    /// o fio é texto.
    pub enum MarketingLeadHandoffStatus {
        Pending = "pending",
        Done = "done",
        Dead = "dead",
        Empty = "",
    }
}

/// Os campos editáveis de um lead (`POST` e `PUT`).
///
/// ⚠️ É o estado **desejado**, não um delta: no `PUT`, campo ausente ou vazio
/// é apagado, como diz o contrato do `UpdateLead` (a exceção é `external_id`,
/// que vazio fica como está).
///
/// Os tetos daqui são de transporte, em bytes, e folgados de propósito: o
/// limite de verdade, em caracteres, é do serviço. Na importação em lista isso
/// importa: um lead com a UF por extenso ou um nome longo tem de virar UMA
/// linha recusada no relatório, e não derrubar a chamada inteira com 422.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct MarketingLeadInput {
    /// Para onde o anúncio manda o clique (`whatsapp`, `site`...).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ad_destination: Option<String>,
    /// Endereço completo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    /// Anuncia na Biblioteca de Anúncios da Meta.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub advertises_meta: Option<bool>,
    /// Colunas livres; viram variáveis `{{chave}}` na mensagem.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attributes: Option<BTreeMap<String, String>>,
    /// Categoria da empresa ("Dentista").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// Cidade.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// Razão social ou nome da empresa.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub company: Option<String>,
    /// Quando o titular consentiu (RFC 3339, nunca no futuro). Vazio com
    /// origem e texto preenchidos = agora.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub consent_at: Option<String>,
    /// Onde o consentimento foi dado (formulário, evento...). Vazio, com o
    /// texto também vazio = sem consentimento, e a base legal é o legítimo
    /// interesse. ⚠️ Gravado uma vez: no lead que já tem consentimento, o que
    /// vier aqui é ignorado.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub consent_source: Option<String>,
    /// O texto que o titular aceitou, como ele leu.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub consent_text: Option<String>,
    /// Diagnóstico de presença digital, em código (`no_website`...).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub diagnosis: Option<String>,
    /// E-mail.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Valor esperado do negócio em reais, decimal em texto com ponto e até
    /// dois decimais (`"1500.50"`). Vazio = sem valor; zero é um
    /// valor.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub expected_value: Option<Decimal>,
    /// Id do lead no sistema de origem, até 128 caracteres, único por
    /// organização. A importação casa por ele; no `PUT`, vazio MANTÉM o atual.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    /// Perfil do Instagram, com ou sem `@`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instagram: Option<String>,
    /// Latitude, decimal em texto. Vazio = sem.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub latitude: Option<Decimal>,
    /// Longitude, decimal em texto. Vazio = sem.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub longitude: Option<Decimal>,
    /// Nome de quem se aborda (pessoa ou estabelecimento).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Próxima ação (RFC 3339). Vazio = nenhuma. Vale só na criação: o `PUT`
    /// a ignora, porque ela é o resumo das tarefas do lead (`/v1/work/tasks`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_action_at: Option<String>,
    /// Nicho ou categoria.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub niche: Option<String>,
    /// Anotação livre.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// Membro responsável. Vazio = ninguém.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner_member_id: Option<String>,
    /// Telefone em qualquer formatação; o serviço normaliza para E.164.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    /// Prioridade. Ausente = sem.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub priority: Nullable<MarketingLeadPriority>,
    /// Nota pública da empresa, decimal em texto (`"4.7"`). Vazio =
    /// sem nota.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub rating: Option<Decimal>,
    /// Quantas avaliações públicas a empresa tem. Ausente ou `null` =
    /// desconhecido.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub reviews: Nullable<i32>,
    /// Origem. Ausente = o serviço decide (`manual` no cadastro à mão).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub source: Nullable<MarketingLeadSource>,
    /// UF.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// Situação. Só vale no `PUT`: no cadastro o lead nasce `new`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub status: Nullable<MarketingLeadStatus>,
    /// Etiquetas.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// Site.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,
}

impl MarketingLeadInput {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            ad_destination: None,
            address: None,
            advertises_meta: None,
            attributes: None,
            category: None,
            city: None,
            company: None,
            consent_at: None,
            consent_source: None,
            consent_text: None,
            diagnosis: None,
            email: None,
            expected_value: None,
            external_id: None,
            instagram: None,
            latitude: None,
            longitude: None,
            name: None,
            next_action_at: None,
            niche: None,
            notes: None,
            owner_member_id: None,
            phone: None,
            priority: Nullable::Absent,
            rating: None,
            reviews: Nullable::Absent,
            source: Nullable::Absent,
            state: None,
            status: Nullable::Absent,
            tags: None,
            website: None,
        }
    }

    /// Preenche `ad_destination`.
    #[must_use]
    #[inline]
    pub fn ad_destination(mut self, ad_destination: impl Into<String>) -> Self {
        self.ad_destination = Some(ad_destination.into());
        self
    }

    /// Preenche `address`.
    #[must_use]
    #[inline]
    pub fn address(mut self, address: impl Into<String>) -> Self {
        self.address = Some(address.into());
        self
    }

    /// Preenche `advertises_meta`.
    #[must_use]
    #[inline]
    pub fn advertises_meta(mut self, advertises_meta: bool) -> Self {
        self.advertises_meta = Some(advertises_meta);
        self
    }

    /// Preenche `attributes`.
    #[must_use]
    #[inline]
    pub fn attributes(mut self, attributes: BTreeMap<String, String>) -> Self {
        self.attributes = Some(attributes);
        self
    }

    /// Preenche `category`.
    #[must_use]
    #[inline]
    pub fn category(mut self, category: impl Into<String>) -> Self {
        self.category = Some(category.into());
        self
    }

    /// Preenche `city`.
    #[must_use]
    #[inline]
    pub fn city(mut self, city: impl Into<String>) -> Self {
        self.city = Some(city.into());
        self
    }

    /// Preenche `company`.
    #[must_use]
    #[inline]
    pub fn company(mut self, company: impl Into<String>) -> Self {
        self.company = Some(company.into());
        self
    }

    /// Preenche `consent_at`.
    #[must_use]
    #[inline]
    pub fn consent_at(mut self, consent_at: impl Into<String>) -> Self {
        self.consent_at = Some(consent_at.into());
        self
    }

    /// Preenche `consent_source`.
    #[must_use]
    #[inline]
    pub fn consent_source(mut self, consent_source: impl Into<String>) -> Self {
        self.consent_source = Some(consent_source.into());
        self
    }

    /// Preenche `consent_text`.
    #[must_use]
    #[inline]
    pub fn consent_text(mut self, consent_text: impl Into<String>) -> Self {
        self.consent_text = Some(consent_text.into());
        self
    }

    /// Preenche `diagnosis`.
    #[must_use]
    #[inline]
    pub fn diagnosis(mut self, diagnosis: impl Into<String>) -> Self {
        self.diagnosis = Some(diagnosis.into());
        self
    }

    /// Preenche `email`.
    #[must_use]
    #[inline]
    pub fn email(mut self, email: impl Into<String>) -> Self {
        self.email = Some(email.into());
        self
    }

    /// Preenche `expected_value`.
    #[must_use]
    #[inline]
    pub fn expected_value(mut self, expected_value: Decimal) -> Self {
        self.expected_value = Some(expected_value);
        self
    }

    /// Preenche `external_id`.
    #[must_use]
    #[inline]
    pub fn external_id(mut self, external_id: impl Into<String>) -> Self {
        self.external_id = Some(external_id.into());
        self
    }

    /// Preenche `instagram`.
    #[must_use]
    #[inline]
    pub fn instagram(mut self, instagram: impl Into<String>) -> Self {
        self.instagram = Some(instagram.into());
        self
    }

    /// Preenche `latitude`.
    #[must_use]
    #[inline]
    pub fn latitude(mut self, latitude: Decimal) -> Self {
        self.latitude = Some(latitude);
        self
    }

    /// Preenche `longitude`.
    #[must_use]
    #[inline]
    pub fn longitude(mut self, longitude: Decimal) -> Self {
        self.longitude = Some(longitude);
        self
    }

    /// Preenche `name`.
    #[must_use]
    #[inline]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Preenche `next_action_at`.
    #[must_use]
    #[inline]
    pub fn next_action_at(mut self, next_action_at: impl Into<String>) -> Self {
        self.next_action_at = Some(next_action_at.into());
        self
    }

    /// Preenche `niche`.
    #[must_use]
    #[inline]
    pub fn niche(mut self, niche: impl Into<String>) -> Self {
        self.niche = Some(niche.into());
        self
    }

    /// Preenche `notes`.
    #[must_use]
    #[inline]
    pub fn notes(mut self, notes: impl Into<String>) -> Self {
        self.notes = Some(notes.into());
        self
    }

    /// Preenche `owner_member_id`.
    #[must_use]
    #[inline]
    pub fn owner_member_id(mut self, owner_member_id: impl Into<String>) -> Self {
        self.owner_member_id = Some(owner_member_id.into());
        self
    }

    /// Preenche `phone`.
    #[must_use]
    #[inline]
    pub fn phone(mut self, phone: impl Into<String>) -> Self {
        self.phone = Some(phone.into());
        self
    }

    /// Preenche `priority`.
    #[must_use]
    #[inline]
    pub fn priority(mut self, priority: impl Into<Nullable<MarketingLeadPriority>>) -> Self {
        self.priority = priority.into();
        self
    }

    /// Preenche `rating`.
    #[must_use]
    #[inline]
    pub fn rating(mut self, rating: Decimal) -> Self {
        self.rating = Some(rating);
        self
    }

    /// Preenche `reviews`.
    #[must_use]
    #[inline]
    pub fn reviews(mut self, reviews: impl Into<Nullable<i32>>) -> Self {
        self.reviews = reviews.into();
        self
    }

    /// Preenche `source`.
    #[must_use]
    #[inline]
    pub fn source(mut self, source: impl Into<Nullable<MarketingLeadSource>>) -> Self {
        self.source = source.into();
        self
    }

    /// Preenche `state`.
    #[must_use]
    #[inline]
    pub fn state(mut self, state: impl Into<String>) -> Self {
        self.state = Some(state.into());
        self
    }

    /// Preenche `status`.
    #[must_use]
    #[inline]
    pub fn status(mut self, status: impl Into<Nullable<MarketingLeadStatus>>) -> Self {
        self.status = status.into();
        self
    }

    /// Preenche `tags`.
    #[must_use]
    #[inline]
    pub fn tags(mut self, tags: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.tags = Some(tags.into_iter().map(Into::into).collect());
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

/// Ligação, reunião, visita ou e-mail que aconteceu fora do sistema.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingLeadInteraction {
    /// Por onde.
    pub channel: MarketingInteractionChannel,
    /// Quando aconteceu (RFC 3339). Sem ele é agora; até 365 dias atrás,
    /// nunca no futuro.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub occurred_at: Nullable<DateTime<Utc>>,
    /// O que foi conversado.
    pub summary: String,
}

impl MarketingLeadInteraction {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(channel: MarketingInteractionChannel, summary: impl Into<String>) -> Self {
        Self {
            channel,
            summary: summary.into(),
            occurred_at: Nullable::Absent,
        }
    }

    /// Preenche `occurred_at`.
    #[must_use]
    #[inline]
    pub fn occurred_at(mut self, occurred_at: impl Into<Nullable<DateTime<Utc>>>) -> Self {
        self.occurred_at = occurred_at.into();
        self
    }
}

/// Anotação livre na linha do tempo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingLeadNote {
    /// O texto.
    pub note: String,
}

impl MarketingLeadNote {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(note: impl Into<String>) -> Self {
        Self { note: note.into() }
    }
}

/// Um pacote de leads da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingLeadPack {
    /// A campanha em que a captação roda. Vazio na concessão
    /// do operador e nos pacotes de antes dela.
    pub campaign_id: String,
    /// Município (IBGE).
    pub city_ibge: String,
    /// Nome do município.
    pub city_name: String,
    /// Leads criados na base.
    pub created: i32,
    /// Quando o pacote nasceu (compra ou concessão).
    pub created_at: DateTime<Utc>,
    /// O crédito que o pacote gerou ao falhar: `none`,
    /// `available` ou `spent`.
    pub credit: String,
    /// Quando foi entregue (RFC 3339). `null` = ainda não.
    pub delivered_at: Option<DateTime<Utc>>,
    /// Identidade.
    pub id: String,
    /// Leads do pacote que entraram na campanha (inscritos, ou candidatos da
    /// triagem quando ela tem classificador). Zero antes da entrega.
    pub in_campaign: i32,
    /// `quick`, `medium` ou `deep`: o que o pacote promete.
    pub mode: String,
    /// Nome do nicho.
    pub niche_name: String,
    /// Nicho.
    pub niche_slug: String,
    /// `purchase:<id>`, `grant:<ref>` ou `credit:<ref>`.
    pub origin: String,
    /// Lugares no retrato entregue.
    pub places: i32,
    /// Lugares que não entraram (sem contato, bloqueado).
    pub skipped: i32,
    /// `waiting_collection`, `delivering`, `delivered` ou `failed`.
    pub status: MarketingLeadPackStatus,
    /// Etiqueta aplicada aos leads do pacote.
    pub tag: String,
    /// UF.
    pub uf: String,
    /// Leads que já existiam e foram completados.
    pub updated: i32,
}

/// A cobertura dos pares pedidos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingLeadPackCoverage {
    /// Um por par, na ordem pedida.
    pub items: Vec<MarketingPairCoverage>,
}

/// A fila de coleta da organização, por nicho.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingLeadPackQueue {
    /// Os escolhidos primeiro, depois na ordem em que entraram na fila.
    pub niches: Vec<MarketingQueuedNiche>,
}

string_enum! {
    /// A situação de um pacote de leads: só documenta os valores, o
    /// fio é texto.
    pub enum MarketingLeadPackStatus {
        WaitingCollection = "waiting_collection",
        Delivering = "delivering",
        Delivered = "delivered",
        Failed = "failed",
    }
}

/// Página de pacotes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingLeadPacksPage {
    /// Do mais novo para o mais antigo.
    pub items: Vec<MarketingLeadPack>,
    /// Cursor opaco da página seguinte. Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for MarketingLeadPacksPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for MarketingLeadPacksPage {
    type Item = MarketingLeadPack;
    fn into_items(self) -> Vec<MarketingLeadPack> {
        self.items
    }
}

/// Os dois leads do pedido.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingLeadPairBody {
    /// Um lead.
    pub lead_id: String,
    /// O outro.
    pub other_lead_id: String,
}

impl MarketingLeadPairBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(lead_id: impl Into<String>, other_lead_id: impl Into<String>) -> Self {
        Self {
            lead_id: lead_id.into(),
            other_lead_id: other_lead_id.into(),
        }
    }
}

string_enum! {
    /// Prioridade de abordagem do lead.
    pub enum MarketingLeadPriority {
        High = "high",
        Medium = "medium",
        Low = "low",
    }
}

string_enum! {
    /// De onde veio o lead.
    pub enum MarketingLeadSource {
        Manual = "manual",
        Import = "import",
        BusinessSearch = "business_search",
        Instagram = "instagram",
        MetaAds = "meta_ads",
        Cnpj = "cnpj",
        Referral = "referral",
        Other = "other",
    }
}

string_enum! {
    /// O fato de contato do lead (o funil é a etapa, `stage_id`).
    pub enum MarketingLeadStatus {
        New = "new",
        Contacted = "contacted",
        Replied = "replied",
        Invalid = "invalid",
    }
}

/// O que a I.A. disse sobre o lead.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingLeadVerdict {
    /// O aceite final (já com o corte).
    pub accepted: bool,
    /// A área.
    pub area: String,
    /// A versão do classificador que julgou.
    pub classifier_version: i32,
    /// Quando, RFC 3339.
    pub created_at: DateTime<Utc>,
    /// O erro da classificação, quando houve.
    pub error: String,
    /// O encaixe (0 a 100). Ausente quando não foi pedido.
    pub fit: Option<i32>,
    /// Id do veredito.
    pub id: String,
    /// Tokens de entrada.
    pub input_tokens: i32,
    /// A próxima ação sugerida.
    pub next_action: String,
    /// O nicho.
    pub niche: String,
    /// Tokens de saída.
    pub output_tokens: i32,
    /// O motivo, em texto do modelo.
    pub reason: String,
    /// A rodada que julgou; vazio quando não houve rodada.
    pub run_id: String,
    /// `hot`, `warm`, `cold`; vazio quando não foi pedida.
    pub temperature: String,
}

/// Página de leads.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingLeadsPage {
    /// Os leads, do mais novo para o mais antigo.
    pub items: Vec<MarketingLead>,
    /// Cursor opaco da página seguinte. Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for MarketingLeadsPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for MarketingLeadsPage {
    type Item = MarketingLead;
    fn into_items(self) -> Vec<MarketingLead> {
        self.items
    }
}

/// Uma versão do teste de legítimo interesse.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingLegitimateInterest {
    /// Balanceamento.
    pub balancing: String,
    /// Necessidade.
    pub necessity: String,
    /// Finalidade.
    pub purpose: String,
    /// RFC 3339.
    pub recorded_at: DateTime<Utc>,
    /// Quem registrou; vazio = sem membro (seed).
    pub recorded_by_member_id: String,
    /// Salvaguardas.
    pub safeguards: String,
    /// Sobe de 1 em 1 por organização.
    pub version: i32,
}

/// Uma versão nova do teste de legítimo interesse.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingLegitimateInterestInput {
    /// Balanceamento: a expectativa do titular e o impacto nele.
    pub balancing: String,
    /// Necessidade: por que só o dado mínimo, e só esse.
    pub necessity: String,
    /// Finalidade: o interesse, legítimo e concreto.
    pub purpose: String,
    /// Salvaguardas: transparência, saída, retenção.
    pub safeguards: String,
}

impl MarketingLegitimateInterestInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        balancing: impl Into<String>,
        necessity: impl Into<String>,
        purpose: impl Into<String>,
        safeguards: impl Into<String>,
    ) -> Self {
        Self {
            balancing: balancing.into(),
            necessity: necessity.into(),
            purpose: purpose.into(),
            safeguards: safeguards.into(),
        }
    }
}

/// Página das versões do teste, da mais nova para a mais antiga.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingLegitimateInterestPage {
    /// As versões.
    pub items: Vec<MarketingLegitimateInterest>,
    /// Cursor opaco da página seguinte. Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for MarketingLegitimateInterestPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for MarketingLegitimateInterestPage {
    type Item = MarketingLegitimateInterest;
    fn into_items(self) -> Vec<MarketingLegitimateInterest> {
        self.items
    }
}

/// Uma opção da lista de motivos de perda.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingLossReason {
    /// Id (Snowflake): o `lost_reason_id` do lote e do lead.
    pub id: String,
    /// Nome (e o texto gravado no lead quando a opção não pede texto).
    pub label: String,
    /// Escolher esta opção pede o texto livre.
    pub needs_text: bool,
}

/// Uma linha do ranking dos motivos de perda.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingLossReasonCount {
    /// Leads da coorte perdidos por ela.
    #[serde(with = "crate::wire::exact")]
    pub count: i64,
    /// O nome da opção; vazio sem opção.
    pub label: String,
    /// A opção da lista; vazio = texto livre antigo ou perda sem motivo.
    pub reason_id: String,
}

/// Uma opção da lista de motivos, ao gravar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingLossReasonInput {
    /// A opção que já existe (renomeada ou não). Ausente ou vazio = nova.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Nome, até 60 caracteres, único na lista (sem diferenciar maiúscula).
    pub label: String,
    /// Escolher esta opção pede o texto livre (o "Outro"). Ausente = não.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub needs_text: Option<bool>,
}

impl MarketingLossReasonInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            id: None,
            needs_text: None,
        }
    }

    /// Preenche `id`.
    #[must_use]
    #[inline]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Preenche `needs_text`.
    #[must_use]
    #[inline]
    pub fn needs_text(mut self, needs_text: bool) -> Self {
        self.needs_text = Some(needs_text);
        self
    }
}

/// A lista de motivos de perda da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingLossReasons {
    /// As opções, na ordem.
    pub items: Vec<MarketingLossReason>,
}

/// A lista inteira de motivos, na ordem nova.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingLossReasonsInput {
    /// De 1 a 20 opções, na ordem em que aparecem na escolha.
    pub reasons: Vec<MarketingLossReasonInput>,
}

impl MarketingLossReasonsInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(reasons: impl IntoIterator<Item = impl Into<MarketingLossReasonInput>>) -> Self {
        Self {
            reasons: reasons.into_iter().map(Into::into).collect(),
        }
    }
}

/// Marcação de um anúncio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct MarketingMarkAd {
    /// Presente = marca ou desmarca o favorito.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub favorite: Nullable<bool>,
    /// Presente = grava a anotação (vazia apaga).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub note: Nullable<String>,
}

impl MarketingMarkAd {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            favorite: Nullable::Absent,
            note: Nullable::Absent,
        }
    }

    /// Preenche `favorite`.
    #[must_use]
    #[inline]
    pub fn favorite(mut self, favorite: impl Into<Nullable<bool>>) -> Self {
        self.favorite = favorite.into();
        self
    }

    /// Preenche `note`.
    #[must_use]
    #[inline]
    pub fn note(mut self, note: impl Into<Nullable<String>>) -> Self {
        self.note = note.into();
        self
    }
}

/// Marcação manual de um anunciante.
///
/// ⚠️ `class` ausente ou `null` DEVOLVE o anunciante à regra automática: quem
/// só quer anotar manda a classe manual atual junto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct MarketingMarkAdvertiser {
    /// A classe manual. Ausente = volta à regra.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub class: Nullable<MarketingAdvertiserMarkClass>,
    /// Presente = grava a anotação (vazia apaga). Ausente = mantém.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub note: Nullable<String>,
}

impl MarketingMarkAdvertiser {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            class: Nullable::Absent,
            note: Nullable::Absent,
        }
    }

    /// Preenche `class`.
    #[must_use]
    #[inline]
    pub fn class(mut self, class: impl Into<Nullable<MarketingAdvertiserMarkClass>>) -> Self {
        self.class = class.into();
        self
    }

    /// Preenche `note`.
    #[must_use]
    #[inline]
    pub fn note(mut self, note: impl Into<Nullable<String>>) -> Self {
        self.note = note.into();
        self
    }
}

/// O que a mescla fez.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingMergeReport {
    /// Linhas da linha do tempo que passaram.
    pub activities_moved: i32,
    /// Inscrições que passaram.
    pub enrollments_moved: i32,
    /// Inscrições da que saiu paradas porque a que fica já estava na campanha.
    pub enrollments_stopped: i32,
    /// A ficha que ficou.
    pub kept_id: String,
    /// A que saiu (apagada, apontando para a que ficou).
    pub merged_id: String,
}

/// A cobertura de um par num modo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingModeCoverage {
    /// Teto de lugares do modo (rápido 120, médio 500). 0 = sem teto.
    pub cap: i32,
    /// `quick`, `medium` ou `deep`.
    pub mode: String,
    /// Quando comprou (RFC 3339). `null` = não comprou.
    pub owned_at: Option<DateTime<Utc>>,
    /// Pacote da organização neste modo, se já comprou.
    pub owned_pack_id: String,
}

/// Um nicho do catálogo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingNiche {
    /// Nome.
    pub name: String,
    /// 1, 2 ou 3 (quanto o nicho costuma comprar presença digital); 0 = fora.
    pub priority: i32,
    /// Os termos da busca de empresas.
    pub search_terms: Vec<String>,
    /// Chave estável de compra (`dentistas`).
    pub slug: String,
}

/// Um nicho da coorte.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingNicheCohort {
    /// Desses, os que receberam toque.
    #[serde(with = "crate::wire::exact")]
    pub contacted: i64,
    /// Leads que entraram no período.
    #[serde(with = "crate::wire::exact")]
    pub leads: i64,
    /// O nicho; vazio = lead sem nicho.
    pub niche: String,
    /// Os que responderam.
    #[serde(with = "crate::wire::exact")]
    pub replied: i64,
    /// Os que ganharam.
    #[serde(with = "crate::wire::exact")]
    pub won: i64,
}

/// O catálogo de nichos e as tags de busca da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingNiches {
    /// A vitrine: os nichos que a Ferrazio oferece, na ordem do catálogo.
    pub items: Vec<MarketingNiche>,
    /// As tags de busca da organização: nichos que ela criou ou adotou
    /// digitando, na ordem em que entraram.
    pub own: Vec<MarketingNiche>,
}

/// Os créditos da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingPackCredits {
    /// Créditos livres: cada um paga um par novo.
    pub available: i32,
}

/// A cobertura de um par nicho x cidade.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingPairCoverage {
    /// Município (IBGE, 7 dígitos).
    pub city_ibge: String,
    /// Nome do município.
    pub city_name: String,
    /// Os três modos, do rápido ao profundo.
    pub modes: Vec<MarketingModeCoverage>,
    /// Nome do nicho.
    pub niche_name: String,
    /// Nicho.
    pub niche_slug: String,
    /// Quando comprou (RFC 3339). `null` = não comprou.
    pub owned_at: Option<DateTime<Utc>>,
    /// Pacote da organização para este par no modo profundo, se já comprou.
    pub owned_pack_id: String,
    /// UF.
    pub uf: String,
}

string_enum! {
    /// Filtro tri-estado de "tem ou não tem". `null` ou ausente = tanto faz.
    pub enum MarketingPresence {
        Yes = "yes",
        No = "no",
    }
}

/// O texto renderizado para um lead.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingPreview {
    /// O texto como sairia.
    pub body: String,
    /// O lead usado.
    pub lead_id: String,
    /// Variáveis usadas que o lead não tem (saem vazias).
    pub missing_variables: Vec<String>,
}

/// Prévia de um texto para um lead, sem enviar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingPreviewBody {
    /// Lead de exemplo. Ausente = o mais recente da base.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub lead_id: Nullable<String>,
    /// O texto com as variáveis (`{{primeiro_nome}}`...).
    pub template: String,
}

impl MarketingPreviewBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(template: impl Into<String>) -> Self {
        Self {
            template: template.into(),
            lead_id: Nullable::Absent,
        }
    }

    /// Preenche `lead_id`.
    #[must_use]
    #[inline]
    pub fn lead_id(mut self, lead_id: impl Into<Nullable<String>>) -> Self {
        self.lead_id = lead_id.into();
        self
    }
}

/// A escolha de um nicho na fila.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingPrioritizeNiche {
    /// `true` põe os pacotes do nicho que esperam na frente; `false` os
    /// devolve à ordem de chegada.
    pub first: bool,
}

impl MarketingPrioritizeNiche {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(first: bool) -> Self {
        Self { first }
    }
}

/// A privacidade da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingPrivacy {
    /// O teste vigente; `null` = nenhum registrado (nenhuma campanha inicia).
    pub assessment: Option<MarketingLegitimateInterest>,
    /// O aviso como sai para cada origem.
    pub previews: Vec<MarketingTransparencyPreview>,
    /// Leads que o expurgo alcança nos próximos 30 dias, se nada mudar.
    pub purge_due_30d: i32,
    /// Dias de retenção do lead de legítimo interesse nunca contatado.
    pub retention_days: i32,
    /// O aviso do primeiro contato, com `{origem}`.
    pub transparency_text: String,
    /// RFC 3339; `null` = nunca gravada.
    pub updated_at: Option<DateTime<Utc>>,
    /// Quem gravou por último; vazio = nunca gravada.
    pub updated_by_member_id: String,
    /// Sobe a cada gravação; zero = nunca gravada (vale o padrão).
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

/// O prazo e o aviso, com a versão lida.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingPrivacyInput {
    /// Dias sem sinal de vida até o lead de legítimo interesse nunca
    /// contatado ser anonimizado. O serviço aceita de 30 a 730.
    pub retention_days: i32,
    /// O aviso do primeiro contato. Precisa conter `{origem}` e a palavra
    /// SAIR.
    pub transparency_text: String,
    /// A `version` da leitura (zero = nunca gravada). Outra gravação depois
    /// dela = 409.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

impl MarketingPrivacyInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(retention_days: i32, transparency_text: impl Into<String>, version: i64) -> Self {
        Self {
            retention_days,
            transparency_text: transparency_text.into(),
            version,
        }
    }
}

/// O formulário como a página pública o desenha.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingPublicLeadForm {
    /// A aparência da página, com os padrões preenchidos.
    pub appearance: MarketingLeadFormAppearance,
    /// Pede cidade.
    pub ask_city: bool,
    /// Pede empresa.
    pub ask_company: bool,
    /// Pede e-mail.
    pub ask_email: bool,
    /// Pede mensagem livre.
    pub ask_message: bool,
    /// Campos pedidos (nome é sempre pedido).
    pub ask_phone: bool,
    /// Chave pública do widget Turnstile. Vazia: o formulário não pede
    /// captcha.
    pub captcha_site_key: String,
    /// Texto do consentimento.
    pub consent_text: String,
    /// Título.
    pub name: String,
    /// O formulário personalizado; ausente, os campos fixos acima.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schema: Option<MarketingLeadFormSchema>,
    /// Carimbo de tempo assinado; volta igual no envio.
    pub stamp: String,
    /// Agradecimento depois do envio.
    pub thank_you: String,
}

/// Uma resposta do formulário personalizado no envio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingPublicLeadFormAnswer {
    /// A chave do campo.
    pub key: String,
    /// Os valores: um nos campos de uma resposta, os valores das opções
    /// marcadas em `checkboxes`, `"true"` na caixa marcada.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub values: Option<Vec<String>>,
}

impl MarketingPublicLeadFormAnswer {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            values: None,
        }
    }

    /// Preenche `values`.
    #[must_use]
    #[inline]
    pub fn values(mut self, values: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.values = Some(values.into_iter().map(Into::into).collect());
        self
    }
}

/// O envio da página pública.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct MarketingPublicLeadFormSubmission {
    /// As respostas do formulário personalizado (até 200); ignoradas no de
    /// campos fixos.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answers: Option<Vec<MarketingPublicLeadFormAnswer>>,
    /// O token do widget Turnstile (`cf-turnstile-response`), quando o
    /// formulário pede captcha.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub captcha_token: Option<Secret>,
    /// Cidade.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// Empresa.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub company: Option<String>,
    /// A caixa do consentimento marcada.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub consent: Option<bool>,
    /// E-mail.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Mensagem livre.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// Nome.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Endereço da página que mostrou o formulário.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_url: Option<String>,
    /// Telefone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    /// O carimbo que o `GET` entregou.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stamp: Option<String>,
    /// `utm_campaign`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub utm_campaign: Option<String>,
    /// `utm_content`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub utm_content: Option<String>,
    /// `utm_medium`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub utm_medium: Option<String>,
    /// `utm_source` da página.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub utm_source: Option<String>,
    /// `utm_term`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub utm_term: Option<String>,
    /// Campo escondido que pessoa não preenche.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,
}

impl MarketingPublicLeadFormSubmission {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            answers: None,
            captcha_token: None,
            city: None,
            company: None,
            consent: None,
            email: None,
            message: None,
            name: None,
            page_url: None,
            phone: None,
            stamp: None,
            utm_campaign: None,
            utm_content: None,
            utm_medium: None,
            utm_source: None,
            utm_term: None,
            website: None,
        }
    }

    /// Preenche `answers`.
    #[must_use]
    #[inline]
    pub fn answers(
        mut self,
        answers: impl IntoIterator<Item = impl Into<MarketingPublicLeadFormAnswer>>,
    ) -> Self {
        self.answers = Some(answers.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `captcha_token`.
    #[must_use]
    #[inline]
    pub fn captcha_token(mut self, captcha_token: impl Into<Secret>) -> Self {
        self.captcha_token = Some(captcha_token.into());
        self
    }

    /// Preenche `city`.
    #[must_use]
    #[inline]
    pub fn city(mut self, city: impl Into<String>) -> Self {
        self.city = Some(city.into());
        self
    }

    /// Preenche `company`.
    #[must_use]
    #[inline]
    pub fn company(mut self, company: impl Into<String>) -> Self {
        self.company = Some(company.into());
        self
    }

    /// Preenche `consent`.
    #[must_use]
    #[inline]
    pub fn consent(mut self, consent: bool) -> Self {
        self.consent = Some(consent);
        self
    }

    /// Preenche `email`.
    #[must_use]
    #[inline]
    pub fn email(mut self, email: impl Into<String>) -> Self {
        self.email = Some(email.into());
        self
    }

    /// Preenche `message`.
    #[must_use]
    #[inline]
    pub fn message(mut self, message: impl Into<String>) -> Self {
        self.message = Some(message.into());
        self
    }

    /// Preenche `name`.
    #[must_use]
    #[inline]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Preenche `page_url`.
    #[must_use]
    #[inline]
    pub fn page_url(mut self, page_url: impl Into<String>) -> Self {
        self.page_url = Some(page_url.into());
        self
    }

    /// Preenche `phone`.
    #[must_use]
    #[inline]
    pub fn phone(mut self, phone: impl Into<String>) -> Self {
        self.phone = Some(phone.into());
        self
    }

    /// Preenche `stamp`.
    #[must_use]
    #[inline]
    pub fn stamp(mut self, stamp: impl Into<String>) -> Self {
        self.stamp = Some(stamp.into());
        self
    }

    /// Preenche `utm_campaign`.
    #[must_use]
    #[inline]
    pub fn utm_campaign(mut self, utm_campaign: impl Into<String>) -> Self {
        self.utm_campaign = Some(utm_campaign.into());
        self
    }

    /// Preenche `utm_content`.
    #[must_use]
    #[inline]
    pub fn utm_content(mut self, utm_content: impl Into<String>) -> Self {
        self.utm_content = Some(utm_content.into());
        self
    }

    /// Preenche `utm_medium`.
    #[must_use]
    #[inline]
    pub fn utm_medium(mut self, utm_medium: impl Into<String>) -> Self {
        self.utm_medium = Some(utm_medium.into());
        self
    }

    /// Preenche `utm_source`.
    #[must_use]
    #[inline]
    pub fn utm_source(mut self, utm_source: impl Into<String>) -> Self {
        self.utm_source = Some(utm_source.into());
        self
    }

    /// Preenche `utm_term`.
    #[must_use]
    #[inline]
    pub fn utm_term(mut self, utm_term: impl Into<String>) -> Self {
        self.utm_term = Some(utm_term.into());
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

/// Um nicho com pacotes da organização na fila de coleta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingQueuedNiche {
    /// Nome do nicho.
    pub niche_name: String,
    /// Slug do nicho.
    pub niche_slug: String,
    /// Quantos deles vão primeiro (a organização escolheu).
    pub prioritized: i32,
    /// Quantos estão coletando agora.
    pub running: i32,
    /// Pacotes esperando coleta.
    pub waiting: i32,
}

/// Um anunciante no ranking.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingRankedAdvertiser {
    /// Anúncios.
    pub ads: i32,
    /// Anunciante.
    pub advertiser_id: String,
    /// Criativos distintos.
    pub artworks: i32,
    /// Nome.
    pub name: String,
    /// Dias do anúncio mais antigo.
    pub oldest_days: i32,
    /// Ameaça média (decimal em texto). Vazio = sem nota.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub threat: Option<Decimal>,
}

/// O resgate de créditos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingRedeemPackCredits {
    /// A campanha aberta em que a captação roda: os leads
    /// entregues entram nela.
    pub campaign_id: String,
    /// Os pares; um crédito por par novo.
    pub pairs: Vec<MarketingRedeemPair>,
    /// Chave de idempotência gerada pelo cliente a cada resgate: repetir a
    /// mesma com os mesmos pares devolve os mesmos pacotes sem gastar de novo;
    /// com outros pares, `409` `idempotency_key_reused`.
    pub redeem_ref: String,
}

impl MarketingRedeemPackCredits {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        campaign_id: impl Into<String>,
        pairs: impl IntoIterator<Item = impl Into<MarketingRedeemPair>>,
        redeem_ref: impl Into<String>,
    ) -> Self {
        Self {
            campaign_id: campaign_id.into(),
            pairs: pairs.into_iter().map(Into::into).collect(),
            redeem_ref: redeem_ref.into(),
        }
    }
}

/// Um par pago com crédito.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingRedeemPair {
    /// Código IBGE do município, 7 dígitos.
    pub city_ibge: String,
    /// `quick`, `medium` ou `deep` (vazio = `deep`). O crédito de um pacote
    /// que falhou paga o mesmo modo ou um mais raso.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    /// Slug do nicho (`dentistas`, ou o devolvido por `niches/resolve`).
    pub niche_slug: String,
}

impl MarketingRedeemPair {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(city_ibge: impl Into<String>, niche_slug: impl Into<String>) -> Self {
        Self {
            city_ibge: city_ibge.into(),
            niche_slug: niche_slug.into(),
            mode: None,
        }
    }

    /// Preenche `mode`.
    #[must_use]
    #[inline]
    pub fn mode(mut self, mode: impl Into<String>) -> Self {
        self.mode = Some(mode.into());
        self
    }
}

/// Os pacotes criados pelo resgate.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingRedeemedPacks {
    /// Um por par.
    pub items: Vec<MarketingLeadPack>,
}

/// O nicho que a pessoa digitou.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingResolveNiche {
    /// O texto (`caminhão`). O serviço confere a forma: 3 a 60 caracteres.
    pub term: String,
}

impl MarketingResolveNiche {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(term: impl Into<String>) -> Self {
        Self { term: term.into() }
    }
}

/// O nicho resolvido.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingResolvedNiche {
    /// Nasceu agora (o termo não casou com nenhum nicho existente).
    pub created: bool,
    /// O nicho: o do catálogo, ou o novo. O `slug` é o que se compra.
    pub niche: MarketingNiche,
}

string_enum! {
    /// A faixa da nota, no filtro de público.
    pub enum MarketingScoreBand {
        Cold = "cold",
        Warm = "warm",
        Hot = "hot",
    }
}

/// Uma regra que casou na nota do lead (`MarketingLead.score_reasons`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingScoreReason {
    /// `fit` (perfil) ou `engagement` (engajamento).
    pub axis: String,
    /// O rótulo da regra.
    pub label: String,
    /// Os pontos que deu (negativo tira; zero no veto).
    pub points: i32,
    /// A regra zerou a nota.
    pub veto: bool,
}

/// O que uma regra pode olhar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingScoringAttribute {
    /// `fit` (perfil) ou `engagement`: em que eixo a regra soma.
    pub axis: String,
    /// As opções de um texto fechado. Vazio = texto livre.
    pub choices: Vec<MarketingScoringChoice>,
    /// A chave (`ScoringRule.attribute`).
    pub key: String,
    /// `number`, `text`, `bool` ou `date`: escolhe os operadores.
    pub kind: MarketingScoringAttributeKind,
    /// O nome na tela.
    pub label: String,
}

string_enum! {
    /// O tipo do valor de um atributo da régua: só documenta os
    /// valores, o fio é texto.
    pub enum MarketingScoringAttributeKind {
        Number = "number",
        Text = "text",
        Bool = "bool",
        Date = "date",
    }
}

/// Uma opção de um atributo de texto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingScoringChoice {
    /// O que a tela mostra.
    pub label: String,
    /// O código gravado na regra (`no_website`).
    pub value: String,
}

/// A régua da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingScoringModel {
    /// O catálogo do que uma regra pode olhar (só leitura).
    pub attributes: Vec<MarketingScoringAttribute>,
    /// Quente a partir desta nota.
    pub hot_min: i32,
    /// As regras, na ordem.
    pub rules: Vec<MarketingScoringRule>,
    /// Quando foi gravada (RFC 3339). `null` = a régua padrão, nunca mexida.
    pub updated_at: Option<DateTime<Utc>>,
    /// Sobe a cada gravação; o `PUT` manda a lida.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
    /// Morno a partir desta nota.
    pub warm_min: i32,
}

/// A régua inteira, com a versão lida.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingScoringModelInput {
    /// Quente a partir desta nota (acima do morno, até 100).
    pub hot_min: i32,
    /// As regras, na ordem, até 50. Vazio vale: toda nota fica zero.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rules: Option<Vec<MarketingScoringRule>>,
    /// A `version` da leitura. Outra gravação depois dela = 409.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
    /// Morno a partir desta nota (1 a 99).
    pub warm_min: i32,
}

impl MarketingScoringModelInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(hot_min: i32, version: i64, warm_min: i32) -> Self {
        Self {
            hot_min,
            version,
            warm_min,
            rules: None,
        }
    }

    /// Preenche `rules`.
    #[must_use]
    #[inline]
    pub fn rules(
        mut self,
        rules: impl IntoIterator<Item = impl Into<MarketingScoringRule>>,
    ) -> Self {
        self.rules = Some(rules.into_iter().map(Into::into).collect());
        self
    }
}

/// Uma regra da régua.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingScoringRule {
    /// Um `attributes[].key` da leitura (`has_mobile`, `reviews`).
    pub attribute: String,
    /// O que a gaveta mostra, até 80 caracteres, uma linha.
    pub label: String,
    /// `eq`, `ne`, `gt`, `gte`, `lt`, `lte`, `in`, `exists` ou `within_days`,
    /// dos que cabem no tipo do atributo.
    pub op: String,
    /// De -100 a 100, sem zero. Zero (ou ausente) no veto.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub points: Option<i32>,
    /// Nenhum em `exists`, a lista em `in`, um no resto. Número com ponto ou
    /// vírgula, `true`/`false`, ou dias em `within_days`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub values: Option<Vec<String>>,
    /// Casou, a nota é zero. Ausente = não.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub veto: Option<bool>,
}

impl MarketingScoringRule {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        attribute: impl Into<String>,
        label: impl Into<String>,
        op: impl Into<String>,
    ) -> Self {
        Self {
            attribute: attribute.into(),
            label: label.into(),
            op: op.into(),
            points: None,
            values: None,
            veto: None,
        }
    }

    /// Preenche `points`.
    #[must_use]
    #[inline]
    pub fn points(mut self, points: i32) -> Self {
        self.points = Some(points);
        self
    }

    /// Preenche `values`.
    #[must_use]
    #[inline]
    pub fn values(mut self, values: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.values = Some(values.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `veto`.
    #[must_use]
    #[inline]
    pub fn veto(mut self, veto: bool) -> Self {
        self.veto = Some(veto);
        self
    }
}

/// Uma etapa do funil.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingStage {
    /// `contacted`, `replied`, ou ausente.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_on: Option<String>,
    /// Cor da paleta (`gray`, `blue`, `teal`, `green`, `amber`, `orange`,
    /// `red`, `violet`, `pink`).
    pub color: String,
    /// Em quantos dias depois da entrada ela vence. Ausente = sem prazo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entry_task_days: Option<i32>,
    /// O tipo dela (`todo`, `call`, `message`, `email`, `meeting`, `visit`).
    /// Ausente sem tarefa.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entry_task_kind: Option<WorkTaskKind>,
    /// A tarefa que a etapa pede quando um lead entra nela. Ausente = nenhuma.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entry_task_title: Option<String>,
    /// Desses, os esquecidos: nenhuma tarefa aberta (`/v1/work/tasks`).
    /// Zero em etapa de ganho ou perda.
    #[serde(with = "crate::wire::exact")]
    pub forgotten_count: i64,
    /// Id (Snowflake).
    pub id: String,
    /// `open`, `won` ou `lost`.
    pub kind: MarketingStageKind,
    /// Leads nela agora (o número que a coluna lista: bloqueados fora).
    #[serde(with = "crate::wire::exact")]
    pub lead_count: i64,
    /// Nome.
    pub name: String,
    /// Ordem (0 = primeira coluna).
    pub position: i32,
    /// Chance de 0 a 100 de terminar ganho. Ausente = fora do ponderado.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub probability: Option<i32>,
    /// Dias na etapa até o lead contar como parado. Ausente = sem aviso.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stale_after_days: Option<i32>,
    /// Desses, os parados. Zero sem limite.
    #[serde(with = "crate::wire::exact")]
    pub stale_count: i64,
    /// A soma do valor esperado dos leads que a coluna lista, em reais
    /// (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub value_sum: Decimal,
    /// Desses, quantos têm valor.
    #[serde(with = "crate::wire::exact")]
    pub valued_count: i64,
}

string_enum! {
    /// A cor da coluna, de uma paleta fechada.
    pub enum MarketingStageColor {
        Gray = "gray",
        Blue = "blue",
        Teal = "teal",
        Green = "green",
        Amber = "amber",
        Orange = "orange",
        Red = "red",
        Violet = "violet",
        Pink = "pink",
    }
}

/// Uma etapa, na criação ou na edição (a edição manda a etapa inteira).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingStageInput {
    /// Gatilho de avanço automático. Ausente ou `null` = nenhum. Só em etapa
    /// `open`; dar o gatilho a esta tira de quem o tinha.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub auto_on: Nullable<MarketingStageTrigger>,
    /// Cor. Ausente = `gray`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub color: Nullable<MarketingStageColor>,
    /// Em quantos dias depois da entrada a tarefa vence, 0 a 365 (zero = no
    /// instante da entrada). Ausente ou `null` = sem prazo. Só com título.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub entry_task_days: Nullable<i32>,
    /// O tipo da tarefa ao entrar. Ausente = `todo`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub entry_task_kind: Nullable<WorkTaskKind>,
    /// A tarefa que a etapa pede quando um lead entra nela: o que fazer, até
    /// 200 caracteres numa linha. Ausente, `null` ou vazio = nenhuma. Vale em
    /// etapa de qualquer tipo; a tarefa fica com o responsável do lead (sem
    /// responsável, com quem moveu).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub entry_task_title: Nullable<String>,
    /// Tipo.
    pub kind: MarketingStageKind,
    /// Nome, até 60 caracteres, único no funil (sem diferenciar maiúscula).
    pub name: String,
    /// Chance, de 0 a 100, de um lead desta etapa terminar ganho: o peso do
    /// valor dela na previsão. Ausente ou `null` = fora do ponderado; zero é
    /// uma probabilidade. Só em etapa `open`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub probability: Nullable<i32>,
    /// Dias na etapa até o lead contar como parado, 1 a 365. Ausente, `null`
    /// ou `0` = sem aviso. Só em etapa `open`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub stale_after_days: Nullable<i32>,
}

impl MarketingStageInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(kind: MarketingStageKind, name: impl Into<String>) -> Self {
        Self {
            kind,
            name: name.into(),
            auto_on: Nullable::Absent,
            color: Nullable::Absent,
            entry_task_days: Nullable::Absent,
            entry_task_kind: Nullable::Absent,
            entry_task_title: Nullable::Absent,
            probability: Nullable::Absent,
            stale_after_days: Nullable::Absent,
        }
    }

    /// Preenche `auto_on`.
    #[must_use]
    #[inline]
    pub fn auto_on(mut self, auto_on: impl Into<Nullable<MarketingStageTrigger>>) -> Self {
        self.auto_on = auto_on.into();
        self
    }

    /// Preenche `color`.
    #[must_use]
    #[inline]
    pub fn color(mut self, color: impl Into<Nullable<MarketingStageColor>>) -> Self {
        self.color = color.into();
        self
    }

    /// Preenche `entry_task_days`.
    #[must_use]
    #[inline]
    pub fn entry_task_days(mut self, entry_task_days: impl Into<Nullable<i32>>) -> Self {
        self.entry_task_days = entry_task_days.into();
        self
    }

    /// Preenche `entry_task_kind`.
    #[must_use]
    #[inline]
    pub fn entry_task_kind(mut self, entry_task_kind: impl Into<Nullable<WorkTaskKind>>) -> Self {
        self.entry_task_kind = entry_task_kind.into();
        self
    }

    /// Preenche `entry_task_title`.
    #[must_use]
    #[inline]
    pub fn entry_task_title(mut self, entry_task_title: impl Into<Nullable<String>>) -> Self {
        self.entry_task_title = entry_task_title.into();
        self
    }

    /// Preenche `probability`.
    #[must_use]
    #[inline]
    pub fn probability(mut self, probability: impl Into<Nullable<i32>>) -> Self {
        self.probability = probability.into();
        self
    }

    /// Preenche `stale_after_days`.
    #[must_use]
    #[inline]
    pub fn stale_after_days(mut self, stale_after_days: impl Into<Nullable<i32>>) -> Self {
        self.stale_after_days = stale_after_days.into();
        self
    }
}

string_enum! {
    /// O tipo da etapa.
    pub enum MarketingStageKind {
        Open = "open",
        Won = "won",
        Lost = "lost",
    }
}

/// A ordem nova do funil.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingStageOrder {
    /// Todas as etapas do funil, cada uma uma vez, na ordem nova.
    pub ids: Vec<String>,
}

impl MarketingStageOrder {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(ids: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            ids: ids.into_iter().map(Into::into).collect(),
        }
    }
}

/// Uma etapa na linha do tempo: o id e o nome de agora.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingStageRef {
    /// Id da etapa.
    pub id: String,
    /// Nome atual (a etapa removida mantém o último).
    pub name: String,
}

string_enum! {
    /// O fato de contato que faz o lead avançar sozinho para a etapa.
    pub enum MarketingStageTrigger {
        Contacted = "contacted",
        Replied = "replied",
    }
}

/// Um envio da campanha.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingTouch {
    /// O texto que saiu.
    pub body: String,
    /// Conexão que enviou.
    pub connection_id: String,
    /// Quando foi gravado.
    pub created_at: DateTime<Utc>,
    /// Inscrição.
    pub enrollment_id: String,
    /// Identidade.
    pub id: String,
    /// Lead.
    pub lead_id: String,
    /// Nome do lead.
    pub lead_name: String,
    /// Telefone do lead.
    pub lead_phone: String,
    /// Motivo da recusa em código (`quota_exhausted`, `suppressed`...).
    pub rejection: String,
    /// Detalhe da recusa.
    pub rejection_detail: String,
    /// `queued`, `pending`, `sent`, `rejected` ou `unknown`.
    pub status: MarketingTouchStatus,
    /// Passo.
    pub step: i32,
}

string_enum! {
    /// A situação de um envio da campanha: só documenta os valores, o
    /// fio é texto.
    pub enum MarketingTouchStatus {
        Queued = "queued",
        Pending = "pending",
        Sent = "sent",
        Rejected = "rejected",
        Unknown = "unknown",
    }
}

/// Página de envios.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingTouchesPage {
    /// Os envios, do mais novo para o mais antigo.
    pub items: Vec<MarketingTouch>,
    /// Cursor opaco da página seguinte. Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for MarketingTouchesPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for MarketingTouchesPage {
    type Item = MarketingTouch;
    fn into_items(self) -> Vec<MarketingTouch> {
        self.items
    }
}

/// O aviso pronto para uma origem de lead.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingTransparencyPreview {
    /// A origem (`business_search`, `import`...).
    pub source: String,
    /// O aviso como vai no primeiro contato.
    pub text: String,
}

/// Mudança de um termo acompanhado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingUpdateIntelTerm {
    /// O grupo novo.
    pub group: MarketingIntelTermGroup,
}

impl MarketingUpdateIntelTerm {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(group: MarketingIntelTermGroup) -> Self {
        Self { group }
    }
}

/// A resposta aos toques de uma variação de um passo de campanha.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketingVariantReplies {
    /// A campanha.
    pub campaign_id: String,
    /// O nome dela.
    pub campaign_name: String,
    /// O começo do texto da variação, numa linha.
    pub preview: String,
    /// Desses, os que o lead respondeu.
    #[serde(with = "crate::wire::exact")]
    pub replied: i64,
    /// Toques enviados.
    #[serde(with = "crate::wire::exact")]
    pub sent: i64,
    /// O passo (1 = primeira mensagem).
    pub step: i32,
    /// A variação sorteada (0 = primeira). Ausente nos toques de antes do
    /// registro da variação.
    pub variant_index: Option<i32>,
}
