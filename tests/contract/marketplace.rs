// Gerado por scripts/generate.ts. Não edite.

use crate::harness::{self, Contract};

#[test]
fn types() {
    let mut t = Contract::shapes();
    t.shape::<ferrazio::marketplace::AnswerMarketplaceFoodDisputeBody>(
        "AnswerMarketplaceFoodDisputeBody",
    );
    t.shape::<ferrazio::marketplace::AttachOrderInvoiceBody>("AttachOrderInvoiceBody");
    t.shape::<ferrazio::marketplace::CancelMarketplaceOrderBody>("CancelMarketplaceOrderBody");
    t.shape::<ferrazio::marketplace::CancelMarketplaceProjectionBody>(
        "CancelMarketplaceProjectionBody",
    );
    t.shape::<ferrazio::marketplace::CompleteMarketplaceAuthorizationBody>(
        "CompleteMarketplaceAuthorizationBody",
    );
    t.shape::<ferrazio::marketplace::ConfirmMarketplaceShipmentBody>(
        "ConfirmMarketplaceShipmentBody",
    );
    t.shape::<ferrazio::marketplace::CopyListingPhotosBody>("CopyListingPhotosBody");
    t.shape::<ferrazio::marketplace::CopyListingPhotosResultDto>("CopyListingPhotosResultDto");
    t.shape::<ferrazio::marketplace::CreateAndLinkVariantBody>("CreateAndLinkVariantBody");
    t.shape::<ferrazio::marketplace::CreateAndLinkVariantResultDto>(
        "CreateAndLinkVariantResultDto",
    );
    t.shape::<ferrazio::marketplace::CreateMarketplaceAccountBody>("CreateMarketplaceAccountBody");
    t.shape::<ferrazio::marketplace::FoodMenuDto>("FoodMenuDto");
    t.shape::<ferrazio::marketplace::FoodMenuSectionBody>("FoodMenuSectionBody");
    t.shape::<ferrazio::marketplace::FoodMenuSectionDto>("FoodMenuSectionDto");
    t.shape::<ferrazio::marketplace::FoodMenuSectionItemsBody>("FoodMenuSectionItemsBody");
    t.shape::<ferrazio::marketplace::FoodMenuSectionStatusDto>("FoodMenuSectionStatusDto");
    t.shape::<ferrazio::marketplace::FoodMenuSectionTemplateDto>("FoodMenuSectionTemplateDto");
    t.shape::<ferrazio::marketplace::FoodMenuStateDto>("FoodMenuStateDto");
    t.shape::<ferrazio::marketplace::IssueOrderInvoiceBody>("IssueOrderInvoiceBody");
    t.shape::<ferrazio::marketplace::LinkMarketplaceFoodStoreBody>("LinkMarketplaceFoodStoreBody");
    t.shape::<ferrazio::marketplace::LinkMarketplaceVariantBody>("LinkMarketplaceVariantBody");
    t.shape::<ferrazio::marketplace::MarketplaceAccountDto>("MarketplaceAccountDto");
    t.shape::<ferrazio::marketplace::MarketplaceAccountEventDto>("MarketplaceAccountEventDto");
    t.shape::<ferrazio::marketplace::MarketplaceAccountEventsPageDto>(
        "MarketplaceAccountEventsPageDto",
    );
    t.shape::<ferrazio::marketplace::MarketplaceAccountPolicyDto>("MarketplaceAccountPolicyDto");
    t.shape::<ferrazio::marketplace::MarketplaceAccountStallDto>("MarketplaceAccountStallDto");
    t.shape::<ferrazio::marketplace::MarketplaceAccountStatus>("MarketplaceAccountStatus");
    t.shape::<ferrazio::marketplace::MarketplaceAccountsPageDto>("MarketplaceAccountsPageDto");
    t.shape::<ferrazio::marketplace::MarketplaceAuthorizationDto>("MarketplaceAuthorizationDto");
    t.shape::<ferrazio::marketplace::MarketplaceBuyerDto>("MarketplaceBuyerDto");
    t.shape::<ferrazio::marketplace::MarketplaceCapabilitiesDto>("MarketplaceCapabilitiesDto");
    t.shape::<ferrazio::marketplace::MarketplaceCategoryAttributeDto>(
        "MarketplaceCategoryAttributeDto",
    );
    t.shape::<ferrazio::marketplace::MarketplaceCategoryAttributeValueDto>(
        "MarketplaceCategoryAttributeValueDto",
    );
    t.shape::<ferrazio::marketplace::MarketplaceCategoryAttributesDto>(
        "MarketplaceCategoryAttributesDto",
    );
    t.shape::<ferrazio::marketplace::MarketplaceCategoryPredictionDto>(
        "MarketplaceCategoryPredictionDto",
    );
    t.shape::<ferrazio::marketplace::MarketplaceCategoryPredictionsDto>(
        "MarketplaceCategoryPredictionsDto",
    );
    t.shape::<ferrazio::marketplace::MarketplaceDeadLetterDto>("MarketplaceDeadLetterDto");
    t.shape::<ferrazio::marketplace::MarketplaceDeadLetterSource>("MarketplaceDeadLetterSource");
    t.shape::<ferrazio::marketplace::MarketplaceDeadLettersPageDto>(
        "MarketplaceDeadLettersPageDto",
    );
    t.shape::<ferrazio::marketplace::MarketplaceDraftStatus>("MarketplaceDraftStatus");
    t.shape::<ferrazio::marketplace::MarketplaceExternalStockDto>("MarketplaceExternalStockDto");
    t.shape::<ferrazio::marketplace::MarketplaceExternalStockPageDto>(
        "MarketplaceExternalStockPageDto",
    );
    t.shape::<ferrazio::marketplace::MarketplaceFeeDto>("MarketplaceFeeDto");
    t.shape::<ferrazio::marketplace::MarketplaceFeeType>("MarketplaceFeeType");
    t.shape::<ferrazio::marketplace::MarketplaceFoodAdjustmentDto>("MarketplaceFoodAdjustmentDto");
    t.shape::<ferrazio::marketplace::MarketplaceFoodAdjustmentKind>(
        "MarketplaceFoodAdjustmentKind",
    );
    t.shape::<ferrazio::marketplace::MarketplaceFoodAdjustmentParty>(
        "MarketplaceFoodAdjustmentParty",
    );
    t.shape::<ferrazio::marketplace::MarketplaceFoodAdjustmentTarget>(
        "MarketplaceFoodAdjustmentTarget",
    );
    t.shape::<ferrazio::marketplace::MarketplaceFoodAlternativeKind>(
        "MarketplaceFoodAlternativeKind",
    );
    t.shape::<ferrazio::marketplace::MarketplaceFoodCancellationReasonDto>(
        "MarketplaceFoodCancellationReasonDto",
    );
    t.shape::<ferrazio::marketplace::MarketplaceFoodCancellationReasonsDto>(
        "MarketplaceFoodCancellationReasonsDto",
    );
    t.shape::<ferrazio::marketplace::MarketplaceFoodCommand>("MarketplaceFoodCommand");
    t.shape::<ferrazio::marketplace::MarketplaceFoodConfirmMethod>("MarketplaceFoodConfirmMethod");
    t.shape::<ferrazio::marketplace::MarketplaceFoodDisputeAlternativeDto>(
        "MarketplaceFoodDisputeAlternativeDto",
    );
    t.shape::<ferrazio::marketplace::MarketplaceFoodDisputeAnswer>("MarketplaceFoodDisputeAnswer");
    t.shape::<ferrazio::marketplace::MarketplaceFoodDisputeDto>("MarketplaceFoodDisputeDto");
    t.shape::<ferrazio::marketplace::MarketplaceFoodDisputeKind>("MarketplaceFoodDisputeKind");
    t.shape::<ferrazio::marketplace::MarketplaceFoodDisputeOptionsDto>(
        "MarketplaceFoodDisputeOptionsDto",
    );
    t.shape::<ferrazio::marketplace::MarketplaceFoodDisputeStatus>("MarketplaceFoodDisputeStatus");
    t.shape::<ferrazio::marketplace::MarketplaceFoodDisputesDto>("MarketplaceFoodDisputesDto");
    t.shape::<ferrazio::marketplace::MarketplaceFoodEventChannel>("MarketplaceFoodEventChannel");
    t.shape::<ferrazio::marketplace::MarketplaceFoodExpectedOperationStatus>(
        "MarketplaceFoodExpectedOperationStatus",
    );
    t.shape::<ferrazio::marketplace::MarketplaceFoodFinanceStateDto>(
        "MarketplaceFoodFinanceStateDto",
    );
    t.shape::<ferrazio::marketplace::MarketplaceFoodFinanceSyncDto>(
        "MarketplaceFoodFinanceSyncDto",
    );
    t.shape::<ferrazio::marketplace::MarketplaceFoodFulfillment>("MarketplaceFoodFulfillment");
    t.shape::<ferrazio::marketplace::MarketplaceFoodLineOptionDto>("MarketplaceFoodLineOptionDto");
    t.shape::<ferrazio::marketplace::MarketplaceFoodOperationStatus>(
        "MarketplaceFoodOperationStatus",
    );
    t.shape::<ferrazio::marketplace::MarketplaceFoodOrderDto>("MarketplaceFoodOrderDto");
    t.shape::<ferrazio::marketplace::MarketplaceFoodPauseOrigin>("MarketplaceFoodPauseOrigin");
    t.shape::<ferrazio::marketplace::MarketplaceFoodPauseStatus>("MarketplaceFoodPauseStatus");
    t.shape::<ferrazio::marketplace::MarketplaceFoodPaymentDto>("MarketplaceFoodPaymentDto");
    t.shape::<ferrazio::marketplace::MarketplaceFoodPaymentMethod>("MarketplaceFoodPaymentMethod");
    t.shape::<ferrazio::marketplace::MarketplaceFoodPayoutDto>("MarketplaceFoodPayoutDto");
    t.shape::<ferrazio::marketplace::MarketplaceFoodPayoutOperationsDto>(
        "MarketplaceFoodPayoutOperationsDto",
    );
    t.shape::<ferrazio::marketplace::MarketplaceFoodPayoutStatus>("MarketplaceFoodPayoutStatus");
    t.shape::<ferrazio::marketplace::MarketplaceFoodPayoutsPageDto>(
        "MarketplaceFoodPayoutsPageDto",
    );
    t.shape::<ferrazio::marketplace::MarketplaceFoodStoreDto>("MarketplaceFoodStoreDto");
    t.shape::<ferrazio::marketplace::MarketplaceFoodStorePauseDto>("MarketplaceFoodStorePauseDto");
    t.shape::<ferrazio::marketplace::MarketplaceFoodStoreShiftDto>("MarketplaceFoodStoreShiftDto");
    t.shape::<ferrazio::marketplace::MarketplaceFoodStoreStatus>("MarketplaceFoodStoreStatus");
    t.shape::<ferrazio::marketplace::MarketplaceInventoryAuthority>(
        "MarketplaceInventoryAuthority",
    );
    t.shape::<ferrazio::marketplace::MarketplaceInvoiceStatus>("MarketplaceInvoiceStatus");
    t.shape::<ferrazio::marketplace::MarketplaceInvoiceTrigger>("MarketplaceInvoiceTrigger");
    t.shape::<ferrazio::marketplace::MarketplaceLinkSuggestionDto>("MarketplaceLinkSuggestionDto");
    t.shape::<ferrazio::marketplace::MarketplaceLinkSuggestionOptionDto>(
        "MarketplaceLinkSuggestionOptionDto",
    );
    t.shape::<ferrazio::marketplace::MarketplaceLinkSuggestionReason>(
        "MarketplaceLinkSuggestionReason",
    );
    t.shape::<ferrazio::marketplace::MarketplaceLinkSuggestionsPageDto>(
        "MarketplaceLinkSuggestionsPageDto",
    );
    t.shape::<ferrazio::marketplace::MarketplaceListingDto>("MarketplaceListingDto");
    t.shape::<ferrazio::marketplace::MarketplaceListingStatus>("MarketplaceListingStatus");
    t.shape::<ferrazio::marketplace::MarketplaceListingStatusChange>(
        "MarketplaceListingStatusChange",
    );
    t.shape::<ferrazio::marketplace::MarketplaceListingVariantDto>("MarketplaceListingVariantDto");
    t.shape::<ferrazio::marketplace::MarketplaceListingsPageDto>("MarketplaceListingsPageDto");
    t.shape::<ferrazio::marketplace::MarketplaceLogisticType>("MarketplaceLogisticType");
    t.shape::<ferrazio::marketplace::MarketplaceOrderAcceptance>("MarketplaceOrderAcceptance");
    t.shape::<ferrazio::marketplace::MarketplaceOrderDto>("MarketplaceOrderDto");
    t.shape::<ferrazio::marketplace::MarketplaceOrderEventDto>("MarketplaceOrderEventDto");
    t.shape::<ferrazio::marketplace::MarketplaceOrderEventsPageDto>(
        "MarketplaceOrderEventsPageDto",
    );
    t.shape::<ferrazio::marketplace::MarketplaceOrderFinancialsDto>(
        "MarketplaceOrderFinancialsDto",
    );
    t.shape::<ferrazio::marketplace::MarketplaceOrderInvoiceDto>("MarketplaceOrderInvoiceDto");
    t.shape::<ferrazio::marketplace::MarketplaceOrderInvoicesDto>("MarketplaceOrderInvoicesDto");
    t.shape::<ferrazio::marketplace::MarketplaceOrderLineDto>("MarketplaceOrderLineDto");
    t.shape::<ferrazio::marketplace::MarketplaceOrderReturnDto>("MarketplaceOrderReturnDto");
    t.shape::<ferrazio::marketplace::MarketplaceOrderStatus>("MarketplaceOrderStatus");
    t.shape::<ferrazio::marketplace::MarketplaceOrdersPageDto>("MarketplaceOrdersPageDto");
    t.shape::<ferrazio::marketplace::MarketplaceProjectionStatus>("MarketplaceProjectionStatus");
    t.shape::<ferrazio::marketplace::MarketplaceProvider>("MarketplaceProvider");
    t.shape::<ferrazio::marketplace::MarketplaceProviderDto>("MarketplaceProviderDto");
    t.shape::<ferrazio::marketplace::MarketplaceProvidersDto>("MarketplaceProvidersDto");
    t.shape::<ferrazio::marketplace::MarketplacePublishDraftBody>("MarketplacePublishDraftBody");
    t.shape::<ferrazio::marketplace::MarketplacePublishDraftDto>("MarketplacePublishDraftDto");
    t.shape::<ferrazio::marketplace::MarketplacePublishDraftsPageDto>(
        "MarketplacePublishDraftsPageDto",
    );
    t.shape::<ferrazio::marketplace::MarketplacePushOutcome>("MarketplacePushOutcome");
    t.shape::<ferrazio::marketplace::MarketplaceReturnStatus>("MarketplaceReturnStatus");
    t.shape::<ferrazio::marketplace::MarketplaceSellableDto>("MarketplaceSellableDto");
    t.shape::<ferrazio::marketplace::MarketplaceSellablePageDto>("MarketplaceSellablePageDto");
    t.shape::<ferrazio::marketplace::MarketplaceSellablePushDto>("MarketplaceSellablePushDto");
    t.shape::<ferrazio::marketplace::MarketplaceSellablePushesPageDto>(
        "MarketplaceSellablePushesPageDto",
    );
    t.shape::<ferrazio::marketplace::MarketplaceSellerCancelReason>(
        "MarketplaceSellerCancelReason",
    );
    t.shape::<ferrazio::marketplace::MarketplaceSettlementDto>("MarketplaceSettlementDto");
    t.shape::<ferrazio::marketplace::MarketplaceSettlementLineDto>("MarketplaceSettlementLineDto");
    t.shape::<ferrazio::marketplace::MarketplaceSettlementLineType>(
        "MarketplaceSettlementLineType",
    );
    t.shape::<ferrazio::marketplace::MarketplaceSettlementResidueDto>(
        "MarketplaceSettlementResidueDto",
    );
    t.shape::<ferrazio::marketplace::MarketplaceSettlementResidueStatus>(
        "MarketplaceSettlementResidueStatus",
    );
    t.shape::<ferrazio::marketplace::MarketplaceSettlementStatus>("MarketplaceSettlementStatus");
    t.shape::<ferrazio::marketplace::MarketplaceSettlementsPageDto>(
        "MarketplaceSettlementsPageDto",
    );
    t.shape::<ferrazio::marketplace::MarketplaceShipmentDto>("MarketplaceShipmentDto");
    t.shape::<ferrazio::marketplace::MarketplaceShipmentStatus>("MarketplaceShipmentStatus");
    t.shape::<ferrazio::marketplace::MarketplaceShipmentsDto>("MarketplaceShipmentsDto");
    t.shape::<ferrazio::marketplace::MarketplaceStatusOrigin>("MarketplaceStatusOrigin");
    t.shape::<ferrazio::marketplace::MarketplaceSyncOperationDto>("MarketplaceSyncOperationDto");
    t.shape::<ferrazio::marketplace::MarketplaceSyncOperationKind>("MarketplaceSyncOperationKind");
    t.shape::<ferrazio::marketplace::MarketplaceSyncOperationsPageDto>(
        "MarketplaceSyncOperationsPageDto",
    );
    t.shape::<ferrazio::marketplace::MarketplaceSyncStatus>("MarketplaceSyncStatus");
    t.shape::<ferrazio::marketplace::MarketplaceUsageAccountDto>("MarketplaceUsageAccountDto");
    t.shape::<ferrazio::marketplace::MarketplaceUsageDto>("MarketplaceUsageDto");
    t.shape::<ferrazio::marketplace::MarketplaceUsageOrderDto>("MarketplaceUsageOrderDto");
    t.shape::<ferrazio::marketplace::MarketplaceVariantPoliciesPageDto>(
        "MarketplaceVariantPoliciesPageDto",
    );
    t.shape::<ferrazio::marketplace::MarketplaceVariantPolicyDeletedDto>(
        "MarketplaceVariantPolicyDeletedDto",
    );
    t.shape::<ferrazio::marketplace::MarketplaceVariantPolicyDto>("MarketplaceVariantPolicyDto");
    t.shape::<ferrazio::marketplace::PauseMarketplaceFoodStoreBody>(
        "PauseMarketplaceFoodStoreBody",
    );
    t.shape::<ferrazio::marketplace::PredictMarketplaceCategoryBody>(
        "PredictMarketplaceCategoryBody",
    );
    t.shape::<ferrazio::marketplace::ResolveMarketplaceOrderLineBody>(
        "ResolveMarketplaceOrderLineBody",
    );
    t.shape::<ferrazio::marketplace::SendMarketplaceFoodCommandBody>(
        "SendMarketplaceFoodCommandBody",
    );
    t.shape::<ferrazio::marketplace::SetMarketplaceFoodStoreConfirmMethodBody>(
        "SetMarketplaceFoodStoreConfirmMethodBody",
    );
    t.shape::<ferrazio::marketplace::SetMarketplaceFoodStoreHoursBody>(
        "SetMarketplaceFoodStoreHoursBody",
    );
    t.shape::<ferrazio::marketplace::SetMarketplaceFoodStorePresenceBody>(
        "SetMarketplaceFoodStorePresenceBody",
    );
    t.shape::<ferrazio::marketplace::SetMarketplaceVariantPolicyBody>(
        "SetMarketplaceVariantPolicyBody",
    );
    t.shape::<ferrazio::marketplace::StartMarketplaceAuthorizationBody>(
        "StartMarketplaceAuthorizationBody",
    );
    t.shape::<ferrazio::marketplace::UpdateMarketplaceAccountPolicyBody>(
        "UpdateMarketplaceAccountPolicyBody",
    );
    t.shape::<ferrazio::marketplace::UpdateMarketplaceListingBody>("UpdateMarketplaceListingBody");
    t.shape::<ferrazio::marketplace::SheetImportBody>("SheetImportBody");
    t.shape::<ferrazio::marketplace::SheetImportKeyDto>("SheetImportKeyDto");
    t.shape::<ferrazio::marketplace::SheetImportRejectionDto>("SheetImportRejectionDto");
    t.shape::<ferrazio::marketplace::SheetImportReportDto>("SheetImportReportDto");
    t.finish();
}

#[tokio::test]
async fn calls_0() {
    let mut t = Contract::calls().await;
    t.call(
        "POST",
        "/v1/marketplace/orders/{id}/food/disputes/{dispute_id}/answer",
        "/v1/marketplace/orders/s%201/food/disputes/s%201/answer",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .answer_food_dispute(
                        "s 1",
                        "s 1",
                        &harness::sample("AnswerMarketplaceFoodDisputeBody"),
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
        "/v1/marketplace/orders/{id}/invoices/attach",
        "/v1/marketplace/orders/s%201/invoices/attach",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .attach_order_invoice("s 1")
                    .body(&harness::sample("AttachOrderInvoiceBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketplace/authorize/callback",
        "/v1/marketplace/authorize/callback",
        &["code=s 1", "state=s 1", "error=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .authorization_callback()
                    .code("s 1")
                    .state("s 1")
                    .error("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketplace/orders/{id}/cancel",
        "/v1/marketplace/orders/s%201/cancel",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .cancel_order_at_provider("s 1", &harness::sample("CancelMarketplaceOrderBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketplace/orders/{id}/project/cancel",
        "/v1/marketplace/orders/s%201/project/cancel",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .cancel_order_projection(
                        "s 1",
                        &harness::sample("CancelMarketplaceProjectionBody"),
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
        "/v1/marketplace/accounts/{id}/authorize/complete",
        "/v1/marketplace/accounts/s%201/authorize/complete",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .complete_authorization(
                        "s 1",
                        &harness::sample("CompleteMarketplaceAuthorizationBody"),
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
        "/v1/marketplace/orders/{id}/food/cash-received",
        "/v1/marketplace/orders/s%201/food/cash-received",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .confirm_food_cash("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketplace/orders/{id}/shipment/confirm",
        "/v1/marketplace/orders/s%201/shipment/confirm",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .confirm_order_shipment(
                        "s 1",
                        &harness::sample("ConfirmMarketplaceShipmentBody"),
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
        "/v1/marketplace/listings/{id}/photos/copy",
        "/v1/marketplace/listings/s%201/photos/copy",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .copy_listing_photos("s 1", &harness::sample("CopyListingPhotosBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketplace/accounts",
        "/v1/marketplace/accounts",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .create_account(&harness::sample("CreateMarketplaceAccountBody"))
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
        "/v1/marketplace/listings/{id}/variants/{variant_id}/create-and-link",
        "/v1/marketplace/listings/s%201/variants/s%201/create-and-link",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .create_and_link_variant(
                        "s 1",
                        "s 1",
                        &harness::sample("CreateAndLinkVariantBody"),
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
        "/v1/marketplace/accounts/{id}/drafts",
        "/v1/marketplace/accounts/s%201/drafts",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .create_draft("s 1", &harness::sample("MarketplacePublishDraftBody"))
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
        "/v1/marketplace/accounts/{id}/variant-policies/{catalog_variant_id}",
        "/v1/marketplace/accounts/s%201/variant-policies/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .delete_variant_policy("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/marketplace/accounts/{id}",
        "/v1/marketplace/accounts/s%201",
        &["reason=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .disconnect_account("s 1")
                    .reason("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketplace/accounts/{id}/store/pauses/{pause_id}/end",
        "/v1/marketplace/accounts/s%201/store/pauses/s%201/end",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .end_food_store_pause("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketplace/accounts/{id}",
        "/v1/marketplace/accounts/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.marketplace().get_account("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/marketplace/drafts/{id}",
        "/v1/marketplace/drafts/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.marketplace().get_draft("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/marketplace/accounts/{id}/payouts/{payout_id}/operations",
        "/v1/marketplace/accounts/s%201/payouts/s%201/operations",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .get_food_payout_operations("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketplace/accounts/{id}/store",
        "/v1/marketplace/accounts/s%201/store",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .get_food_store("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketplace/listings/{id}",
        "/v1/marketplace/listings/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.marketplace().get_listing("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/marketplace/orders/{id}",
        "/v1/marketplace/orders/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.marketplace().get_order("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/marketplace/orders/{id}/financials",
        "/v1/marketplace/orders/s%201/financials",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .get_order_financials("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketplace/accounts/{id}/policy",
        "/v1/marketplace/accounts/s%201/policy",
        &[],
        &[],
        |fz| Box::pin(async move { fz.marketplace().get_policy("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/marketplace/sellable/{variant_id}",
        "/v1/marketplace/sellable/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.marketplace().get_sellable("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/marketplace/settlements/{id}",
        "/v1/marketplace/settlements/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .get_settlement("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketplace/usage",
        "/v1/marketplace/usage",
        &["period=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .get_usage()
                    .period("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketplace/accounts/{id}/links/import",
        "/v1/marketplace/accounts/s%201/links/import",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .import_links("s 1", &harness::sample("SheetImportBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketplace/accounts/{id}/listings/import",
        "/v1/marketplace/accounts/s%201/listings/import",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .import_listings("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketplace/orders/{id}/invoices",
        "/v1/marketplace/orders/s%201/invoices",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .issue_order_invoice("s 1")
                    .body(&harness::sample("IssueOrderInvoiceBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketplace/accounts/{id}/store/link",
        "/v1/marketplace/accounts/s%201/store/link",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .link_food_store("s 1", &harness::sample("LinkMarketplaceFoodStoreBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketplace/listings/{id}/variants/{variant_id}/link",
        "/v1/marketplace/listings/s%201/variants/s%201/link",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .link_variant("s 1", "s 1", &harness::sample("LinkMarketplaceVariantBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketplace/accounts/{id}/events",
        "/v1/marketplace/accounts/s%201/events",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .list_account_events("s 1")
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
        "/v1/marketplace/accounts",
        "/v1/marketplace/accounts",
        &[
            "provider=mercadolivre",
            "status=pending",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .list_accounts()
                    .provider(ferrazio::marketplace::MarketplaceProvider::from(
                        "mercadolivre",
                    ))
                    .status(ferrazio::marketplace::MarketplaceAccountStatus::from(
                        "pending",
                    ))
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
        "/v1/marketplace/accounts/{id}/categories/{category_id}/attributes",
        "/v1/marketplace/accounts/s%201/categories/s%201/attributes",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .list_category_attributes("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketplace/accounts/{id}/dead-letters",
        "/v1/marketplace/accounts/s%201/dead-letters",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .list_dead_letters("s 1")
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
        "/v1/marketplace/accounts/{id}/drafts",
        "/v1/marketplace/accounts/s%201/drafts",
        &["status=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .list_drafts("s 1")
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
        "/v1/marketplace/accounts/{id}/external-stock",
        "/v1/marketplace/accounts/s%201/external-stock",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .list_external_stock("s 1")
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
        "/v1/marketplace/orders/{id}/food/cancellation-reasons",
        "/v1/marketplace/orders/s%201/food/cancellation-reasons",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .list_food_cancellation_reasons("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketplace/orders/{id}/food/disputes",
        "/v1/marketplace/orders/s%201/food/disputes",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .list_food_disputes("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketplace/accounts/{id}/payouts",
        "/v1/marketplace/accounts/s%201/payouts",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .list_food_payouts("s 1")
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
async fn calls_1() {
    let mut t = Contract::calls().await;
    t.call(
        "GET",
        "/v1/marketplace/accounts/{id}/link-suggestions",
        "/v1/marketplace/accounts/s%201/link-suggestions",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .list_link_suggestions("s 1")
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
        "/v1/marketplace/accounts/{id}/listings",
        "/v1/marketplace/accounts/s%201/listings",
        &[
            "status=active",
            "unlinked_only=true",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .list_listings("s 1")
                    .status(ferrazio::marketplace::MarketplaceListingStatus::from(
                        "active",
                    ))
                    .unlinked_only(true)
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
        "/v1/marketplace/orders/{id}/events",
        "/v1/marketplace/orders/s%201/events",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .list_order_events("s 1")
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
        "/v1/marketplace/orders/{id}/invoices",
        "/v1/marketplace/orders/s%201/invoices",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .list_order_invoices("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketplace/accounts/{id}/orders",
        "/v1/marketplace/accounts/s%201/orders",
        &[
            "status=created",
            "projection_status=pending",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .list_orders("s 1")
                    .status(ferrazio::marketplace::MarketplaceOrderStatus::from(
                        "created",
                    ))
                    .projection_status(ferrazio::marketplace::MarketplaceProjectionStatus::from(
                        "pending",
                    ))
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
        "/v1/marketplace/providers",
        "/v1/marketplace/providers",
        &[],
        &[],
        |fz| Box::pin(async move { fz.marketplace().list_providers().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/marketplace/accounts/{id}/sellable",
        "/v1/marketplace/accounts/s%201/sellable",
        &["divergent_only=true", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .list_sellable("s 1")
                    .divergent_only(true)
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
        "/v1/marketplace/sellable/{variant_id}/pushes",
        "/v1/marketplace/sellable/s%201/pushes",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .list_sellable_pushes("s 1")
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
        "/v1/marketplace/accounts/{id}/settlements",
        "/v1/marketplace/accounts/s%201/settlements",
        &["status=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .list_settlements("s 1")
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
        "/v1/marketplace/orders/{id}/shipments",
        "/v1/marketplace/orders/s%201/shipments",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .list_shipments("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketplace/accounts/{id}/sync-operations",
        "/v1/marketplace/accounts/s%201/sync-operations",
        &["status=pending", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .list_sync_operations("s 1")
                    .status(ferrazio::marketplace::MarketplaceSyncStatus::from(
                        "pending",
                    ))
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
        "/v1/marketplace/accounts/{id}/variant-policies",
        "/v1/marketplace/accounts/s%201/variant-policies",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .list_variant_policies("s 1")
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
        "/v1/marketplace/accounts/{id}/store/pauses",
        "/v1/marketplace/accounts/s%201/store/pauses",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .pause_food_store("s 1", &harness::sample("PauseMarketplaceFoodStoreBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketplace/accounts/{id}/categories/predict",
        "/v1/marketplace/accounts/s%201/categories/predict",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .predict_category("s 1", &harness::sample("PredictMarketplaceCategoryBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketplace/sellable/{variant_id}/push",
        "/v1/marketplace/sellable/s%201/push",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .push_sellable_now("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketplace/drafts/{id}/queue",
        "/v1/marketplace/drafts/s%201/queue",
        &[],
        &[],
        |fz| Box::pin(async move { fz.marketplace().queue_draft("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/marketplace/orders/{id}/refetch",
        "/v1/marketplace/orders/s%201/refetch",
        &[],
        &[],
        |fz| Box::pin(async move { fz.marketplace().refetch_order("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/marketplace/accounts/{id}/store/refresh",
        "/v1/marketplace/accounts/s%201/store/refresh",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .refresh_food_store("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketplace/sync-operations/{id}/reprocess",
        "/v1/marketplace/sync-operations/s%201/reprocess",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .reprocess_sync_operation("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketplace/orders/{id}/project",
        "/v1/marketplace/orders/s%201/project",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .reproject_order("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketplace/orders/{id}/lines/{line_id}/resolve",
        "/v1/marketplace/orders/s%201/lines/s%201/resolve",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .resolve_order_line(
                        "s 1",
                        "s 1",
                        &harness::sample("ResolveMarketplaceOrderLineBody"),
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
        "/v1/marketplace/orders/{id}/food/commands",
        "/v1/marketplace/orders/s%201/food/commands",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .send_food_command("s 1", &harness::sample("SendMarketplaceFoodCommandBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/marketplace/accounts/{id}/store/confirm-method",
        "/v1/marketplace/accounts/s%201/store/confirm-method",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .set_food_store_confirm_method(
                        "s 1",
                        &harness::sample("SetMarketplaceFoodStoreConfirmMethodBody"),
                    )
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/marketplace/accounts/{id}/store/hours",
        "/v1/marketplace/accounts/s%201/store/hours",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .set_food_store_hours(
                        "s 1",
                        &harness::sample("SetMarketplaceFoodStoreHoursBody"),
                    )
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/marketplace/accounts/{id}/store/presence",
        "/v1/marketplace/accounts/s%201/store/presence",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .set_food_store_presence(
                        "s 1",
                        &harness::sample("SetMarketplaceFoodStorePresenceBody"),
                    )
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/marketplace/accounts/{id}/variant-policies/{catalog_variant_id}",
        "/v1/marketplace/accounts/s%201/variant-policies/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .set_variant_policy(
                        "s 1",
                        "s 1",
                        &harness::sample("SetMarketplaceVariantPolicyBody"),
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
        "/v1/marketplace/accounts/{id}/authorize",
        "/v1/marketplace/accounts/s%201/authorize",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .start_authorization("s 1")
                    .body(&harness::sample("StartMarketplaceAuthorizationBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketplace/accounts/{id}/payouts/sync",
        "/v1/marketplace/accounts/s%201/payouts/sync",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .sync_food_finance("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/marketplace/listings/{id}/variants/{variant_id}/link",
        "/v1/marketplace/listings/s%201/variants/s%201/link",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .unlink_variant("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/marketplace/drafts/{id}",
        "/v1/marketplace/drafts/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .update_draft("s 1", &harness::sample("MarketplacePublishDraftBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/marketplace/listings/{id}",
        "/v1/marketplace/listings/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .update_listing("s 1", &harness::sample("UpdateMarketplaceListingBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/marketplace/accounts/{id}/policy",
        "/v1/marketplace/accounts/s%201/policy",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .update_policy(
                        "s 1",
                        &harness::sample("UpdateMarketplaceAccountPolicyBody"),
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
        "/v1/marketplace/orders/{id}/residue/write-off",
        "/v1/marketplace/orders/s%201/residue/write-off",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .write_off_order_residue("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketplace/accounts/{id}/menu/sections",
        "/v1/marketplace/accounts/s%201/menu/sections",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .food_menu()
                    .create_food_menu_section("s 1", &harness::sample("FoodMenuSectionBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/marketplace/accounts/{id}/menu/sections/{section_id}",
        "/v1/marketplace/accounts/s%201/menu/sections/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .food_menu()
                    .delete_food_menu_section("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/marketplace/accounts/{id}/menu",
        "/v1/marketplace/accounts/s%201/menu",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .food_menu()
                    .get_food_menu("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/marketplace/accounts/{id}/menu/push",
        "/v1/marketplace/accounts/s%201/menu/push",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .food_menu()
                    .push_food_menu("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/marketplace/accounts/{id}/menu/sections/{section_id}/items",
        "/v1/marketplace/accounts/s%201/menu/sections/s%201/items",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .food_menu()
                    .set_food_menu_section_items(
                        "s 1",
                        "s 1",
                        &harness::sample("FoodMenuSectionItemsBody"),
                    )
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/marketplace/accounts/{id}/menu/sections/{section_id}",
        "/v1/marketplace/accounts/s%201/menu/sections/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.marketplace()
                    .food_menu()
                    .update_food_menu_section("s 1", "s 1", &harness::sample("FoodMenuSectionBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}
