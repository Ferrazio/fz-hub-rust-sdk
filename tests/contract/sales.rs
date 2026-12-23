// Gerado por scripts/generate.ts. Não edite.

use crate::harness::{self, Contract};

#[test]
fn types() {
    let mut t = Contract::shapes();
    t.shape::<ferrazio::sales::AddCashMovementBody>("AddCashMovementBody");
    t.shape::<ferrazio::sales::AddSalespersonBody>("AddSalespersonBody");
    t.shape::<ferrazio::sales::ApplyCouponBody>("ApplyCouponBody");
    t.shape::<ferrazio::sales::CancelOrderBody>("CancelOrderBody");
    t.shape::<ferrazio::sales::CashCountBody>("CashCountBody");
    t.shape::<ferrazio::sales::CashSessionPrintDto>("CashSessionPrintDto");
    t.shape::<ferrazio::sales::CashSessionPrintKind>("CashSessionPrintKind");
    t.shape::<ferrazio::sales::CloseCashSessionBody>("CloseCashSessionBody");
    t.shape::<ferrazio::sales::CommissionPayoutBody>("CommissionPayoutBody");
    t.shape::<ferrazio::sales::CounterCancelledItemBody>("CounterCancelledItemBody");
    t.shape::<ferrazio::sales::CounterCardBody>("CounterCardBody");
    t.shape::<ferrazio::sales::CounterExchangeBody>("CounterExchangeBody");
    t.shape::<ferrazio::sales::CounterPaymentBody>("CounterPaymentBody");
    t.shape::<ferrazio::sales::CounterSaleItemBody>("CounterSaleItemBody");
    t.shape::<ferrazio::sales::CounterVoucherBody>("CounterVoucherBody");
    t.shape::<ferrazio::sales::CouponDto>("CouponDto");
    t.shape::<ferrazio::sales::CouponOrderPreviewDto>("CouponOrderPreviewDto");
    t.shape::<ferrazio::sales::CouponPageDto>("CouponPageDto");
    t.shape::<ferrazio::sales::CouponRedemptionDto>("CouponRedemptionDto");
    t.shape::<ferrazio::sales::CouponRedemptionPageDto>("CouponRedemptionPageDto");
    t.shape::<ferrazio::sales::CouponStatusBody>("CouponStatusBody");
    t.shape::<ferrazio::sales::CouponTargetBody>("CouponTargetBody");
    t.shape::<ferrazio::sales::CouponTargetDto>("CouponTargetDto");
    t.shape::<ferrazio::sales::CreateCashTerminalBody>("CreateCashTerminalBody");
    t.shape::<ferrazio::sales::CreateCouponBody>("CreateCouponBody");
    t.shape::<ferrazio::sales::CreateOrderBody>("CreateOrderBody");
    t.shape::<ferrazio::sales::CreatePairingCodeBody>("CreatePairingCodeBody");
    t.shape::<ferrazio::sales::CreatePriceListBody>("CreatePriceListBody");
    t.shape::<ferrazio::sales::DiscrepancyTotalsDto>("DiscrepancyTotalsDto");
    t.shape::<ferrazio::sales::GenerateReceivablesBody>("GenerateReceivablesBody");
    t.shape::<ferrazio::sales::IssueFiscalDocumentBody>("IssueFiscalDocumentBody");
    t.shape::<ferrazio::sales::IssueReturnDocumentBody>("IssueReturnDocumentBody");
    t.shape::<ferrazio::sales::LocalModuleDto>("LocalModuleDto");
    t.shape::<ferrazio::sales::LocalServerBatchBody>("LocalServerBatchBody");
    t.shape::<ferrazio::sales::LocalServerBatchItemDto>("LocalServerBatchItemDto");
    t.shape::<ferrazio::sales::LocalServerBatchResultDto>("LocalServerBatchResultDto");
    t.shape::<ferrazio::sales::LocalServerDto>("LocalServerDto");
    t.shape::<ferrazio::sales::LocalServerFeedDto>("LocalServerFeedDto");
    t.shape::<ferrazio::sales::LocalServerHealthDto>("LocalServerHealthDto");
    t.shape::<ferrazio::sales::LocalServerHealthQueueDto>("LocalServerHealthQueueDto");
    t.shape::<ferrazio::sales::LocalServerItemResultDto>("LocalServerItemResultDto");
    t.shape::<ferrazio::sales::LocalServerItemStatus>("LocalServerItemStatus");
    t.shape::<ferrazio::sales::LocalServerListDto>("LocalServerListDto");
    t.shape::<ferrazio::sales::LocalServerPairBody>("LocalServerPairBody");
    t.shape::<ferrazio::sales::LocalServerPairedDto>("LocalServerPairedDto");
    t.shape::<ferrazio::sales::LocalServerPairingCodeDto>("LocalServerPairingCodeDto");
    t.shape::<ferrazio::sales::LocalServerReservedSeriesDto>("LocalServerReservedSeriesDto");
    t.shape::<ferrazio::sales::LocalServerSeqDto>("LocalServerSeqDto");
    t.shape::<ferrazio::sales::LocalServerSeqItemDto>("LocalServerSeqItemDto");
    t.shape::<ferrazio::sales::LocalServerSeriesDto>("LocalServerSeriesDto");
    t.shape::<ferrazio::sales::LocalServerStatus>("LocalServerStatus");
    t.shape::<ferrazio::sales::MarkPaidExternallyBody>("MarkPaidExternallyBody");
    t.shape::<ferrazio::sales::NfceConflictDto>("NfceConflictDto");
    t.shape::<ferrazio::sales::NfceConflictPageDto>("NfceConflictPageDto");
    t.shape::<ferrazio::sales::OpenCashSessionBody>("OpenCashSessionBody");
    t.shape::<ferrazio::sales::OrderItemBody>("OrderItemBody");
    t.shape::<ferrazio::sales::PosMethodListDto>("PosMethodListDto");
    t.shape::<ferrazio::sales::PosMethodRowDto>("PosMethodRowDto");
    t.shape::<ferrazio::sales::PosProductPageDto>("PosProductPageDto");
    t.shape::<ferrazio::sales::PosProductRowDto>("PosProductRowDto");
    t.shape::<ferrazio::sales::PosSummaryPageDto>("PosSummaryPageDto");
    t.shape::<ferrazio::sales::PosSummaryRowDto>("PosSummaryRowDto");
    t.shape::<ferrazio::sales::PosTotalsDto>("PosTotalsDto");
    t.shape::<ferrazio::sales::PublishCheckoutBody>("PublishCheckoutBody");
    t.shape::<ferrazio::sales::ReconciliationMethodDto>("ReconciliationMethodDto");
    t.shape::<ferrazio::sales::ReconciliationPageDto>("ReconciliationPageDto");
    t.shape::<ferrazio::sales::ReconciliationRowDto>("ReconciliationRowDto");
    t.shape::<ferrazio::sales::RegisterCounterSaleBody>("RegisterCounterSaleBody");
    t.shape::<ferrazio::sales::RegisterReturnBody>("RegisterReturnBody");
    t.shape::<ferrazio::sales::ReserveStockBody>("ReserveStockBody");
    t.shape::<ferrazio::sales::RetryCashFinanceIssueBody>("RetryCashFinanceIssueBody");
    t.shape::<ferrazio::sales::ReturnLineBody>("ReturnLineBody");
    t.shape::<ferrazio::sales::SalesAdjustMode>("SalesAdjustMode");
    t.shape::<ferrazio::sales::SalesAutoIssueChannel>("SalesAutoIssueChannel");
    t.shape::<ferrazio::sales::SalesAutoIssueMethod>("SalesAutoIssueMethod");
    t.shape::<ferrazio::sales::SalesAutoIssueRuleBody>("SalesAutoIssueRuleBody");
    t.shape::<ferrazio::sales::SalesAutoIssueRuleDto>("SalesAutoIssueRuleDto");
    t.shape::<ferrazio::sales::SalesCashFinanceIssueDto>("SalesCashFinanceIssueDto");
    t.shape::<ferrazio::sales::SalesCashFinanceIssueKind>("SalesCashFinanceIssueKind");
    t.shape::<ferrazio::sales::SalesCashFinanceIssuePageDto>("SalesCashFinanceIssuePageDto");
    t.shape::<ferrazio::sales::SalesCashFinanceIssueReason>("SalesCashFinanceIssueReason");
    t.shape::<ferrazio::sales::SalesCashMethodDto>("SalesCashMethodDto");
    t.shape::<ferrazio::sales::SalesCashMovementDto>("SalesCashMovementDto");
    t.shape::<ferrazio::sales::SalesCashMovementKind>("SalesCashMovementKind");
    t.shape::<ferrazio::sales::SalesCashSessionDto>("SalesCashSessionDto");
    t.shape::<ferrazio::sales::SalesCashSessionPageDto>("SalesCashSessionPageDto");
    t.shape::<ferrazio::sales::SalesCashSessionStatus>("SalesCashSessionStatus");
    t.shape::<ferrazio::sales::SalesCashTerminalDto>("SalesCashTerminalDto");
    t.shape::<ferrazio::sales::SalesCashTerminalListDto>("SalesCashTerminalListDto");
    t.shape::<ferrazio::sales::SalesCheckoutRevokedDto>("SalesCheckoutRevokedDto");
    t.shape::<ferrazio::sales::SalesCommissionDistribution>("SalesCommissionDistribution");
    t.shape::<ferrazio::sales::SalesCommissionLineScope>("SalesCommissionLineScope");
    t.shape::<ferrazio::sales::SalesCommissionPayout>("SalesCommissionPayout");
    t.shape::<ferrazio::sales::SalesCommissionPayoutBalanceDto>("SalesCommissionPayoutBalanceDto");
    t.shape::<ferrazio::sales::SalesCommissionPayoutDto>("SalesCommissionPayoutDto");
    t.shape::<ferrazio::sales::SalesCommissionPayoutMadeDto>("SalesCommissionPayoutMadeDto");
    t.shape::<ferrazio::sales::SalesCommissionPayoutOwedDto>("SalesCommissionPayoutOwedDto");
    t.shape::<ferrazio::sales::SalesCommissionPayoutReleaseDto>("SalesCommissionPayoutReleaseDto");
    t.shape::<ferrazio::sales::SalesCommissionRuleDto>("SalesCommissionRuleDto");
    t.shape::<ferrazio::sales::SalesCommissionRuleListDto>("SalesCommissionRuleListDto");
    t.shape::<ferrazio::sales::SalesCommissionStatementDto>("SalesCommissionStatementDto");
    t.shape::<ferrazio::sales::SalesCommissionStatementLineDto>("SalesCommissionStatementLineDto");
    t.shape::<ferrazio::sales::SalesCounterCancelledItemDto>("SalesCounterCancelledItemDto");
    t.shape::<ferrazio::sales::SalesCounterCardBrand>("SalesCounterCardBrand");
    t.shape::<ferrazio::sales::SalesCounterCardDto>("SalesCounterCardDto");
    t.shape::<ferrazio::sales::SalesCounterCardEntry>("SalesCounterCardEntry");
    t.shape::<ferrazio::sales::SalesCounterCustomerDto>("SalesCounterCustomerDto");
    t.shape::<ferrazio::sales::SalesCounterFinanceStatus>("SalesCounterFinanceStatus");
    t.shape::<ferrazio::sales::SalesCounterLineDto>("SalesCounterLineDto");
    t.shape::<ferrazio::sales::SalesCounterMethodTotalDto>("SalesCounterMethodTotalDto");
    t.shape::<ferrazio::sales::SalesCounterPaymentDto>("SalesCounterPaymentDto");
    t.shape::<ferrazio::sales::SalesCounterPaymentMethod>("SalesCounterPaymentMethod");
    t.shape::<ferrazio::sales::SalesCounterSaleDto>("SalesCounterSaleDto");
    t.shape::<ferrazio::sales::SalesCounterSalespersonDto>("SalesCounterSalespersonDto");
    t.shape::<ferrazio::sales::SalesCounterStockStatus>("SalesCounterStockStatus");
    t.shape::<ferrazio::sales::SalesCounterSummaryDto>("SalesCounterSummaryDto");
    t.shape::<ferrazio::sales::SalesCounterVoucherDto>("SalesCounterVoucherDto");
    t.shape::<ferrazio::sales::SalesCouponDiscountType>("SalesCouponDiscountType");
    t.shape::<ferrazio::sales::SalesCouponRecurrenceScope>("SalesCouponRecurrenceScope");
    t.shape::<ferrazio::sales::SalesCouponRedemptionStatus>("SalesCouponRedemptionStatus");
    t.shape::<ferrazio::sales::SalesCouponReferenceType>("SalesCouponReferenceType");
    t.shape::<ferrazio::sales::SalesCouponStacking>("SalesCouponStacking");
    t.shape::<ferrazio::sales::SalesCouponStatus>("SalesCouponStatus");
    t.shape::<ferrazio::sales::SalesCouponTargetType>("SalesCouponTargetType");
    t.shape::<ferrazio::sales::SalesCouponTrialStacking>("SalesCouponTrialStacking");
    t.shape::<ferrazio::sales::SalesCreditDestination>("SalesCreditDestination");
    t.shape::<ferrazio::sales::SalesCustomerSnapshotBody>("SalesCustomerSnapshotBody");
    t.shape::<ferrazio::sales::SalesCustomerSnapshotDto>("SalesCustomerSnapshotDto");
    t.shape::<ferrazio::sales::SalesFinancialConfigBody>("SalesFinancialConfigBody");
    t.shape::<ferrazio::sales::SalesFinancialConfigDto>("SalesFinancialConfigDto");
    t.shape::<ferrazio::sales::SalesFiscalConfigBody>("SalesFiscalConfigBody");
    t.shape::<ferrazio::sales::SalesFiscalConfigDto>("SalesFiscalConfigDto");
    t.shape::<ferrazio::sales::SalesFiscalDocumentStatus>("SalesFiscalDocumentStatus");
    t.shape::<ferrazio::sales::SalesFiscalEnvironment>("SalesFiscalEnvironment");
    t.shape::<ferrazio::sales::SalesGoalBody>("SalesGoalBody");
    t.shape::<ferrazio::sales::SalesGoalDto>("SalesGoalDto");
    t.shape::<ferrazio::sales::SalesGoalKeyDto>("SalesGoalKeyDto");
    t.shape::<ferrazio::sales::SalesGoalPageDto>("SalesGoalPageDto");
    t.shape::<ferrazio::sales::SalesGoalProgressDto>("SalesGoalProgressDto");
    t.shape::<ferrazio::sales::SalesGoalProgressRowDto>("SalesGoalProgressRowDto");
    t.shape::<ferrazio::sales::SalesGoalStepDto>("SalesGoalStepDto");
    t.shape::<ferrazio::sales::SalesIndicatorRowDto>("SalesIndicatorRowDto");
    t.shape::<ferrazio::sales::SalesIndicatorsDto>("SalesIndicatorsDto");
    t.shape::<ferrazio::sales::SalesMarginCostStatus>("SalesMarginCostStatus");
    t.shape::<ferrazio::sales::SalesOrderCheckoutLinkDto>("SalesOrderCheckoutLinkDto");
    t.shape::<ferrazio::sales::SalesOrderCheckoutLinkListDto>("SalesOrderCheckoutLinkListDto");
    t.shape::<ferrazio::sales::SalesOrderCommissionDto>("SalesOrderCommissionDto");
    t.shape::<ferrazio::sales::SalesOrderCommissionListDto>("SalesOrderCommissionListDto");
    t.shape::<ferrazio::sales::SalesOrderDto>("SalesOrderDto");
    t.shape::<ferrazio::sales::SalesOrderFiscalDocumentDto>("SalesOrderFiscalDocumentDto");
    t.shape::<ferrazio::sales::SalesOrderFiscalDocumentListDto>("SalesOrderFiscalDocumentListDto");
    t.shape::<ferrazio::sales::SalesOrderItemDto>("SalesOrderItemDto");
    t.shape::<ferrazio::sales::SalesOrderItemOptionDto>("SalesOrderItemOptionDto");
    t.shape::<ferrazio::sales::SalesOrderMarginDto>("SalesOrderMarginDto");
    t.shape::<ferrazio::sales::SalesOrderMarginLineDto>("SalesOrderMarginLineDto");
    t.shape::<ferrazio::sales::SalesOrderOrigin>("SalesOrderOrigin");
    t.shape::<ferrazio::sales::SalesOrderPageDto>("SalesOrderPageDto");
    t.shape::<ferrazio::sales::SalesOrderParticipantDto>("SalesOrderParticipantDto");
    t.shape::<ferrazio::sales::SalesOrderParticipantsDto>("SalesOrderParticipantsDto");
    t.shape::<ferrazio::sales::SalesOrderReceivableDto>("SalesOrderReceivableDto");
    t.shape::<ferrazio::sales::SalesOrderReceivableListDto>("SalesOrderReceivableListDto");
    t.shape::<ferrazio::sales::SalesOrderReservationDto>("SalesOrderReservationDto");
    t.shape::<ferrazio::sales::SalesOrderReservationListDto>("SalesOrderReservationListDto");
    t.shape::<ferrazio::sales::SalesOrderReturnDocumentDto>("SalesOrderReturnDocumentDto");
    t.shape::<ferrazio::sales::SalesOrderReturnDocumentListDto>("SalesOrderReturnDocumentListDto");
    t.shape::<ferrazio::sales::SalesOrderReturnDto>("SalesOrderReturnDto");
    t.shape::<ferrazio::sales::SalesOrderReturnLineDto>("SalesOrderReturnLineDto");
    t.shape::<ferrazio::sales::SalesOrderReturnListDto>("SalesOrderReturnListDto");
    t.shape::<ferrazio::sales::SalesOrderStatus>("SalesOrderStatus");
    t.shape::<ferrazio::sales::SalesParticipantRole>("SalesParticipantRole");
    t.shape::<ferrazio::sales::SalesPoolSource>("SalesPoolSource");
    t.shape::<ferrazio::sales::SalesPriceDto>("SalesPriceDto");
    t.shape::<ferrazio::sales::SalesPriceListDto>("SalesPriceListDto");
    t.shape::<ferrazio::sales::SalesPriceListPageDto>("SalesPriceListPageDto");
    t.shape::<ferrazio::sales::SalesPricePageDto>("SalesPricePageDto");
    t.shape::<ferrazio::sales::SalesPriceRemovedDto>("SalesPriceRemovedDto");
    t.shape::<ferrazio::sales::SalesReceivableStatus>("SalesReceivableStatus");
    t.shape::<ferrazio::sales::SalesReservationStatus>("SalesReservationStatus");
    t.shape::<ferrazio::sales::SalesReturnReason>("SalesReturnReason");
    t.shape::<ferrazio::sales::SalesReturnRefundStatus>("SalesReturnRefundStatus");
    t.shape::<ferrazio::sales::SalesReturnResolution>("SalesReturnResolution");
    t.shape::<ferrazio::sales::SalesReturnStockStatus>("SalesReturnStockStatus");
    t.shape::<ferrazio::sales::SalesRevenueBasis>("SalesRevenueBasis");
    t.shape::<ferrazio::sales::SalesRoleBody>("SalesRoleBody");
    t.shape::<ferrazio::sales::SalesRoleDto>("SalesRoleDto");
    t.shape::<ferrazio::sales::SalesRolePageDto>("SalesRolePageDto");
    t.shape::<ferrazio::sales::SalesRuleScope>("SalesRuleScope");
    t.shape::<ferrazio::sales::SalesSettlementMode>("SalesSettlementMode");
    t.shape::<ferrazio::sales::SalesVoucherDto>("SalesVoucherDto");
    t.shape::<ferrazio::sales::SalesVoucherMovementDto>("SalesVoucherMovementDto");
    t.shape::<ferrazio::sales::SalesVoucherMovementKind>("SalesVoucherMovementKind");
    t.shape::<ferrazio::sales::SalesVoucherPageDto>("SalesVoucherPageDto");
    t.shape::<ferrazio::sales::SalesVoucherSettingsDto>("SalesVoucherSettingsDto");
    t.shape::<ferrazio::sales::SalesVoucherStatementDto>("SalesVoucherStatementDto");
    t.shape::<ferrazio::sales::SalespersonDto>("SalespersonDto");
    t.shape::<ferrazio::sales::SalespersonPageDto>("SalespersonPageDto");
    t.shape::<ferrazio::sales::SetCommissionRuleBody>("SetCommissionRuleBody");
    t.shape::<ferrazio::sales::SetParticipantsBody>("SetParticipantsBody");
    t.shape::<ferrazio::sales::SetPriceBody>("SetPriceBody");
    t.shape::<ferrazio::sales::StoreDiscrepancyDto>("StoreDiscrepancyDto");
    t.shape::<ferrazio::sales::StoreDiscrepancyKind>("StoreDiscrepancyKind");
    t.shape::<ferrazio::sales::StoreDiscrepancyPageDto>("StoreDiscrepancyPageDto");
    t.shape::<ferrazio::sales::StoreDiscrepancyStatus>("StoreDiscrepancyStatus");
    t.shape::<ferrazio::sales::UpdateCashTerminalBody>("UpdateCashTerminalBody");
    t.shape::<ferrazio::sales::UpdateCouponBody>("UpdateCouponBody");
    t.shape::<ferrazio::sales::UpdateOrderBody>("UpdateOrderBody");
    t.shape::<ferrazio::sales::UpdateOrderItemBody>("UpdateOrderItemBody");
    t.shape::<ferrazio::sales::UpdatePriceListBody>("UpdatePriceListBody");
    t.shape::<ferrazio::sales::UpdateSalespersonBody>("UpdateSalespersonBody");
    t.shape::<ferrazio::sales::UpdateVoucherSettingsBody>("UpdateVoucherSettingsBody");
    t.shape::<ferrazio::sales::PayPayableStatus>("PayPayableStatus");
    t.finish();
}

#[tokio::test]
async fn calls_0() {
    let mut t = Contract::calls().await;
    t.call(
        "POST",
        "/v1/sales/cash-sessions/{id}/movements",
        "/v1/sales/cash-sessions/s%201/movements",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .cash_register()
                    .add_cash_movement("s 1", &harness::sample("AddCashMovementBody"), "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sales/pos-reports/reconciliation",
        "/v1/sales/pos-reports/reconciliation",
        &[
            "from=s 1",
            "to=s 1",
            "warehouse_id=s 1",
            "terminal_id=s 1",
            "operator_member_id=s 1",
            "group_by=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .cash_register()
                    .cash_reconciliation()
                    .from("s 1")
                    .to("s 1")
                    .warehouse_id("s 1")
                    .terminal_id("s 1")
                    .operator_member_id("s 1")
                    .group_by("s 1")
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
        "/v1/sales/cash-sessions/{id}/print",
        "/v1/sales/cash-sessions/s%201/print",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .cash_register()
                    .cash_session_print("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sales/cash-sessions/{id}/close",
        "/v1/sales/cash-sessions/s%201/close",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .cash_register()
                    .close_cash_session("s 1", &harness::sample("CloseCashSessionBody"), "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sales/cash-terminals",
        "/v1/sales/cash-terminals",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .cash_register()
                    .create_cash_terminal(&harness::sample("CreateCashTerminalBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sales/cash-sessions/{id}",
        "/v1/sales/cash-sessions/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .cash_register()
                    .get_cash_session("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sales/cash-terminals/{id}",
        "/v1/sales/cash-terminals/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .cash_register()
                    .get_cash_terminal("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sales/cash-finance-issues",
        "/v1/sales/cash-finance-issues",
        &["reason=dead", "cursor=s 1", "limit=7"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .cash_register()
                    .list_cash_finance_issues(ferrazio::sales::SalesCashFinanceIssueReason::from(
                        "dead",
                    ))
                    .cursor("s 1")
                    .limit(7)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sales/cash-sessions",
        "/v1/sales/cash-sessions",
        &[
            "terminal_id=s 1",
            "status=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .cash_register()
                    .list_cash_sessions()
                    .terminal_id("s 1")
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
        "/v1/sales/cash-terminals",
        "/v1/sales/cash-terminals",
        &["include_inactive=true"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .cash_register()
                    .list_cash_terminals()
                    .include_inactive(true)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sales/cash-sessions",
        "/v1/sales/cash-sessions",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .cash_register()
                    .open_cash_session(&harness::sample("OpenCashSessionBody"), "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sales/pos-reports/methods",
        "/v1/sales/pos-reports/methods",
        &[
            "from=s 1",
            "to=s 1",
            "warehouse_id=s 1",
            "terminal_id=s 1",
            "operator_member_id=s 1",
            "group_by=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .cash_register()
                    .pos_methods()
                    .from("s 1")
                    .to("s 1")
                    .warehouse_id("s 1")
                    .terminal_id("s 1")
                    .operator_member_id("s 1")
                    .group_by("s 1")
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
        "/v1/sales/pos-reports/products",
        "/v1/sales/pos-reports/products",
        &[
            "from=s 1",
            "to=s 1",
            "warehouse_id=s 1",
            "terminal_id=s 1",
            "operator_member_id=s 1",
            "group_by=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .cash_register()
                    .pos_products()
                    .from("s 1")
                    .to("s 1")
                    .warehouse_id("s 1")
                    .terminal_id("s 1")
                    .operator_member_id("s 1")
                    .group_by("s 1")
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
        "/v1/sales/pos-reports/summary",
        "/v1/sales/pos-reports/summary",
        &[
            "from=s 1",
            "to=s 1",
            "warehouse_id=s 1",
            "terminal_id=s 1",
            "operator_member_id=s 1",
            "group_by=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .cash_register()
                    .pos_summary()
                    .from("s 1")
                    .to("s 1")
                    .warehouse_id("s 1")
                    .terminal_id("s 1")
                    .operator_member_id("s 1")
                    .group_by("s 1")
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
        "/v1/sales/cash-finance-issues/{id}/retry",
        "/v1/sales/cash-finance-issues/s%201/retry",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .cash_register()
                    .retry_cash_finance_issue("s 1", &harness::sample("RetryCashFinanceIssueBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sales/pos-reports/store-discrepancies",
        "/v1/sales/pos-reports/store-discrepancies",
        &["include_resolved=true", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .cash_register()
                    .store_discrepancies()
                    .include_resolved(true)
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
        "/v1/sales/cash-terminals/{id}",
        "/v1/sales/cash-terminals/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .cash_register()
                    .update_cash_terminal("s 1", &harness::sample("UpdateCashTerminalBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/sales/commission-rules/{id}",
        "/v1/sales/commission-rules/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .commission()
                    .delete_commission_rule("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sales/commission-statement",
        "/v1/sales/commission-statement",
        &[
            "from=s 1",
            "to=s 1",
            "member_id=s 1",
            "participant_role=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .commission()
                    .get_commission_statement("s 1", "s 1")
                    .member_id("s 1")
                    .participant_role("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sales/commission-rules",
        "/v1/sales/commission-rules",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .commission()
                    .list_commission_rules()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sales/orders/{id}/commissions",
        "/v1/sales/orders/s%201/commissions",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .commission()
                    .list_order_commissions("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sales/commission/me",
        "/v1/sales/commission/me",
        &["from=s 1", "to=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .commission()
                    .my_commission_statement("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sales/orders/{id}/commissions/recalculate",
        "/v1/sales/orders/s%201/commissions/recalculate",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .commission()
                    .recalculate_order_commissions("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sales/commission/me/payouts",
        "/v1/sales/commission/me/payouts",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .commission()
                    .request_my_commission_payout(&harness::sample("CommissionPayoutBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/sales/commission-rules",
        "/v1/sales/commission-rules",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .commission()
                    .set_commission_rule(&harness::sample("SetCommissionRuleBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sales/counter-sales/summary",
        "/v1/sales/counter-sales/summary",
        &["from=s 1", "to=s 1", "salesperson_member_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .counter()
                    .counter_summary("s 1", "s 1")
                    .salesperson_member_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sales/counter-sales/{id}",
        "/v1/sales/counter-sales/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .counter()
                    .get_counter_sale("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sales/counter-sales",
        "/v1/sales/counter-sales",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .counter()
                    .register_counter_sale(&harness::sample("RegisterCounterSaleBody"), "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sales/counter-sales/{id}/retry",
        "/v1/sales/counter-sales/s%201/retry",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .counter()
                    .retry_counter_sale("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sales/orders/{id}/coupon",
        "/v1/sales/orders/s%201/coupon",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .coupons()
                    .apply_coupon("s 1", &harness::sample("ApplyCouponBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sales/coupons",
        "/v1/sales/coupons",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .coupons()
                    .create_coupon(&harness::sample("CreateCouponBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sales/coupons/{id}",
        "/v1/sales/coupons/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .coupons()
                    .get_coupon("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sales/coupons",
        "/v1/sales/coupons",
        &["status=s 1", "q=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .coupons()
                    .list_coupons()
                    .status("s 1")
                    .q("s 1")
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
        "/v1/sales/coupons/{id}/redemptions",
        "/v1/sales/coupons/s%201/redemptions",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .coupons()
                    .list_redemptions("s 1")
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
        "/v1/sales/orders/{id}/coupon/preview",
        "/v1/sales/orders/s%201/coupon/preview",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .coupons()
                    .preview_coupon("s 1", &harness::sample("ApplyCouponBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/sales/orders/{id}/coupon",
        "/v1/sales/orders/s%201/coupon",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .coupons()
                    .remove_coupon("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sales/coupons/{id}/status",
        "/v1/sales/coupons/s%201/status",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .coupons()
                    .set_coupon_status("s 1", &harness::sample("CouponStatusBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/sales/coupons/{id}",
        "/v1/sales/coupons/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .coupons()
                    .update_coupon("s 1", &harness::sample("UpdateCouponBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sales/goals",
        "/v1/sales/goals",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .goals()
                    .create_goal(&harness::sample("SalesGoalBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/sales/goals/{id}",
        "/v1/sales/goals/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.sales().goals().delete_goal("s 1").send().await.map(drop) }),
    )
    .await;
    t.finish();
}

#[tokio::test]
async fn calls_1() {
    let mut t = Contract::calls().await;
    t.call(
        "GET",
        "/v1/sales/goals/progress",
        "/v1/sales/goals/progress",
        &["periodicity=s 1", "period=s 1", "member_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .goals()
                    .goal_progress("s 1", "s 1")
                    .member_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sales/goals",
        "/v1/sales/goals",
        &["member_id=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .goals()
                    .list_goals()
                    .member_id("s 1")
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
        "/v1/sales/goals/me",
        "/v1/sales/goals/me",
        &["periodicity=s 1", "period=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .goals()
                    .my_goal_progress("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/sales/goals/{id}",
        "/v1/sales/goals/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .goals()
                    .update_goal("s 1", &harness::sample("SalesGoalBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sales/orders/{id}/margin",
        "/v1/sales/orders/s%201/margin",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .indicators()
                    .order_margin("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sales/indicators",
        "/v1/sales/indicators",
        &["from=s 1", "to=s 1", "group_by=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .indicators()
                    .sales_indicators("s 1", "s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sales/local-servers/pairing-codes",
        "/v1/sales/local-servers/pairing-codes",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .local_server()
                    .create_pairing_code(&harness::sample("CreatePairingCodeBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sales/local-servers",
        "/v1/sales/local-servers",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .local_server()
                    .list_local_servers()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sales/local-servers/nfce-conflicts",
        "/v1/sales/local-servers/nfce-conflicts",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .local_server()
                    .list_nfce_conflicts()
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
        "/v1/sales/local-servers/feed",
        "/v1/sales/local-servers/feed",
        &["collection=s 1", "cursor=s 1", "limit=7"],
        &[
            "x-fz-server",
            "x-fz-timestamp",
            "x-fz-nonce",
            "x-fz-signature",
        ],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .local_server()
                    .local_server_feed("s 1", "s 1", "s 1", "s 1", "s 1")
                    .cursor("s 1")
                    .limit(7)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sales/local-servers/seq",
        "/v1/sales/local-servers/seq",
        &[],
        &[
            "x-fz-server",
            "x-fz-timestamp",
            "x-fz-nonce",
            "x-fz-signature",
        ],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .local_server()
                    .local_server_seq("s 1", "s 1", "s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sales/local-servers/pair",
        "/v1/sales/local-servers/pair",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .local_server()
                    .pair_local_server(&harness::sample("LocalServerPairBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sales/local-servers/{id}/revoke",
        "/v1/sales/local-servers/s%201/revoke",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .local_server()
                    .revoke_local_server("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sales/local-servers/batches",
        "/v1/sales/local-servers/batches",
        &[],
        &[
            "x-fz-server",
            "x-fz-timestamp",
            "x-fz-nonce",
            "x-fz-signature",
        ],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .local_server()
                    .submit_local_server_batch(
                        &harness::sample("LocalServerBatchBody"),
                        "s 1",
                        "s 1",
                        "s 1",
                        "s 1",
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
        "/v1/sales/orders/{id}/receivables",
        "/v1/sales/orders/s%201/receivables",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .money()
                    .generate_receivables("s 1", &harness::sample("GenerateReceivablesBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sales/financial-config",
        "/v1/sales/financial-config",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .money()
                    .get_financial_config()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sales/fiscal-config",
        "/v1/sales/fiscal-config",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .money()
                    .get_fiscal_config()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sales/orders/{id}/checkout",
        "/v1/sales/orders/s%201/checkout",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .money()
                    .get_order_checkout("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sales/orders/{id}/fiscal-documents",
        "/v1/sales/orders/s%201/fiscal-documents",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .money()
                    .issue_fiscal_document("s 1", &harness::sample("IssueFiscalDocumentBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sales/orders/{id}/fiscal-documents",
        "/v1/sales/orders/s%201/fiscal-documents",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .money()
                    .list_fiscal_documents("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sales/orders/{id}/checkouts",
        "/v1/sales/orders/s%201/checkouts",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .money()
                    .list_order_checkouts("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sales/orders/{id}/receivables",
        "/v1/sales/orders/s%201/receivables",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .money()
                    .list_receivables("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sales/orders/{id}/reservations",
        "/v1/sales/orders/s%201/reservations",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .money()
                    .list_reservations("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sales/orders/{id}/receivables/mark-paid-externally",
        "/v1/sales/orders/s%201/receivables/mark-paid-externally",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .money()
                    .mark_paid_externally("s 1", &harness::sample("MarkPaidExternallyBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sales/orders/{id}/checkout",
        "/v1/sales/orders/s%201/checkout",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .money()
                    .publish_order_checkout("s 1", &harness::sample("PublishCheckoutBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sales/orders/{id}/reservations",
        "/v1/sales/orders/s%201/reservations",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .money()
                    .reserve_stock("s 1", &harness::sample("ReserveStockBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/sales/orders/{id}/checkout",
        "/v1/sales/orders/s%201/checkout",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .money()
                    .revoke_order_checkout("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/sales/financial-config",
        "/v1/sales/financial-config",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .money()
                    .set_financial_config(&harness::sample("SalesFinancialConfigBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/sales/fiscal-config",
        "/v1/sales/fiscal-config",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .money()
                    .set_fiscal_config(&harness::sample("SalesFiscalConfigBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sales/orders/{id}/items",
        "/v1/sales/orders/s%201/items",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .orders()
                    .add_item("s 1", &harness::sample("OrderItemBody"))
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
        "/v1/sales/orders/{id}/cancel",
        "/v1/sales/orders/s%201/cancel",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .orders()
                    .cancel_order("s 1", &harness::sample("CancelOrderBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sales/orders/{id}/confirm",
        "/v1/sales/orders/s%201/confirm",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .orders()
                    .confirm_order("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sales/orders",
        "/v1/sales/orders",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .orders()
                    .create_order(&harness::sample("CreateOrderBody"))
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
        "/v1/sales/orders/{id}",
        "/v1/sales/orders/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.sales().orders().get_order("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/sales/orders",
        "/v1/sales/orders",
        &[
            "status=s 1",
            "customer_person_id=s 1",
            "reservation_status=s 1",
            "salesperson_member_id=s 1",
            "origin=s 1",
            "created_from=s 1",
            "created_to=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .orders()
                    .list_orders()
                    .status("s 1")
                    .customer_person_id("s 1")
                    .reservation_status("s 1")
                    .salesperson_member_id("s 1")
                    .origin("s 1")
                    .created_from("s 1")
                    .created_to("s 1")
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
        "DELETE",
        "/v1/sales/orders/{id}/items/{item_id}",
        "/v1/sales/orders/s%201/items/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .orders()
                    .remove_item("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/sales/orders/{id}/items/{item_id}",
        "/v1/sales/orders/s%201/items/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .orders()
                    .update_item("s 1", "s 1", &harness::sample("UpdateOrderItemBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/sales/orders/{id}",
        "/v1/sales/orders/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .orders()
                    .update_order("s 1", &harness::sample("UpdateOrderBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sales/price-lists",
        "/v1/sales/price-lists",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .price_lists()
                    .create_price_list(&harness::sample("CreatePriceListBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sales/price-lists",
        "/v1/sales/price-lists",
        &["include_inactive=true", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .price_lists()
                    .list_price_lists()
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
    t.finish();
}

#[tokio::test]
async fn calls_2() {
    let mut t = Contract::calls().await;
    t.call(
        "GET",
        "/v1/sales/price-lists/{id}/prices",
        "/v1/sales/price-lists/s%201/prices",
        &["q=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .price_lists()
                    .list_prices("s 1")
                    .q("s 1")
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
        "DELETE",
        "/v1/sales/price-lists/{id}/prices/{variant_id}",
        "/v1/sales/price-lists/s%201/prices/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .price_lists()
                    .remove_price("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/sales/price-lists/{id}/prices/{variant_id}",
        "/v1/sales/price-lists/s%201/prices/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .price_lists()
                    .set_price("s 1", "s 1", &harness::sample("SetPriceBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/sales/price-lists/{id}",
        "/v1/sales/price-lists/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .price_lists()
                    .update_price_list("s 1", &harness::sample("UpdatePriceListBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sales/returns/{id}",
        "/v1/sales/returns/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .returns()
                    .get_return("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sales/returns/{id}/fiscal-documents",
        "/v1/sales/returns/s%201/fiscal-documents",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .returns()
                    .issue_return_document("s 1", &harness::sample("IssueReturnDocumentBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sales/returns/{id}/fiscal-documents",
        "/v1/sales/returns/s%201/fiscal-documents",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .returns()
                    .list_return_documents("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sales/orders/{id}/returns",
        "/v1/sales/orders/s%201/returns",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .returns()
                    .list_returns("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sales/orders/{id}/returns",
        "/v1/sales/orders/s%201/returns",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .returns()
                    .register_return("s 1", &harness::sample("RegisterReturnBody"))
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
        "/v1/sales/salespeople",
        "/v1/sales/salespeople",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .team()
                    .add_salesperson(&harness::sample("AddSalespersonBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sales/roles",
        "/v1/sales/roles",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .team()
                    .create_role(&harness::sample("SalesRoleBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/sales/roles/{id}",
        "/v1/sales/roles/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.sales().team().delete_role("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/sales/orders/{id}/participants",
        "/v1/sales/orders/s%201/participants",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .team()
                    .get_participants("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sales/roles",
        "/v1/sales/roles",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .team()
                    .list_roles()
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
        "/v1/sales/salespeople",
        "/v1/sales/salespeople",
        &[
            "active=true",
            "role_id=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .team()
                    .list_salespeople()
                    .active(true)
                    .role_id("s 1")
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
        "/v1/sales/orders/{id}/participants/{role}",
        "/v1/sales/orders/s%201/participants/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .team()
                    .set_participants("s 1", "s 1", &harness::sample("SetParticipantsBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/sales/roles/{id}",
        "/v1/sales/roles/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .team()
                    .update_role("s 1", &harness::sample("SalesRoleBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/sales/salespeople/{member_id}",
        "/v1/sales/salespeople/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .team()
                    .update_salesperson("s 1", &harness::sample("UpdateSalespersonBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sales/vouchers/{code}",
        "/v1/sales/vouchers/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .vouchers()
                    .get_voucher("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sales/voucher-settings",
        "/v1/sales/voucher-settings",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .vouchers()
                    .get_voucher_settings()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sales/vouchers",
        "/v1/sales/vouchers",
        &[
            "person_id=s 1",
            "usable=true",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .vouchers()
                    .list_vouchers()
                    .person_id("s 1")
                    .usable(true)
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
        "/v1/sales/voucher-settings",
        "/v1/sales/voucher-settings",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sales()
                    .vouchers()
                    .update_voucher_settings(&harness::sample("UpdateVoucherSettingsBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}
