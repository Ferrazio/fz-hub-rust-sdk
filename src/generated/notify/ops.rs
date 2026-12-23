//! Chamadas com parâmetros opcionais do módulo `notify`.
// Gerado por scripts/generate.ts. Não edite.

use super::InboxPageDto;
use crate::call::{operation, paginated};

operation! {
    /// Chamada de `notify().list_inbox`.
    ListInbox -> InboxPageDto
}
impl ListInbox {
    /// Só não-lidas (default: false)
    #[inline]
    pub fn unread_only(mut self, unread_only: bool) -> Self {
        self.0.set_query("unread_only", &unread_only);
        self
    }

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
paginated!(ListInbox, InboxPageDto, items);
