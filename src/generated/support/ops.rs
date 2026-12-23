//! Chamadas com parâmetros opcionais do módulo `support`.
// Gerado por scripts/generate.ts. Não edite.

use super::TicketPageDto;
use crate::call::{operation, paginated};

operation! {
    /// Chamada de `support().list_tickets`.
    ListTickets -> TicketPageDto
}
impl ListTickets {
    /// Itens por página (clamp no serviço)
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(ListTickets, TicketPageDto, items);
