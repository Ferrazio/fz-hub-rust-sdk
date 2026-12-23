//! Chamadas com parâmetros opcionais do módulo `marketplace`.
// Gerado por scripts/generate.ts. Não edite.

use super::{
    AttachOrderInvoiceBody, IssueOrderInvoiceBody, MarketplaceAccountDto,
    MarketplaceAccountEventsPageDto, MarketplaceAccountStatus, MarketplaceAccountsPageDto,
    MarketplaceAuthorizationDto, MarketplaceDeadLettersPageDto, MarketplaceExternalStockPageDto,
    MarketplaceFoodPayoutsPageDto, MarketplaceLinkSuggestionsPageDto, MarketplaceListingStatus,
    MarketplaceListingsPageDto, MarketplaceOrderEventsPageDto, MarketplaceOrderInvoiceDto,
    MarketplaceOrderInvoicesDto, MarketplaceOrderStatus, MarketplaceOrdersPageDto,
    MarketplaceProjectionStatus, MarketplaceProvider, MarketplacePublishDraftDto,
    MarketplacePublishDraftsPageDto, MarketplaceSellablePageDto, MarketplaceSellablePushesPageDto,
    MarketplaceSettlementsPageDto, MarketplaceSyncOperationsPageDto, MarketplaceSyncStatus,
    MarketplaceUsageDto, MarketplaceVariantPoliciesPageDto, StartMarketplaceAuthorizationBody,
};
use crate::RawResponse;
use crate::call::{operation, paginated};

operation! {
    /// Chamada de `marketplace().attach_order_invoice`.
    AttachOrderInvoice -> MarketplaceOrderInvoicesDto
}
impl AttachOrderInvoice {
    /// Corpo da requisição (opcional).
    #[inline]
    pub fn body(mut self, body: &AttachOrderInvoiceBody) -> Self {
        self.0.set_json(body);
        self
    }
}

operation! {
    /// Chamada de `marketplace().authorization_callback`.
    AuthorizationCallback -> RawResponse
}
impl AuthorizationCallback {
    /// `code` devolvido pelo provider.
    #[inline]
    pub fn code(mut self, code: &str) -> Self {
        self.0.set_query("code", &code);
        self
    }

    /// `state` emitido em `/authorize`.
    #[inline]
    pub fn state(mut self, state: &str) -> Self {
        self.0.set_query("state", &state);
        self
    }

    /// Erro do provider (ex. `access_denied`).
    #[inline]
    pub fn error(mut self, error: &str) -> Self {
        self.0.set_query("error", &error);
        self
    }
}

operation! {
    /// Chamada de `marketplace().create_account`.
    CreateAccount -> MarketplaceAccountDto
}
impl CreateAccount {
    /// Opcional, 1 a 128 caracteres ASCII visiveis. Repetir com a mesma chave devolve a conta ja criada por ela, sem criar outra
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `marketplace().create_draft`.
    CreateDraft -> MarketplacePublishDraftDto
}
impl CreateDraft {
    /// Opcional, 1 a 128 caracteres ASCII visiveis. Repetir com a mesma chave devolve o rascunho ja criado por ela, sem criar outro
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `marketplace().disconnect_account`.
    DisconnectAccount -> MarketplaceAccountDto
}
impl DisconnectAccount {
    /// Por que a conta sai de circulação. Vai para o histórico.
    #[inline]
    pub fn reason(mut self, reason: &str) -> Self {
        self.0.set_query("reason", &reason);
        self
    }
}

operation! {
    /// Chamada de `marketplace().get_usage`.
    GetUsage -> MarketplaceUsageDto
}
impl GetUsage {
    /// `YYYY-MM`. Ausente = o mês corrente (UTC).
    #[inline]
    pub fn period(mut self, period: &str) -> Self {
        self.0.set_query("period", &period);
        self
    }
}

operation! {
    /// Chamada de `marketplace().issue_order_invoice`.
    IssueOrderInvoice -> MarketplaceOrderInvoiceDto
}
impl IssueOrderInvoice {
    /// Corpo da requisição (opcional).
    #[inline]
    pub fn body(mut self, body: &IssueOrderInvoiceBody) -> Self {
        self.0.set_json(body);
        self
    }
}

operation! {
    /// Chamada de `marketplace().list_account_events`.
    ListAccountEvents -> MarketplaceAccountEventsPageDto
}
impl ListAccountEvents {
    /// Tamanho da página. Aparado pelo serviço (default 25, teto 100).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página seguinte.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(ListAccountEvents, MarketplaceAccountEventsPageDto, items);

operation! {
    /// Chamada de `marketplace().list_accounts`.
    ListAccounts -> MarketplaceAccountsPageDto
}
impl ListAccounts {
    /// `mercadolivre` | `shopee` | `amazon` | `shopify` | `tiktokshop` | `shein` | `whatsappcatalog` | `magalu` | `ifood` | `99food`. Ausente = qualquer; outro valor é `400`.
    #[inline]
    pub fn provider(mut self, provider: MarketplaceProvider) -> Self {
        self.0.set_query("provider", &provider);
        self
    }

    /// `pending` | `authorizing` | `active` | `reauth_required` | `suspended`
    /// | `disconnected`. Ausente = qualquer.
    #[inline]
    pub fn status(mut self, status: MarketplaceAccountStatus) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Tamanho da página. Aparado pelo serviço (default 25, teto 100).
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
paginated!(ListAccounts, MarketplaceAccountsPageDto, items);

operation! {
    /// Chamada de `marketplace().list_dead_letters`.
    ListDeadLetters -> MarketplaceDeadLettersPageDto
}
impl ListDeadLetters {
    /// Tamanho da página. Aparado pelo serviço (default 25, teto 100).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página seguinte.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(ListDeadLetters, MarketplaceDeadLettersPageDto, items);

operation! {
    /// Chamada de `marketplace().list_drafts`.
    ListDrafts -> MarketplacePublishDraftsPageDto
}
impl ListDrafts {
    /// Status no vocabulário do recurso. Ausente = qualquer.
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Tamanho da página.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(ListDrafts, MarketplacePublishDraftsPageDto, items);

operation! {
    /// Chamada de `marketplace().list_external_stock`.
    ListExternalStock -> MarketplaceExternalStockPageDto
}
impl ListExternalStock {
    /// Tamanho da página. Aparado pelo serviço (default 25, teto 100).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página seguinte.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(ListExternalStock, MarketplaceExternalStockPageDto, items);

operation! {
    /// Chamada de `marketplace().list_food_payouts`.
    ListFoodPayouts -> MarketplaceFoodPayoutsPageDto
}
impl ListFoodPayouts {
    /// Tamanho da página. Aparado pelo serviço (default 25, teto 100).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página seguinte.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(ListFoodPayouts, MarketplaceFoodPayoutsPageDto, items);

operation! {
    /// Chamada de `marketplace().list_link_suggestions`.
    ListLinkSuggestions -> MarketplaceLinkSuggestionsPageDto
}
impl ListLinkSuggestions {
    /// Tamanho da página. Aparado pelo serviço (default 200, teto 1000).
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
paginated!(
    ListLinkSuggestions,
    MarketplaceLinkSuggestionsPageDto,
    items
);

operation! {
    /// Chamada de `marketplace().list_listings`.
    ListListings -> MarketplaceListingsPageDto
}
impl ListListings {
    /// `active` | `paused` | `closed` | `under_review` | `other`. Ausente =
    /// qualquer.
    #[inline]
    pub fn status(mut self, status: MarketplaceListingStatus) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Só anúncios com alguma variação **sem** vínculo. É a fila de trabalho
    /// de quem faz o de-para.
    #[inline]
    pub fn unlinked_only(mut self, unlinked_only: bool) -> Self {
        self.0.set_query("unlinked_only", &unlinked_only);
        self
    }

    /// Tamanho da página. Aparado pelo serviço (default 25, teto 100).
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
paginated!(ListListings, MarketplaceListingsPageDto, items);

operation! {
    /// Chamada de `marketplace().list_order_events`.
    ListOrderEvents -> MarketplaceOrderEventsPageDto
}
impl ListOrderEvents {
    /// Tamanho da página. Aparado pelo serviço (default 25, teto 100).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página seguinte.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(ListOrderEvents, MarketplaceOrderEventsPageDto, items);

operation! {
    /// Chamada de `marketplace().list_orders`.
    ListOrders -> MarketplaceOrdersPageDto
}
impl ListOrders {
    /// `created` | `paid` | `shipped` | `delivered` | `cancelled` | `returned`
    /// | `other`. Ausente = qualquer.
    #[inline]
    pub fn status(mut self, status: MarketplaceOrderStatus) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// `pending` | `unmapped` | `projected` | `failed` | `skipped`. Ausente =
    /// qualquer. `unmapped` é a fila "linha sem vínculo".
    #[inline]
    pub fn projection_status(mut self, projection_status: MarketplaceProjectionStatus) -> Self {
        self.0.set_query("projection_status", &projection_status);
        self
    }

    /// Tamanho da página.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(ListOrders, MarketplaceOrdersPageDto, items);

operation! {
    /// Chamada de `marketplace().list_sellable`.
    ListSellable -> MarketplaceSellablePageDto
}
impl ListSellable {
    /// `true` = só linhas cujo empurrado difere do desejado.
    #[inline]
    pub fn divergent_only(mut self, divergent_only: bool) -> Self {
        self.0.set_query("divergent_only", &divergent_only);
        self
    }

    /// Tamanho da página.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(ListSellable, MarketplaceSellablePageDto, items);

operation! {
    /// Chamada de `marketplace().list_sellable_pushes`.
    ListSellablePushes -> MarketplaceSellablePushesPageDto
}
impl ListSellablePushes {
    /// Tamanho da página. Aparado pelo serviço (default 25, teto 100).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página seguinte.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(ListSellablePushes, MarketplaceSellablePushesPageDto, items);

operation! {
    /// Chamada de `marketplace().list_settlements`.
    ListSettlements -> MarketplaceSettlementsPageDto
}
impl ListSettlements {
    /// Status no vocabulário do recurso. Ausente = qualquer.
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Tamanho da página.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(ListSettlements, MarketplaceSettlementsPageDto, items);

operation! {
    /// Chamada de `marketplace().list_sync_operations`.
    ListSyncOperations -> MarketplaceSyncOperationsPageDto
}
impl ListSyncOperations {
    /// `pending` | `running` | `succeeded` | `retryable_failed`
    /// | `permanent_failed` | `superseded`. Ausente = qualquer.
    #[inline]
    pub fn status(mut self, status: MarketplaceSyncStatus) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Tamanho da página. Aparado pelo serviço (default 25, teto 100).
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
paginated!(ListSyncOperations, MarketplaceSyncOperationsPageDto, items);

operation! {
    /// Chamada de `marketplace().list_variant_policies`.
    ListVariantPolicies -> MarketplaceVariantPoliciesPageDto
}
impl ListVariantPolicies {
    /// Tamanho da página. Aparado pelo serviço (default 25, teto 100).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página seguinte.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(
    ListVariantPolicies,
    MarketplaceVariantPoliciesPageDto,
    items
);

operation! {
    /// Chamada de `marketplace().start_authorization`.
    StartAuthorization -> MarketplaceAuthorizationDto
}
impl StartAuthorization {
    /// Corpo da requisição (opcional).
    #[inline]
    pub fn body(mut self, body: &StartMarketplaceAuthorizationBody) -> Self {
        self.0.set_json(body);
        self
    }
}
