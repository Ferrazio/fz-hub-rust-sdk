//! Tipos do módulo `integrations`.
// Gerado por scripts/generate.ts. Não edite.

use crate::generated::shared::{AiModelOptionDto, AiPurposeDto};
use crate::types::{Nullable, string_enum};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Um degrau da cadeia pela entrada nova.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiChainStepBody {
    /// Id do modelo (snowflake em texto).
    pub model_id: String,
    /// O prazo do degrau, em milissegundos (10000 a 120000). Ausente = sem
    /// prazo próprio. A soma dos prazos vai até 210000.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub timeout_ms: Nullable<i32>,
}

impl AiChainStepBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(model_id: impl Into<String>) -> Self {
        Self {
            model_id: model_id.into(),
            timeout_ms: Nullable::Absent,
        }
    }

    /// Preenche `timeout_ms`.
    #[must_use]
    #[inline]
    pub fn timeout_ms(mut self, timeout_ms: impl Into<Nullable<i32>>) -> Self {
        self.timeout_ms = timeout_ms.into();
        self
    }
}

/// O aceite único da I.A. pela organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiConsentDto {
    /// Vale agora: aceito e não revogado. Sem ele, atendimento, agentes,
    /// chat e classificação de lead recusam com `ai_consent_required`.
    pub accepted: bool,
    /// Quando aceitou (RFC3339).
    pub accepted_at: Option<String>,
    /// Quem aceitou por último; `null` = nunca aceitou.
    pub accepted_by_member_id: Option<String>,
    /// Quem pede pode aceitar e revogar (`ai_consent.manage`: dono ou
    /// administrador).
    pub can_accept: bool,
    /// Quando revogou (RFC3339).
    pub revoked_at: Option<String>,
    /// Quem revogou; `null` = não revogado.
    pub revoked_by_member_id: Option<String>,
}

/// O `GET /v1/integrations/ai/models`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiModelOptionsDto {
    /// Um item por uso.
    pub items: Vec<AiPurposeOptionsDto>,
}

/// Um provedor de I.A. visto pela organização: sem chave nem base.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiProviderOptionDto {
    /// Quando o aceite único foi dado (RFC 3339). `null` = sem aceite, ou
    /// provedor da casa.
    pub accepted_at: Option<DateTime<Utc>>,
    /// Quem deu o aceite único (membro). `null` = sem aceite, ou provedor da
    /// casa.
    pub accepted_by_member_id: Option<String>,
    /// O provedor é externo e o aceite único da I.A. vale agora.
    pub consented: bool,
    /// O dado sai da Ferrazio: entrar numa cadeia exige o aceite único.
    pub external: bool,
    /// O nome na tela.
    pub name: String,
    /// Id do provedor (snowflake em texto).
    pub provider_id: String,
}

/// O `GET /v1/integrations/ai/providers`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiProvidersDto {
    /// Os provedores habilitados.
    pub items: Vec<AiProviderOptionDto>,
}

/// Os modelos de um uso, do mais barato ao mais caro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiPurposeOptionsDto {
    /// Os modelos que a organização pode escolher.
    pub options: Vec<AiModelOptionDto>,
    /// O uso.
    pub purpose: AiPurposeDto,
}

/// O corpo do `PUT /v1/integrations/ai/models/{purpose}/allowed`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AllowedAiModelsBody {
    /// Ids dos modelos permitidos (snowflake em texto). Vazio permite todos.
    pub model_ids: Vec<String>,
}

impl AllowedAiModelsBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(model_ids: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            model_ids: model_ids.into_iter().map(Into::into).collect(),
        }
    }
}

/// O corpo do `PUT /v1/integrations/ai/models/{purpose}`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChooseAiModelBody {
    /// OBSOLETO: aceito e ignorado, para o cliente antigo não
    /// tomar 422 de campo desconhecido. Vale o aceite único,
    /// `POST /v1/integrations/ai/consent`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accept_external: Option<bool>,
    /// Id do modelo (snowflake em texto).
    pub model_id: String,
}

impl ChooseAiModelBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(model_id: impl Into<String>) -> Self {
        Self {
            model_id: model_id.into(),
            accept_external: None,
        }
    }

    /// Preenche `accept_external`.
    #[must_use]
    #[inline]
    pub fn accept_external(mut self, accept_external: bool) -> Self {
        self.accept_external = Some(accept_external);
        self
    }
}

string_enum! {
    /// Por que a conexão pede atenção (`AttentionKind`). Só documenta.
    pub enum IntegrationAttentionKind {
        Reauth = "reauth",
        Expiring = "expiring",
        Failing = "failing",
        Refused = "refused",
        Delivery = "delivery",
    }
}

/// O catálogo da central.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IntegrationCatalogDto {
    /// Os provedores visíveis.
    pub providers: Vec<IntegrationProviderDto>,
}

string_enum! {
    /// Área da central (`Category`). Só documenta; o fio é texto.
    pub enum IntegrationCategory {
        Marketplace = "marketplace",
        Fiscal = "fiscal",
        Payments = "payments",
        Messaging = "messaging",
        Shipping = "shipping",
        Email = "email",
        Accounts = "accounts",
        Ai = "ai",
        Products = "products",
        Developers = "developers",
        Servers = "servers",
    }
}

string_enum! {
    /// Como a organização conecta o provedor (`ConnectKind`). Só documenta.
    pub enum IntegrationConnectKind {
        OauthRedirect = "oauth_redirect",
        LinkById = "link_by_id",
        Form = "form",
        Upload = "upload",
        None = "none",
    }
}

/// Uma conexão da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IntegrationConnectionDto {
    /// A área da central.
    pub category: IntegrationCategory,
    /// A conexão.
    pub connection: IntegrationSourceConnectionDto,
    /// Id na central (snowflake como string).
    pub id: String,
    /// A fonte (`marketplace`).
    pub source: String,
    /// A última leitura da fonte falhou: o estado pode estar velho.
    pub stale: bool,
    /// Última leitura bem-sucedida da fonte (RFC 3339).
    pub synced_at: Option<DateTime<Utc>>,
}

/// Página de conexões, com o estado da leitura de cada fonte.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IntegrationConnectionPageDto {
    /// As conexões.
    pub items: Vec<IntegrationConnectionDto>,
    /// Cursor da próxima página; vazio no fim.
    pub next_page_token: String,
    /// O estado da leitura de cada fonte.
    pub sources: Vec<IntegrationSourceSyncDto>,
}

impl crate::Page for IntegrationConnectionPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for IntegrationConnectionPageDto {
    type Item = IntegrationConnectionDto;
    fn into_items(self) -> Vec<IntegrationConnectionDto> {
        self.items
    }
}

string_enum! {
    /// Estado único de uma conexão. Só documenta; o fio é texto.
    pub enum IntegrationConnectionState {
        Connected = "connected",
        Attention = "attention",
        Paused = "paused",
        Disconnected = "disconnected",
        NotConfigured = "not_configured",
        Unavailable = "unavailable",
    }
}

/// Um provedor do catálogo, já com a camada do operador.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IntegrationProviderDto {
    /// Pode conectar daqui (configurado e não "em breve").
    pub can_connect: bool,
    /// O domínio desliga a conexão.
    pub can_disconnect: bool,
    /// O domínio confere a conexão.
    pub can_verify: bool,
    /// A área da central.
    pub category: IntegrationCategory,
    /// "Em breve": aparece sem botão de conectar.
    pub coming_soon: bool,
    /// O provedor está configurado neste ambiente. `false`: indisponível.
    pub configured: bool,
    /// Como se conecta: a tela escolhe a rota do domínio por aqui.
    pub connect_kind: IntegrationConnectKind,
    /// Descrição curta; `null` quando ninguém escreveu.
    pub description: Option<String>,
    /// Nome para a tela (pt-BR).
    pub display_name: String,
    /// Chave estável `<fonte>.<provedor>` (`marketplace.mercadolivre`).
    pub key: String,
    /// URL pública do logo; `null` usa o ícone da área.
    pub logo_url: Option<String>,
    /// A organização pode ter mais de uma conexão deste provedor.
    pub multiple: bool,
    /// Módulo pago que a organização precisa para conectar; `null` = nenhum.
    pub required_module: Option<String>,
    /// A fonte (`marketplace`), igual ao prefixo da chave.
    pub source: String,
}

/// Uma conexão como a fonte a traduz. Nunca leva segredo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IntegrationSourceConnectionDto {
    /// Por que pede atenção; `null` fora de `attention`.
    pub attention: Option<IntegrationAttentionKind>,
    /// Prazo (vencimento do certificado, do token) (RFC 3339).
    pub attention_deadline: Option<DateTime<Utc>>,
    /// Desde quando pede atenção (RFC 3339).
    pub attention_since: Option<DateTime<Utc>>,
    /// Quando foi conectada (RFC 3339).
    pub connected_at: Option<DateTime<Utc>>,
    /// Validade da credencial (RFC 3339).
    pub expires_at: Option<DateTime<Utc>>,
    /// Id da conexão na fonte (conta, certificado, destino).
    pub external_id: String,
    /// Titular no provedor (conta, e-mail, CNPJ mascarado). Pode vir vazio.
    pub holder: String,
    /// Rótulo para a tela.
    pub label: String,
    /// Última vez que funcionou (RFC 3339).
    pub last_ok_at: Option<DateTime<Utc>>,
    /// Chave do provedor.
    pub provider_key: String,
    /// Código fechado do motivo (`reauth_required`, `certificate_expiring`);
    /// vazio quando conectada.
    pub reason: String,
    /// Os 4 últimos caracteres de uma credencial; `null` quando não se mostra.
    pub secret_hint: Option<String>,
    /// O estado na língua da fonte (`reauth_required`, `tripped`).
    pub source_status: String,
    /// O estado único.
    pub state: IntegrationConnectionState,
}

/// Como cada fonte foi lida.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IntegrationSourceSyncDto {
    /// Código fechado da última falha (`unavailable`, `deadline_exceeded`);
    /// vazio quando leu.
    pub last_error: String,
    /// A fonte.
    pub source: String,
    /// A leitura falhou na última tentativa.
    pub stale: bool,
    /// Última leitura bem-sucedida (RFC 3339).
    pub synced_at: Option<DateTime<Utc>>,
}

/// O corpo do `PUT /v1/integrations/ai/chain`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SetAiChainBody {
    /// O agente do Chat I.A., só no uso `attendance`. Ausente = a cadeia da
    /// organização.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub agent_id: Nullable<String>,
    /// Até 3 modelos, em ordem, sem repetir. Vazia apaga a cadeia e volta
    /// à de cima (organização ou padrão da Ferrazio). Não junto com `steps`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_ids: Option<Vec<String>>,
    /// O uso.
    pub purpose: AiPurposeDto,
    /// A entrada nova: até 5 degraus, em ordem, sem repetir, com
    /// prazo opcional por degrau. Quando vem, vale no lugar de `model_ids`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub steps: Option<Vec<AiChainStepBody>>,
}

impl SetAiChainBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(purpose: AiPurposeDto) -> Self {
        Self {
            purpose,
            agent_id: Nullable::Absent,
            model_ids: None,
            steps: None,
        }
    }

    /// Preenche `agent_id`.
    #[must_use]
    #[inline]
    pub fn agent_id(mut self, agent_id: impl Into<Nullable<String>>) -> Self {
        self.agent_id = agent_id.into();
        self
    }

    /// Preenche `model_ids`.
    #[must_use]
    #[inline]
    pub fn model_ids(mut self, model_ids: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.model_ids = Some(model_ids.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `steps`.
    #[must_use]
    #[inline]
    pub fn steps(mut self, steps: impl IntoIterator<Item = impl Into<AiChainStepBody>>) -> Self {
        self.steps = Some(steps.into_iter().map(Into::into).collect());
        self
    }
}
