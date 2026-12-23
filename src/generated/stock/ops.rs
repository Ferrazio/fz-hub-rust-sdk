//! Chamadas com parâmetros opcionais do módulo `stock`.
// Gerado por scripts/generate.ts. Não edite.

use super::{
    ProductionMaterialPlan, ProductionMrpRequestCreated, ProductionOrder, ProductionOrderStatus,
    ProductionOrdersPage, ProductionRoutingsPage, ProductionWorkCentersPage, StockAbcCurveDto,
    StockBalanceDto, StockBalancePageDto, StockBinBalancePageDto, StockBinMovementPageDto,
    StockBinPageDto, StockCostingConfigDto, StockInventoryDto, StockInventoryPageDto,
    StockLotPageDto, StockMovementDto, StockMovementPageDto, StockPendingInboundDocumentPageDto,
    StockPosBatchDto, StockPurchaseOrderDto, StockPurchaseOrderPageDto, StockPurchaseRequestDto,
    StockPurchaseRequestPageDto, StockQuotationDto, StockQuotationPageDto, StockReceiptPageDto,
    StockReceiptPostDto, StockRelocationDto, StockReplenishmentPolicyPageDto,
    StockReplenishmentSuggestionPageDto, StockReservationPageDto, StockSerialPageDto,
    StockSupplierItemPageDto, StockSupplierReturnPageDto, StockSupplierScorecardPageDto,
    StockTransferDto, StockTransferOrderDto, StockTransferOrderPageDto, StockTransformationPageDto,
    StockWarehousePageDto,
};
use crate::call::{operation, paginated};

operation! {
    /// Chamada de `stock().accounting().list_pending_accounting`.
    AccountingListPendingAccounting -> StockMovementPageDto
}
impl AccountingListPendingAccounting {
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
paginated!(AccountingListPendingAccounting, StockMovementPageDto, items);

operation! {
    /// Chamada de `stock().addressing().list_bin_balances`.
    AddressingListBinBalances -> StockBinBalancePageDto
}
impl AddressingListBinBalances {
    /// Filtra pela variante
    #[inline]
    pub fn variant_id(mut self, variant_id: &str) -> Self {
        self.0.set_query("variant_id", &variant_id);
        self
    }

    /// Filtra pela posição
    #[inline]
    pub fn bin_id(mut self, bin_id: &str) -> Self {
        self.0.set_query("bin_id", &bin_id);
        self
    }
}

operation! {
    /// Chamada de `stock().addressing().list_bin_movements`.
    AddressingListBinMovements -> StockBinMovementPageDto
}
impl AddressingListBinMovements {
    /// Filtra pela variante
    #[inline]
    pub fn variant_id(mut self, variant_id: &str) -> Self {
        self.0.set_query("variant_id", &variant_id);
        self
    }

    /// Filtra pela posição
    #[inline]
    pub fn bin_id(mut self, bin_id: &str) -> Self {
        self.0.set_query("bin_id", &bin_id);
        self
    }
}

operation! {
    /// Chamada de `stock().addressing().list_bins`.
    AddressingListBins -> StockBinPageDto
}
impl AddressingListBins {
    /// Recorte por prefixo de caminho
    #[inline]
    pub fn path_prefix(mut self, path_prefix: &str) -> Self {
        self.0.set_query("path_prefix", &path_prefix);
        self
    }

    /// Só as posições ativas
    #[inline]
    pub fn only_active(mut self, only_active: bool) -> Self {
        self.0.set_query("only_active", &only_active);
        self
    }

    /// Cursor: id da última posição lida
    #[inline]
    pub fn after_id(mut self, after_id: &str) -> Self {
        self.0.set_query("after_id", &after_id);
        self
    }
}

operation! {
    /// Chamada de `stock().addressing().relocate_stock`.
    AddressingRelocateStock -> StockRelocationDto
}
impl AddressingRelocateStock {
    /// Opcional, 1 a 128 caracteres ASCII visiveis. Repetir com a mesma chave devolve as pernas ja gravadas, sem mover de novo
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `stock().balances().get_balance`.
    BalancesGetBalance -> StockBalanceDto
}
impl BalancesGetBalance {
    /// Ausente = depósito Principal
    #[inline]
    pub fn warehouse_id(mut self, warehouse_id: &str) -> Self {
        self.0.set_query("warehouse_id", &warehouse_id);
        self
    }
}

operation! {
    /// Chamada de `stock().balances().list_balances`.
    BalancesListBalances -> StockBalancePageDto
}
impl BalancesListBalances {
    /// Filtra pelas variantes de um produto
    #[inline]
    pub fn product_id(mut self, product_id: &str) -> Self {
        self.0.set_query("product_id", &product_id);
        self
    }

    /// Filtra por depósito
    #[inline]
    pub fn warehouse_id(mut self, warehouse_id: &str) -> Self {
        self.0.set_query("warehouse_id", &warehouse_id);
        self
    }

    /// Só linhas com saldo > 0
    #[inline]
    pub fn only_with_stock(mut self, only_with_stock: bool) -> Self {
        self.0.set_query("only_with_stock", &only_with_stock);
        self
    }

    /// Quebra cada linha por lote em vez de consolidar a variante no depósito
    #[inline]
    pub fn group_by_lot(mut self, group_by_lot: bool) -> Self {
        self.0.set_query("group_by_lot", &group_by_lot);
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
paginated!(BalancesListBalances, StockBalancePageDto, items);

operation! {
    /// Chamada de `stock().costing().get_costing`.
    CostingGetCosting -> StockCostingConfigDto
}
impl CostingGetCosting {
    /// Ausente = default do tenant, não "todos os produtos"
    #[inline]
    pub fn product_id(mut self, product_id: &str) -> Self {
        self.0.set_query("product_id", &product_id);
        self
    }
}

operation! {
    /// Chamada de `stock().inventories().list_inventories`.
    InventoriesListInventories -> StockInventoryPageDto
}
impl InventoriesListInventories {
    /// Filtra pelo depósito contado
    #[inline]
    pub fn warehouse_id(mut self, warehouse_id: &str) -> Self {
        self.0.set_query("warehouse_id", &warehouse_id);
        self
    }

    /// open|counted|posted|cancelled; ausente = todos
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

    /// Cursor opaco da página anterior
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(InventoriesListInventories, StockInventoryPageDto, items);

operation! {
    /// Chamada de `stock().inventories().post_inventory`.
    InventoriesPostInventory -> StockInventoryDto
}
impl InventoriesPostInventory {
    /// Chave de idempotencia; vale o mesmo que `idempotency_key` no corpo, e os dois diferentes dao 422
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `stock().lots().list_expiring_lots`.
    LotsListExpiringLots -> StockLotPageDto
}
impl LotsListExpiringLots {
    /// Vence nos próximos N dias; 0 = só os já vencidos
    #[inline]
    pub fn within_days(mut self, within_days: i32) -> Self {
        self.0.set_query("within_days", &within_days);
        self
    }

    /// Filtra pelo depósito
    #[inline]
    pub fn warehouse_id(mut self, warehouse_id: &str) -> Self {
        self.0.set_query("warehouse_id", &warehouse_id);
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
paginated!(LotsListExpiringLots, StockLotPageDto, items);

operation! {
    /// Chamada de `stock().lots().list_lots`.
    LotsListLots -> StockLotPageDto
}
impl LotsListLots {
    /// Filtra pela variante
    #[inline]
    pub fn variant_id(mut self, variant_id: &str) -> Self {
        self.0.set_query("variant_id", &variant_id);
        self
    }

    /// Filtra pelo depósito
    #[inline]
    pub fn warehouse_id(mut self, warehouse_id: &str) -> Self {
        self.0.set_query("warehouse_id", &warehouse_id);
        self
    }

    /// Só lotes com saldo > 0
    #[inline]
    pub fn only_with_stock(mut self, only_with_stock: bool) -> Self {
        self.0.set_query("only_with_stock", &only_with_stock);
        self
    }

    /// Inclui os já vencidos
    #[inline]
    pub fn include_expired(mut self, include_expired: bool) -> Self {
        self.0.set_query("include_expired", &include_expired);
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
paginated!(LotsListLots, StockLotPageDto, items);

operation! {
    /// Chamada de `stock().lots().list_serials`.
    LotsListSerials -> StockSerialPageDto
}
impl LotsListSerials {
    /// Filtra pela variante
    #[inline]
    pub fn variant_id(mut self, variant_id: &str) -> Self {
        self.0.set_query("variant_id", &variant_id);
        self
    }

    /// in_stock|sold|written_off|returned; ausente = todos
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

    /// Cursor opaco da página anterior
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(LotsListSerials, StockSerialPageDto, items);

operation! {
    /// Chamada de `stock().movements().list_movements`.
    MovementsListMovements -> StockMovementPageDto
}
impl MovementsListMovements {
    /// Filtra pela variante
    #[inline]
    pub fn variant_id(mut self, variant_id: &str) -> Self {
        self.0.set_query("variant_id", &variant_id);
        self
    }

    /// Filtra pelo depósito
    #[inline]
    pub fn warehouse_id(mut self, warehouse_id: &str) -> Self {
        self.0.set_query("warehouse_id", &warehouse_id);
        self
    }

    /// Filtra pela referência de origem
    #[inline]
    pub fn origin_ref(mut self, origin_ref: &str) -> Self {
        self.0.set_query("origin_ref", &origin_ref);
        self
    }

    /// entry|exit|transfer_out|transfer_in|adjustment|loss|write_off|supplier_return|transform_out|transform_in|sale_return; ausente = todos; outro valor = 400
    #[inline]
    pub fn movement_type(mut self, movement_type: &str) -> Self {
        self.0.set_query("movement_type", &movement_type);
        self
    }

    /// manual|receipt|sale|pdv|inventory|transfer|reversal; ausente = todas
    #[inline]
    pub fn origin_type(mut self, origin_type: &str) -> Self {
        self.0.set_query("origin_type", &origin_type);
        self
    }

    /// Só os movimentos que tocaram este lote
    #[inline]
    pub fn lot_id(mut self, lot_id: &str) -> Self {
        self.0.set_query("lot_id", &lot_id);
        self
    }

    /// Início do período (RFC3339); ausente = sem limite
    #[inline]
    pub fn from(mut self, from: &str) -> Self {
        self.0.set_query("from", &from);
        self
    }

    /// Fim do período (RFC3339); ausente = sem limite
    #[inline]
    pub fn to(mut self, to: &str) -> Self {
        self.0.set_query("to", &to);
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
paginated!(MovementsListMovements, StockMovementPageDto, items);

operation! {
    /// Chamada de `stock().movements().post_movement`.
    MovementsPostMovement -> StockMovementDto
}
impl MovementsPostMovement {
    /// Chave de idempotencia; vale o mesmo que `idempotency_key` no corpo, e os dois diferentes dao 422
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `stock().movements().reverse_movement`.
    MovementsReverseMovement -> StockMovementDto
}
impl MovementsReverseMovement {
    /// Chave de idempotencia; vale o mesmo que `idempotency_key` no corpo, e os dois diferentes dao 422
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `stock().pdv().post_pos_return`.
    PdvPostPosReturn -> StockPosBatchDto
}
impl PdvPostPosReturn {
    /// Chave de idempotencia; vale o mesmo que `idempotency_key` no corpo, e os dois diferentes dao 422
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `stock().pdv().post_pos_sale`.
    PdvPostPosSale -> StockPosBatchDto
}
impl PdvPostPosSale {
    /// Chave de idempotencia; vale o mesmo que `idempotency_key` no corpo, e os dois diferentes dao 422
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `stock().production().create_mrp_request`.
    ProductionCreateMrpRequest -> ProductionMrpRequestCreated
}
impl ProductionCreateMrpRequest {
    /// Chave de idempotencia; vale o mesmo que `idempotency_key` no corpo, e os dois diferentes dao 422
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `stock().production().create_order`.
    ProductionCreateOrderCall -> ProductionOrder
}
impl ProductionCreateOrderCall {
    /// Chave de idempotencia; vale o mesmo que `idempotency_key` no corpo, e os dois diferentes dao 422
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `stock().production().list_orders`.
    ProductionListOrders -> ProductionOrdersPage
}
impl ProductionListOrders {
    /// O depósito.
    #[inline]
    pub fn warehouse_id(mut self, warehouse_id: &str) -> Self {
        self.0.set_query("warehouse_id", &warehouse_id);
        self
    }

    /// A situação. Ausente = qualquer uma.
    #[inline]
    pub fn status(mut self, status: ProductionOrderStatus) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// O produto principal.
    #[inline]
    pub fn variant_id(mut self, variant_id: &str) -> Self {
        self.0.set_query("variant_id", &variant_id);
        self
    }

    /// Só as abertas (planejada, liberada, em andamento).
    #[inline]
    pub fn open_only(mut self, open_only: bool) -> Self {
        self.0.set_query("open_only", &open_only);
        self
    }

    /// Tamanho da página.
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
paginated!(ProductionListOrders, ProductionOrdersPage, items);

operation! {
    /// Chamada de `stock().production().list_routings`.
    ProductionListRoutings -> ProductionRoutingsPage
}
impl ProductionListRoutings {
    /// Traz também os desativados.
    #[inline]
    pub fn include_inactive(mut self, include_inactive: bool) -> Self {
        self.0.set_query("include_inactive", &include_inactive);
        self
    }

    /// Tamanho da página.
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
paginated!(ProductionListRoutings, ProductionRoutingsPage, items);

operation! {
    /// Chamada de `stock().production().list_work_centers`.
    ProductionListWorkCenters -> ProductionWorkCentersPage
}
impl ProductionListWorkCenters {
    /// Traz também os desativados.
    #[inline]
    pub fn include_inactive(mut self, include_inactive: bool) -> Self {
        self.0.set_query("include_inactive", &include_inactive);
        self
    }

    /// Tamanho da página.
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
paginated!(ProductionListWorkCenters, ProductionWorkCentersPage, items);

operation! {
    /// Chamada de `stock().production().plan_materials`.
    ProductionPlanMaterials -> ProductionMaterialPlan
}
impl ProductionPlanMaterials {
    /// O depósito. Ausente = o Principal.
    #[inline]
    pub fn warehouse_id(mut self, warehouse_id: &str) -> Self {
        self.0.set_query("warehouse_id", &warehouse_id);
        self
    }
}

operation! {
    /// Chamada de `stock().production().report_operation`.
    ProductionReportOperationCall -> ProductionOrder
}
impl ProductionReportOperationCall {
    /// Chave de idempotencia; vale o mesmo que `idempotency_key` no corpo, e os dois diferentes dao 422
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `stock().purchasing().create_purchase_order`.
    PurchasingCreatePurchaseOrder -> StockPurchaseOrderDto
}
impl PurchasingCreatePurchaseOrder {
    /// Chave de idempotencia; vale o mesmo que `idempotency_key` no corpo, e os dois diferentes dao 422
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `stock().purchasing().create_purchase_request`.
    PurchasingCreatePurchaseRequest -> StockPurchaseRequestDto
}
impl PurchasingCreatePurchaseRequest {
    /// Chave de idempotencia; vale o mesmo que `idempotency_key` no corpo, e os dois diferentes dao 422
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `stock().purchasing().create_quotation`.
    PurchasingCreateQuotation -> StockQuotationDto
}
impl PurchasingCreateQuotation {
    /// Chave de idempotencia; vale o mesmo que `idempotency_key` no corpo, e os dois diferentes dao 422
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `stock().purchasing().email_purchase_order`.
    PurchasingEmailPurchaseOrder -> StockPurchaseOrderDto
}
impl PurchasingEmailPurchaseOrder {
    /// Opcional, 1 a 128 caracteres ASCII visiveis. Repetir com a mesma chave nao manda outro e-mail ao fornecedor
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `stock().purchasing().list_purchase_orders`.
    PurchasingListPurchaseOrders -> StockPurchaseOrderPageDto
}
impl PurchasingListPurchaseOrders {
    /// draft | pending_approval | approved | sent | partially_received | received | closed | cancelled
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Só os pedidos deste fornecedor
    #[inline]
    pub fn supplier_person_id(mut self, supplier_person_id: &str) -> Self {
        self.0.set_query("supplier_person_id", &supplier_person_id);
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
paginated!(
    PurchasingListPurchaseOrders,
    StockPurchaseOrderPageDto,
    items
);

operation! {
    /// Chamada de `stock().purchasing().list_purchase_requests`.
    PurchasingListPurchaseRequests -> StockPurchaseRequestPageDto
}
impl PurchasingListPurchaseRequests {
    /// open | quoting | ordered | cancelled
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Só as deste depósito
    #[inline]
    pub fn warehouse_id(mut self, warehouse_id: &str) -> Self {
        self.0.set_query("warehouse_id", &warehouse_id);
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
paginated!(
    PurchasingListPurchaseRequests,
    StockPurchaseRequestPageDto,
    items
);

operation! {
    /// Chamada de `stock().purchasing().list_quotations`.
    PurchasingListQuotations -> StockQuotationPageDto
}
impl PurchasingListQuotations {
    /// open | awarded | cancelled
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

    /// Cursor opaco da página anterior
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(PurchasingListQuotations, StockQuotationPageDto, items);

operation! {
    /// Chamada de `stock().purchasing().list_supplier_items`.
    PurchasingListSupplierItems -> StockSupplierItemPageDto
}
impl PurchasingListSupplierItems {
    /// Só de um fornecedor
    #[inline]
    pub fn supplier_person_id(mut self, supplier_person_id: &str) -> Self {
        self.0.set_query("supplier_person_id", &supplier_person_id);
        self
    }

    /// Só de uma variante
    #[inline]
    pub fn variant_id(mut self, variant_id: &str) -> Self {
        self.0.set_query("variant_id", &variant_id);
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
paginated!(PurchasingListSupplierItems, StockSupplierItemPageDto, items);

operation! {
    /// Chamada de `stock().purchasing().list_supplier_scorecards`.
    PurchasingListSupplierScorecards -> StockSupplierScorecardPageDto
}
impl PurchasingListSupplierScorecards {
    /// Primeiro dia, YYYY-MM-DD
    #[inline]
    pub fn from(mut self, from: &str) -> Self {
        self.0.set_query("from", &from);
        self
    }

    /// Último dia, YYYY-MM-DD
    #[inline]
    pub fn to(mut self, to: &str) -> Self {
        self.0.set_query("to", &to);
        self
    }

    /// Só um fornecedor
    #[inline]
    pub fn supplier_person_id(mut self, supplier_person_id: &str) -> Self {
        self.0.set_query("supplier_person_id", &supplier_person_id);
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
paginated!(
    PurchasingListSupplierScorecards,
    StockSupplierScorecardPageDto,
    items
);

operation! {
    /// Chamada de `stock().receipts().list_receipts`.
    ReceiptsListReceipts -> StockReceiptPageDto
}
impl ReceiptsListReceipts {
    /// open|checked|posted|cancelled; ausente = todos
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Filtra pelo fornecedor resolvido
    #[inline]
    pub fn supplier_person_id(mut self, supplier_person_id: &str) -> Self {
        self.0.set_query("supplier_person_id", &supplier_person_id);
        self
    }

    /// Filtra pelo depósito de destino
    #[inline]
    pub fn warehouse_id(mut self, warehouse_id: &str) -> Self {
        self.0.set_query("warehouse_id", &warehouse_id);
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
paginated!(ReceiptsListReceipts, StockReceiptPageDto, items);

operation! {
    /// Chamada de `stock().receipts().post_receipt`.
    ReceiptsPostReceipt -> StockReceiptPostDto
}
impl ReceiptsPostReceipt {
    /// Chave de idempotencia; vale o mesmo que `idempotency_key` no corpo, e os dois diferentes dao 422
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `stock().receiving().list_pending_inbound_documents`.
    ReceivingListPendingInboundDocuments -> StockPendingInboundDocumentPageDto
}
impl ReceivingListPendingInboundDocuments {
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
paginated!(
    ReceivingListPendingInboundDocuments,
    StockPendingInboundDocumentPageDto,
    items
);

operation! {
    /// Chamada de `stock().remittances().list_pending_remittances`.
    RemittancesListPendingRemittances -> StockMovementPageDto
}
impl RemittancesListPendingRemittances {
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
paginated!(
    RemittancesListPendingRemittances,
    StockMovementPageDto,
    items
);

operation! {
    /// Chamada de `stock().replenishment().get_abc_curve`.
    ReplenishmentGetAbcCurve -> StockAbcCurveDto
}
impl ReplenishmentGetAbcCurve {
    /// Depósito; ausente = a organização inteira
    #[inline]
    pub fn warehouse_id(mut self, warehouse_id: &str) -> Self {
        self.0.set_query("warehouse_id", &warehouse_id);
        self
    }

    /// consumed_value (padrão) | quantity | margin
    #[inline]
    pub fn criterion(mut self, criterion: &str) -> Self {
        self.0.set_query("criterion", &criterion);
        self
    }
}

operation! {
    /// Chamada de `stock().replenishment().list_replenishment_policies`.
    ReplenishmentListReplenishmentPolicies -> StockReplenishmentPolicyPageDto
}
impl ReplenishmentListReplenishmentPolicies {
    /// Filtra pelo depósito
    #[inline]
    pub fn warehouse_id(mut self, warehouse_id: &str) -> Self {
        self.0.set_query("warehouse_id", &warehouse_id);
        self
    }

    /// Filtra pela variante
    #[inline]
    pub fn variant_id(mut self, variant_id: &str) -> Self {
        self.0.set_query("variant_id", &variant_id);
        self
    }

    /// Só as políticas ativas
    #[inline]
    pub fn only_active(mut self, only_active: bool) -> Self {
        self.0.set_query("only_active", &only_active);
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
paginated!(
    ReplenishmentListReplenishmentPolicies,
    StockReplenishmentPolicyPageDto,
    items
);

operation! {
    /// Chamada de `stock().replenishment().list_replenishment_suggestions`.
    ReplenishmentListReplenishmentSuggestions -> StockReplenishmentSuggestionPageDto
}
impl ReplenishmentListReplenishmentSuggestions {
    /// Filtra pelo depósito
    #[inline]
    pub fn warehouse_id(mut self, warehouse_id: &str) -> Self {
        self.0.set_query("warehouse_id", &warehouse_id);
        self
    }

    /// Filtra pela variante
    #[inline]
    pub fn variant_id(mut self, variant_id: &str) -> Self {
        self.0.set_query("variant_id", &variant_id);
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
paginated!(
    ReplenishmentListReplenishmentSuggestions,
    StockReplenishmentSuggestionPageDto,
    items
);

operation! {
    /// Chamada de `stock().reservations().confirm_reservation`.
    ReservationsConfirmReservation -> StockMovementDto
}
impl ReservationsConfirmReservation {
    /// Chave de idempotencia; vale o mesmo que `idempotency_key` no corpo, e os dois diferentes dao 422
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `stock().reservations().list_reservations`.
    ReservationsListReservations -> StockReservationPageDto
}
impl ReservationsListReservations {
    /// Filtra pelo SKU
    #[inline]
    pub fn variant_id(mut self, variant_id: &str) -> Self {
        self.0.set_query("variant_id", &variant_id);
        self
    }

    /// Filtra pelo depósito
    #[inline]
    pub fn warehouse_id(mut self, warehouse_id: &str) -> Self {
        self.0.set_query("warehouse_id", &warehouse_id);
        self
    }

    /// active|consumed|expired|cancelled; ausente = todos
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// A origem exata (qual venda prendeu)
    #[inline]
    pub fn origin_ref(mut self, origin_ref: &str) -> Self {
        self.0.set_query("origin_ref", &origin_ref);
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
paginated!(ReservationsListReservations, StockReservationPageDto, items);

operation! {
    /// Chamada de `stock().supplier_returns().list_pending_supplier_returns`.
    SupplierReturnsListPendingSupplierReturns -> StockSupplierReturnPageDto
}
impl SupplierReturnsListPendingSupplierReturns {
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
paginated!(
    SupplierReturnsListPendingSupplierReturns,
    StockSupplierReturnPageDto,
    items
);

operation! {
    /// Chamada de `stock().supplier_returns().list_supplier_returns`.
    SupplierReturnsListSupplierReturns -> StockSupplierReturnPageDto
}
impl SupplierReturnsListSupplierReturns {
    /// Filtra pelo recebimento devolvido
    #[inline]
    pub fn receipt_id(mut self, receipt_id: &str) -> Self {
        self.0.set_query("receipt_id", &receipt_id);
        self
    }

    /// draft|posted|cancelled; ausente = todos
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

    /// Cursor opaco da página anterior
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(
    SupplierReturnsListSupplierReturns,
    StockSupplierReturnPageDto,
    items
);

operation! {
    /// Chamada de `stock().transfer_orders().create_cross_org_transfer_order`.
    TransferOrdersCreateCrossOrgTransferOrder -> StockTransferOrderDto
}
impl TransferOrdersCreateCrossOrgTransferOrder {
    /// Chave de idempotencia; vale o mesmo que `idempotency_key` no corpo, e os dois diferentes dao 422
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `stock().transfer_orders().create_transfer_order`.
    TransferOrdersCreateTransferOrder -> StockTransferOrderDto
}
impl TransferOrdersCreateTransferOrder {
    /// Chave de idempotencia; vale o mesmo que `idempotency_key` no corpo, e os dois diferentes dao 422
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `stock().transfer_orders().list_transfer_orders`.
    TransferOrdersListTransferOrders -> StockTransferOrderPageDto
}
impl TransferOrdersListTransferOrders {
    /// draft | dispatched | partially_received | received | cancelled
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

    /// Cursor opaco da página anterior
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(
    TransferOrdersListTransferOrders,
    StockTransferOrderPageDto,
    items
);

operation! {
    /// Chamada de `stock().transfer_orders().receive_transfer_order`.
    TransferOrdersReceiveTransferOrder -> StockTransferOrderDto
}
impl TransferOrdersReceiveTransferOrder {
    /// Chave de idempotencia; vale o mesmo que `idempotency_key` no corpo, e os dois diferentes dao 422
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `stock().transfers().transfer`.
    TransfersTransfer -> StockTransferDto
}
impl TransfersTransfer {
    /// Chave de idempotencia; vale o mesmo que `idempotency_key` no corpo, e os dois diferentes dao 422
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `stock().transfers().transfer_cross_organization`.
    TransfersTransferCrossOrganization -> StockTransferDto
}
impl TransfersTransferCrossOrganization {
    /// Chave de idempotencia; vale o mesmo que `idempotency_key` no corpo, e os dois diferentes dao 422
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `stock().transformations().list_transformations`.
    TransformationsListTransformations -> StockTransformationPageDto
}
impl TransformationsListTransformations {
    /// Recorte por depósito
    #[inline]
    pub fn warehouse_id(mut self, warehouse_id: &str) -> Self {
        self.0.set_query("warehouse_id", &warehouse_id);
        self
    }

    /// draft | posted | cancelled
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// SKU citado em qualquer um dos dois lados
    #[inline]
    pub fn variant_id(mut self, variant_id: &str) -> Self {
        self.0.set_query("variant_id", &variant_id);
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
paginated!(
    TransformationsListTransformations,
    StockTransformationPageDto,
    items
);

operation! {
    /// Chamada de `stock().warehouses().list_warehouses`.
    WarehousesListWarehouses -> StockWarehousePageDto
}
impl WarehousesListWarehouses {
    /// Inclui depósitos inativos (default false)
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
paginated!(WarehousesListWarehouses, StockWarehousePageDto, items);
