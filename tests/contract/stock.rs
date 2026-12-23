// Gerado por scripts/generate.ts. Não edite.

use crate::harness::{self, Contract};

#[test]
fn types() {
    let mut t = Contract::shapes();
    t.shape::<ferrazio::stock::AcceptReceiptDivergenceBody>("AcceptReceiptDivergenceBody");
    t.shape::<ferrazio::stock::AttachRemittanceDocumentBody>("AttachRemittanceDocumentBody");
    t.shape::<ferrazio::stock::AwardQuotationBody>("AwardQuotationBody");
    t.shape::<ferrazio::stock::BinLevelBody>("BinLevelBody");
    t.shape::<ferrazio::stock::CancelBody>("CancelBody");
    t.shape::<ferrazio::stock::CancelPurchaseOrderBody>("CancelPurchaseOrderBody");
    t.shape::<ferrazio::stock::CancelSourcingBody>("CancelSourcingBody");
    t.shape::<ferrazio::stock::CancelSupplierReturnBody>("CancelSupplierReturnBody");
    t.shape::<ferrazio::stock::CancelTransferOrderBody>("CancelTransferOrderBody");
    t.shape::<ferrazio::stock::ComputeAbcBody>("ComputeAbcBody");
    t.shape::<ferrazio::stock::ConfirmReservationBody>("ConfirmReservationBody");
    t.shape::<ferrazio::stock::CostAdjustmentLineBody>("CostAdjustmentLineBody");
    t.shape::<ferrazio::stock::CountLineBody>("CountLineBody");
    t.shape::<ferrazio::stock::CreateBinBody>("CreateBinBody");
    t.shape::<ferrazio::stock::CreatePurchaseOrderBody>("CreatePurchaseOrderBody");
    t.shape::<ferrazio::stock::CreatePurchaseRequestBody>("CreatePurchaseRequestBody");
    t.shape::<ferrazio::stock::CreateQuotationBody>("CreateQuotationBody");
    t.shape::<ferrazio::stock::CreateReceiptBody>("CreateReceiptBody");
    t.shape::<ferrazio::stock::CreateSupplierReturnBody>("CreateSupplierReturnBody");
    t.shape::<ferrazio::stock::CreateTransferOrderBody>("CreateTransferOrderBody");
    t.shape::<ferrazio::stock::CreateTransformationBody>("CreateTransformationBody");
    t.shape::<ferrazio::stock::CreateTransformationFromBomBody>("CreateTransformationFromBomBody");
    t.shape::<ferrazio::stock::CreateWarehouseBody>("CreateWarehouseBody");
    t.shape::<ferrazio::stock::EmailPurchaseOrderBody>("EmailPurchaseOrderBody");
    t.shape::<ferrazio::stock::IssueSupplierReturnDocumentBody>("IssueSupplierReturnDocumentBody");
    t.shape::<ferrazio::stock::LinkReceiptPurchaseOrderBody>("LinkReceiptPurchaseOrderBody");
    t.shape::<ferrazio::stock::LotCustomValueBody>("LotCustomValueBody");
    t.shape::<ferrazio::stock::LotRefBody>("LotRefBody");
    t.shape::<ferrazio::stock::ManualLineBody>("ManualLineBody");
    t.shape::<ferrazio::stock::OpenInventoryBody>("OpenInventoryBody");
    t.shape::<ferrazio::stock::OrderPurchaseRequestBody>("OrderPurchaseRequestBody");
    t.shape::<ferrazio::stock::PosReturnLineBody>("PosReturnLineBody");
    t.shape::<ferrazio::stock::PosSaleLineBody>("PosSaleLineBody");
    t.shape::<ferrazio::stock::PostInventoryBody>("PostInventoryBody");
    t.shape::<ferrazio::stock::PostMovementBody>("PostMovementBody");
    t.shape::<ferrazio::stock::PostPosReturnBody>("PostPosReturnBody");
    t.shape::<ferrazio::stock::PostPosSaleBody>("PostPosSaleBody");
    t.shape::<ferrazio::stock::PostReceiptBody>("PostReceiptBody");
    t.shape::<ferrazio::stock::PostSupplierReturnBody>("PostSupplierReturnBody");
    t.shape::<ferrazio::stock::PostTransformationBody>("PostTransformationBody");
    t.shape::<ferrazio::stock::ProductionCancelOrder>("ProductionCancelOrder");
    t.shape::<ferrazio::stock::ProductionCompleteOrder>("ProductionCompleteOrder");
    t.shape::<ferrazio::stock::ProductionCreateOrder>("ProductionCreateOrder");
    t.shape::<ferrazio::stock::ProductionMaterialNeed>("ProductionMaterialNeed");
    t.shape::<ferrazio::stock::ProductionMaterialPlan>("ProductionMaterialPlan");
    t.shape::<ferrazio::stock::ProductionMrpLine>("ProductionMrpLine");
    t.shape::<ferrazio::stock::ProductionMrpRequest>("ProductionMrpRequest");
    t.shape::<ferrazio::stock::ProductionMrpRequestCreated>("ProductionMrpRequestCreated");
    t.shape::<ferrazio::stock::ProductionOrder>("ProductionOrder");
    t.shape::<ferrazio::stock::ProductionOrderLine>("ProductionOrderLine");
    t.shape::<ferrazio::stock::ProductionOrderOperation>("ProductionOrderOperation");
    t.shape::<ferrazio::stock::ProductionOrderStatus>("ProductionOrderStatus");
    t.shape::<ferrazio::stock::ProductionOrdersPage>("ProductionOrdersPage");
    t.shape::<ferrazio::stock::ProductionReport>("ProductionReport");
    t.shape::<ferrazio::stock::ProductionReportOperation>("ProductionReportOperation");
    t.shape::<ferrazio::stock::ProductionRouting>("ProductionRouting");
    t.shape::<ferrazio::stock::ProductionRoutingDraft>("ProductionRoutingDraft");
    t.shape::<ferrazio::stock::ProductionRoutingOperation>("ProductionRoutingOperation");
    t.shape::<ferrazio::stock::ProductionRoutingOperationDraft>("ProductionRoutingOperationDraft");
    t.shape::<ferrazio::stock::ProductionRoutingsPage>("ProductionRoutingsPage");
    t.shape::<ferrazio::stock::ProductionUpdateOrder>("ProductionUpdateOrder");
    t.shape::<ferrazio::stock::ProductionWorkCenter>("ProductionWorkCenter");
    t.shape::<ferrazio::stock::ProductionWorkCenterDraft>("ProductionWorkCenterDraft");
    t.shape::<ferrazio::stock::ProductionWorkCenterLoad>("ProductionWorkCenterLoad");
    t.shape::<ferrazio::stock::ProductionWorkCentersPage>("ProductionWorkCentersPage");
    t.shape::<ferrazio::stock::PurchaseAutomationBody>("PurchaseAutomationBody");
    t.shape::<ferrazio::stock::PurchaseMatchConfigBody>("PurchaseMatchConfigBody");
    t.shape::<ferrazio::stock::PurchaseOrderLineBody>("PurchaseOrderLineBody");
    t.shape::<ferrazio::stock::PutQuotationProposalBody>("PutQuotationProposalBody");
    t.shape::<ferrazio::stock::PutSupplierItemBody>("PutSupplierItemBody");
    t.shape::<ferrazio::stock::QuotationAwardChoiceBody>("QuotationAwardChoiceBody");
    t.shape::<ferrazio::stock::QuotationPriceBody>("QuotationPriceBody");
    t.shape::<ferrazio::stock::ReceiveLineBody>("ReceiveLineBody");
    t.shape::<ferrazio::stock::ReceiveTransferOrderBody>("ReceiveTransferOrderBody");
    t.shape::<ferrazio::stock::RecordCostAdjustmentBody>("RecordCostAdjustmentBody");
    t.shape::<ferrazio::stock::RelocateBody>("RelocateBody");
    t.shape::<ferrazio::stock::RemittanceConfigBody>("RemittanceConfigBody");
    t.shape::<ferrazio::stock::ReserveBody>("ReserveBody");
    t.shape::<ferrazio::stock::ReverseBody>("ReverseBody");
    t.shape::<ferrazio::stock::SerialVehicleBody>("SerialVehicleBody");
    t.shape::<ferrazio::stock::SetAccountingBody>("SetAccountingBody");
    t.shape::<ferrazio::stock::SetAcquisitionBody>("SetAcquisitionBody");
    t.shape::<ferrazio::stock::SetBinLevelsBody>("SetBinLevelsBody");
    t.shape::<ferrazio::stock::SetCostingBody>("SetCostingBody");
    t.shape::<ferrazio::stock::SetDfeIngestionBody>("SetDfeIngestionBody");
    t.shape::<ferrazio::stock::SetLotCustomValuesBody>("SetLotCustomValuesBody");
    t.shape::<ferrazio::stock::SetReceiptExpensesBody>("SetReceiptExpensesBody");
    t.shape::<ferrazio::stock::SetReplenishmentPolicyBody>("SetReplenishmentPolicyBody");
    t.shape::<ferrazio::stock::SourcingLineBody>("SourcingLineBody");
    t.shape::<ferrazio::stock::StockAbcClass>("StockAbcClass");
    t.shape::<ferrazio::stock::StockAbcCriterion>("StockAbcCriterion");
    t.shape::<ferrazio::stock::StockAbcCurveDto>("StockAbcCurveDto");
    t.shape::<ferrazio::stock::StockAbcEntryDto>("StockAbcEntryDto");
    t.shape::<ferrazio::stock::StockAccountingConfigDto>("StockAccountingConfigDto");
    t.shape::<ferrazio::stock::StockAccountingStatus>("StockAccountingStatus");
    t.shape::<ferrazio::stock::StockAcquisitionConfigDto>("StockAcquisitionConfigDto");
    t.shape::<ferrazio::stock::StockAddressingMode>("StockAddressingMode");
    t.shape::<ferrazio::stock::StockAllocationCriterion>("StockAllocationCriterion");
    t.shape::<ferrazio::stock::StockBalanceDiscrepancyDto>("StockBalanceDiscrepancyDto");
    t.shape::<ferrazio::stock::StockBalanceDto>("StockBalanceDto");
    t.shape::<ferrazio::stock::StockBalancePageDto>("StockBalancePageDto");
    t.shape::<ferrazio::stock::StockBinBalanceDto>("StockBinBalanceDto");
    t.shape::<ferrazio::stock::StockBinBalancePageDto>("StockBinBalancePageDto");
    t.shape::<ferrazio::stock::StockBinConsistencyDto>("StockBinConsistencyDto");
    t.shape::<ferrazio::stock::StockBinDivergenceDto>("StockBinDivergenceDto");
    t.shape::<ferrazio::stock::StockBinDto>("StockBinDto");
    t.shape::<ferrazio::stock::StockBinLevelDto>("StockBinLevelDto");
    t.shape::<ferrazio::stock::StockBinLevelPageDto>("StockBinLevelPageDto");
    t.shape::<ferrazio::stock::StockBinMovementDto>("StockBinMovementDto");
    t.shape::<ferrazio::stock::StockBinMovementPageDto>("StockBinMovementPageDto");
    t.shape::<ferrazio::stock::StockBinPageDto>("StockBinPageDto");
    t.shape::<ferrazio::stock::StockBinType>("StockBinType");
    t.shape::<ferrazio::stock::StockConsistencyDto>("StockConsistencyDto");
    t.shape::<ferrazio::stock::StockCostAdjustmentDto>("StockCostAdjustmentDto");
    t.shape::<ferrazio::stock::StockCostAdjustmentKind>("StockCostAdjustmentKind");
    t.shape::<ferrazio::stock::StockCostAdjustmentLayerDto>("StockCostAdjustmentLayerDto");
    t.shape::<ferrazio::stock::StockCostAdjustmentLineDto>("StockCostAdjustmentLineDto");
    t.shape::<ferrazio::stock::StockCostAdjustmentListDto>("StockCostAdjustmentListDto");
    t.shape::<ferrazio::stock::StockCostingConfigDto>("StockCostingConfigDto");
    t.shape::<ferrazio::stock::StockCostingMethod>("StockCostingMethod");
    t.shape::<ferrazio::stock::StockCustomValue>("StockCustomValue");
    t.shape::<ferrazio::stock::StockDfeIngestionConfigDto>("StockDfeIngestionConfigDto");
    t.shape::<ferrazio::stock::StockExpenseAllocation>("StockExpenseAllocation");
    t.shape::<ferrazio::stock::StockFiscalStatus>("StockFiscalStatus");
    t.shape::<ferrazio::stock::StockInventoryDto>("StockInventoryDto");
    t.shape::<ferrazio::stock::StockInventoryItemDto>("StockInventoryItemDto");
    t.shape::<ferrazio::stock::StockInventoryPageDto>("StockInventoryPageDto");
    t.shape::<ferrazio::stock::StockInventoryScope>("StockInventoryScope");
    t.shape::<ferrazio::stock::StockInventoryStatus>("StockInventoryStatus");
    t.shape::<ferrazio::stock::StockLotCustomValueDto>("StockLotCustomValueDto");
    t.shape::<ferrazio::stock::StockLotCustomValuesDto>("StockLotCustomValuesDto");
    t.shape::<ferrazio::stock::StockLotDto>("StockLotDto");
    t.shape::<ferrazio::stock::StockLotFieldType>("StockLotFieldType");
    t.shape::<ferrazio::stock::StockLotPageDto>("StockLotPageDto");
    t.shape::<ferrazio::stock::StockLotTraceDto>("StockLotTraceDto");
    t.shape::<ferrazio::stock::StockMovementAllocationDto>("StockMovementAllocationDto");
    t.shape::<ferrazio::stock::StockMovementDto>("StockMovementDto");
    t.shape::<ferrazio::stock::StockMovementPageDto>("StockMovementPageDto");
    t.shape::<ferrazio::stock::StockMovementType>("StockMovementType");
    t.shape::<ferrazio::stock::StockOriginType>("StockOriginType");
    t.shape::<ferrazio::stock::StockPendingInboundDocumentDto>("StockPendingInboundDocumentDto");
    t.shape::<ferrazio::stock::StockPendingInboundDocumentPageDto>(
        "StockPendingInboundDocumentPageDto",
    );
    t.shape::<ferrazio::stock::StockPendingInboundReason>("StockPendingInboundReason");
    t.shape::<ferrazio::stock::StockPolicySource>("StockPolicySource");
    t.shape::<ferrazio::stock::StockPosBatchDto>("StockPosBatchDto");
    t.shape::<ferrazio::stock::StockPosBatchKind>("StockPosBatchKind");
    t.shape::<ferrazio::stock::StockPosReturnLineDto>("StockPosReturnLineDto");
    t.shape::<ferrazio::stock::StockProductionOperationStatus>("StockProductionOperationStatus");
    t.shape::<ferrazio::stock::StockPurchaseAutoError>("StockPurchaseAutoError");
    t.shape::<ferrazio::stock::StockPurchaseAutomationDto>("StockPurchaseAutomationDto");
    t.shape::<ferrazio::stock::StockPurchaseAutomationMode>("StockPurchaseAutomationMode");
    t.shape::<ferrazio::stock::StockPurchaseDivergenceDto>("StockPurchaseDivergenceDto");
    t.shape::<ferrazio::stock::StockPurchaseDivergenceKind>("StockPurchaseDivergenceKind");
    t.shape::<ferrazio::stock::StockPurchaseMatchConfigDto>("StockPurchaseMatchConfigDto");
    t.shape::<ferrazio::stock::StockPurchaseOrderDto>("StockPurchaseOrderDto");
    t.shape::<ferrazio::stock::StockPurchaseOrderItemDto>("StockPurchaseOrderItemDto");
    t.shape::<ferrazio::stock::StockPurchaseOrderListDto>("StockPurchaseOrderListDto");
    t.shape::<ferrazio::stock::StockPurchaseOrderOrigin>("StockPurchaseOrderOrigin");
    t.shape::<ferrazio::stock::StockPurchaseOrderPageDto>("StockPurchaseOrderPageDto");
    t.shape::<ferrazio::stock::StockPurchaseOrderStatus>("StockPurchaseOrderStatus");
    t.shape::<ferrazio::stock::StockPurchaseRequestDto>("StockPurchaseRequestDto");
    t.shape::<ferrazio::stock::StockPurchaseRequestItemDto>("StockPurchaseRequestItemDto");
    t.shape::<ferrazio::stock::StockPurchaseRequestOrderedDto>("StockPurchaseRequestOrderedDto");
    t.shape::<ferrazio::stock::StockPurchaseRequestOrigin>("StockPurchaseRequestOrigin");
    t.shape::<ferrazio::stock::StockPurchaseRequestPageDto>("StockPurchaseRequestPageDto");
    t.shape::<ferrazio::stock::StockPurchaseRequestStatus>("StockPurchaseRequestStatus");
    t.shape::<ferrazio::stock::StockQuotationAwardDto>("StockQuotationAwardDto");
    t.shape::<ferrazio::stock::StockQuotationDto>("StockQuotationDto");
    t.shape::<ferrazio::stock::StockQuotationItemDto>("StockQuotationItemDto");
    t.shape::<ferrazio::stock::StockQuotationPageDto>("StockQuotationPageDto");
    t.shape::<ferrazio::stock::StockQuotationPriceDto>("StockQuotationPriceDto");
    t.shape::<ferrazio::stock::StockQuotationProposalDto>("StockQuotationProposalDto");
    t.shape::<ferrazio::stock::StockQuotationStatus>("StockQuotationStatus");
    t.shape::<ferrazio::stock::StockReceiptDto>("StockReceiptDto");
    t.shape::<ferrazio::stock::StockReceiptItemDto>("StockReceiptItemDto");
    t.shape::<ferrazio::stock::StockReceiptMatchDto>("StockReceiptMatchDto");
    t.shape::<ferrazio::stock::StockReceiptPageDto>("StockReceiptPageDto");
    t.shape::<ferrazio::stock::StockReceiptPostDto>("StockReceiptPostDto");
    t.shape::<ferrazio::stock::StockReceiptSource>("StockReceiptSource");
    t.shape::<ferrazio::stock::StockReceiptStatus>("StockReceiptStatus");
    t.shape::<ferrazio::stock::StockRelocationDto>("StockRelocationDto");
    t.shape::<ferrazio::stock::StockRemittanceAttemptDto>("StockRemittanceAttemptDto");
    t.shape::<ferrazio::stock::StockRemittanceAttemptStatus>("StockRemittanceAttemptStatus");
    t.shape::<ferrazio::stock::StockRemittanceConfigDto>("StockRemittanceConfigDto");
    t.shape::<ferrazio::stock::StockRemittanceEnvironment>("StockRemittanceEnvironment");
    t.shape::<ferrazio::stock::StockReplenishmentPolicyDto>("StockReplenishmentPolicyDto");
    t.shape::<ferrazio::stock::StockReplenishmentPolicyPageDto>("StockReplenishmentPolicyPageDto");
    t.shape::<ferrazio::stock::StockReplenishmentSuggestionDto>("StockReplenishmentSuggestionDto");
    t.shape::<ferrazio::stock::StockReplenishmentSuggestionPageDto>(
        "StockReplenishmentSuggestionPageDto",
    );
    t.shape::<ferrazio::stock::StockReservationCancelDto>("StockReservationCancelDto");
    t.shape::<ferrazio::stock::StockReservationDto>("StockReservationDto");
    t.shape::<ferrazio::stock::StockReservationPageDto>("StockReservationPageDto");
    t.shape::<ferrazio::stock::StockReservationStatus>("StockReservationStatus");
    t.shape::<ferrazio::stock::StockSerialDto>("StockSerialDto");
    t.shape::<ferrazio::stock::StockSerialPageDto>("StockSerialPageDto");
    t.shape::<ferrazio::stock::StockSerialStatus>("StockSerialStatus");
    t.shape::<ferrazio::stock::StockSerialVehicleDto>("StockSerialVehicleDto");
    t.shape::<ferrazio::stock::StockSuggestionReason>("StockSuggestionReason");
    t.shape::<ferrazio::stock::StockSupplierItemDto>("StockSupplierItemDto");
    t.shape::<ferrazio::stock::StockSupplierItemPageDto>("StockSupplierItemPageDto");
    t.shape::<ferrazio::stock::StockSupplierReturnDto>("StockSupplierReturnDto");
    t.shape::<ferrazio::stock::StockSupplierReturnFiscalRequestDto>(
        "StockSupplierReturnFiscalRequestDto",
    );
    t.shape::<ferrazio::stock::StockSupplierReturnFiscalRequestStatus>(
        "StockSupplierReturnFiscalRequestStatus",
    );
    t.shape::<ferrazio::stock::StockSupplierReturnItemDto>("StockSupplierReturnItemDto");
    t.shape::<ferrazio::stock::StockSupplierReturnPageDto>("StockSupplierReturnPageDto");
    t.shape::<ferrazio::stock::StockSupplierReturnStatus>("StockSupplierReturnStatus");
    t.shape::<ferrazio::stock::StockSupplierScorecardDto>("StockSupplierScorecardDto");
    t.shape::<ferrazio::stock::StockSupplierScorecardPageDto>("StockSupplierScorecardPageDto");
    t.shape::<ferrazio::stock::StockTaxCreditMode>("StockTaxCreditMode");
    t.shape::<ferrazio::stock::StockTransferDto>("StockTransferDto");
    t.shape::<ferrazio::stock::StockTransferOrderDetailDto>("StockTransferOrderDetailDto");
    t.shape::<ferrazio::stock::StockTransferOrderDto>("StockTransferOrderDto");
    t.shape::<ferrazio::stock::StockTransferOrderLineDto>("StockTransferOrderLineDto");
    t.shape::<ferrazio::stock::StockTransferOrderPageDto>("StockTransferOrderPageDto");
    t.shape::<ferrazio::stock::StockTransferOrderReceiptDto>("StockTransferOrderReceiptDto");
    t.shape::<ferrazio::stock::StockTransferOrderStatus>("StockTransferOrderStatus");
    t.shape::<ferrazio::stock::StockTransformationDisposition>("StockTransformationDisposition");
    t.shape::<ferrazio::stock::StockTransformationDto>("StockTransformationDto");
    t.shape::<ferrazio::stock::StockTransformationLineDto>("StockTransformationLineDto");
    t.shape::<ferrazio::stock::StockTransformationPageDto>("StockTransformationPageDto");
    t.shape::<ferrazio::stock::StockTransformationSide>("StockTransformationSide");
    t.shape::<ferrazio::stock::StockTransformationStatus>("StockTransformationStatus");
    t.shape::<ferrazio::stock::StockVehicleCondition>("StockVehicleCondition");
    t.shape::<ferrazio::stock::StockVehicleRestriction>("StockVehicleRestriction");
    t.shape::<ferrazio::stock::StockVehicleVinCondition>("StockVehicleVinCondition");
    t.shape::<ferrazio::stock::StockWarehouseDto>("StockWarehouseDto");
    t.shape::<ferrazio::stock::StockWarehousePageDto>("StockWarehousePageDto");
    t.shape::<ferrazio::stock::SubmitCountBody>("SubmitCountBody");
    t.shape::<ferrazio::stock::SuggestCostAdjustmentPayableBody>(
        "SuggestCostAdjustmentPayableBody",
    );
    t.shape::<ferrazio::stock::SupplierReturnLineBody>("SupplierReturnLineBody");
    t.shape::<ferrazio::stock::TransferBody>("TransferBody");
    t.shape::<ferrazio::stock::TransferOrderLineBody>("TransferOrderLineBody");
    t.shape::<ferrazio::stock::TransformationLineBody>("TransformationLineBody");
    t.shape::<ferrazio::stock::TransformationReasonBody>("TransformationReasonBody");
    t.shape::<ferrazio::stock::UpdateBinBody>("UpdateBinBody");
    t.shape::<ferrazio::stock::UpdateReceiptItemBody>("UpdateReceiptItemBody");
    t.shape::<ferrazio::stock::UpdateWarehouseBody>("UpdateWarehouseBody");
    t.shape::<ferrazio::stock::VariantPriceBody>("VariantPriceBody");
    t.shape::<ferrazio::stock::WaiveRemittanceBody>("WaiveRemittanceBody");
    t.shape::<ferrazio::stock::SheetImportBody>("SheetImportBody");
    t.shape::<ferrazio::stock::SheetImportKeyDto>("SheetImportKeyDto");
    t.shape::<ferrazio::stock::SheetImportRejectionDto>("SheetImportRejectionDto");
    t.shape::<ferrazio::stock::SheetImportReportDto>("SheetImportReportDto");
    t.finish();
}

#[tokio::test]
async fn calls_0() {
    let mut t = Contract::calls().await;
    t.call(
        "GET",
        "/v1/stock/accounting",
        "/v1/stock/accounting",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .accounting()
                    .get_accounting()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/acquisition",
        "/v1/stock/acquisition",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .accounting()
                    .get_acquisition()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/accounting/pending",
        "/v1/stock/accounting/pending",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .accounting()
                    .list_pending_accounting()
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/stock/accounting",
        "/v1/stock/accounting",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .accounting()
                    .set_accounting(&harness::sample("SetAccountingBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/stock/acquisition",
        "/v1/stock/acquisition",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .accounting()
                    .set_acquisition(&harness::sample("SetAcquisitionBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/consistency/bins",
        "/v1/stock/consistency/bins",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .addressing()
                    .check_bin_consistency()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call("POST", "/v1/stock/bins", "/v1/stock/bins", &[], &[], |fz| {
        Box::pin(async move {
            fz.stock()
                .addressing()
                .create_bin(&harness::sample("CreateBinBody"))
                .send()
                .await
                .map(drop)
        })
    })
    .await;
    t.call(
        "DELETE",
        "/v1/stock/warehouses/{id}/addressing",
        "/v1/stock/warehouses/s%201/addressing",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .addressing()
                    .disable_addressing("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/warehouses/{id}/addressing",
        "/v1/stock/warehouses/s%201/addressing",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .addressing()
                    .enable_addressing("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/bins/{id}",
        "/v1/stock/bins/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .addressing()
                    .get_bin("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/bin-balances",
        "/v1/stock/bin-balances",
        &["warehouse_id=s 1", "variant_id=s 1", "bin_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .addressing()
                    .list_bin_balances("s 1")
                    .variant_id("s 1")
                    .bin_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/warehouses/{id}/bin-levels",
        "/v1/stock/warehouses/s%201/bin-levels",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .addressing()
                    .list_bin_levels("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/bin-movements",
        "/v1/stock/bin-movements",
        &["warehouse_id=s 1", "variant_id=s 1", "bin_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .addressing()
                    .list_bin_movements("s 1")
                    .variant_id("s 1")
                    .bin_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/bins",
        "/v1/stock/bins",
        &[
            "warehouse_id=s 1",
            "path_prefix=s 1",
            "only_active=true",
            "after_id=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .addressing()
                    .list_bins("s 1")
                    .path_prefix("s 1")
                    .only_active(true)
                    .after_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/relocations",
        "/v1/stock/relocations",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .addressing()
                    .relocate_stock(&harness::sample("RelocateBody"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/stock/warehouses/{id}/bin-levels",
        "/v1/stock/warehouses/s%201/bin-levels",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .addressing()
                    .set_bin_levels("s 1", &harness::sample("SetBinLevelsBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/stock/bins/{id}",
        "/v1/stock/bins/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .addressing()
                    .update_bin("s 1", &harness::sample("UpdateBinBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/consistency",
        "/v1/stock/consistency",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .audit()
                    .check_consistency()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/balances/{variant_id}",
        "/v1/stock/balances/s%201",
        &["warehouse_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .balances()
                    .get_balance("s 1")
                    .warehouse_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/balances",
        "/v1/stock/balances",
        &[
            "product_id=s 1",
            "warehouse_id=s 1",
            "only_with_stock=true",
            "group_by_lot=true",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .balances()
                    .list_balances()
                    .product_id("s 1")
                    .warehouse_id("s 1")
                    .only_with_stock(true)
                    .group_by_lot(true)
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/costing",
        "/v1/stock/costing",
        &["product_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .costing()
                    .get_costing()
                    .product_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/stock/costing",
        "/v1/stock/costing",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .costing()
                    .set_costing(&harness::sample("SetCostingBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/inventories/{id}/cancel",
        "/v1/stock/inventories/s%201/cancel",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .inventories()
                    .cancel_inventory("s 1", &harness::sample("CancelBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/inventories/{id}",
        "/v1/stock/inventories/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .inventories()
                    .get_inventory("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/inventories",
        "/v1/stock/inventories",
        &[
            "warehouse_id=s 1",
            "status=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .inventories()
                    .list_inventories()
                    .warehouse_id("s 1")
                    .status("s 1")
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/inventories",
        "/v1/stock/inventories",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .inventories()
                    .open_inventory(&harness::sample("OpenInventoryBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/inventories/{id}/post",
        "/v1/stock/inventories/s%201/post",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .inventories()
                    .post_inventory("s 1", &harness::sample("PostInventoryBody"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/inventories/{id}/count",
        "/v1/stock/inventories/s%201/count",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .inventories()
                    .submit_count("s 1", &harness::sample("SubmitCountBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/serials/{id}/vehicle",
        "/v1/stock/serials/s%201/vehicle",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .lots()
                    .get_serial_vehicle("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/lots/expiring",
        "/v1/stock/lots/expiring",
        &[
            "within_days=7",
            "warehouse_id=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .lots()
                    .list_expiring_lots()
                    .within_days(7)
                    .warehouse_id("s 1")
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/lots",
        "/v1/stock/lots",
        &[
            "variant_id=s 1",
            "warehouse_id=s 1",
            "only_with_stock=true",
            "include_expired=true",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .lots()
                    .list_lots()
                    .variant_id("s 1")
                    .warehouse_id("s 1")
                    .only_with_stock(true)
                    .include_expired(true)
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/serials",
        "/v1/stock/serials",
        &[
            "variant_id=s 1",
            "status=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .lots()
                    .list_serials()
                    .variant_id("s 1")
                    .status("s 1")
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/stock/serials/{id}/vehicle",
        "/v1/stock/serials/s%201/vehicle",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .lots()
                    .put_serial_vehicle("s 1", &harness::sample("SerialVehicleBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/stock/lots/{id}/custom-values",
        "/v1/stock/lots/s%201/custom-values",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .lots()
                    .set_lot_custom_values("s 1", &harness::sample("SetLotCustomValuesBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/stock/serials/{id}/custom-values",
        "/v1/stock/serials/s%201/custom-values",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .lots()
                    .set_serial_custom_values("s 1", &harness::sample("SetLotCustomValuesBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/lots/{id}/trace",
        "/v1/stock/lots/s%201/trace",
        &[],
        &[],
        |fz| Box::pin(async move { fz.stock().lots().trace_lot("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/movements/{id}",
        "/v1/stock/movements/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .movements()
                    .get_movement("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/opening-balance/import",
        "/v1/stock/opening-balance/import",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .movements()
                    .import_opening_balance(&harness::sample("SheetImportBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/movements",
        "/v1/stock/movements",
        &[
            "variant_id=s 1",
            "warehouse_id=s 1",
            "origin_ref=s 1",
            "movement_type=s 1",
            "origin_type=s 1",
            "lot_id=s 1",
            "from=s 1",
            "to=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .movements()
                    .list_movements()
                    .variant_id("s 1")
                    .warehouse_id("s 1")
                    .origin_ref("s 1")
                    .movement_type("s 1")
                    .origin_type("s 1")
                    .lot_id("s 1")
                    .from("s 1")
                    .to("s 1")
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/movements",
        "/v1/stock/movements",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .movements()
                    .post_movement(&harness::sample("PostMovementBody"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}

#[tokio::test]
async fn calls_1() {
    let mut t = Contract::calls().await;
    t.call(
        "POST",
        "/v1/stock/movements/{id}/reverse",
        "/v1/stock/movements/s%201/reverse",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .movements()
                    .reverse_movement("s 1", &harness::sample("ReverseBody"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/pos/batches/{id}",
        "/v1/stock/pos/batches/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.stock().pdv().get_pos_batch("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/pos/returns",
        "/v1/stock/pos/returns",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .pdv()
                    .post_pos_return(&harness::sample("PostPosReturnBody"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/pos/sales",
        "/v1/stock/pos/sales",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .pdv()
                    .post_pos_sale(&harness::sample("PostPosSaleBody"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/production/orders/{id}/cancel",
        "/v1/stock/production/orders/s%201/cancel",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .production()
                    .cancel_order("s 1", &harness::sample("ProductionCancelOrder"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/production/orders/{id}/complete",
        "/v1/stock/production/orders/s%201/complete",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .production()
                    .complete_order("s 1", &harness::sample("ProductionCompleteOrder"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/production/mrp/requests",
        "/v1/stock/production/mrp/requests",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .production()
                    .create_mrp_request(&harness::sample("ProductionMrpRequest"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/production/orders",
        "/v1/stock/production/orders",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .production()
                    .create_order(&harness::sample("ProductionCreateOrder"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/production/routings",
        "/v1/stock/production/routings",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .production()
                    .create_routing(&harness::sample("ProductionRoutingDraft"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/production/work-centers",
        "/v1/stock/production/work-centers",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .production()
                    .create_work_center(&harness::sample("ProductionWorkCenterDraft"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/production/orders/{id}",
        "/v1/stock/production/orders/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .production()
                    .get_order("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/production/routings/{id}",
        "/v1/stock/production/routings/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .production()
                    .get_routing("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/production/orders",
        "/v1/stock/production/orders",
        &[
            "warehouse_id=s 1",
            "status=planned",
            "variant_id=s 1",
            "open_only=true",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .production()
                    .list_orders()
                    .warehouse_id("s 1")
                    .status(ferrazio::stock::ProductionOrderStatus::from("planned"))
                    .variant_id("s 1")
                    .open_only(true)
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/production/routings",
        "/v1/stock/production/routings",
        &["include_inactive=true", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .production()
                    .list_routings()
                    .include_inactive(true)
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/production/work-centers",
        "/v1/stock/production/work-centers",
        &["include_inactive=true", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .production()
                    .list_work_centers()
                    .include_inactive(true)
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/production/mrp",
        "/v1/stock/production/mrp",
        &["warehouse_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .production()
                    .plan_materials()
                    .warehouse_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/production/orders/{id}/release",
        "/v1/stock/production/orders/s%201/release",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .production()
                    .release_order("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/production/orders/{id}/reports",
        "/v1/stock/production/orders/s%201/reports",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .production()
                    .report_operation("s 1", &harness::sample("ProductionReportOperation"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/stock/production/orders/{id}",
        "/v1/stock/production/orders/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .production()
                    .update_order("s 1", &harness::sample("ProductionUpdateOrder"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/stock/production/routings/{id}",
        "/v1/stock/production/routings/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .production()
                    .update_routing("s 1", &harness::sample("ProductionRoutingDraft"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/stock/production/work-centers/{id}",
        "/v1/stock/production/work-centers/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .production()
                    .update_work_center("s 1", &harness::sample("ProductionWorkCenterDraft"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/receipts/{id}/accept-divergence",
        "/v1/stock/receipts/s%201/accept-divergence",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .purchasing()
                    .accept_receipt_divergence(
                        "s 1",
                        &harness::sample("AcceptReceiptDivergenceBody"),
                    )
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/quotations/{id}/award",
        "/v1/stock/quotations/s%201/award",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .purchasing()
                    .award_quotation("s 1", &harness::sample("AwardQuotationBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/purchase-orders/{id}/cancel",
        "/v1/stock/purchase-orders/s%201/cancel",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .purchasing()
                    .cancel_purchase_order("s 1", &harness::sample("CancelPurchaseOrderBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/purchase-requests/{id}/cancel",
        "/v1/stock/purchase-requests/s%201/cancel",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .purchasing()
                    .cancel_purchase_request("s 1", &harness::sample("CancelSourcingBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/quotations/{id}/cancel",
        "/v1/stock/quotations/s%201/cancel",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .purchasing()
                    .cancel_quotation("s 1", &harness::sample("CancelSourcingBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/purchase-orders/{id}/close",
        "/v1/stock/purchase-orders/s%201/close",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .purchasing()
                    .close_purchase_order("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/purchase-orders",
        "/v1/stock/purchase-orders",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .purchasing()
                    .create_purchase_order(&harness::sample("CreatePurchaseOrderBody"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/purchase-requests",
        "/v1/stock/purchase-requests",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .purchasing()
                    .create_purchase_request(&harness::sample("CreatePurchaseRequestBody"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/quotations",
        "/v1/stock/quotations",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .purchasing()
                    .create_quotation(&harness::sample("CreateQuotationBody"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/stock/quotations/{id}/proposals/{proposal_id}",
        "/v1/stock/quotations/s%201/proposals/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .purchasing()
                    .delete_quotation_proposal("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/stock/supplier-items/{id}",
        "/v1/stock/supplier-items/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .purchasing()
                    .delete_supplier_item("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/purchase-orders/{id}/email",
        "/v1/stock/purchase-orders/s%201/email",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .purchasing()
                    .email_purchase_order("s 1", &harness::sample("EmailPurchaseOrderBody"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/purchase-automation",
        "/v1/stock/purchase-automation",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .purchasing()
                    .get_purchase_automation()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/purchase-match-config",
        "/v1/stock/purchase-match-config",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .purchasing()
                    .get_purchase_match_config()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/purchase-orders/{id}",
        "/v1/stock/purchase-orders/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .purchasing()
                    .get_purchase_order("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/purchase-requests/{id}",
        "/v1/stock/purchase-requests/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .purchasing()
                    .get_purchase_request("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/quotations/{id}",
        "/v1/stock/quotations/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .purchasing()
                    .get_quotation("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/receipts/{id}/match",
        "/v1/stock/receipts/s%201/match",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .purchasing()
                    .get_receipt_match("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/stock/receipts/{id}/purchase-order",
        "/v1/stock/receipts/s%201/purchase-order",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .purchasing()
                    .link_receipt_purchase_order(
                        "s 1",
                        &harness::sample("LinkReceiptPurchaseOrderBody"),
                    )
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}

#[tokio::test]
async fn calls_2() {
    let mut t = Contract::calls().await;
    t.call(
        "GET",
        "/v1/stock/purchase-orders",
        "/v1/stock/purchase-orders",
        &[
            "status=s 1",
            "supplier_person_id=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .purchasing()
                    .list_purchase_orders()
                    .status("s 1")
                    .supplier_person_id("s 1")
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/purchase-requests",
        "/v1/stock/purchase-requests",
        &[
            "status=s 1",
            "warehouse_id=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .purchasing()
                    .list_purchase_requests()
                    .status("s 1")
                    .warehouse_id("s 1")
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/quotations",
        "/v1/stock/quotations",
        &["status=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .purchasing()
                    .list_quotations()
                    .status("s 1")
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/receipts/{id}/purchase-orders",
        "/v1/stock/receipts/s%201/purchase-orders",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .purchasing()
                    .list_receipt_purchase_orders("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/supplier-items",
        "/v1/stock/supplier-items",
        &[
            "supplier_person_id=s 1",
            "variant_id=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .purchasing()
                    .list_supplier_items()
                    .supplier_person_id("s 1")
                    .variant_id("s 1")
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/supplier-scorecards",
        "/v1/stock/supplier-scorecards",
        &[
            "from=s 1",
            "to=s 1",
            "supplier_person_id=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .purchasing()
                    .list_supplier_scorecards()
                    .from("s 1")
                    .to("s 1")
                    .supplier_person_id("s 1")
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/purchase-requests/{id}/order",
        "/v1/stock/purchase-requests/s%201/order",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .purchasing()
                    .order_purchase_request("s 1", &harness::sample("OrderPurchaseRequestBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/purchase-orders/{id}/pdf",
        "/v1/stock/purchase-orders/s%201/pdf",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .purchasing()
                    .purchase_order_pdf("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/stock/purchase-automation",
        "/v1/stock/purchase-automation",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .purchasing()
                    .put_purchase_automation(&harness::sample("PurchaseAutomationBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/stock/purchase-match-config",
        "/v1/stock/purchase-match-config",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .purchasing()
                    .put_purchase_match_config(&harness::sample("PurchaseMatchConfigBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/stock/quotations/{id}/proposals",
        "/v1/stock/quotations/s%201/proposals",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .purchasing()
                    .put_quotation_proposal("s 1", &harness::sample("PutQuotationProposalBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/stock/supplier-items",
        "/v1/stock/supplier-items",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .purchasing()
                    .put_supplier_item(&harness::sample("PutSupplierItemBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/purchase-orders/{id}/send",
        "/v1/stock/purchase-orders/s%201/send",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .purchasing()
                    .send_purchase_order("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/purchase-orders/{id}/submit",
        "/v1/stock/purchase-orders/s%201/submit",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .purchasing()
                    .submit_purchase_order("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/receipts/{id}/cancel",
        "/v1/stock/receipts/s%201/cancel",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .receipts()
                    .cancel_receipt("s 1", &harness::sample("CancelBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/receipts/{id}/check",
        "/v1/stock/receipts/s%201/check",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .receipts()
                    .check_receipt("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/receipts",
        "/v1/stock/receipts",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .receipts()
                    .create_receipt(&harness::sample("CreateReceiptBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/receipts/{id}",
        "/v1/stock/receipts/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .receipts()
                    .get_receipt("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/receipts/{id}/cost-adjustments",
        "/v1/stock/receipts/s%201/cost-adjustments",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .receipts()
                    .list_cost_adjustments("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/receipts",
        "/v1/stock/receipts",
        &[
            "status=s 1",
            "supplier_person_id=s 1",
            "warehouse_id=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .receipts()
                    .list_receipts()
                    .status("s 1")
                    .supplier_person_id("s 1")
                    .warehouse_id("s 1")
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/receipts/{id}/post",
        "/v1/stock/receipts/s%201/post",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .receipts()
                    .post_receipt("s 1", &harness::sample("PostReceiptBody"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/receipts/{id}/cost-adjustments",
        "/v1/stock/receipts/s%201/cost-adjustments",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .receipts()
                    .record_cost_adjustment("s 1", &harness::sample("RecordCostAdjustmentBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/stock/receipts/{id}/expenses",
        "/v1/stock/receipts/s%201/expenses",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .receipts()
                    .set_receipt_expenses("s 1", &harness::sample("SetReceiptExpensesBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/receipts/{id}/cost-adjustments/{adjustment_id}/payable",
        "/v1/stock/receipts/s%201/cost-adjustments/s%201/payable",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .receipts()
                    .suggest_cost_adjustment_payable(
                        "s 1",
                        "s 1",
                        &harness::sample("SuggestCostAdjustmentPayableBody"),
                    )
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/stock/receipts/{id}/items/{item_id}",
        "/v1/stock/receipts/s%201/items/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .receipts()
                    .update_receipt_item("s 1", "s 1", &harness::sample("UpdateReceiptItemBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/dfe-ingestion",
        "/v1/stock/dfe-ingestion",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .receiving()
                    .get_dfe_ingestion()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/dfe-ingestion/pending",
        "/v1/stock/dfe-ingestion/pending",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .receiving()
                    .list_pending_inbound_documents()
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/stock/dfe-ingestion",
        "/v1/stock/dfe-ingestion",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .receiving()
                    .set_dfe_ingestion(&harness::sample("SetDfeIngestionBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/remittances/{id}/document",
        "/v1/stock/remittances/s%201/document",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .remittances()
                    .attach_remittance_document(
                        "s 1",
                        &harness::sample("AttachRemittanceDocumentBody"),
                    )
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/remittances/pending",
        "/v1/stock/remittances/pending",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .remittances()
                    .list_pending_remittances()
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/remittances/{id}/waive",
        "/v1/stock/remittances/s%201/waive",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .remittances()
                    .waive_remittance_document("s 1", &harness::sample("WaiveRemittanceBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/replenishment/abc",
        "/v1/stock/replenishment/abc",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .replenishment()
                    .compute_abc_curve(&harness::sample("ComputeAbcBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/replenishment/abc",
        "/v1/stock/replenishment/abc",
        &["warehouse_id=s 1", "criterion=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .replenishment()
                    .get_abc_curve()
                    .warehouse_id("s 1")
                    .criterion("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/replenishment/policies",
        "/v1/stock/replenishment/policies",
        &[
            "warehouse_id=s 1",
            "variant_id=s 1",
            "only_active=true",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .replenishment()
                    .list_replenishment_policies()
                    .warehouse_id("s 1")
                    .variant_id("s 1")
                    .only_active(true)
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/replenishment/suggestions",
        "/v1/stock/replenishment/suggestions",
        &[
            "warehouse_id=s 1",
            "variant_id=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .replenishment()
                    .list_replenishment_suggestions()
                    .warehouse_id("s 1")
                    .variant_id("s 1")
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/stock/replenishment/policies",
        "/v1/stock/replenishment/policies",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .replenishment()
                    .set_replenishment_policy(&harness::sample("SetReplenishmentPolicyBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/stock/reservations/{id}",
        "/v1/stock/reservations/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .reservations()
                    .cancel_reservation("s 1", &harness::sample("CancelBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/reservations/{id}/confirm",
        "/v1/stock/reservations/s%201/confirm",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .reservations()
                    .confirm_reservation("s 1", &harness::sample("ConfirmReservationBody"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/reservations",
        "/v1/stock/reservations",
        &[
            "variant_id=s 1",
            "warehouse_id=s 1",
            "status=s 1",
            "origin_ref=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .reservations()
                    .list_reservations()
                    .variant_id("s 1")
                    .warehouse_id("s 1")
                    .status("s 1")
                    .origin_ref("s 1")
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/reservations",
        "/v1/stock/reservations",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .reservations()
                    .reserve(&harness::sample("ReserveBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}

#[tokio::test]
async fn calls_3() {
    let mut t = Contract::calls().await;
    t.call(
        "POST",
        "/v1/stock/supplier-returns/{id}/document",
        "/v1/stock/supplier-returns/s%201/document",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .supplier_returns()
                    .attach_supplier_return_document(
                        "s 1",
                        &harness::sample("AttachRemittanceDocumentBody"),
                    )
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/supplier-returns/{id}/cancel",
        "/v1/stock/supplier-returns/s%201/cancel",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .supplier_returns()
                    .cancel_supplier_return("s 1", &harness::sample("CancelSupplierReturnBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/supplier-returns",
        "/v1/stock/supplier-returns",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .supplier_returns()
                    .create_supplier_return(&harness::sample("CreateSupplierReturnBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/supplier-returns/{id}",
        "/v1/stock/supplier-returns/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .supplier_returns()
                    .get_supplier_return("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/supplier-returns/{id}/issue-document",
        "/v1/stock/supplier-returns/s%201/issue-document",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .supplier_returns()
                    .issue_supplier_return_document(
                        "s 1",
                        &harness::sample("IssueSupplierReturnDocumentBody"),
                    )
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/supplier-returns/pending",
        "/v1/stock/supplier-returns/pending",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .supplier_returns()
                    .list_pending_supplier_returns()
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/supplier-returns",
        "/v1/stock/supplier-returns",
        &[
            "receipt_id=s 1",
            "status=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .supplier_returns()
                    .list_supplier_returns()
                    .receipt_id("s 1")
                    .status("s 1")
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/supplier-returns/{id}/post",
        "/v1/stock/supplier-returns/s%201/post",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .supplier_returns()
                    .post_supplier_return("s 1", &harness::sample("PostSupplierReturnBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/supplier-returns/{id}/refresh-document",
        "/v1/stock/supplier-returns/s%201/refresh-document",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .supplier_returns()
                    .refresh_supplier_return_document("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/supplier-returns/{id}/waive",
        "/v1/stock/supplier-returns/s%201/waive",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .supplier_returns()
                    .waive_supplier_return_document("s 1", &harness::sample("WaiveRemittanceBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/transfer-orders/{id}/document",
        "/v1/stock/transfer-orders/s%201/document",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .transfer_orders()
                    .attach_transfer_order_document(
                        "s 1",
                        &harness::sample("AttachRemittanceDocumentBody"),
                    )
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/transfer-orders/{id}/cancel",
        "/v1/stock/transfer-orders/s%201/cancel",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .transfer_orders()
                    .cancel_transfer_order("s 1", &harness::sample("CancelTransferOrderBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/transfer-orders/cross-organization",
        "/v1/stock/transfer-orders/cross-organization",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .transfer_orders()
                    .create_cross_org_transfer_order(&harness::sample("CreateTransferOrderBody"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/transfer-orders",
        "/v1/stock/transfer-orders",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .transfer_orders()
                    .create_transfer_order(&harness::sample("CreateTransferOrderBody"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/transfer-orders/{id}/dispatch",
        "/v1/stock/transfer-orders/s%201/dispatch",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .transfer_orders()
                    .dispatch_transfer_order("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/remittance-config",
        "/v1/stock/remittance-config",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .transfer_orders()
                    .get_remittance_config()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/transfer-orders/{id}",
        "/v1/stock/transfer-orders/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .transfer_orders()
                    .get_transfer_order("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/transfer-orders/{id}/issue-document",
        "/v1/stock/transfer-orders/s%201/issue-document",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .transfer_orders()
                    .issue_transfer_order_document("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/transfer-orders",
        "/v1/stock/transfer-orders",
        &["status=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .transfer_orders()
                    .list_transfer_orders()
                    .status("s 1")
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/stock/remittance-config",
        "/v1/stock/remittance-config",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .transfer_orders()
                    .put_remittance_config(&harness::sample("RemittanceConfigBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/transfer-orders/{id}/receive",
        "/v1/stock/transfer-orders/s%201/receive",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .transfer_orders()
                    .receive_transfer_order("s 1", &harness::sample("ReceiveTransferOrderBody"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/transfer-orders/{id}/refresh-document",
        "/v1/stock/transfer-orders/s%201/refresh-document",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .transfer_orders()
                    .refresh_transfer_order_document("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/transfer-orders/{id}/waive",
        "/v1/stock/transfer-orders/s%201/waive",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .transfer_orders()
                    .waive_transfer_order_document("s 1", &harness::sample("WaiveRemittanceBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/transfers",
        "/v1/stock/transfers",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .transfers()
                    .transfer(&harness::sample("TransferBody"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/transfers/cross-organization",
        "/v1/stock/transfers/cross-organization",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .transfers()
                    .transfer_cross_organization(&harness::sample("TransferBody"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/transformations/{id}/cancel",
        "/v1/stock/transformations/s%201/cancel",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .transformations()
                    .cancel_transformation("s 1", &harness::sample("TransformationReasonBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/transformations",
        "/v1/stock/transformations",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .transformations()
                    .create_transformation(&harness::sample("CreateTransformationBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/transformations/from-bom",
        "/v1/stock/transformations/from-bom",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .transformations()
                    .create_transformation_from_bom(&harness::sample(
                        "CreateTransformationFromBomBody",
                    ))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/transformations/{id}",
        "/v1/stock/transformations/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .transformations()
                    .get_transformation("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/transformations",
        "/v1/stock/transformations",
        &[
            "warehouse_id=s 1",
            "status=s 1",
            "variant_id=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .transformations()
                    .list_transformations()
                    .warehouse_id("s 1")
                    .status("s 1")
                    .variant_id("s 1")
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/transformations/{id}/post",
        "/v1/stock/transformations/s%201/post",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .transformations()
                    .post_transformation("s 1", &harness::sample("PostTransformationBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/transformations/{id}/reverse",
        "/v1/stock/transformations/s%201/reverse",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .transformations()
                    .reverse_transformation("s 1", &harness::sample("TransformationReasonBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/stock/warehouses",
        "/v1/stock/warehouses",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .warehouses()
                    .create_warehouse(&harness::sample("CreateWarehouseBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/stock/warehouses",
        "/v1/stock/warehouses",
        &["include_inactive=true", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .warehouses()
                    .list_warehouses()
                    .include_inactive(true)
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/stock/warehouses/{id}",
        "/v1/stock/warehouses/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.stock()
                    .warehouses()
                    .update_warehouse("s 1", &harness::sample("UpdateWarehouseBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}
