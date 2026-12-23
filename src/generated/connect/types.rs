//! Tipos do módulo `connect`.
// Gerado por scripts/generate.ts. Não edite.

use crate::types::string_enum;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Uma organização do Azure DevOps do titular.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AdoOrganizationDto {
    /// Id da organização no Azure DevOps.
    pub id: String,
    /// Nome (o que vai no caminho dos projetos).
    pub name: String,
    /// Endereço da organização.
    pub url: String,
}

/// Página de organizações do Azure DevOps.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AdoOrganizationPageDto {
    /// Organizações desta página, por nome.
    pub items: Vec<AdoOrganizationDto>,
    /// Cursor **opaco** da próxima página (vazio = última).
    pub next_page_token: String,
}

impl crate::Page for AdoOrganizationPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for AdoOrganizationPageDto {
    type Item = AdoOrganizationDto;
    fn into_items(self) -> Vec<AdoOrganizationDto> {
        self.items
    }
}

/// Um projeto do Azure DevOps.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AdoProjectDto {
    /// Descrição; `null` sem descrição.
    pub description: Option<String>,
    /// Id do projeto.
    pub id: String,
    /// Última atualização (RFC 3339); `null` quando o provedor não informa.
    pub last_update_time: Option<DateTime<Utc>>,
    /// Nome do projeto.
    pub name: String,
    /// Situação no Azure DevOps (`wellFormed`...).
    pub state: String,
    /// Visibilidade (`private` ou `public`).
    pub visibility: String,
}

/// Página de projetos do Azure DevOps.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AdoProjectPageDto {
    /// Projetos desta página.
    pub items: Vec<AdoProjectDto>,
    /// Cursor **opaco** da próxima página (vazio = última).
    pub next_page_token: String,
}

impl crate::Page for AdoProjectPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for AdoProjectPageDto {
    type Item = AdoProjectDto;
    fn into_items(self) -> Vec<AdoProjectDto> {
        self.items
    }
}

/// Uma conexão da organização com uma conta de fora.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ConnectConnectionDto {
    /// Quem conectou (id do usuário). Só registro: a conexão é da organização.
    pub connected_by_user_id: String,
    /// Criação (RFC 3339, UTC).
    pub created_at: DateTime<Utc>,
    /// O diretório (tenant do Entra) do titular; `null` quando não informado.
    pub directory_tenant_id: Option<String>,
    /// O nome do titular no provedor.
    pub display_name: String,
    /// O e-mail do titular; `null` quando o provedor não informa.
    pub email: Option<String>,
    /// O id do titular no provedor.
    pub external_account_id: String,
    /// Id da conexão (snowflake como string).
    pub id: String,
    /// O código do último problema (`invalid_grant`...); `null` sem problema.
    pub last_error_code: Option<String>,
    /// Última conferência com o provedor (RFC 3339, UTC); `null` se nunca.
    pub last_verified_at: Option<DateTime<Utc>>,
    /// O provedor (`azure_devops`).
    pub provider: ConnectProvider,
    /// Os escopos concedidos.
    pub scopes: Vec<String>,
    /// `active` (funcionando), `reauth_required` (a autorização caiu: alguém
    /// precisa conectar de novo) ou `revoked` (desconectada).
    pub status: ConnectConnectionStatus,
    /// Última mudança (RFC 3339, UTC).
    pub updated_at: DateTime<Utc>,
}

/// Página de conexões + cursor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ConnectConnectionPageDto {
    /// Conexões desta página, da mais recente para a mais antiga.
    pub items: Vec<ConnectConnectionDto>,
    /// Cursor **opaco** da próxima página (vazio = última).
    pub next_page_token: String,
}

impl crate::Page for ConnectConnectionPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for ConnectConnectionPageDto {
    type Item = ConnectConnectionDto;
    fn into_items(self) -> Vec<ConnectConnectionDto> {
        self.items
    }
}

string_enum! {
    /// Situação da conexão: só documenta os valores, o fio é texto.
    pub enum ConnectConnectionStatus {
        Active = "active",
        ReauthRequired = "reauth_required",
        Revoked = "revoked",
    }
}

string_enum! {
    /// Provedor da conexão: só documenta os valores, o fio é texto.
    pub enum ConnectProvider {
        AzureDevops = "azure_devops",
    }
}

/// Corpo do fim de uma conexão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FinishConnectionBody {
    /// O bilhete que a volta do provedor entregou em `?connect_ticket=`.
    pub ticket: String,
}

impl FinishConnectionBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(ticket: impl Into<String>) -> Self {
        Self {
            ticket: ticket.into(),
        }
    }
}

/// Corpo do começo de uma conexão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StartConnectionBody {
    /// O provedor. Hoje só `azure_devops`.
    pub provider: ConnectProvider,
}

impl StartConnectionBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(provider: ConnectProvider) -> Self {
        Self { provider }
    }
}

/// Para onde mandar a pessoa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StartConnectionDto {
    /// A URL de autorização do provedor. A tela abre esta URL no navegador.
    pub authorization_url: String,
    /// Até quando o login vale (RFC 3339, UTC; 10 minutos).
    pub expires_at: DateTime<Utc>,
}

/// Resultado da conferência.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VerifyConnectionDto {
    /// A conexão depois da conferência.
    pub connection: ConnectConnectionDto,
    /// `true` quando o provedor aceitou a conexão.
    pub ok: bool,
    /// O código do problema quando `ok` é `false` (`provider_refused` com a
    /// conexão ainda ativa, ou o código da autorização perdida); `null` quando `ok`.
    pub problem: Option<String>,
}
