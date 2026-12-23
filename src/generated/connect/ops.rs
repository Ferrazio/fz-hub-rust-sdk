//! Chamadas com parâmetros opcionais do módulo `connect`.
// Gerado por scripts/generate.ts. Não edite.

use super::{AdoOrganizationPageDto, AdoProjectPageDto, ConnectConnectionPageDto};
use crate::RawResponse;
use crate::call::{operation, paginated};

operation! {
    /// Chamada de `connect().list_ado_organizations`.
    ListAdoOrganizations -> AdoOrganizationPageDto
}
impl ListAdoOrganizations {
    /// Itens por página (clamp no serviço).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor **opaco**.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(ListAdoOrganizations, AdoOrganizationPageDto, items);

operation! {
    /// Chamada de `connect().list_ado_projects`.
    ListAdoProjects -> AdoProjectPageDto
}
impl ListAdoProjects {
    /// Itens por página (clamp no serviço).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor **opaco**.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(ListAdoProjects, AdoProjectPageDto, items);

operation! {
    /// Chamada de `connect().list_connections`.
    ListConnections -> ConnectConnectionPageDto
}
impl ListConnections {
    /// Itens por página (clamp no serviço).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor **opaco**.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }

    /// Só deste provedor (`azure_devops`).
    #[inline]
    pub fn provider(mut self, provider: &str) -> Self {
        self.0.set_query("provider", &provider);
        self
    }

    /// Inclui as desconectadas (`revoked`). Padrão: `false`.
    #[inline]
    pub fn include_revoked(mut self, include_revoked: bool) -> Self {
        self.0.set_query("include_revoked", &include_revoked);
        self
    }
}
paginated!(ListConnections, ConnectConnectionPageDto, items);

operation! {
    /// Chamada de `connect().oauth_callback`.
    OauthCallback -> RawResponse
}
impl OauthCallback {
    /// O state sorteado no começo
    #[inline]
    pub fn state(mut self, state: &str) -> Self {
        self.0.set_query("state", &state);
        self
    }

    /// Código de autorização
    #[inline]
    pub fn code(mut self, code: &str) -> Self {
        self.0.set_query("code", &code);
        self
    }

    /// Erro OAuth devolvido pelo provedor (access_denied)
    #[inline]
    pub fn error(mut self, error: &str) -> Self {
        self.0.set_query("error", &error);
        self
    }
}
