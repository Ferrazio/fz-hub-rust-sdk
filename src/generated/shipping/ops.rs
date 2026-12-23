//! Chamadas com parâmetros opcionais do módulo `shipping`.
// Gerado por scripts/generate.ts. Não edite.

use super::RateTablesPageDto;
use crate::call::{operation, paginated};

operation! {
    /// Chamada de `shipping().rate_tables().list_rate_tables`.
    RateTablesListRateTables -> RateTablesPageDto
}
impl RateTablesListRateTables {
    /// Inclui as tabelas desativadas. Ausente = só as ativas.
    #[inline]
    pub fn include_inactive(mut self, include_inactive: bool) -> Self {
        self.0.set_query("include_inactive", &include_inactive);
        self
    }

    /// Tamanho da página. Aparado pelo serviço (default 20, teto 100).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor **opaco** da página seguinte.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(RateTablesListRateTables, RateTablesPageDto, items);
