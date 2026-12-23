//! Chamadas com parâmetros opcionais do módulo `sales`.
// Gerado por scripts/generate.ts. Não edite.

use super::{
    CouponPageDto, CouponRedemptionPageDto, LocalServerFeedDto, NfceConflictPageDto,
    PosMethodListDto, PosProductPageDto, PosSummaryPageDto, ReconciliationPageDto,
    SalesCashFinanceIssuePageDto, SalesCashSessionPageDto, SalesCashTerminalListDto,
    SalesCommissionStatementDto, SalesCounterSummaryDto, SalesGoalPageDto, SalesGoalProgressDto,
    SalesOrderDto, SalesOrderPageDto, SalesOrderReturnDto, SalesPriceListPageDto,
    SalesPricePageDto, SalesRolePageDto, SalesVoucherPageDto, SalespersonPageDto,
    StoreDiscrepancyPageDto,
};
use crate::call::{operation, paginated};

operation! {
    /// Chamada de `sales().cash_register().cash_reconciliation`.
    CashRegisterCashReconciliation -> ReconciliationPageDto
}
impl CashRegisterCashReconciliation {
    /// Primeiro dia (`AAAA-MM-DD`, Brasília), inclusive. Vazio = hoje.
    #[inline]
    pub fn from(mut self, from: &str) -> Self {
        self.0.set_query("from", &from);
        self
    }

    /// Último dia (`AAAA-MM-DD`, Brasília), inclusive. Vazio = hoje.
    #[inline]
    pub fn to(mut self, to: &str) -> Self {
        self.0.set_query("to", &to);
        self
    }

    /// Só esta loja (depósito). Vazio = todas.
    #[inline]
    pub fn warehouse_id(mut self, warehouse_id: &str) -> Self {
        self.0.set_query("warehouse_id", &warehouse_id);
        self
    }

    /// Só este terminal (no filtro) ou o terminal do turno.
    #[inline]
    pub fn terminal_id(mut self, terminal_id: &str) -> Self {
        self.0.set_query("terminal_id", &terminal_id);
        self
    }

    /// Só este operador (no filtro) ou o operador do turno.
    #[inline]
    pub fn operator_member_id(mut self, operator_member_id: &str) -> Self {
        self.0.set_query("operator_member_id", &operator_member_id);
        self
    }

    /// Resumo: `hour` | `day` | `warehouse` | `terminal` | `operator`.
    /// Produtos: `product` | `category`.
    #[inline]
    pub fn group_by(mut self, group_by: &str) -> Self {
        self.0.set_query("group_by", &group_by);
        self
    }

    /// Tamanho da página (0 = padrão).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor da próxima página (vazio = primeira).
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(CashRegisterCashReconciliation, ReconciliationPageDto, items);

operation! {
    /// Chamada de `sales().cash_register().list_cash_finance_issues`.
    CashRegisterListCashFinanceIssues -> SalesCashFinanceIssuePageDto
}
impl CashRegisterListCashFinanceIssues {
    /// O `next_cursor` da pagina anterior
    #[inline]
    pub fn cursor(mut self, cursor: &str) -> Self {
        self.0.set_query("cursor", &cursor);
        self
    }

    /// 1 a 100; ausente = 50
    #[inline]
    pub fn limit(mut self, limit: i32) -> Self {
        self.0.set_query("limit", &limit);
        self
    }
}

operation! {
    /// Chamada de `sales().cash_register().list_cash_sessions`.
    CashRegisterListCashSessions -> SalesCashSessionPageDto
}
impl CashRegisterListCashSessions {
    /// Só deste terminal
    #[inline]
    pub fn terminal_id(mut self, terminal_id: &str) -> Self {
        self.0.set_query("terminal_id", &terminal_id);
        self
    }

    /// `open` ou `closed`
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Tamanho da página
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor da página
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(CashRegisterListCashSessions, SalesCashSessionPageDto, items);

operation! {
    /// Chamada de `sales().cash_register().list_cash_terminals`.
    CashRegisterListCashTerminals -> SalesCashTerminalListDto
}
impl CashRegisterListCashTerminals {
    /// Inclui os desligados
    #[inline]
    pub fn include_inactive(mut self, include_inactive: bool) -> Self {
        self.0.set_query("include_inactive", &include_inactive);
        self
    }
}

operation! {
    /// Chamada de `sales().cash_register().pos_methods`.
    CashRegisterPosMethods -> PosMethodListDto
}
impl CashRegisterPosMethods {
    /// Primeiro dia (`AAAA-MM-DD`, Brasília), inclusive. Vazio = hoje.
    #[inline]
    pub fn from(mut self, from: &str) -> Self {
        self.0.set_query("from", &from);
        self
    }

    /// Último dia (`AAAA-MM-DD`, Brasília), inclusive. Vazio = hoje.
    #[inline]
    pub fn to(mut self, to: &str) -> Self {
        self.0.set_query("to", &to);
        self
    }

    /// Só esta loja (depósito). Vazio = todas.
    #[inline]
    pub fn warehouse_id(mut self, warehouse_id: &str) -> Self {
        self.0.set_query("warehouse_id", &warehouse_id);
        self
    }

    /// Só este terminal (no filtro) ou o terminal do turno.
    #[inline]
    pub fn terminal_id(mut self, terminal_id: &str) -> Self {
        self.0.set_query("terminal_id", &terminal_id);
        self
    }

    /// Só este operador (no filtro) ou o operador do turno.
    #[inline]
    pub fn operator_member_id(mut self, operator_member_id: &str) -> Self {
        self.0.set_query("operator_member_id", &operator_member_id);
        self
    }

    /// Resumo: `hour` | `day` | `warehouse` | `terminal` | `operator`.
    /// Produtos: `product` | `category`.
    #[inline]
    pub fn group_by(mut self, group_by: &str) -> Self {
        self.0.set_query("group_by", &group_by);
        self
    }

    /// Tamanho da página (0 = padrão).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor da próxima página (vazio = primeira).
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}

operation! {
    /// Chamada de `sales().cash_register().pos_products`.
    CashRegisterPosProducts -> PosProductPageDto
}
impl CashRegisterPosProducts {
    /// Primeiro dia (`AAAA-MM-DD`, Brasília), inclusive. Vazio = hoje.
    #[inline]
    pub fn from(mut self, from: &str) -> Self {
        self.0.set_query("from", &from);
        self
    }

    /// Último dia (`AAAA-MM-DD`, Brasília), inclusive. Vazio = hoje.
    #[inline]
    pub fn to(mut self, to: &str) -> Self {
        self.0.set_query("to", &to);
        self
    }

    /// Só esta loja (depósito). Vazio = todas.
    #[inline]
    pub fn warehouse_id(mut self, warehouse_id: &str) -> Self {
        self.0.set_query("warehouse_id", &warehouse_id);
        self
    }

    /// Só este terminal (no filtro) ou o terminal do turno.
    #[inline]
    pub fn terminal_id(mut self, terminal_id: &str) -> Self {
        self.0.set_query("terminal_id", &terminal_id);
        self
    }

    /// Só este operador (no filtro) ou o operador do turno.
    #[inline]
    pub fn operator_member_id(mut self, operator_member_id: &str) -> Self {
        self.0.set_query("operator_member_id", &operator_member_id);
        self
    }

    /// Resumo: `hour` | `day` | `warehouse` | `terminal` | `operator`.
    /// Produtos: `product` | `category`.
    #[inline]
    pub fn group_by(mut self, group_by: &str) -> Self {
        self.0.set_query("group_by", &group_by);
        self
    }

    /// Tamanho da página (0 = padrão).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor da próxima página (vazio = primeira).
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(CashRegisterPosProducts, PosProductPageDto, items);

operation! {
    /// Chamada de `sales().cash_register().pos_summary`.
    CashRegisterPosSummary -> PosSummaryPageDto
}
impl CashRegisterPosSummary {
    /// Primeiro dia (`AAAA-MM-DD`, Brasília), inclusive. Vazio = hoje.
    #[inline]
    pub fn from(mut self, from: &str) -> Self {
        self.0.set_query("from", &from);
        self
    }

    /// Último dia (`AAAA-MM-DD`, Brasília), inclusive. Vazio = hoje.
    #[inline]
    pub fn to(mut self, to: &str) -> Self {
        self.0.set_query("to", &to);
        self
    }

    /// Só esta loja (depósito). Vazio = todas.
    #[inline]
    pub fn warehouse_id(mut self, warehouse_id: &str) -> Self {
        self.0.set_query("warehouse_id", &warehouse_id);
        self
    }

    /// Só este terminal (no filtro) ou o terminal do turno.
    #[inline]
    pub fn terminal_id(mut self, terminal_id: &str) -> Self {
        self.0.set_query("terminal_id", &terminal_id);
        self
    }

    /// Só este operador (no filtro) ou o operador do turno.
    #[inline]
    pub fn operator_member_id(mut self, operator_member_id: &str) -> Self {
        self.0.set_query("operator_member_id", &operator_member_id);
        self
    }

    /// Resumo: `hour` | `day` | `warehouse` | `terminal` | `operator`.
    /// Produtos: `product` | `category`.
    #[inline]
    pub fn group_by(mut self, group_by: &str) -> Self {
        self.0.set_query("group_by", &group_by);
        self
    }

    /// Tamanho da página (0 = padrão).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor da próxima página (vazio = primeira).
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(CashRegisterPosSummary, PosSummaryPageDto, items);

operation! {
    /// Chamada de `sales().cash_register().store_discrepancies`.
    CashRegisterStoreDiscrepancies -> StoreDiscrepancyPageDto
}
impl CashRegisterStoreDiscrepancies {
    /// Incluir as resolvidas (padrao: so abertas).
    #[inline]
    pub fn include_resolved(mut self, include_resolved: bool) -> Self {
        self.0.set_query("include_resolved", &include_resolved);
        self
    }

    /// Tamanho da pagina (0 = padrao).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor da proxima pagina (vazio = primeira).
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(
    CashRegisterStoreDiscrepancies,
    StoreDiscrepancyPageDto,
    items
);

operation! {
    /// Chamada de `sales().commission().get_commission_statement`.
    CommissionGetCommissionStatement -> SalesCommissionStatementDto
}
impl CommissionGetCommissionStatement {
    /// Só uma pessoa
    #[inline]
    pub fn member_id(mut self, member_id: &str) -> Self {
        self.0.set_query("member_id", &member_id);
        self
    }

    /// seller | executor. Ausente = os dois
    #[inline]
    pub fn participant_role(mut self, participant_role: &str) -> Self {
        self.0.set_query("participant_role", &participant_role);
        self
    }
}

operation! {
    /// Chamada de `sales().counter().counter_summary`.
    CounterCounterSummary -> SalesCounterSummaryDto
}
impl CounterCounterSummary {
    /// Só as vendas deste vendedor
    #[inline]
    pub fn salesperson_member_id(mut self, salesperson_member_id: &str) -> Self {
        self.0
            .set_query("salesperson_member_id", &salesperson_member_id);
        self
    }
}

operation! {
    /// Chamada de `sales().coupons().list_coupons`.
    CouponsListCoupons -> CouponPageDto
}
impl CouponsListCoupons {
    /// active | paused | archived
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Casa código e nome
    #[inline]
    pub fn q(mut self, q: &str) -> Self {
        self.0.set_query("q", &q);
        self
    }

    /// Tamanho da página
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(CouponsListCoupons, CouponPageDto, items);

operation! {
    /// Chamada de `sales().coupons().list_redemptions`.
    CouponsListRedemptions -> CouponRedemptionPageDto
}
impl CouponsListRedemptions {
    /// Tamanho da página
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(CouponsListRedemptions, CouponRedemptionPageDto, items);

operation! {
    /// Chamada de `sales().goals().goal_progress`.
    GoalsGoalProgress -> SalesGoalProgressDto
}
impl GoalsGoalProgress {
    /// Só uma pessoa
    #[inline]
    pub fn member_id(mut self, member_id: &str) -> Self {
        self.0.set_query("member_id", &member_id);
        self
    }
}

operation! {
    /// Chamada de `sales().goals().list_goals`.
    GoalsListGoals -> SalesGoalPageDto
}
impl GoalsListGoals {
    /// Só as metas cadastradas para a pessoa
    #[inline]
    pub fn member_id(mut self, member_id: &str) -> Self {
        self.0.set_query("member_id", &member_id);
        self
    }

    /// Tamanho da página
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
paginated!(GoalsListGoals, SalesGoalPageDto, items);

operation! {
    /// Chamada de `sales().local_server().list_nfce_conflicts`.
    LocalServerListNfceConflicts -> NfceConflictPageDto
}
impl LocalServerListNfceConflicts {
    /// Tamanho da página (até 100)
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
paginated!(LocalServerListNfceConflicts, NfceConflictPageDto, items);

operation! {
    /// Chamada de `sales().local_server().local_server_feed`.
    LocalServerLocalServerFeed -> LocalServerFeedDto
}
impl LocalServerLocalServerFeed {
    /// Opaco; vazio é carga completa
    #[inline]
    pub fn cursor(mut self, cursor: &str) -> Self {
        self.0.set_query("cursor", &cursor);
        self
    }

    /// 1 a 1000; padrão 200
    #[inline]
    pub fn limit(mut self, limit: i32) -> Self {
        self.0.set_query("limit", &limit);
        self
    }
}

operation! {
    /// Chamada de `sales().orders().add_item`.
    OrdersAddItem -> SalesOrderDto
}
impl OrdersAddItem {
    /// Opcional, 1 a 128 caracteres ASCII visiveis. Repetir com a mesma chave e o mesmo corpo devolve o documento sem gravar de novo; a mesma chave com outro corpo da 409 `idempotency_key_reused`
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `sales().orders().create_order`.
    OrdersCreateOrder -> SalesOrderDto
}
impl OrdersCreateOrder {
    /// Opcional, 1 a 128 caracteres ASCII visiveis. Repetir com a mesma chave e o mesmo corpo devolve o documento sem gravar de novo; a mesma chave com outro corpo da 409 `idempotency_key_reused`
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `sales().orders().list_orders`.
    OrdersListOrders -> SalesOrderPageDto
}
impl OrdersListOrders {
    /// quote | sale | cancelled. Ausente = todos
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Recorte por cliente
    #[inline]
    pub fn customer_person_id(mut self, customer_person_id: &str) -> Self {
        self.0.set_query("customer_person_id", &customer_person_id);
        self
    }

    /// not_applicable | pending | reserved | failed | released. A fila de separação é pending + failed
    #[inline]
    pub fn reservation_status(mut self, reservation_status: &str) -> Self {
        self.0.set_query("reservation_status", &reservation_status);
        self
    }

    /// Recorte por vendedor (membro do `iam`)
    #[inline]
    pub fn salesperson_member_id(mut self, salesperson_member_id: &str) -> Self {
        self.0
            .set_query("salesperson_member_id", &salesperson_member_id);
        self
    }

    /// direct | marketplace | checkout | marketing | service_order | counter. Ausente = todas
    #[inline]
    pub fn origin(mut self, origin: &str) -> Self {
        self.0.set_query("origin", &origin);
        self
    }

    /// Criados a partir deste dia (YYYY-MM-DD, Brasília), inclusive
    #[inline]
    pub fn created_from(mut self, created_from: &str) -> Self {
        self.0.set_query("created_from", &created_from);
        self
    }

    /// Criados até este dia (YYYY-MM-DD, Brasília), inclusive
    #[inline]
    pub fn created_to(mut self, created_to: &str) -> Self {
        self.0.set_query("created_to", &created_to);
        self
    }

    /// Tamanho da página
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
paginated!(OrdersListOrders, SalesOrderPageDto, items);

operation! {
    /// Chamada de `sales().price_lists().list_price_lists`.
    PriceListsListPriceLists -> SalesPriceListPageDto
}
impl PriceListsListPriceLists {
    /// Inclui tabelas aposentadas (default false)
    #[inline]
    pub fn include_inactive(mut self, include_inactive: bool) -> Self {
        self.0.set_query("include_inactive", &include_inactive);
        self
    }

    /// Tamanho da página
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
paginated!(PriceListsListPriceLists, SalesPriceListPageDto, items);

operation! {
    /// Chamada de `sales().price_lists().list_prices`.
    PriceListsListPrices -> SalesPricePageDto
}
impl PriceListsListPrices {
    /// Busca por SKU ou nome da variante
    #[inline]
    pub fn q(mut self, q: &str) -> Self {
        self.0.set_query("q", &q);
        self
    }

    /// Tamanho da página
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
paginated!(PriceListsListPrices, SalesPricePageDto, items);

operation! {
    /// Chamada de `sales().returns().register_return`.
    ReturnsRegisterReturn -> SalesOrderReturnDto
}
impl ReturnsRegisterReturn {
    /// Chave de idempotencia; vale o mesmo que `idempotency_key` no corpo, e os dois diferentes dao 422
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `sales().team().list_roles`.
    TeamListRoles -> SalesRolePageDto
}
impl TeamListRoles {
    /// Tamanho da página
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
paginated!(TeamListRoles, SalesRolePageDto, items);

operation! {
    /// Chamada de `sales().team().list_salespeople`.
    TeamListSalespeople -> SalespersonPageDto
}
impl TeamListSalespeople {
    /// true = só ativos; false = só inativos
    #[inline]
    pub fn active(mut self, active: bool) -> Self {
        self.0.set_query("active", &active);
        self
    }

    /// Recorte por cargo
    #[inline]
    pub fn role_id(mut self, role_id: &str) -> Self {
        self.0.set_query("role_id", &role_id);
        self
    }

    /// Tamanho da página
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
paginated!(TeamListSalespeople, SalespersonPageDto, items);

operation! {
    /// Chamada de `sales().vouchers().list_vouchers`.
    VouchersListVouchers -> SalesVoucherPageDto
}
impl VouchersListVouchers {
    /// Só os deste cliente. Vazio = todos.
    #[inline]
    pub fn person_id(mut self, person_id: &str) -> Self {
        self.0.set_query("person_id", &person_id);
        self
    }

    /// `true` = só com saldo e dentro da validade.
    #[inline]
    pub fn usable(mut self, usable: bool) -> Self {
        self.0.set_query("usable", &usable);
        self
    }

    /// Tamanho da página (0 = padrão).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor da próxima página (vazio = primeira).
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(VouchersListVouchers, SalesVoucherPageDto, items);
