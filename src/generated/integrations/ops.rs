//! Chamadas com parâmetros opcionais do módulo `integrations`.
// Gerado por scripts/generate.ts. Não edite.

use super::{
    AiChainDto, IntegrationCategory, IntegrationConnectionPageDto, IntegrationConnectionState,
};
use crate::call::{operation, paginated};

operation! {
    /// Chamada de `integrations().list_attention`.
    ListAttention -> IntegrationConnectionPageDto
}
impl ListAttention {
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
paginated!(ListAttention, IntegrationConnectionPageDto, items);

operation! {
    /// Chamada de `integrations().list_connections`.
    ListConnections -> IntegrationConnectionPageDto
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

    /// Só desta área (`marketplace`, `fiscal`...).
    #[inline]
    pub fn category(mut self, category: IntegrationCategory) -> Self {
        self.0.set_query("category", &category);
        self
    }

    /// Só neste estado (`attention`...).
    #[inline]
    pub fn state(mut self, state: IntegrationConnectionState) -> Self {
        self.0.set_query("state", &state);
        self
    }

    /// Só desta fonte (`marketplace`).
    #[inline]
    pub fn source(mut self, source: &str) -> Self {
        self.0.set_query("source", &source);
        self
    }

    /// Inclui as desconectadas. Padrão: `false`.
    #[inline]
    pub fn include_disconnected(mut self, include_disconnected: bool) -> Self {
        self.0
            .set_query("include_disconnected", &include_disconnected);
        self
    }
}
paginated!(ListConnections, IntegrationConnectionPageDto, items);

operation! {
    /// Chamada de `integrations().ai().get_ai_chain`.
    AiGetAiChain -> AiChainDto
}
impl AiGetAiChain {
    /// O agente do Chat I.A., só no uso `attendance`. Ausente = a cadeia da
    /// organização.
    #[inline]
    pub fn agent_id(mut self, agent_id: &str) -> Self {
        self.0.set_query("agent_id", &agent_id);
        self
    }
}
