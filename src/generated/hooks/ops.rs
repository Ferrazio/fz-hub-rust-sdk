//! Chamadas com parâmetros opcionais do módulo `hooks`.
// Gerado por scripts/generate.ts. Não edite.

use super::{
    EventTypeDto, HookSubscriptionsListDto, HooksDeliveryStatus, WebhookDeliveriesListDto,
};
use crate::call::{operation, paginated};

operation! {
    /// Chamada de `hooks().list_deliveries`.
    ListDeliveries -> WebhookDeliveriesListDto
}
impl ListDeliveries {
    /// Filtro por subscription
    #[inline]
    pub fn subscription_id(mut self, subscription_id: &str) -> Self {
        self.0.set_query("subscription_id", &subscription_id);
        self
    }

    /// Filtro por status (pending|delivering|succeeded|failed); outro valor é 422
    #[inline]
    pub fn status(mut self, status: HooksDeliveryStatus) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Filtro por tipo de evento
    #[inline]
    pub fn event_type(mut self, event_type: &str) -> Self {
        self.0.set_query("event_type", &event_type);
        self
    }

    /// Filtro pelo fato (Snowflake do evento)
    #[inline]
    pub fn event_id(mut self, event_id: &str) -> Self {
        self.0.set_query("event_id", &event_id);
        self
    }

    /// Filtro pelo fluxo que pediu a chamada
    #[inline]
    pub fn flow_id(mut self, flow_id: &str) -> Self {
        self.0.set_query("flow_id", &flow_id);
        self
    }

    /// Tamanho da página (teto aplicado pelo serviço)
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior (next_page_token)
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(ListDeliveries, WebhookDeliveriesListDto, items);

operation! {
    /// Chamada de `hooks().list_event_types`.
    ListEventTypes -> Vec<EventTypeDto>
}
impl ListEventTypes {
    /// Filtro por prefixo do tipo de evento (ex.: `pay.`)
    #[inline]
    pub fn prefix(mut self, prefix: &str) -> Self {
        self.0.set_query("prefix", &prefix);
        self
    }
}

operation! {
    /// Chamada de `hooks().list_subscriptions`.
    ListSubscriptions -> HookSubscriptionsListDto
}
impl ListSubscriptions {
    /// Filtro por organização (vazio = tenant-wide)
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Tamanho da página (teto aplicado pelo serviço)
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior (next_page_token)
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(ListSubscriptions, HookSubscriptionsListDto, items);
