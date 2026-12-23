// Gerado por scripts/generate.ts. Não edite.

use crate::harness::{self, Contract};

#[test]
fn types() {
    let mut t = Contract::shapes();
    t.shape::<ferrazio::pay::AccountSessionDto>("AccountSessionDto");
    t.shape::<ferrazio::pay::AccountingBalanceLineDto>("AccountingBalanceLineDto");
    t.shape::<ferrazio::pay::AccountingBalanceSheetDto>("AccountingBalanceSheetDto");
    t.shape::<ferrazio::pay::AccountingDreClassAccountDto>("AccountingDreClassAccountDto");
    t.shape::<ferrazio::pay::AccountingDreClassListDto>("AccountingDreClassListDto");
    t.shape::<ferrazio::pay::AccountingIncomeLinesDto>("AccountingIncomeLinesDto");
    t.shape::<ferrazio::pay::AccountingIncomeStatementDto>("AccountingIncomeStatementDto");
    t.shape::<ferrazio::pay::AccountingSetDreClassBody>("AccountingSetDreClassBody");
    t.shape::<ferrazio::pay::AccountingStatementAccountDto>("AccountingStatementAccountDto");
    t.shape::<ferrazio::pay::AccountingWorkingCapitalDto>("AccountingWorkingCapitalDto");
    t.shape::<ferrazio::pay::AccountsPayableDto>("AccountsPayableDto");
    t.shape::<ferrazio::pay::AccountsReceivableDto>("AccountsReceivableDto");
    t.shape::<ferrazio::pay::AcquirerPinDto>("AcquirerPinDto");
    t.shape::<ferrazio::pay::AcquirerPinsDto>("AcquirerPinsDto");
    t.shape::<ferrazio::pay::AcquirerReceivablesBoardDto>("AcquirerReceivablesBoardDto");
    t.shape::<ferrazio::pay::AcquirerReceivablesDto>("AcquirerReceivablesDto");
    t.shape::<ferrazio::pay::AcquiringInstallmentPriceDto>("AcquiringInstallmentPriceDto");
    t.shape::<ferrazio::pay::AcquiringOptionDto>("AcquiringOptionDto");
    t.shape::<ferrazio::pay::AcquiringPublicKeyDto>("AcquiringPublicKeyDto");
    t.shape::<ferrazio::pay::AgingReportDto>("AgingReportDto");
    t.shape::<ferrazio::pay::AllocationDto>("AllocationDto");
    t.shape::<ferrazio::pay::AllocationLineBody>("AllocationLineBody");
    t.shape::<ferrazio::pay::AllocationsListDto>("AllocationsListDto");
    t.shape::<ferrazio::pay::AnticipateReceivableBody>("AnticipateReceivableBody");
    t.shape::<ferrazio::pay::ApplyChargesBody>("ApplyChargesBody");
    t.shape::<ferrazio::pay::ApprovalFlowDto>("ApprovalFlowDto");
    t.shape::<ferrazio::pay::ApprovalFlowStepBody>("ApprovalFlowStepBody");
    t.shape::<ferrazio::pay::ApprovalFlowStepDto>("ApprovalFlowStepDto");
    t.shape::<ferrazio::pay::ApprovalFlowsListDto>("ApprovalFlowsListDto");
    t.shape::<ferrazio::pay::ApprovalInstanceDto>("ApprovalInstanceDto");
    t.shape::<ferrazio::pay::ApprovalInstancesListDto>("ApprovalInstancesListDto");
    t.shape::<ferrazio::pay::ApprovalStepDecisionDto>("ApprovalStepDecisionDto");
    t.shape::<ferrazio::pay::ApprovalStepInstanceDto>("ApprovalStepInstanceDto");
    t.shape::<ferrazio::pay::AttachFileBody>("AttachFileBody");
    t.shape::<ferrazio::pay::AttachmentDto>("AttachmentDto");
    t.shape::<ferrazio::pay::AttachmentsListDto>("AttachmentsListDto");
    t.shape::<ferrazio::pay::BankAccountDto>("BankAccountDto");
    t.shape::<ferrazio::pay::BankAccountsListDto>("BankAccountsListDto");
    t.shape::<ferrazio::pay::BankReconciliationDto>("BankReconciliationDto");
    t.shape::<ferrazio::pay::BankStatementLineDto>("BankStatementLineDto");
    t.shape::<ferrazio::pay::BudgetComparisonDto>("BudgetComparisonDto");
    t.shape::<ferrazio::pay::BudgetComparisonRowDto>("BudgetComparisonRowDto");
    t.shape::<ferrazio::pay::BudgetCreateBody>("BudgetCreateBody");
    t.shape::<ferrazio::pay::BudgetDeletedDto>("BudgetDeletedDto");
    t.shape::<ferrazio::pay::BudgetDetailDto>("BudgetDetailDto");
    t.shape::<ferrazio::pay::BudgetDto>("BudgetDto");
    t.shape::<ferrazio::pay::BudgetLineDto>("BudgetLineDto");
    t.shape::<ferrazio::pay::BudgetLinesBody>("BudgetLinesBody");
    t.shape::<ferrazio::pay::BudgetPageDto>("BudgetPageDto");
    t.shape::<ferrazio::pay::BudgetUpdateBody>("BudgetUpdateBody");
    t.shape::<ferrazio::pay::BusinessUnitDto>("BusinessUnitDto");
    t.shape::<ferrazio::pay::BusinessUnitsListDto>("BusinessUnitsListDto");
    t.shape::<ferrazio::pay::CancelPayableSeriesBody>("CancelPayableSeriesBody");
    t.shape::<ferrazio::pay::CancelReceivableSeriesBody>("CancelReceivableSeriesBody");
    t.shape::<ferrazio::pay::CaptureChargeBody>("CaptureChargeBody");
    t.shape::<ferrazio::pay::CardAuthenticationDto>("CardAuthenticationDto");
    t.shape::<ferrazio::pay::CardIntentDto>("CardIntentDto");
    t.shape::<ferrazio::pay::CardIntentOutcomeDto>("CardIntentOutcomeDto");
    t.shape::<ferrazio::pay::CardPaymentBody>("CardPaymentBody");
    t.shape::<ferrazio::pay::CashCycleDto>("CashCycleDto");
    t.shape::<ferrazio::pay::CashFlowForecastDto>("CashFlowForecastDto");
    t.shape::<ferrazio::pay::CashFlowRealizedDto>("CashFlowRealizedDto");
    t.shape::<ferrazio::pay::CategoriesListDto>("CategoriesListDto");
    t.shape::<ferrazio::pay::CategoryDto>("CategoryDto");
    t.shape::<ferrazio::pay::CategorySuggestionDto>("CategorySuggestionDto");
    t.shape::<ferrazio::pay::CategorySuggestionsDto>("CategorySuggestionsDto");
    t.shape::<ferrazio::pay::ChangeSubscriptionPlanBody>("ChangeSubscriptionPlanBody");
    t.shape::<ferrazio::pay::ChargeAccountsBody>("ChargeAccountsBody");
    t.shape::<ferrazio::pay::ChargeCardDetailsDto>("ChargeCardDetailsDto");
    t.shape::<ferrazio::pay::ChargeCryptoDetailsDto>("ChargeCryptoDetailsDto");
    t.shape::<ferrazio::pay::ChargeDto>("ChargeDto");
    t.shape::<ferrazio::pay::ChargeInstructionDto>("ChargeInstructionDto");
    t.shape::<ferrazio::pay::ChargeInstructionsListDto>("ChargeInstructionsListDto");
    t.shape::<ferrazio::pay::ChargeOverviewDto>("ChargeOverviewDto");
    t.shape::<ferrazio::pay::ChargeOverviewPageDto>("ChargeOverviewPageDto");
    t.shape::<ferrazio::pay::ChargePayerAddressBody>("ChargePayerAddressBody");
    t.shape::<ferrazio::pay::ChargePayerBody>("ChargePayerBody");
    t.shape::<ferrazio::pay::ChargeReceivableDto>("ChargeReceivableDto");
    t.shape::<ferrazio::pay::ChargeReceivablesPageDto>("ChargeReceivablesPageDto");
    t.shape::<ferrazio::pay::ChargeSubscriptionCycleBody>("ChargeSubscriptionCycleBody");
    t.shape::<ferrazio::pay::ChargeSubscriptionCycleDto>("ChargeSubscriptionCycleDto");
    t.shape::<ferrazio::pay::ChargeTermsTemplateDto>("ChargeTermsTemplateDto");
    t.shape::<ferrazio::pay::ChargeTermsTemplatesListDto>("ChargeTermsTemplatesListDto");
    t.shape::<ferrazio::pay::ChartAccountDto>("ChartAccountDto");
    t.shape::<ferrazio::pay::ChartAccountTreeDto>("ChartAccountTreeDto");
    t.shape::<ferrazio::pay::ChartAccountsListDto>("ChartAccountsListDto");
    t.shape::<ferrazio::pay::CloseFiscalPeriodRangeBody>("CloseFiscalPeriodRangeBody");
    t.shape::<ferrazio::pay::ClosePortalSessionBody>("ClosePortalSessionBody");
    t.shape::<ferrazio::pay::ClosedPortalSessionDto>("ClosedPortalSessionDto");
    t.shape::<ferrazio::pay::CnaeDto>("CnaeDto");
    t.shape::<ferrazio::pay::CnpjInfoDto>("CnpjInfoDto");
    t.shape::<ferrazio::pay::CommentsListDto>("CommentsListDto");
    t.shape::<ferrazio::pay::CompleteCardIntentBody>("CompleteCardIntentBody");
    t.shape::<ferrazio::pay::ConfirmPortalAccessBody>("ConfirmPortalAccessBody");
    t.shape::<ferrazio::pay::ConfirmPortalContactBody>("ConfirmPortalContactBody");
    t.shape::<ferrazio::pay::ContractCreateBody>("ContractCreateBody");
    t.shape::<ferrazio::pay::ContractDetailDto>("ContractDetailDto");
    t.shape::<ferrazio::pay::ContractDto>("ContractDto");
    t.shape::<ferrazio::pay::ContractEventDto>("ContractEventDto");
    t.shape::<ferrazio::pay::ContractItemCreateBody>("ContractItemCreateBody");
    t.shape::<ferrazio::pay::ContractItemDto>("ContractItemDto");
    t.shape::<ferrazio::pay::ContractItemUpdateBody>("ContractItemUpdateBody");
    t.shape::<ferrazio::pay::ContractPageDto>("ContractPageDto");
    t.shape::<ferrazio::pay::ContractReadjustApplyBody>("ContractReadjustApplyBody");
    t.shape::<ferrazio::pay::ContractReadjustPreviewDto>("ContractReadjustPreviewDto");
    t.shape::<ferrazio::pay::ContractReadjustResultDto>("ContractReadjustResultDto");
    t.shape::<ferrazio::pay::ContractTermsDto>("ContractTermsDto");
    t.shape::<ferrazio::pay::ContractUpdateBody>("ContractUpdateBody");
    t.shape::<ferrazio::pay::CostCenterDto>("CostCenterDto");
    t.shape::<ferrazio::pay::CostCenterTreeDto>("CostCenterTreeDto");
    t.shape::<ferrazio::pay::CostCentersListDto>("CostCentersListDto");
    t.shape::<ferrazio::pay::CreateApprovalFlowBody>("CreateApprovalFlowBody");
    t.shape::<ferrazio::pay::CreateBankAccountBody>("CreateBankAccountBody");
    t.shape::<ferrazio::pay::CreateBusinessUnitBody>("CreateBusinessUnitBody");
    t.shape::<ferrazio::pay::CreateCardIntentBody>("CreateCardIntentBody");
    t.shape::<ferrazio::pay::CreateCategoryBody>("CreateCategoryBody");
    t.shape::<ferrazio::pay::CreateChargeBody>("CreateChargeBody");
    t.shape::<ferrazio::pay::CreateChargeTermsTemplateBody>("CreateChargeTermsTemplateBody");
    t.shape::<ferrazio::pay::CreateChartAccountBody>("CreateChartAccountBody");
    t.shape::<ferrazio::pay::CreateCommentBody>("CreateCommentBody");
    t.shape::<ferrazio::pay::CreateCostCenterBody>("CreateCostCenterBody");
    t.shape::<ferrazio::pay::CreateFinancialAccountBody>("CreateFinancialAccountBody");
    t.shape::<ferrazio::pay::CreateFiscalDispatchScheduleBody>("CreateFiscalDispatchScheduleBody");
    t.shape::<ferrazio::pay::CreateFiscalPlanBody>("CreateFiscalPlanBody");
    t.shape::<ferrazio::pay::CreatePayableBody>("CreatePayableBody");
    t.shape::<ferrazio::pay::CreatePayableInstallmentBody>("CreatePayableInstallmentBody");
    t.shape::<ferrazio::pay::CreatePaymentConditionBody>("CreatePaymentConditionBody");
    t.shape::<ferrazio::pay::CreatePaymentLinkBody>("CreatePaymentLinkBody");
    t.shape::<ferrazio::pay::CreatePaymentLinkResponseDto>("CreatePaymentLinkResponseDto");
    t.shape::<ferrazio::pay::CreatePixMandateBody>("CreatePixMandateBody");
    t.shape::<ferrazio::pay::CreateReceivableBody>("CreateReceivableBody");
    t.shape::<ferrazio::pay::CreateReceivableInstallmentBody>("CreateReceivableInstallmentBody");
    t.shape::<ferrazio::pay::CreateReceivableSeriesBody>("CreateReceivableSeriesBody");
    t.shape::<ferrazio::pay::CreateRecurrencePlanBody>("CreateRecurrencePlanBody");
    t.shape::<ferrazio::pay::CreateSeriesBody>("CreateSeriesBody");
    t.shape::<ferrazio::pay::CreateSocioPaymentBody>("CreateSocioPaymentBody");
    t.shape::<ferrazio::pay::CreateTaxRateBody>("CreateTaxRateBody");
    t.shape::<ferrazio::pay::CreateWalletBody>("CreateWalletBody");
    t.shape::<ferrazio::pay::CreatedChargeDto>("CreatedChargeDto");
    t.shape::<ferrazio::pay::CreditPolicyDto>("CreditPolicyDto");
    t.shape::<ferrazio::pay::CreditPolicyLookupDto>("CreditPolicyLookupDto");
    t.shape::<ferrazio::pay::CurrencyTotalDto>("CurrencyTotalDto");
    t.shape::<ferrazio::pay::CustomerCreditDto>("CustomerCreditDto");
    t.shape::<ferrazio::pay::DebtContractDetailDto>("DebtContractDetailDto");
    t.shape::<ferrazio::pay::DebtContractDto>("DebtContractDto");
    t.shape::<ferrazio::pay::DebtContractPageDto>("DebtContractPageDto");
    t.shape::<ferrazio::pay::DebtCreateBody>("DebtCreateBody");
    t.shape::<ferrazio::pay::DebtGenerateBody>("DebtGenerateBody");
    t.shape::<ferrazio::pay::DebtInstallmentDto>("DebtInstallmentDto");
    t.shape::<ferrazio::pay::DebtPayablesGeneratedDto>("DebtPayablesGeneratedDto");
    t.shape::<ferrazio::pay::DebtPortfolioDto>("DebtPortfolioDto");
    t.shape::<ferrazio::pay::DebtPortfolioItemDto>("DebtPortfolioItemDto");
    t.shape::<ferrazio::pay::DebtPositionDto>("DebtPositionDto");
    t.shape::<ferrazio::pay::DebtScheduleDto>("DebtScheduleDto");
    t.shape::<ferrazio::pay::DebtScheduleRowDto>("DebtScheduleRowDto");
    t.shape::<ferrazio::pay::DebtSimulateBody>("DebtSimulateBody");
    t.shape::<ferrazio::pay::DecideBody>("DecideBody");
    t.shape::<ferrazio::pay::DeleteAcquirerPinDto>("DeleteAcquirerPinDto");
    t.shape::<ferrazio::pay::DeleteApprovalFlowResultDto>("DeleteApprovalFlowResultDto");
    t.shape::<ferrazio::pay::DeleteBankAccountResultDto>("DeleteBankAccountResultDto");
    t.shape::<ferrazio::pay::DeleteBusinessUnitResultDto>("DeleteBusinessUnitResultDto");
    t.shape::<ferrazio::pay::DeleteCategoryResultDto>("DeleteCategoryResultDto");
    t.shape::<ferrazio::pay::DeleteChargeInstructionResultDto>("DeleteChargeInstructionResultDto");
    t.shape::<ferrazio::pay::DeleteChargeTermsTemplateResultDto>(
        "DeleteChargeTermsTemplateResultDto",
    );
    t.shape::<ferrazio::pay::DeleteFiscalDispatchScheduleResultDto>(
        "DeleteFiscalDispatchScheduleResultDto",
    );
    t.shape::<ferrazio::pay::DeleteFiscalPlanResultDto>("DeleteFiscalPlanResultDto");
    t.shape::<ferrazio::pay::DeleteMethodDiscountDto>("DeleteMethodDiscountDto");
    t.shape::<ferrazio::pay::DeletePaymentConditionResultDto>("DeletePaymentConditionResultDto");
    t.shape::<ferrazio::pay::DeleteRolePaymentLimitResultDto>("DeleteRolePaymentLimitResultDto");
    t.shape::<ferrazio::pay::DeleteSocioPaymentResultDto>("DeleteSocioPaymentResultDto");
    t.shape::<ferrazio::pay::DeleteTaxRateResultDto>("DeleteTaxRateResultDto");
    t.shape::<ferrazio::pay::DreCurrentDto>("DreCurrentDto");
    t.shape::<ferrazio::pay::FinancialAccountDto>("FinancialAccountDto");
    t.shape::<ferrazio::pay::FinancialAccountsListDto>("FinancialAccountsListDto");
    t.shape::<ferrazio::pay::FinancialOperationDto>("FinancialOperationDto");
    t.shape::<ferrazio::pay::FinancialPositionDto>("FinancialPositionDto");
    t.shape::<ferrazio::pay::FinancialSettingsDto>("FinancialSettingsDto");
    t.shape::<ferrazio::pay::FirstChargeDto>("FirstChargeDto");
    t.shape::<ferrazio::pay::FiscalDispatchRunDto>("FiscalDispatchRunDto");
    t.shape::<ferrazio::pay::FiscalDispatchScheduleDto>("FiscalDispatchScheduleDto");
    t.shape::<ferrazio::pay::FiscalDispatchSchedulesListDto>("FiscalDispatchSchedulesListDto");
    t.shape::<ferrazio::pay::FiscalPeriodBody>("FiscalPeriodBody");
    t.shape::<ferrazio::pay::FiscalPeriodDto>("FiscalPeriodDto");
    t.shape::<ferrazio::pay::FiscalPeriodsListDto>("FiscalPeriodsListDto");
    t.shape::<ferrazio::pay::FiscalPlanDto>("FiscalPlanDto");
    t.shape::<ferrazio::pay::FiscalPlansListDto>("FiscalPlansListDto");
    t.shape::<ferrazio::pay::FixedAssetCreateBody>("FixedAssetCreateBody");
    t.shape::<ferrazio::pay::FixedAssetDeletedDto>("FixedAssetDeletedDto");
    t.shape::<ferrazio::pay::FixedAssetDepreciationDto>("FixedAssetDepreciationDto");
    t.shape::<ferrazio::pay::FixedAssetDetailDto>("FixedAssetDetailDto");
    t.shape::<ferrazio::pay::FixedAssetDisposeBody>("FixedAssetDisposeBody");
    t.shape::<ferrazio::pay::FixedAssetDisposeDto>("FixedAssetDisposeDto");
    t.shape::<ferrazio::pay::FixedAssetDto>("FixedAssetDto");
    t.shape::<ferrazio::pay::FixedAssetListDto>("FixedAssetListDto");
    t.shape::<ferrazio::pay::FixedAssetPostingDto>("FixedAssetPostingDto");
    t.shape::<ferrazio::pay::FixedAssetRunBody>("FixedAssetRunBody");
    t.shape::<ferrazio::pay::FixedAssetRunDto>("FixedAssetRunDto");
    t.shape::<ferrazio::pay::FixedAssetSkipDto>("FixedAssetSkipDto");
    t.shape::<ferrazio::pay::FixedAssetUpdateBody>("FixedAssetUpdateBody");
    t.shape::<ferrazio::pay::ForecastDayDto>("ForecastDayDto");
    t.shape::<ferrazio::pay::FullOperationDto>("FullOperationDto");
    t.shape::<ferrazio::pay::GetFinancialSettingsDto>("GetFinancialSettingsDto");
    t.shape::<ferrazio::pay::HolderAccountDto>("HolderAccountDto");
    t.shape::<ferrazio::pay::HolderRepresentativeBody>("HolderRepresentativeBody");
    t.shape::<ferrazio::pay::ImportStatementBody>("ImportStatementBody");
    t.shape::<ferrazio::pay::ImportStatementFileBody>("ImportStatementFileBody");
    t.shape::<ferrazio::pay::ImportStatementResultDto>("ImportStatementResultDto");
    t.shape::<ferrazio::pay::IndexRateDto>("IndexRateDto");
    t.shape::<ferrazio::pay::IndexRateInputDto>("IndexRateInputDto");
    t.shape::<ferrazio::pay::IndexRateListDto>("IndexRateListDto");
    t.shape::<ferrazio::pay::IndexRatesBody>("IndexRatesBody");
    t.shape::<ferrazio::pay::InstallmentConfigBody>("InstallmentConfigBody");
    t.shape::<ferrazio::pay::InstallmentOptionDto>("InstallmentOptionDto");
    t.shape::<ferrazio::pay::InstallmentOverrideBody>("InstallmentOverrideBody");
    t.shape::<ferrazio::pay::InstallmentPlanPayableResponseDto>(
        "InstallmentPlanPayableResponseDto",
    );
    t.shape::<ferrazio::pay::InstallmentPlanReceivableResponseDto>(
        "InstallmentPlanReceivableResponseDto",
    );
    t.shape::<ferrazio::pay::InstallmentPolicyDto>("InstallmentPolicyDto");
    t.shape::<ferrazio::pay::InstallmentPolicyViewDto>("InstallmentPolicyViewDto");
    t.shape::<ferrazio::pay::InstallmentQuoteDto>("InstallmentQuoteDto");
    t.shape::<ferrazio::pay::InterestFineBody>("InterestFineBody");
    t.shape::<ferrazio::pay::ListAcquiringOptionsDto>("ListAcquiringOptionsDto");
    t.shape::<ferrazio::pay::MatchReconciliationBody>("MatchReconciliationBody");
    t.shape::<ferrazio::pay::MeasurementCreateBody>("MeasurementCreateBody");
    t.shape::<ferrazio::pay::MeasurementDto>("MeasurementDto");
    t.shape::<ferrazio::pay::MeasurementLineDto>("MeasurementLineDto");
    t.shape::<ferrazio::pay::MeasurementLineInputDto>("MeasurementLineInputDto");
    t.shape::<ferrazio::pay::MeasurementListDto>("MeasurementListDto");
    t.shape::<ferrazio::pay::MeasurementUpdateBody>("MeasurementUpdateBody");
    t.shape::<ferrazio::pay::MethodDiscountDto>("MethodDiscountDto");
    t.shape::<ferrazio::pay::MethodDiscountsDto>("MethodDiscountsDto");
    t.shape::<ferrazio::pay::MigrateRecipientBody>("MigrateRecipientBody");
    t.shape::<ferrazio::pay::NewEntryBody>("NewEntryBody");
    t.shape::<ferrazio::pay::NewStatementLineBody>("NewStatementLineBody");
    t.shape::<ferrazio::pay::NewTransactionBody>("NewTransactionBody");
    t.shape::<ferrazio::pay::OperationEntryDto>("OperationEntryDto");
    t.shape::<ferrazio::pay::OperationListItemDto>("OperationListItemDto");
    t.shape::<ferrazio::pay::OperationTransactionDto>("OperationTransactionDto");
    t.shape::<ferrazio::pay::OperationsListDto>("OperationsListDto");
    t.shape::<ferrazio::pay::PartyTermsBody>("PartyTermsBody");
    t.shape::<ferrazio::pay::PartyTermsDeletedDto>("PartyTermsDeletedDto");
    t.shape::<ferrazio::pay::PartyTermsDto>("PartyTermsDto");
    t.shape::<ferrazio::pay::PartyTermsListDto>("PartyTermsListDto");
    t.shape::<ferrazio::pay::PartyTermsViewDto>("PartyTermsViewDto");
    t.shape::<ferrazio::pay::PayAccountRole>("PayAccountRole");
    t.shape::<ferrazio::pay::PayAcquiringMethod>("PayAcquiringMethod");
    t.shape::<ferrazio::pay::PayAllocationBasis>("PayAllocationBasis");
    t.shape::<ferrazio::pay::PayAmortizationSystem>("PayAmortizationSystem");
    t.shape::<ferrazio::pay::PayAnticipationCapability>("PayAnticipationCapability");
    t.shape::<ferrazio::pay::PayApprovalDecision>("PayApprovalDecision");
    t.shape::<ferrazio::pay::PayApprovalScopeKind>("PayApprovalScopeKind");
    t.shape::<ferrazio::pay::PayApprovalStatus>("PayApprovalStatus");
    t.shape::<ferrazio::pay::PayApprovalTarget>("PayApprovalTarget");
    t.shape::<ferrazio::pay::PayAttachmentReferenceKind>("PayAttachmentReferenceKind");
    t.shape::<ferrazio::pay::PayBankAccountType>("PayBankAccountType");
    t.shape::<ferrazio::pay::PayBillingAnchor>("PayBillingAnchor");
    t.shape::<ferrazio::pay::PayBudgetRowKind>("PayBudgetRowKind");
    t.shape::<ferrazio::pay::PayBudgetSource>("PayBudgetSource");
    t.shape::<ferrazio::pay::PayBudgetStatus>("PayBudgetStatus");
    t.shape::<ferrazio::pay::PayCardIntentPurpose>("PayCardIntentPurpose");
    t.shape::<ferrazio::pay::PayCardIntentStatus>("PayCardIntentStatus");
    t.shape::<ferrazio::pay::PayCardOperationType>("PayCardOperationType");
    t.shape::<ferrazio::pay::PayCategoryTarget>("PayCategoryTarget");
    t.shape::<ferrazio::pay::PayChargeClosureReason>("PayChargeClosureReason");
    t.shape::<ferrazio::pay::PayChargeInstructionMethod>("PayChargeInstructionMethod");
    t.shape::<ferrazio::pay::PayChargeModality>("PayChargeModality");
    t.shape::<ferrazio::pay::PayChargeReceivableStatus>("PayChargeReceivableStatus");
    t.shape::<ferrazio::pay::PayChargeStatus>("PayChargeStatus");
    t.shape::<ferrazio::pay::PayChartNature>("PayChartNature");
    t.shape::<ferrazio::pay::PayCommentReferenceKind>("PayCommentReferenceKind");
    t.shape::<ferrazio::pay::PayContractEventKind>("PayContractEventKind");
    t.shape::<ferrazio::pay::PayContractPriceIndex>("PayContractPriceIndex");
    t.shape::<ferrazio::pay::PayContractReadjustIndex>("PayContractReadjustIndex");
    t.shape::<ferrazio::pay::PayContractReadjustPreviewStatus>("PayContractReadjustPreviewStatus");
    t.shape::<ferrazio::pay::PayContractReadjustResultStatus>("PayContractReadjustResultStatus");
    t.shape::<ferrazio::pay::PayContractRenewal>("PayContractRenewal");
    t.shape::<ferrazio::pay::PayCostCenterStatus>("PayCostCenterStatus");
    t.shape::<ferrazio::pay::PayCouponScope>("PayCouponScope");
    t.shape::<ferrazio::pay::PayCryptoProgress>("PayCryptoProgress");
    t.shape::<ferrazio::pay::PayCycleChargeOutcome>("PayCycleChargeOutcome");
    t.shape::<ferrazio::pay::PayDebtKind>("PayDebtKind");
    t.shape::<ferrazio::pay::PayDebtRatePeriod>("PayDebtRatePeriod");
    t.shape::<ferrazio::pay::PayDebtTermInput>("PayDebtTermInput");
    t.shape::<ferrazio::pay::PayDiscountKind>("PayDiscountKind");
    t.shape::<ferrazio::pay::PayDreClass>("PayDreClass");
    t.shape::<ferrazio::pay::PayDreClassSource>("PayDreClassSource");
    t.shape::<ferrazio::pay::PayDuePolicy>("PayDuePolicy");
    t.shape::<ferrazio::pay::PayEmbeddedComponent>("PayEmbeddedComponent");
    t.shape::<ferrazio::pay::PayEntryType>("PayEntryType");
    t.shape::<ferrazio::pay::PayFinancialAccountStatus>("PayFinancialAccountStatus");
    t.shape::<ferrazio::pay::PayFineType>("PayFineType");
    t.shape::<ferrazio::pay::PayFirstChargeKind>("PayFirstChargeKind");
    t.shape::<ferrazio::pay::PayFirstCyclePolicy>("PayFirstCyclePolicy");
    t.shape::<ferrazio::pay::PayFiscalDispatchStatus>("PayFiscalDispatchStatus");
    t.shape::<ferrazio::pay::PayFiscalDocumentKind>("PayFiscalDocumentKind");
    t.shape::<ferrazio::pay::PayFiscalPeriodStatus>("PayFiscalPeriodStatus");
    t.shape::<ferrazio::pay::PayFixedAssetStatus>("PayFixedAssetStatus");
    t.shape::<ferrazio::pay::PayHolderAccountStatus>("PayHolderAccountStatus");
    t.shape::<ferrazio::pay::PayHolderKycStatus>("PayHolderKycStatus");
    t.shape::<ferrazio::pay::PayInstallmentInterval>("PayInstallmentInterval");
    t.shape::<ferrazio::pay::PayInstallmentLimit>("PayInstallmentLimit");
    t.shape::<ferrazio::pay::PayInterestType>("PayInterestType");
    t.shape::<ferrazio::pay::PayLateChargePolicy>("PayLateChargePolicy");
    t.shape::<ferrazio::pay::PayMatchReason>("PayMatchReason");
    t.shape::<ferrazio::pay::PayMeasurementStatus>("PayMeasurementStatus");
    t.shape::<ferrazio::pay::PayObligationAlertStage>("PayObligationAlertStage");
    t.shape::<ferrazio::pay::PayObligationDueKind>("PayObligationDueKind");
    t.shape::<ferrazio::pay::PayObligationPeriodicity>("PayObligationPeriodicity");
    t.shape::<ferrazio::pay::PayObligationRuleSource>("PayObligationRuleSource");
    t.shape::<ferrazio::pay::PayObligationStatus>("PayObligationStatus");
    t.shape::<ferrazio::pay::PayOperationStatus>("PayOperationStatus");
    t.shape::<ferrazio::pay::PayOperationType>("PayOperationType");
    t.shape::<ferrazio::pay::PayOrgScope>("PayOrgScope");
    t.shape::<ferrazio::pay::PayPayableMethod>("PayPayableMethod");
    t.shape::<ferrazio::pay::PayPayablePriority>("PayPayablePriority");
    t.shape::<ferrazio::pay::PayPaymentLinkStatus>("PayPaymentLinkStatus");
    t.shape::<ferrazio::pay::PayPayoutBlockedCode>("PayPayoutBlockedCode");
    t.shape::<ferrazio::pay::PayPayoutLegStatus>("PayPayoutLegStatus");
    t.shape::<ferrazio::pay::PayPayoutRefusal>("PayPayoutRefusal");
    t.shape::<ferrazio::pay::PayPayoutRoute>("PayPayoutRoute");
    t.shape::<ferrazio::pay::PayPayoutStatus>("PayPayoutStatus");
    t.shape::<ferrazio::pay::PayPinMethod>("PayPinMethod");
    t.shape::<ferrazio::pay::PayPixMandatePeriodicity>("PayPixMandatePeriodicity");
    t.shape::<ferrazio::pay::PayPixMandateRetry>("PayPixMandateRetry");
    t.shape::<ferrazio::pay::PayPixMandateStatus>("PayPixMandateStatus");
    t.shape::<ferrazio::pay::PayPlanStatus>("PayPlanStatus");
    t.shape::<ferrazio::pay::PayPublicLinkBody>("PayPublicLinkBody");
    t.shape::<ferrazio::pay::PayPublicLinkStatus>("PayPublicLinkStatus");
    t.shape::<ferrazio::pay::PayReceiptChannel>("PayReceiptChannel");
    t.shape::<ferrazio::pay::PayReceivableStatus>("PayReceivableStatus");
    t.shape::<ferrazio::pay::PayRecipientAddressState>("PayRecipientAddressState");
    t.shape::<ferrazio::pay::PayRecipientBankAccountType>("PayRecipientBankAccountType");
    t.shape::<ferrazio::pay::PayRecipientMigrationReason>("PayRecipientMigrationReason");
    t.shape::<ferrazio::pay::PayRecipientStatus>("PayRecipientStatus");
    t.shape::<ferrazio::pay::PayReconciliationStatus>("PayReconciliationStatus");
    t.shape::<ferrazio::pay::PayRefundCapability>("PayRefundCapability");
    t.shape::<ferrazio::pay::PayRemainderTarget>("PayRemainderTarget");
    t.shape::<ferrazio::pay::PaySavedCardStatus>("PaySavedCardStatus");
    t.shape::<ferrazio::pay::PaySeriesCanceledDto>("PaySeriesCanceledDto");
    t.shape::<ferrazio::pay::PaySeriesFrequency>("PaySeriesFrequency");
    t.shape::<ferrazio::pay::PaySeriesUpdateScope>("PaySeriesUpdateScope");
    t.shape::<ferrazio::pay::PaySeriesUpdatedDto>("PaySeriesUpdatedDto");
    t.shape::<ferrazio::pay::PaySimplesAnexo>("PaySimplesAnexo");
    t.shape::<ferrazio::pay::PaySimplesLevel>("PaySimplesLevel");
    t.shape::<ferrazio::pay::PaySimplesLimit>("PaySimplesLimit");
    t.shape::<ferrazio::pay::PaySimulatedCycleKind>("PaySimulatedCycleKind");
    t.shape::<ferrazio::pay::PaySimulatedOutcome>("PaySimulatedOutcome");
    t.shape::<ferrazio::pay::PaySocioPartnerKind>("PaySocioPartnerKind");
    t.shape::<ferrazio::pay::PaySocioPaymentKind>("PaySocioPaymentKind");
    t.shape::<ferrazio::pay::PaySplitCategory>("PaySplitCategory");
    t.shape::<ferrazio::pay::PaySplitPrimaryStrategy>("PaySplitPrimaryStrategy");
    t.shape::<ferrazio::pay::PaySplitProfileMethod>("PaySplitProfileMethod");
    t.shape::<ferrazio::pay::PaySplitRuleType>("PaySplitRuleType");
    t.shape::<ferrazio::pay::PayStatementAccountCheck>("PayStatementAccountCheck");
    t.shape::<ferrazio::pay::PayStatementFileFormat>("PayStatementFileFormat");
    t.shape::<ferrazio::pay::PayStatementSource>("PayStatementSource");
    t.shape::<ferrazio::pay::PayStatementWarningCode>("PayStatementWarningCode");
    t.shape::<ferrazio::pay::PaySubscriptionStatus>("PaySubscriptionStatus");
    t.shape::<ferrazio::pay::PaySubscriptionStatusChange>("PaySubscriptionStatusChange");
    t.shape::<ferrazio::pay::PaySuggestionConfidence>("PaySuggestionConfidence");
    t.shape::<ferrazio::pay::PayTaxKind>("PayTaxKind");
    t.shape::<ferrazio::pay::PayTaxModality>("PayTaxModality");
    t.shape::<ferrazio::pay::PayTaxRegime>("PayTaxRegime");
    t.shape::<ferrazio::pay::PayTermsFineType>("PayTermsFineType");
    t.shape::<ferrazio::pay::PayTermsInterestType>("PayTermsInterestType");
    t.shape::<ferrazio::pay::PayTitleSummaryStatus>("PayTitleSummaryStatus");
    t.shape::<ferrazio::pay::PayTrialStacking>("PayTrialStacking");
    t.shape::<ferrazio::pay::PayWalletStatus>("PayWalletStatus");
    t.shape::<ferrazio::pay::PayablesListDto>("PayablesListDto");
    t.shape::<ferrazio::pay::PaymentConditionDto>("PaymentConditionDto");
    t.shape::<ferrazio::pay::PaymentConditionInstallmentBody>("PaymentConditionInstallmentBody");
    t.shape::<ferrazio::pay::PaymentConditionInstallmentDto>("PaymentConditionInstallmentDto");
    t.shape::<ferrazio::pay::PaymentConditionsListDto>("PaymentConditionsListDto");
    t.shape::<ferrazio::pay::PaymentLinkDto>("PaymentLinkDto");
    t.shape::<ferrazio::pay::PaymentLinkListItemDto>("PaymentLinkListItemDto");
    t.shape::<ferrazio::pay::PaymentLinksListDto>("PaymentLinksListDto");
    t.shape::<ferrazio::pay::PayoutDto>("PayoutDto");
    t.shape::<ferrazio::pay::PayoutLegDto>("PayoutLegDto");
    t.shape::<ferrazio::pay::PayoutPageDto>("PayoutPageDto");
    t.shape::<ferrazio::pay::PayoutQuoteDto>("PayoutQuoteDto");
    t.shape::<ferrazio::pay::PayoutSourceDto>("PayoutSourceDto");
    t.shape::<ferrazio::pay::PixAutomaticOfferDto>("PixAutomaticOfferDto");
    t.shape::<ferrazio::pay::PixMandateDto>("PixMandateDto");
    t.shape::<ferrazio::pay::PlanScheduleSimulationDto>("PlanScheduleSimulationDto");
    t.shape::<ferrazio::pay::PlannedPayoutLegDto>("PlannedPayoutLegDto");
    t.shape::<ferrazio::pay::PortalAccessBody>("PortalAccessBody");
    t.shape::<ferrazio::pay::PortalAccessChallengeDto>("PortalAccessChallengeDto");
    t.shape::<ferrazio::pay::PortalAccountDto>("PortalAccountDto");
    t.shape::<ferrazio::pay::PortalAddressBody>("PortalAddressBody");
    t.shape::<ferrazio::pay::PortalAddressDto>("PortalAddressDto");
    t.shape::<ferrazio::pay::PortalCancellationBody>("PortalCancellationBody");
    t.shape::<ferrazio::pay::PortalCardDto>("PortalCardDto");
    t.shape::<ferrazio::pay::PortalContactChallengeDto>("PortalContactChallengeDto");
    t.shape::<ferrazio::pay::PortalContactChangeBody>("PortalContactChangeBody");
    t.shape::<ferrazio::pay::PortalContactChannel>("PortalContactChannel");
    t.shape::<ferrazio::pay::PortalNewCardBody>("PortalNewCardBody");
    t.shape::<ferrazio::pay::PortalNewCardDto>("PortalNewCardDto");
    t.shape::<ferrazio::pay::PortalPersonDto>("PortalPersonDto");
    t.shape::<ferrazio::pay::PortalProfileBody>("PortalProfileBody");
    t.shape::<ferrazio::pay::PortalSessionDto>("PortalSessionDto");
    t.shape::<ferrazio::pay::PortalSettingsBody>("PortalSettingsBody");
    t.shape::<ferrazio::pay::PortalSettingsDto>("PortalSettingsDto");
    t.shape::<ferrazio::pay::PortalSubscriptionDto>("PortalSubscriptionDto");
    t.shape::<ferrazio::pay::PortalSubscriptionMethod>("PortalSubscriptionMethod");
    t.shape::<ferrazio::pay::PortalSubscriptionPaymentMethodBody>(
        "PortalSubscriptionPaymentMethodBody",
    );
    t.shape::<ferrazio::pay::PortalSubscriptionRemindersBody>("PortalSubscriptionRemindersBody");
    t.shape::<ferrazio::pay::PortalTicketBody>("PortalTicketBody");
    t.shape::<ferrazio::pay::PortalTicketDto>("PortalTicketDto");
    t.shape::<ferrazio::pay::PostOperationBody>("PostOperationBody");
    t.shape::<ferrazio::pay::PreviewInstallmentBody>("PreviewInstallmentBody");
    t.shape::<ferrazio::pay::PreviewInstallmentResponseDto>("PreviewInstallmentResponseDto");
    t.shape::<ferrazio::pay::PriceStepBody>("PriceStepBody");
    t.shape::<ferrazio::pay::ProfitCenterAmountsDto>("ProfitCenterAmountsDto");
    t.shape::<ferrazio::pay::ProfitCenterAssignBody>("ProfitCenterAssignBody");
    t.shape::<ferrazio::pay::ProfitCenterAssignmentDto>("ProfitCenterAssignmentDto");
    t.shape::<ferrazio::pay::ProfitCenterCreateBody>("ProfitCenterCreateBody");
    t.shape::<ferrazio::pay::ProfitCenterDeletedDto>("ProfitCenterDeletedDto");
    t.shape::<ferrazio::pay::ProfitCenterDto>("ProfitCenterDto");
    t.shape::<ferrazio::pay::ProfitCenterLinksDto>("ProfitCenterLinksDto");
    t.shape::<ferrazio::pay::ProfitCenterPageDto>("ProfitCenterPageDto");
    t.shape::<ferrazio::pay::ProfitCenterResultDto>("ProfitCenterResultDto");
    t.shape::<ferrazio::pay::ProfitCenterResultRowDto>("ProfitCenterResultRowDto");
    t.shape::<ferrazio::pay::ProfitCenterTreeDto>("ProfitCenterTreeDto");
    t.shape::<ferrazio::pay::ProfitCenterUpdateBody>("ProfitCenterUpdateBody");
    t.shape::<ferrazio::pay::ProposedInstallmentDto>("ProposedInstallmentDto");
    t.shape::<ferrazio::pay::ProviderCurrenciesListDto>("ProviderCurrenciesListDto");
    t.shape::<ferrazio::pay::ProviderCurrencyDto>("ProviderCurrencyDto");
    t.shape::<ferrazio::pay::ProviderDto>("ProviderDto");
    t.shape::<ferrazio::pay::ProvidersListDto>("ProvidersListDto");
    t.shape::<ferrazio::pay::PublicBrandDto>("PublicBrandDto");
    t.shape::<ferrazio::pay::PublicCardAuthenticationDto>("PublicCardAuthenticationDto");
    t.shape::<ferrazio::pay::PublicCardIntentDto>("PublicCardIntentDto");
    t.shape::<ferrazio::pay::PublicCryptoInstrumentDto>("PublicCryptoInstrumentDto");
    t.shape::<ferrazio::pay::PublicInstrumentDto>("PublicInstrumentDto");
    t.shape::<ferrazio::pay::PublicPaymentLinkDto>("PublicPaymentLinkDto");
    t.shape::<ferrazio::pay::RealizedDayDto>("RealizedDayDto");
    t.shape::<ferrazio::pay::ReceivablesListDto>("ReceivablesListDto");
    t.shape::<ferrazio::pay::ReceivablesReleaseDto>("ReceivablesReleaseDto");
    t.shape::<ferrazio::pay::RecipientAddressBody>("RecipientAddressBody");
    t.shape::<ferrazio::pay::RecipientBankAccountBody>("RecipientBankAccountBody");
    t.shape::<ferrazio::pay::RecipientCompanyRegisterBody>("RecipientCompanyRegisterBody");
    t.shape::<ferrazio::pay::RecipientDto>("RecipientDto");
    t.shape::<ferrazio::pay::RecipientKycLinkDto>("RecipientKycLinkDto");
    t.shape::<ferrazio::pay::RecipientManagingPartnerBody>("RecipientManagingPartnerBody");
    t.shape::<ferrazio::pay::RecipientMethodDto>("RecipientMethodDto");
    t.shape::<ferrazio::pay::RecipientMigrationDto>("RecipientMigrationDto");
    t.shape::<ferrazio::pay::RecipientPersonRegisterBody>("RecipientPersonRegisterBody");
    t.shape::<ferrazio::pay::RecipientPhoneBody>("RecipientPhoneBody");
    t.shape::<ferrazio::pay::RecipientRegisterInformationBody>("RecipientRegisterInformationBody");
    t.shape::<ferrazio::pay::RecipientsListDto>("RecipientsListDto");
    t.shape::<ferrazio::pay::ReconciliationDashboardDto>("ReconciliationDashboardDto");
    t.shape::<ferrazio::pay::ReconciliationSuggestionDto>("ReconciliationSuggestionDto");
    t.shape::<ferrazio::pay::ReconciliationSuggestionsDto>("ReconciliationSuggestionsDto");
    t.shape::<ferrazio::pay::ReconciliationsListDto>("ReconciliationsListDto");
    t.shape::<ferrazio::pay::RecurrencePlanDto>("RecurrencePlanDto");
    t.shape::<ferrazio::pay::RecurrencePlansListDto>("RecurrencePlansListDto");
    t.shape::<ferrazio::pay::RefundChargeBody>("RefundChargeBody");
    t.shape::<ferrazio::pay::RefundReceivableBody>("RefundReceivableBody");
    t.shape::<ferrazio::pay::RegisterPixKeyRecipientBody>("RegisterPixKeyRecipientBody");
    t.shape::<ferrazio::pay::RegisterRecipientBody>("RegisterRecipientBody");
    t.shape::<ferrazio::pay::ReleaseDayDto>("ReleaseDayDto");
    t.shape::<ferrazio::pay::ReopenFiscalPeriodBody>("ReopenFiscalPeriodBody");
    t.shape::<ferrazio::pay::RequestCancellationBody>("RequestCancellationBody");
    t.shape::<ferrazio::pay::RequestPayoutBody>("RequestPayoutBody");
    t.shape::<ferrazio::pay::ResolveApprovalFlowBody>("ResolveApprovalFlowBody");
    t.shape::<ferrazio::pay::ResolveApprovalFlowResultDto>("ResolveApprovalFlowResultDto");
    t.shape::<ferrazio::pay::ResolveFlowApproversResultDto>("ResolveFlowApproversResultDto");
    t.shape::<ferrazio::pay::ResolvedStepApproversDto>("ResolvedStepApproversDto");
    t.shape::<ferrazio::pay::ReverseOperationBody>("ReverseOperationBody");
    t.shape::<ferrazio::pay::RevokePaymentLinkBody>("RevokePaymentLinkBody");
    t.shape::<ferrazio::pay::RolePaymentLimitDto>("RolePaymentLimitDto");
    t.shape::<ferrazio::pay::RolePaymentLimitsListDto>("RolePaymentLimitsListDto");
    t.shape::<ferrazio::pay::SandboxAmountDto>("SandboxAmountDto");
    t.shape::<ferrazio::pay::SandboxAmountsDto>("SandboxAmountsDto");
    t.shape::<ferrazio::pay::SandboxCardDto>("SandboxCardDto");
    t.shape::<ferrazio::pay::SandboxCatalogDto>("SandboxCatalogDto");
    t.shape::<ferrazio::pay::SandboxScenarioDto>("SandboxScenarioDto");
    t.shape::<ferrazio::pay::SaveCardBody>("SaveCardBody");
    t.shape::<ferrazio::pay::SaveCardResponseDto>("SaveCardResponseDto");
    t.shape::<ferrazio::pay::SavedCardActionBody>("SavedCardActionBody");
    t.shape::<ferrazio::pay::SavedCardDto>("SavedCardDto");
    t.shape::<ferrazio::pay::SavedCardsListDto>("SavedCardsListDto");
    t.shape::<ferrazio::pay::SeedDefaultChartBody>("SeedDefaultChartBody");
    t.shape::<ferrazio::pay::SeedDefaultChartResultDto>("SeedDefaultChartResultDto");
    t.shape::<ferrazio::pay::SetAcquirerPinBody>("SetAcquirerPinBody");
    t.shape::<ferrazio::pay::SetAllocationsBody>("SetAllocationsBody");
    t.shape::<ferrazio::pay::SetChargeInstructionBody>("SetChargeInstructionBody");
    t.shape::<ferrazio::pay::SetCreditPolicyBody>("SetCreditPolicyBody");
    t.shape::<ferrazio::pay::SetFinancialSettingsBody>("SetFinancialSettingsBody");
    t.shape::<ferrazio::pay::SetInstallmentPolicyBody>("SetInstallmentPolicyBody");
    t.shape::<ferrazio::pay::SetMethodDiscountBody>("SetMethodDiscountBody");
    t.shape::<ferrazio::pay::SetPlanRemindersBody>("SetPlanRemindersBody");
    t.shape::<ferrazio::pay::SetRolePaymentLimitBody>("SetRolePaymentLimitBody");
    t.shape::<ferrazio::pay::SetSplitProfileActiveBody>("SetSplitProfileActiveBody");
    t.shape::<ferrazio::pay::SetSubscriptionPaymentMethodBody>("SetSubscriptionPaymentMethodBody");
    t.shape::<ferrazio::pay::SetSubscriptionRemindersBody>("SetSubscriptionRemindersBody");
    t.shape::<ferrazio::pay::SetSubscriptionStatusBody>("SetSubscriptionStatusBody");
    t.shape::<ferrazio::pay::SettlePayableBody>("SettlePayableBody");
    t.shape::<ferrazio::pay::SettleReceivableBody>("SettleReceivableBody");
    t.shape::<ferrazio::pay::SimplesHybridSimulationDto>("SimplesHybridSimulationDto");
    t.shape::<ferrazio::pay::SimplesMonthRevenueDto>("SimplesMonthRevenueDto");
    t.shape::<ferrazio::pay::SimplesRateDto>("SimplesRateDto");
    t.shape::<ferrazio::pay::SimplesRegimeOutcomeDto>("SimplesRegimeOutcomeDto");
    t.shape::<ferrazio::pay::SimplesWatchDto>("SimplesWatchDto");
    t.shape::<ferrazio::pay::SimulateOutcomeRequest>("SimulateOutcomeRequest");
    t.shape::<ferrazio::pay::SimulatePaidBody>("SimulatePaidBody");
    t.shape::<ferrazio::pay::SimulatePlanScheduleBody>("SimulatePlanScheduleBody");
    t.shape::<ferrazio::pay::SimulateSimplesHybridBody>("SimulateSimplesHybridBody");
    t.shape::<ferrazio::pay::SimulatedCycleDto>("SimulatedCycleDto");
    t.shape::<ferrazio::pay::SimulatedTrialCouponDto>("SimulatedTrialCouponDto");
    t.shape::<ferrazio::pay::SocioPaymentDto>("SocioPaymentDto");
    t.shape::<ferrazio::pay::SocioPaymentsListDto>("SocioPaymentsListDto");
    t.shape::<ferrazio::pay::SplitProfileDto>("SplitProfileDto");
    t.shape::<ferrazio::pay::SplitProfileInputBody>("SplitProfileInputBody");
    t.shape::<ferrazio::pay::SplitProfileRuleBody>("SplitProfileRuleBody");
    t.shape::<ferrazio::pay::SplitProfileRuleDto>("SplitProfileRuleDto");
    t.shape::<ferrazio::pay::SplitProfileVersionsDto>("SplitProfileVersionsDto");
    t.shape::<ferrazio::pay::SplitProfilesListDto>("SplitProfilesListDto");
    t.shape::<ferrazio::pay::StatementFileImportDto>("StatementFileImportDto");
    t.shape::<ferrazio::pay::StatementFileLineDto>("StatementFileLineDto");
    t.shape::<ferrazio::pay::StatementFileWarningDto>("StatementFileWarningDto");
    t.shape::<ferrazio::pay::StatementLineDto>("StatementLineDto");
    t.shape::<ferrazio::pay::StatementLinesListDto>("StatementLinesListDto");
    t.shape::<ferrazio::pay::StatementResponseDto>("StatementResponseDto");
    t.shape::<ferrazio::pay::SubmitBody>("SubmitBody");
    t.shape::<ferrazio::pay::SubmitHolderAccountBody>("SubmitHolderAccountBody");
    t.shape::<ferrazio::pay::SubscribeBody>("SubscribeBody");
    t.shape::<ferrazio::pay::SubscriptionCycleDto>("SubscriptionCycleDto");
    t.shape::<ferrazio::pay::SubscriptionCyclesListDto>("SubscriptionCyclesListDto");
    t.shape::<ferrazio::pay::SubscriptionDto>("SubscriptionDto");
    t.shape::<ferrazio::pay::SubscriptionsListDto>("SubscriptionsListDto");
    t.shape::<ferrazio::pay::SystemTotalsDto>("SystemTotalsDto");
    t.shape::<ferrazio::pay::TaxObligationDto>("TaxObligationDto");
    t.shape::<ferrazio::pay::TaxObligationPageDto>("TaxObligationPageDto");
    t.shape::<ferrazio::pay::TaxObligationRuleBody>("TaxObligationRuleBody");
    t.shape::<ferrazio::pay::TaxObligationRuleDeletedDto>("TaxObligationRuleDeletedDto");
    t.shape::<ferrazio::pay::TaxObligationRuleDto>("TaxObligationRuleDto");
    t.shape::<ferrazio::pay::TaxObligationRuleViewDto>("TaxObligationRuleViewDto");
    t.shape::<ferrazio::pay::TaxObligationRulesDto>("TaxObligationRulesDto");
    t.shape::<ferrazio::pay::TaxObligationUpdateBody>("TaxObligationUpdateBody");
    t.shape::<ferrazio::pay::TaxRateDto>("TaxRateDto");
    t.shape::<ferrazio::pay::TaxRatesListDto>("TaxRatesListDto");
    t.shape::<ferrazio::pay::TitleCommentDto>("TitleCommentDto");
    t.shape::<ferrazio::pay::TitleOpenTotalDto>("TitleOpenTotalDto");
    t.shape::<ferrazio::pay::TitleStatusCountDto>("TitleStatusCountDto");
    t.shape::<ferrazio::pay::TitleSummaryDto>("TitleSummaryDto");
    t.shape::<ferrazio::pay::UpdateApprovalFlowBody>("UpdateApprovalFlowBody");
    t.shape::<ferrazio::pay::UpdateBankAccountBody>("UpdateBankAccountBody");
    t.shape::<ferrazio::pay::UpdateBusinessUnitBody>("UpdateBusinessUnitBody");
    t.shape::<ferrazio::pay::UpdateCategoryBody>("UpdateCategoryBody");
    t.shape::<ferrazio::pay::UpdateChargeTermsTemplateBody>("UpdateChargeTermsTemplateBody");
    t.shape::<ferrazio::pay::UpdateChartAccountBody>("UpdateChartAccountBody");
    t.shape::<ferrazio::pay::UpdateCommentBody>("UpdateCommentBody");
    t.shape::<ferrazio::pay::UpdateCostCenterBody>("UpdateCostCenterBody");
    t.shape::<ferrazio::pay::UpdateFinancialAccountBody>("UpdateFinancialAccountBody");
    t.shape::<ferrazio::pay::UpdatePayableBody>("UpdatePayableBody");
    t.shape::<ferrazio::pay::UpdatePaymentConditionBody>("UpdatePaymentConditionBody");
    t.shape::<ferrazio::pay::UpdateReceivableBody>("UpdateReceivableBody");
    t.shape::<ferrazio::pay::UpdateReceivableSeriesBody>("UpdateReceivableSeriesBody");
    t.shape::<ferrazio::pay::UpdateSeriesBody>("UpdateSeriesBody");
    t.shape::<ferrazio::pay::UpdateTaxRateBody>("UpdateTaxRateBody");
    t.shape::<ferrazio::pay::UploadHolderDocumentBody>("UploadHolderDocumentBody");
    t.shape::<ferrazio::pay::WalletBalanceDto>("WalletBalanceDto");
    t.shape::<ferrazio::pay::WalletBalanceLineDto>("WalletBalanceLineDto");
    t.shape::<ferrazio::pay::WalletDto>("WalletDto");
    t.shape::<ferrazio::pay::WalletOptionDto>("WalletOptionDto");
    t.shape::<ferrazio::pay::WalletsInternalListDto>("WalletsInternalListDto");
    t.shape::<ferrazio::pay::WalletsListDto>("WalletsListDto");
    t.shape::<ferrazio::pay::CardChallengeDto>("CardChallengeDto");
    t.shape::<ferrazio::pay::CheckoutCardKeyDto>("CheckoutCardKeyDto");
    t.shape::<ferrazio::pay::IssueSandboxCardTokenBody>("IssueSandboxCardTokenBody");
    t.shape::<ferrazio::pay::PayPayableStatus>("PayPayableStatus");
    t.shape::<ferrazio::pay::PaySandboxScenario>("PaySandboxScenario");
    t.shape::<ferrazio::pay::PowChallengeDto>("PowChallengeDto");
    t.shape::<ferrazio::pay::PowSolutionBody>("PowSolutionBody");
    t.shape::<ferrazio::pay::SandboxCardTokenDto>("SandboxCardTokenDto");
    t.shape::<ferrazio::pay::SheetImportBody>("SheetImportBody");
    t.shape::<ferrazio::pay::SheetImportKeyDto>("SheetImportKeyDto");
    t.shape::<ferrazio::pay::SheetImportRejectionDto>("SheetImportRejectionDto");
    t.shape::<ferrazio::pay::SheetImportReportDto>("SheetImportReportDto");
    t.finish();
}

#[tokio::test]
async fn calls_0() {
    let mut t = Contract::calls().await;
    t.call(
        "GET",
        "/v1/pay/accounting/balance-sheet",
        "/v1/pay/accounting/balance-sheet",
        &[
            "as_of=s 1",
            "organization_id=s 1",
            "org_scope=own",
            "currency=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .accounting()
                    .balance_sheet()
                    .as_of("s 1")
                    .organization_id("s 1")
                    .org_scope(ferrazio::pay::PayOrgScope::from("own"))
                    .currency("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/accounting/income-statement",
        "/v1/pay/accounting/income-statement",
        &[
            "from_month=s 1",
            "to_month=s 1",
            "organization_id=s 1",
            "org_scope=own",
            "currency=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .accounting()
                    .income_statement("s 1", "s 1")
                    .organization_id("s 1")
                    .org_scope(ferrazio::pay::PayOrgScope::from("own"))
                    .currency("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/accounting/dre-classes",
        "/v1/pay/accounting/dre-classes",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .accounting()
                    .list_dre_classes()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/pay/accounting/dre-classes/{account_id}",
        "/v1/pay/accounting/dre-classes/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .accounting()
                    .set_dre_class("s 1", &harness::sample("AccountingSetDreClassBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/accounting/working-capital",
        "/v1/pay/accounting/working-capital",
        &[
            "from_month=s 1",
            "to_month=s 1",
            "organization_id=s 1",
            "org_scope=own",
            "currency=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .accounting()
                    .working_capital("s 1", "s 1")
                    .organization_id("s 1")
                    .org_scope(ferrazio::pay::PayOrgScope::from("own"))
                    .currency("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/recipients/{id}/account-session",
        "/v1/pay/recipients/s%201/account-session",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .account_session("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/acquirer-receivables",
        "/v1/pay/acquirer-receivables",
        &["organization_id=s 1", "days=7"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .acquirer_receivables()
                    .organization_id("s 1")
                    .days(7)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/sandbox/amounts",
        "/v1/pay/sandbox/amounts",
        &[],
        &[],
        |fz| Box::pin(async move { fz.pay().acquiring().amounts().send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/card-receivables/{id}/anticipate",
        "/v1/pay/card-receivables/s%201/anticipate",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .anticipate_receivable("s 1", &harness::sample("AnticipateReceivableBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/split-profiles/{id}/versions",
        "/v1/pay/split-profiles/s%201/versions",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .bump("s 1", &harness::sample("SplitProfileInputBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/public/card-intents/{token}/cancel",
        "/v1/pay/public/card-intents/s%201/cancel",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .cancel_card_intent_public("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/pix-automatic/mandates/{id}/cancel",
        "/v1/pay/pix-automatic/mandates/s%201/cancel",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .cancel_pix_mandate("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/charges/{id}/capture",
        "/v1/pay/charges/s%201/capture",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .capture("s 1", &harness::sample("CaptureChargeBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/public/card-intents/{token}/card-key",
        "/v1/pay/public/card-intents/s%201/card-key",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .card_intent_card_key_public("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/public/links/{token}/card-key",
        "/v1/pay/public/links/s%201/card-key",
        &["installments=7"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .card_key_public("s 1")
                    .installments(7)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/acquiring/card-public-key",
        "/v1/pay/acquiring/card-public-key",
        &[
            "method=s 1",
            "organization_id=s 1",
            "beneficiary_wallet_id=s 1",
            "amount=s 1",
            "installments=7",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .card_public_key()
                    .method("s 1")
                    .organization_id("s 1")
                    .beneficiary_wallet_id("s 1")
                    .amount("s 1")
                    .installments(7)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/sandbox/cards",
        "/v1/pay/sandbox/cards",
        &[],
        &[],
        |fz| Box::pin(async move { fz.pay().acquiring().cards().send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/public/card-intents/{token}/complete",
        "/v1/pay/public/card-intents/s%201/complete",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .complete_card_intent_public("s 1", &harness::sample("CompleteCardIntentBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/saved-cards/{id}/confirm",
        "/v1/pay/saved-cards/s%201/confirm",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .confirm("s 1", &harness::sample("SavedCardActionBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/public/card-intents/{token}/confirm",
        "/v1/pay/public/card-intents/s%201/confirm",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .confirm_card_intent_public("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/card-intents",
        "/v1/pay/card-intents",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .create_card_intent(&harness::sample("CreateCardIntentBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/charges",
        "/v1/pay/charges",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .create_charge(&harness::sample("CreateChargeBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/payment-links",
        "/v1/pay/payment-links",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .create_payment_link(&harness::sample("CreatePaymentLinkBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/pix-automatic/mandates",
        "/v1/pay/pix-automatic/mandates",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .create_pix_mandate(&harness::sample("CreatePixMandateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/recipients",
        "/v1/pay/recipients",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .create_recipient(&harness::sample("RegisterRecipientBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/split-profiles",
        "/v1/pay/split-profiles",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .create_split_profile(&harness::sample("SplitProfileInputBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/card-intents/{id}",
        "/v1/pay/card-intents/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .get_card_intent("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/charges/{id}",
        "/v1/pay/charges/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .get_charge("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/acquiring/holder-account",
        "/v1/pay/acquiring/holder-account",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .get_holder_account()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/payouts/{id}",
        "/v1/pay/payouts/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .get_payout("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/pix-automatic/offer",
        "/v1/pay/pix-automatic/offer",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .get_pix_automatic_offer()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/pix-automatic/mandates/{id}",
        "/v1/pay/pix-automatic/mandates/s%201",
        &["reread=true"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .get_pix_mandate("s 1")
                    .reread(true)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/recipients/{id}",
        "/v1/pay/recipients/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .get_recipient("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/split-profiles/{id}",
        "/v1/pay/split-profiles/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .get_split_profile("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/split-profiles/{id}/versions/{version}",
        "/v1/pay/split-profiles/s%201/versions/7",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .get_version("s 1", 7)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/public/links/{token}/installments",
        "/v1/pay/public/links/s%201/installments",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .installments_public("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/sandbox/card-tokens",
        "/v1/pay/sandbox/card-tokens",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .issue_token(&harness::sample("IssueSandboxCardTokenBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/recipients/{id}/kyc-link",
        "/v1/pay/recipients/s%201/kyc-link",
        &[],
        &[],
        |fz| Box::pin(async move { fz.pay().acquiring().kyc_link("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/charges",
        "/v1/pay/charges",
        &[
            "organization_id=s 1",
            "method=pix",
            "modality=single",
            "status=created",
            "provider_id=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .list_charges()
                    .organization_id("s 1")
                    .method(ferrazio::pay::PayAcquiringMethod::from("pix"))
                    .modality(ferrazio::pay::PayChargeModality::from("single"))
                    .status(ferrazio::pay::PayChargeStatus::from("created"))
                    .provider_id("s 1")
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
        "/v1/pay/payment-links",
        "/v1/pay/payment-links",
        &[
            "organization_id=s 1",
            "accounts_receivable_id=s 1",
            "status=active",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .list_payment_links()
                    .organization_id("s 1")
                    .accounts_receivable_id("s 1")
                    .status(ferrazio::pay::PayPaymentLinkStatus::from("active"))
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
        "/v1/pay/payouts",
        "/v1/pay/payouts",
        &["financial_account_id=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .list_payouts()
                    .financial_account_id("s 1")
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
        "/v1/pay/charges/{id}/receivables",
        "/v1/pay/charges/s%201/receivables",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .list_receivables("s 1")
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
        "/v1/pay/recipients",
        "/v1/pay/recipients",
        &["financial_account_id=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .list_recipients()
                    .financial_account_id("s 1")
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
        "/v1/pay/saved-cards",
        "/v1/pay/saved-cards",
        &[
            "iam_person_id=s 1",
            "organization_id=s 1",
            "status=active",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .list_saved_cards("s 1")
                    .organization_id("s 1")
                    .status(ferrazio::pay::PaySavedCardStatus::from("active"))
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
        "/v1/pay/split-profiles",
        "/v1/pay/split-profiles",
        &[
            "organization_id=s 1",
            "page_size=7",
            "page_token=s 1",
            "include_inactive=true",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .list_split_profiles()
                    .organization_id("s 1")
                    .page_size(7)
                    .page_token("s 1")
                    .include_inactive(true)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/split-profiles/{id}/versions",
        "/v1/pay/split-profiles/s%201/versions",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .list_versions("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/recipients/{id}/migrate",
        "/v1/pay/recipients/s%201/migrate",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .migrate("s 1", &harness::sample("MigrateRecipientBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/public/links/{token}/pay",
        "/v1/pay/public/links/s%201/pay",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .pay_public("s 1", &harness::sample("PayPublicLinkBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/payouts/quote",
        "/v1/pay/payouts/quote",
        &[
            "financial_account_id=s 1",
            "currency=s 1",
            "amount=s 1",
            "pinned_provider_id=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .quote("s 1")
                    .currency("s 1")
                    .amount("s 1")
                    .pinned_provider_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/recipients/{id}/refresh",
        "/v1/pay/recipients/s%201/refresh",
        &[],
        &[],
        |fz| Box::pin(async move { fz.pay().acquiring().refresh("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/acquiring/holder-account/refresh",
        "/v1/pay/acquiring/holder-account/refresh",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .refresh_holder_account()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/charges/{id}/refund",
        "/v1/pay/charges/s%201/refund",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .refund("s 1")
                    .idempotency_key("s 1")
                    .body(&harness::sample("RefundChargeBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/recipients/pix-key",
        "/v1/pay/recipients/pix-key",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .register_pix_key_recipient(&harness::sample("RegisterPixKeyRecipientBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/pay/recipients/{id}/pix-key",
        "/v1/pay/recipients/s%201/pix-key",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .remove_pix_key_recipient("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/payouts",
        "/v1/pay/payouts",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .request(&harness::sample("RequestPayoutBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/public/card-intents/{token}",
        "/v1/pay/public/card-intents/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .resolve_card_intent_public("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/public/links/{token}",
        "/v1/pay/public/links/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .resolve_public("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/payment-links/{id}/revoke",
        "/v1/pay/payment-links/s%201/revoke",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .revoke_payment_link("s 1", &harness::sample("RevokePaymentLinkBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/saved-cards/{id}/revoke",
        "/v1/pay/saved-cards/s%201/revoke",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .revoke_saved_card("s 1", &harness::sample("SavedCardActionBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/saved-cards",
        "/v1/pay/saved-cards",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .save(&harness::sample("SaveCardBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/split-profiles/{id}/active",
        "/v1/pay/split-profiles/s%201/active",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .set_active("s 1", &harness::sample("SetSplitProfileActiveBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/charges/{id}/simulate-chargeback",
        "/v1/pay/charges/s%201/simulate-chargeback",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .simulate_chargeback("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/charges/{id}/simulate-outcome",
        "/v1/pay/charges/s%201/simulate-outcome",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .simulate_outcome("s 1", &harness::sample("SimulateOutcomeRequest"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/charges/{id}/simulate-paid",
        "/v1/pay/charges/s%201/simulate-paid",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .simulate_paid("s 1")
                    .body(&harness::sample("SimulatePaidBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/charges/{id}/simulate-receivables-release",
        "/v1/pay/charges/s%201/simulate-receivables-release",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .simulate_receivables_release("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/acquiring/holder-account",
        "/v1/pay/acquiring/holder-account",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .submit_holder_account(&harness::sample("SubmitHolderAccountBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/acquiring/holder-account/documents",
        "/v1/pay/acquiring/holder-account/documents",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .acquiring()
                    .upload_holder_document(&harness::sample("UploadHolderDocumentBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/approval-flows/{id}/approvers",
        "/v1/pay/approval-flows/s%201/approvers",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .approval_flows()
                    .approvers("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/approval-flows",
        "/v1/pay/approval-flows",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .approval_flows()
                    .create(&harness::sample("CreateApprovalFlowBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/pay/approval-flows/{id}",
        "/v1/pay/approval-flows/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .approval_flows()
                    .delete_one("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/approval-flows",
        "/v1/pay/approval-flows",
        &["organization_id=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .approval_flows()
                    .list()
                    .organization_id("s 1")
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
        "/v1/pay/approval-flows/resolve",
        "/v1/pay/approval-flows/resolve",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .approval_flows()
                    .resolve(&harness::sample("ResolveApprovalFlowBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/pay/approval-flows/{id}",
        "/v1/pay/approval-flows/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .approval_flows()
                    .update("s 1", &harness::sample("UpdateApprovalFlowBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/approval-steps/{step_instance_id}/decide",
        "/v1/pay/approval-steps/s%201/decide",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .approval_instances()
                    .decide("s 1", &harness::sample("DecideBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/approval-instances/{id}",
        "/v1/pay/approval-instances/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .approval_instances()
                    .get_one("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/approval-instances",
        "/v1/pay/approval-instances",
        &[
            "organization_id=s 1",
            "status=pending",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .approval_instances()
                    .list()
                    .organization_id("s 1")
                    .status(ferrazio::pay::PayApprovalStatus::from("pending"))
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
        "/v1/pay/approval-instances",
        "/v1/pay/approval-instances",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .approval_instances()
                    .submit(&harness::sample("SubmitBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/bank-accounts",
        "/v1/pay/bank-accounts",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .bank_accounts()
                    .create(&harness::sample("CreateBankAccountBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/pay/bank-accounts/{id}",
        "/v1/pay/bank-accounts/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .bank_accounts()
                    .delete_one("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/bank-accounts",
        "/v1/pay/bank-accounts",
        &["organization_id=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .bank_accounts()
                    .list()
                    .organization_id("s 1")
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
        "PATCH",
        "/v1/pay/bank-accounts/{id}",
        "/v1/pay/bank-accounts/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .bank_accounts()
                    .update("s 1", &harness::sample("UpdateBankAccountBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/budgets/{id}/approve",
        "/v1/pay/budgets/s%201/approve",
        &[],
        &[],
        |fz| Box::pin(async move { fz.pay().budgets().approve("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/budgets/{id}/archive",
        "/v1/pay/budgets/s%201/archive",
        &[],
        &[],
        |fz| Box::pin(async move { fz.pay().budgets().archive("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/budgets/{id}/comparison",
        "/v1/pay/budgets/s%201/comparison",
        &[],
        &[],
        |fz| Box::pin(async move { fz.pay().budgets().comparison("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/budgets",
        "/v1/pay/budgets",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .budgets()
                    .create(&harness::sample("BudgetCreateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/pay/budgets/{id}",
        "/v1/pay/budgets/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.pay().budgets().delete_one("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/budgets/{id}",
        "/v1/pay/budgets/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.pay().budgets().get_one("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/budgets",
        "/v1/pay/budgets",
        &[
            "organization_id=s 1",
            "org_scope=own",
            "fiscal_year=7",
            "status=draft",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .budgets()
                    .list()
                    .organization_id("s 1")
                    .org_scope(ferrazio::pay::PayOrgScope::from("own"))
                    .fiscal_year(7)
                    .status(ferrazio::pay::PayBudgetStatus::from("draft"))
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
        "/v1/pay/budgets/{id}/lines",
        "/v1/pay/budgets/s%201/lines",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .budgets()
                    .put_lines("s 1", &harness::sample("BudgetLinesBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/pay/budgets/{id}",
        "/v1/pay/budgets/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .budgets()
                    .update_one("s 1", &harness::sample("BudgetUpdateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/business-units",
        "/v1/pay/business-units",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .business_units()
                    .create(&harness::sample("CreateBusinessUnitBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/pay/business-units/{id}",
        "/v1/pay/business-units/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .business_units()
                    .delete_one("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/business-units",
        "/v1/pay/business-units",
        &["organization_id=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .business_units()
                    .list()
                    .organization_id("s 1")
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
        "/v1/pay/business-units/{id}",
        "/v1/pay/business-units/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .business_units()
                    .update("s 1", &harness::sample("UpdateBusinessUnitBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/categories/suggestions",
        "/v1/pay/categories/suggestions",
        &["target=s 1", "person_id=s 1", "description=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .categories()
                    .category("s 1", "s 1")
                    .description("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/categories",
        "/v1/pay/categories",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .categories()
                    .create(&harness::sample("CreateCategoryBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/pay/categories/{id}",
        "/v1/pay/categories/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .categories()
                    .delete_one("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/categories",
        "/v1/pay/categories",
        &[
            "organization_id=s 1",
            "page_size=7",
            "page_token=s 1",
            "applies_to=payable",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .categories()
                    .list()
                    .organization_id("s 1")
                    .page_size(7)
                    .page_token("s 1")
                    .applies_to(ferrazio::pay::PayCategoryTarget::from("payable"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/pay/categories/{id}",
        "/v1/pay/categories/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .categories()
                    .update("s 1", &harness::sample("UpdateCategoryBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/pay/charge-instructions/{id}",
        "/v1/pay/charge-instructions/s%201",
        &["organization_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .charge_instructions()
                    .delete_one("s 1")
                    .organization_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/charge-instructions",
        "/v1/pay/charge-instructions",
        &["organization_id=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .charge_instructions()
                    .list()
                    .organization_id("s 1")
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
        "/v1/pay/charge-instructions",
        "/v1/pay/charge-instructions",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .charge_instructions()
                    .set(&harness::sample("SetChargeInstructionBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/charge-terms-templates",
        "/v1/pay/charge-terms-templates",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .charge_terms_templates()
                    .create(&harness::sample("CreateChargeTermsTemplateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/pay/charge-terms-templates/{id}",
        "/v1/pay/charge-terms-templates/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .charge_terms_templates()
                    .delete_one("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/charge-terms-templates/{id}",
        "/v1/pay/charge-terms-templates/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .charge_terms_templates()
                    .get_one("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/charge-terms-templates",
        "/v1/pay/charge-terms-templates",
        &["organization_id=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .charge_terms_templates()
                    .list()
                    .organization_id("s 1")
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
        "/v1/pay/charge-terms-templates/{id}",
        "/v1/pay/charge-terms-templates/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .charge_terms_templates()
                    .update("s 1", &harness::sample("UpdateChargeTermsTemplateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/chart-of-accounts",
        "/v1/pay/chart-of-accounts",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .chart_of_accounts()
                    .create(&harness::sample("CreateChartAccountBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/pay/chart-of-accounts/{id}",
        "/v1/pay/chart-of-accounts/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .chart_of_accounts()
                    .delete_one("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/chart-of-accounts",
        "/v1/pay/chart-of-accounts",
        &[
            "organization_id=s 1",
            "page_size=7",
            "page_token=s 1",
            "include_inactive=true",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .chart_of_accounts()
                    .list()
                    .organization_id("s 1")
                    .page_size(7)
                    .page_token("s 1")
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
        "/v1/pay/chart-of-accounts/seed-default",
        "/v1/pay/chart-of-accounts/seed-default",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .chart_of_accounts()
                    .seed_default(&harness::sample("SeedDefaultChartBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/chart-of-accounts/tree",
        "/v1/pay/chart-of-accounts/tree",
        &["organization_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .chart_of_accounts()
                    .tree()
                    .organization_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/pay/chart-of-accounts/{id}",
        "/v1/pay/chart-of-accounts/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .chart_of_accounts()
                    .update("s 1", &harness::sample("UpdateChartAccountBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/payables/{id}/comments",
        "/v1/pay/payables/s%201/comments",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .comments()
                    .create_on_payable("s 1", &harness::sample("CreateCommentBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/receivables/{id}/comments",
        "/v1/pay/receivables/s%201/comments",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .comments()
                    .create_on_receivable("s 1", &harness::sample("CreateCommentBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/payables/{id}/comments",
        "/v1/pay/payables/s%201/comments",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .comments()
                    .list_on_payable("s 1")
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
        "/v1/pay/receivables/{id}/comments",
        "/v1/pay/receivables/s%201/comments",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .comments()
                    .list_on_receivable("s 1")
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
        "/v1/pay/comments/{id}",
        "/v1/pay/comments/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .comments()
                    .update_comment("s 1", &harness::sample("UpdateCommentBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/contracts/{id}/items",
        "/v1/pay/contracts/s%201/items",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .contracts()
                    .add_item("s 1", &harness::sample("ContractItemCreateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/contracts/{id}/readjust",
        "/v1/pay/contracts/s%201/readjust",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .contracts()
                    .apply_readjust("s 1", &harness::sample("ContractReadjustApplyBody"))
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
        "/v1/pay/contracts/{id}/measurements/{measurement_id}/approve",
        "/v1/pay/contracts/s%201/measurements/s%201/approve",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .contracts()
                    .approve_measurement("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/contracts",
        "/v1/pay/contracts",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .contracts()
                    .create(&harness::sample("ContractCreateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/contracts/{id}/measurements",
        "/v1/pay/contracts/s%201/measurements",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .contracts()
                    .create_measurement("s 1", &harness::sample("MeasurementCreateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/contracts/{id}/measurements/{measurement_id}",
        "/v1/pay/contracts/s%201/measurements/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .contracts()
                    .get_measurement("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/contracts/{id}",
        "/v1/pay/contracts/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.pay().contracts().get_one("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/contracts",
        "/v1/pay/contracts",
        &[
            "organization_id=s 1",
            "subscription_id=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .contracts()
                    .list()
                    .organization_id("s 1")
                    .subscription_id("s 1")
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
        "/v1/pay/contracts/{id}/measurements",
        "/v1/pay/contracts/s%201/measurements",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .contracts()
                    .list_measurements("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/index-rates",
        "/v1/pay/index-rates",
        &["index=ipca", "from=s 1", "to=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .contracts()
                    .list_rates(
                        ferrazio::pay::PayContractPriceIndex::from("ipca"),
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
        "/v1/pay/contracts/{id}/non-renewal",
        "/v1/pay/contracts/s%201/non-renewal",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .contracts()
                    .non_renewal("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/contracts/{id}/readjust/preview",
        "/v1/pay/contracts/s%201/readjust/preview",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .contracts()
                    .preview_readjust("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/pay/index-rates",
        "/v1/pay/index-rates",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .contracts()
                    .put_rates(&harness::sample("IndexRatesBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/pay/contracts/{id}/items/{item_id}",
        "/v1/pay/contracts/s%201/items/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .contracts()
                    .update_item("s 1", "s 1", &harness::sample("ContractItemUpdateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/pay/contracts/{id}/measurements/{measurement_id}",
        "/v1/pay/contracts/s%201/measurements/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .contracts()
                    .update_measurement("s 1", "s 1", &harness::sample("MeasurementUpdateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/pay/contracts/{id}",
        "/v1/pay/contracts/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .contracts()
                    .update_one("s 1", &harness::sample("ContractUpdateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/cost-centers",
        "/v1/pay/cost-centers",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .cost_centers()
                    .create(&harness::sample("CreateCostCenterBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/pay/cost-centers/{id}",
        "/v1/pay/cost-centers/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .cost_centers()
                    .delete_one("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/cost-centers",
        "/v1/pay/cost-centers",
        &[
            "organization_id=s 1",
            "page_size=7",
            "page_token=s 1",
            "include_deleted=true",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .cost_centers()
                    .list()
                    .organization_id("s 1")
                    .page_size(7)
                    .page_token("s 1")
                    .include_deleted(true)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/cost-centers/tree",
        "/v1/pay/cost-centers/tree",
        &["organization_id=s 1", "include_deleted=true"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .cost_centers()
                    .tree()
                    .organization_id("s 1")
                    .include_deleted(true)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/pay/cost-centers/{id}",
        "/v1/pay/cost-centers/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .cost_centers()
                    .update("s 1", &harness::sample("UpdateCostCenterBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/credit-policy",
        "/v1/pay/credit-policy",
        &["organization_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .credit_policy()
                    .get()
                    .organization_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/pay/credit-policy",
        "/v1/pay/credit-policy",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .credit_policy()
                    .set(&harness::sample("SetCreditPolicyBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/dashboards/cash-cycle",
        "/v1/pay/dashboards/cash-cycle",
        &[
            "organization_id=s 1",
            "org_scope=own",
            "from_date=s 1",
            "to_date=s 1",
            "currency=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .dashboards()
                    .cash_cycle()
                    .organization_id("s 1")
                    .org_scope(ferrazio::pay::PayOrgScope::from("own"))
                    .from_date("s 1")
                    .to_date("s 1")
                    .currency("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/dashboards/cash-flow-forecast",
        "/v1/pay/dashboards/cash-flow-forecast",
        &[
            "from_date=s 1",
            "to_date=s 1",
            "organization_id=s 1",
            "org_scope=own",
            "currency=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .dashboards()
                    .cash_flow_forecast("s 1", "s 1")
                    .organization_id("s 1")
                    .org_scope(ferrazio::pay::PayOrgScope::from("own"))
                    .currency("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/dashboards/cash-flow-realized",
        "/v1/pay/dashboards/cash-flow-realized",
        &[
            "from_date=s 1",
            "to_date=s 1",
            "organization_id=s 1",
            "org_scope=own",
            "currency=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .dashboards()
                    .cash_flow_realized("s 1", "s 1")
                    .organization_id("s 1")
                    .org_scope(ferrazio::pay::PayOrgScope::from("own"))
                    .currency("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/dashboards/dre-current",
        "/v1/pay/dashboards/dre-current",
        &[
            "organization_id=s 1",
            "org_scope=own",
            "currency=s 1",
            "month=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .dashboards()
                    .dre_current()
                    .organization_id("s 1")
                    .org_scope(ferrazio::pay::PayOrgScope::from("own"))
                    .currency("s 1")
                    .month("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/dashboards/payables-aging",
        "/v1/pay/dashboards/payables-aging",
        &[
            "organization_id=s 1",
            "org_scope=own",
            "reference_date=s 1",
            "currency=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .dashboards()
                    .payables_aging()
                    .organization_id("s 1")
                    .org_scope(ferrazio::pay::PayOrgScope::from("own"))
                    .reference_date("s 1")
                    .currency("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/dashboards/position",
        "/v1/pay/dashboards/position",
        &["organization_id=s 1", "org_scope=own", "currency=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .dashboards()
                    .position()
                    .organization_id("s 1")
                    .org_scope(ferrazio::pay::PayOrgScope::from("own"))
                    .currency("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/dashboards/receivables-aging",
        "/v1/pay/dashboards/receivables-aging",
        &[
            "organization_id=s 1",
            "org_scope=own",
            "reference_date=s 1",
            "currency=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .dashboards()
                    .receivables_aging()
                    .organization_id("s 1")
                    .org_scope(ferrazio::pay::PayOrgScope::from("own"))
                    .reference_date("s 1")
                    .currency("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/debts/{id}/cancel",
        "/v1/pay/debts/s%201/cancel",
        &[],
        &[],
        |fz| Box::pin(async move { fz.pay().debts().cancel("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/debts",
        "/v1/pay/debts",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .debts()
                    .create(&harness::sample("DebtCreateBody"))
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
        "/v1/pay/debts/{id}/payables",
        "/v1/pay/debts/s%201/payables",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .debts()
                    .generate_payables("s 1", &harness::sample("DebtGenerateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/debts/{id}",
        "/v1/pay/debts/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.pay().debts().get_one("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/debts",
        "/v1/pay/debts",
        &["include_cancelled=true", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .debts()
                    .list()
                    .include_cancelled(true)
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
        "/v1/pay/debts/portfolio",
        "/v1/pay/debts/portfolio",
        &[
            "currency=s 1",
            "equity=s 1",
            "cost_of_equity_percent=s 1",
            "tax_rate_percent=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .debts()
                    .portfolio()
                    .currency("s 1")
                    .equity("s 1")
                    .cost_of_equity_percent("s 1")
                    .tax_rate_percent("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/debts/simulate",
        "/v1/pay/debts/simulate",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .debts()
                    .simulate(&harness::sample("DebtSimulateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/pay/debts/{id}/term",
        "/v1/pay/debts/s%201/term",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .debts()
                    .update_term("s 1", &harness::sample("PayDebtTermInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/pay/financial-accounts/{id}",
        "/v1/pay/financial-accounts/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .financial_accounts()
                    .close("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/financial-accounts",
        "/v1/pay/financial-accounts",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .financial_accounts()
                    .create(&harness::sample("CreateFinancialAccountBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/financial-accounts/{id}",
        "/v1/pay/financial-accounts/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .financial_accounts()
                    .get_one("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/financial-accounts",
        "/v1/pay/financial-accounts",
        &["iam_person_id=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .financial_accounts()
                    .list()
                    .iam_person_id("s 1")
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
async fn calls_4() {
    let mut t = Contract::calls().await;
    t.call(
        "PATCH",
        "/v1/pay/financial-accounts/{id}",
        "/v1/pay/financial-accounts/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .financial_accounts()
                    .update("s 1", &harness::sample("UpdateFinancialAccountBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/pay/financial-settings/method-discounts",
        "/v1/pay/financial-settings/method-discounts",
        &["method=pix", "organization_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .financial_settings()
                    .delete_discount(ferrazio::pay::PayPinMethod::from("pix"))
                    .organization_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/pay/financial-settings/acquirer-pins",
        "/v1/pay/financial-settings/acquirer-pins",
        &["method=pix", "modality=single", "organization_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .financial_settings()
                    .delete_pin(
                        ferrazio::pay::PayPinMethod::from("pix"),
                        ferrazio::pay::PayChargeModality::from("single"),
                    )
                    .organization_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/financial-settings",
        "/v1/pay/financial-settings",
        &["organization_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .financial_settings()
                    .get()
                    .organization_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/financial-settings/installments",
        "/v1/pay/financial-settings/installments",
        &["organization_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .financial_settings()
                    .get_policy()
                    .organization_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/financial-settings/acquiring-options",
        "/v1/pay/financial-settings/acquiring-options",
        &["method=pix", "currency=s 1", "organization_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .financial_settings()
                    .list_acquiring_options(ferrazio::pay::PayAcquiringMethod::from("pix"))
                    .currency("s 1")
                    .organization_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/financial-settings/method-discounts",
        "/v1/pay/financial-settings/method-discounts",
        &["organization_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .financial_settings()
                    .list_discounts()
                    .organization_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/financial-settings/acquirer-pins",
        "/v1/pay/financial-settings/acquirer-pins",
        &["organization_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .financial_settings()
                    .list_pins()
                    .organization_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/financial-settings/installments/quote",
        "/v1/pay/financial-settings/installments/quote",
        &[
            "amount=s 1",
            "currency=s 1",
            "max_installments=7",
            "organization_id=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .financial_settings()
                    .quote("s 1")
                    .currency("s 1")
                    .max_installments(7)
                    .organization_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/pay/financial-settings",
        "/v1/pay/financial-settings",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .financial_settings()
                    .set(&harness::sample("SetFinancialSettingsBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/pay/financial-settings/method-discounts",
        "/v1/pay/financial-settings/method-discounts",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .financial_settings()
                    .set_discount(&harness::sample("SetMethodDiscountBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/pay/financial-settings/acquirer-pins",
        "/v1/pay/financial-settings/acquirer-pins",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .financial_settings()
                    .set_pin(&harness::sample("SetAcquirerPinBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/pay/financial-settings/installments",
        "/v1/pay/financial-settings/installments",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .financial_settings()
                    .set_policy(&harness::sample("SetInstallmentPolicyBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/fiscal-dispatch-schedules",
        "/v1/pay/fiscal-dispatch-schedules",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .fiscal_dispatch()
                    .create(&harness::sample("CreateFiscalDispatchScheduleBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/pay/fiscal-dispatch-schedules/{id}",
        "/v1/pay/fiscal-dispatch-schedules/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .fiscal_dispatch()
                    .delete_one("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/fiscal-dispatch-schedules",
        "/v1/pay/fiscal-dispatch-schedules",
        &["organization_id=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .fiscal_dispatch()
                    .list()
                    .organization_id("s 1")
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
        "/v1/pay/fiscal-periods/close",
        "/v1/pay/fiscal-periods/close",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .fiscal_periods()
                    .close(&harness::sample("FiscalPeriodBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/fiscal-periods/range",
        "/v1/pay/fiscal-periods/range",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .fiscal_periods()
                    .close_range(&harness::sample("CloseFiscalPeriodRangeBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/fiscal-periods",
        "/v1/pay/fiscal-periods",
        &[
            "organization_id=s 1",
            "year=7",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .fiscal_periods()
                    .list()
                    .organization_id("s 1")
                    .year(7)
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
        "/v1/pay/fiscal-periods/reopen",
        "/v1/pay/fiscal-periods/reopen",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .fiscal_periods()
                    .reopen(&harness::sample("ReopenFiscalPeriodBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/fiscal-plans",
        "/v1/pay/fiscal-plans",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .fiscal_plans()
                    .create(&harness::sample("CreateFiscalPlanBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/pay/fiscal-plans/{id}",
        "/v1/pay/fiscal-plans/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .fiscal_plans()
                    .delete_one("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/fiscal-plans",
        "/v1/pay/fiscal-plans",
        &["organization_id=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .fiscal_plans()
                    .list()
                    .organization_id("s 1")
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
        "/v1/pay/fixed-assets",
        "/v1/pay/fixed-assets",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .fixed_assets()
                    .create(&harness::sample("FixedAssetCreateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/pay/fixed-assets/{id}",
        "/v1/pay/fixed-assets/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .fixed_assets()
                    .delete_one("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/fixed-assets/{id}/dispose",
        "/v1/pay/fixed-assets/s%201/dispose",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .fixed_assets()
                    .dispose("s 1", &harness::sample("FixedAssetDisposeBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/fixed-assets/{id}",
        "/v1/pay/fixed-assets/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .fixed_assets()
                    .get_one("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/fixed-assets",
        "/v1/pay/fixed-assets",
        &[
            "organization_id=s 1",
            "org_scope=own",
            "status=active",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .fixed_assets()
                    .list()
                    .organization_id("s 1")
                    .org_scope(ferrazio::pay::PayOrgScope::from("own"))
                    .status(ferrazio::pay::PayFixedAssetStatus::from("active"))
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
        "/v1/pay/fixed-assets/depreciation-runs",
        "/v1/pay/fixed-assets/depreciation-runs",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .fixed_assets()
                    .run_depreciation(&harness::sample("FixedAssetRunBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/pay/fixed-assets/{id}",
        "/v1/pay/fixed-assets/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .fixed_assets()
                    .update("s 1", &harness::sample("FixedAssetUpdateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/socio-payments",
        "/v1/pay/socio-payments",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .holding()
                    .create(&harness::sample("CreateSocioPaymentBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/pay/socio-payments/{id}",
        "/v1/pay/socio-payments/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.pay().holding().delete_one("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/socio-payments",
        "/v1/pay/socio-payments",
        &["organization_id=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .holding()
                    .list()
                    .organization_id("s 1")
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
        "/v1/pay/operations/{id}",
        "/v1/pay/operations/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .ledger()
                    .get_operation("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/operations",
        "/v1/pay/operations",
        &[
            "organization_id=s 1",
            "wallet_id=s 1",
            "iam_person_id=s 1",
            "provider_id=s 1",
            "operation_type=deposit",
            "from_date=s 1",
            "to_date=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .ledger()
                    .list_operations()
                    .organization_id("s 1")
                    .wallet_id("s 1")
                    .iam_person_id("s 1")
                    .provider_id("s 1")
                    .operation_type(ferrazio::pay::PayOperationType::from("deposit"))
                    .from_date("s 1")
                    .to_date("s 1")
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
        "/v1/pay/operations",
        "/v1/pay/operations",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .ledger()
                    .post_operation(&harness::sample("PostOperationBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/operations/{id}/reverse",
        "/v1/pay/operations/s%201/reverse",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .ledger()
                    .reverse_operation("s 1", &harness::sample("ReverseOperationBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/system-totals",
        "/v1/pay/system-totals",
        &[],
        &[],
        |fz| Box::pin(async move { fz.pay().ledger().system_totals().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/wallets/{wallet_id}/statement",
        "/v1/pay/wallets/s%201/statement",
        &[
            "page_size=7",
            "limit=7",
            "page_token=s 1",
            "method=pix",
            "modality=single",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .ledger()
                    .wallet_statement("s 1")
                    .page_size(7)
                    .limit(7)
                    .page_token("s 1")
                    .method(ferrazio::pay::PayAcquiringMethod::from("pix"))
                    .modality(ferrazio::pay::PayChargeModality::from("single"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/pay/party-terms/{person_id}",
        "/v1/pay/party-terms/s%201",
        &["organization_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .party_terms()
                    .delete_one("s 1")
                    .organization_id("s 1")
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
async fn calls_5() {
    let mut t = Contract::calls().await;
    t.call(
        "GET",
        "/v1/pay/party-terms/{person_id}",
        "/v1/pay/party-terms/s%201",
        &["organization_id=s 1", "currency=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .party_terms()
                    .get_one("s 1")
                    .organization_id("s 1")
                    .currency("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/party-terms",
        "/v1/pay/party-terms",
        &["organization_id=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .party_terms()
                    .list()
                    .organization_id("s 1")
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
        "/v1/pay/party-terms/{person_id}",
        "/v1/pay/party-terms/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .party_terms()
                    .put_one("s 1", &harness::sample("PartyTermsBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/payables/{id}/apply-charges",
        "/v1/pay/payables/s%201/apply-charges",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .payables()
                    .apply_charges("s 1", &harness::sample("ApplyChargesBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/payables/{id}/attachments",
        "/v1/pay/payables/s%201/attachments",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .payables()
                    .attach("s 1", &harness::sample("AttachFileBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/payables/{id}/cancel",
        "/v1/pay/payables/s%201/cancel",
        &[],
        &[],
        |fz| Box::pin(async move { fz.pay().payables().cancel("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/payables/{id}/series/cancel",
        "/v1/pay/payables/s%201/series/cancel",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .payables()
                    .cancel_series("s 1", &harness::sample("CancelPayableSeriesBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/payables",
        "/v1/pay/payables",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .payables()
                    .create(&harness::sample("CreatePayableBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/payables/series",
        "/v1/pay/payables/series",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .payables()
                    .create_series(&harness::sample("CreateSeriesBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/pay/attachments/{id}",
        "/v1/pay/attachments/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.pay().payables().detach("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/payables/{id}/allocations",
        "/v1/pay/payables/s%201/allocations",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .payables()
                    .get_allocations("s 1")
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
        "/v1/pay/payables/{id}",
        "/v1/pay/payables/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.pay().payables().get_one("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/payables/import",
        "/v1/pay/payables/import",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .payables()
                    .import_open(&harness::sample("SheetImportBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/payables/installment-plan",
        "/v1/pay/payables/installment-plan",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .payables()
                    .installment_plan(&harness::sample("CreatePayableInstallmentBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/payables",
        "/v1/pay/payables",
        &[
            "organization_id=s 1",
            "status=open",
            "page_size=7",
            "page_token=s 1",
            "iam_person_id=s 1",
            "installment_group_id=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .payables()
                    .list()
                    .organization_id("s 1")
                    .status(ferrazio::pay::PayPayableStatus::from("open"))
                    .page_size(7)
                    .page_token("s 1")
                    .iam_person_id("s 1")
                    .installment_group_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/payables/{id}/attachments",
        "/v1/pay/payables/s%201/attachments",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .payables()
                    .list_attachments("s 1")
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
        "/v1/pay/installments/preview",
        "/v1/pay/installments/preview",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .payables()
                    .preview_installment(&harness::sample("PreviewInstallmentBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/pay/payables/{id}/allocations",
        "/v1/pay/payables/s%201/allocations",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .payables()
                    .set_allocations("s 1", &harness::sample("SetAllocationsBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/payables/{id}/settle",
        "/v1/pay/payables/s%201/settle",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .payables()
                    .settle("s 1", &harness::sample("SettlePayableBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/payables/summary",
        "/v1/pay/payables/summary",
        &["organization_id=s 1", "iam_person_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .payables()
                    .summary()
                    .organization_id("s 1")
                    .iam_person_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/pay/payables/{id}",
        "/v1/pay/payables/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .payables()
                    .update("s 1", &harness::sample("UpdatePayableBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/payables/{id}/series",
        "/v1/pay/payables/s%201/series",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .payables()
                    .update_series("s 1", &harness::sample("UpdateSeriesBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/payment-conditions",
        "/v1/pay/payment-conditions",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .payment_conditions()
                    .create(&harness::sample("CreatePaymentConditionBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/pay/payment-conditions/{id}",
        "/v1/pay/payment-conditions/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .payment_conditions()
                    .delete_one("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/payment-conditions",
        "/v1/pay/payment-conditions",
        &["organization_id=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .payment_conditions()
                    .list()
                    .organization_id("s 1")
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
        "/v1/pay/payment-conditions/{id}",
        "/v1/pay/payment-conditions/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .payment_conditions()
                    .update("s 1", &harness::sample("UpdatePaymentConditionBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/public/portal/subscriptions/{id}/cards",
        "/v1/pay/public/portal/subscriptions/s%201/cards",
        &[],
        &["x-portal-session"],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .portal()
                    .add_portal_subscription_card(
                        "s 1",
                        &harness::sample("PortalNewCardBody"),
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
        "/v1/pay/public/portal/logout",
        "/v1/pay/public/portal/logout",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .portal()
                    .close_portal_session(&harness::sample("ClosePortalSessionBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/public/portal/access/verify",
        "/v1/pay/public/portal/access/verify",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .portal()
                    .confirm_portal_access(&harness::sample("ConfirmPortalAccessBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/pay/public/portal/contact",
        "/v1/pay/public/portal/contact",
        &[],
        &["x-portal-session"],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .portal()
                    .confirm_portal_contact_change(
                        &harness::sample("ConfirmPortalContactBody"),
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
        "/v1/pay/portal/handoff/{ticket}",
        "/v1/pay/portal/handoff/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .portal()
                    .exchange_portal_ticket("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/public/portal/account",
        "/v1/pay/public/portal/account",
        &[],
        &["x-portal-session"],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .portal()
                    .get_portal_account("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/portal/settings",
        "/v1/pay/portal/settings",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .portal()
                    .get_portal_settings()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/public/portal/challenge",
        "/v1/pay/public/portal/challenge",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .portal()
                    .issue_portal_pow_challenge()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/portal/tickets",
        "/v1/pay/portal/tickets",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .portal()
                    .issue_portal_ticket(&harness::sample("PortalTicketBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/public/portal/subscriptions/{id}/card-key",
        "/v1/pay/public/portal/subscriptions/s%201/card-key",
        &[],
        &["x-portal-session"],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .portal()
                    .portal_subscription_card_key("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/public/portal/access",
        "/v1/pay/public/portal/access",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .portal()
                    .request_portal_access(&harness::sample("PortalAccessBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/public/portal/subscriptions/{id}/cancellation",
        "/v1/pay/public/portal/subscriptions/s%201/cancellation",
        &[],
        &["x-portal-session"],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .portal()
                    .request_portal_cancellation(
                        "s 1",
                        &harness::sample("PortalCancellationBody"),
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
        "/v1/pay/public/portal/contact/step-up",
        "/v1/pay/public/portal/contact/step-up",
        &[],
        &["x-portal-session"],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .portal()
                    .request_portal_contact_change(
                        &harness::sample("PortalContactChangeBody"),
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
        "DELETE",
        "/v1/pay/public/portal/subscriptions/{id}/cancellation",
        "/v1/pay/public/portal/subscriptions/s%201/cancellation",
        &[],
        &["x-portal-session"],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .portal()
                    .revoke_portal_cancellation("s 1", "s 1")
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
async fn calls_6() {
    let mut t = Contract::calls().await;
    t.call(
        "PUT",
        "/v1/pay/portal/settings",
        "/v1/pay/portal/settings",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .portal()
                    .set_portal_settings(&harness::sample("PortalSettingsBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/pay/public/portal/subscriptions/{id}/payment-method",
        "/v1/pay/public/portal/subscriptions/s%201/payment-method",
        &[],
        &["x-portal-session"],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .portal()
                    .set_portal_subscription_payment_method(
                        "s 1",
                        &harness::sample("PortalSubscriptionPaymentMethodBody"),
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
        "PUT",
        "/v1/pay/public/portal/subscriptions/{id}/reminders",
        "/v1/pay/public/portal/subscriptions/s%201/reminders",
        &[],
        &["x-portal-session"],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .portal()
                    .set_portal_subscription_reminders(
                        "s 1",
                        &harness::sample("PortalSubscriptionRemindersBody"),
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
        "PUT",
        "/v1/pay/public/portal/profile",
        "/v1/pay/public/portal/profile",
        &[],
        &["x-portal-session"],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .portal()
                    .update_portal_profile(&harness::sample("PortalProfileBody"), "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/profit-centers",
        "/v1/pay/profit-centers",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .profit_centers()
                    .create(&harness::sample("ProfitCenterCreateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/pay/profit-centers/{id}",
        "/v1/pay/profit-centers/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .profit_centers()
                    .delete_one("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/cost-centers/{id}/profit-center",
        "/v1/pay/cost-centers/s%201/profit-center",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .profit_centers()
                    .get_cost_center_origin("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/profit-centers/{id}",
        "/v1/pay/profit-centers/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .profit_centers()
                    .get_one("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/receivables/{id}/profit-center",
        "/v1/pay/receivables/s%201/profit-center",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .profit_centers()
                    .get_receivable_center("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/profit-centers/{id}/links",
        "/v1/pay/profit-centers/s%201/links",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .profit_centers()
                    .links("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/profit-centers",
        "/v1/pay/profit-centers",
        &[
            "organization_id=s 1",
            "org_scope=own",
            "include_deleted=true",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .profit_centers()
                    .list()
                    .organization_id("s 1")
                    .org_scope(ferrazio::pay::PayOrgScope::from("own"))
                    .include_deleted(true)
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
        "/v1/pay/profit-centers/result",
        "/v1/pay/profit-centers/result",
        &[
            "from_date=s 1",
            "to_date=s 1",
            "organization_id=s 1",
            "org_scope=own",
            "currency=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .profit_centers()
                    .result("s 1", "s 1")
                    .organization_id("s 1")
                    .org_scope(ferrazio::pay::PayOrgScope::from("own"))
                    .currency("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/pay/cost-centers/{id}/profit-center",
        "/v1/pay/cost-centers/s%201/profit-center",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .profit_centers()
                    .set_cost_center_origin("s 1", &harness::sample("ProfitCenterAssignBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/pay/receivables/{id}/profit-center",
        "/v1/pay/receivables/s%201/profit-center",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .profit_centers()
                    .set_receivable_center("s 1", &harness::sample("ProfitCenterAssignBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/profit-centers/tree",
        "/v1/pay/profit-centers/tree",
        &[
            "organization_id=s 1",
            "org_scope=own",
            "include_deleted=true",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .profit_centers()
                    .tree()
                    .organization_id("s 1")
                    .org_scope(ferrazio::pay::PayOrgScope::from("own"))
                    .include_deleted(true)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/pay/profit-centers/{id}",
        "/v1/pay/profit-centers/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .profit_centers()
                    .update_one("s 1", &harness::sample("ProfitCenterUpdateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/providers",
        "/v1/pay/providers",
        &["include_inactive=true", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .providers()
                    .list()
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
        "/v1/pay/providers/{provider_id}/currencies",
        "/v1/pay/providers/s%201/currencies",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .providers()
                    .list_currencies("s 1")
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
        "/v1/pay/receivables/{id}/interest-fine",
        "/v1/pay/receivables/s%201/interest-fine",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .receivables()
                    .apply_interest_fine("s 1", &harness::sample("InterestFineBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/receivables/{id}/attachments",
        "/v1/pay/receivables/s%201/attachments",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .receivables()
                    .attach("s 1", &harness::sample("AttachFileBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/receivables/{id}/cancel",
        "/v1/pay/receivables/s%201/cancel",
        &[],
        &[],
        |fz| Box::pin(async move { fz.pay().receivables().cancel("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/receivables/{id}/series/cancel",
        "/v1/pay/receivables/s%201/series/cancel",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .receivables()
                    .cancel_series("s 1", &harness::sample("CancelReceivableSeriesBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/receivables",
        "/v1/pay/receivables",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .receivables()
                    .create(&harness::sample("CreateReceivableBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/receivables/series",
        "/v1/pay/receivables/series",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .receivables()
                    .create_series(&harness::sample("CreateReceivableSeriesBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/receivables/{id}/allocations",
        "/v1/pay/receivables/s%201/allocations",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .receivables()
                    .get_allocations("s 1")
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
        "/v1/pay/receivables/{id}",
        "/v1/pay/receivables/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.pay().receivables().get_one("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/receivables/import",
        "/v1/pay/receivables/import",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .receivables()
                    .import_open(&harness::sample("SheetImportBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/receivables/installment-plan",
        "/v1/pay/receivables/installment-plan",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .receivables()
                    .installment_plan(&harness::sample("CreateReceivableInstallmentBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/receivables",
        "/v1/pay/receivables",
        &[
            "organization_id=s 1",
            "status=open",
            "page_size=7",
            "page_token=s 1",
            "external_client_id=s 1",
            "iam_person_id=s 1",
            "installment_group_id=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .receivables()
                    .list()
                    .organization_id("s 1")
                    .status(ferrazio::pay::PayReceivableStatus::from("open"))
                    .page_size(7)
                    .page_token("s 1")
                    .external_client_id("s 1")
                    .iam_person_id("s 1")
                    .installment_group_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/receivables/{id}/attachments",
        "/v1/pay/receivables/s%201/attachments",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .receivables()
                    .list_attachments("s 1")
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
        "/v1/pay/receivables/{id}/refund",
        "/v1/pay/receivables/s%201/refund",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .receivables()
                    .refund("s 1", &harness::sample("RefundReceivableBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/pay/receivables/{id}/allocations",
        "/v1/pay/receivables/s%201/allocations",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .receivables()
                    .set_allocations("s 1", &harness::sample("SetAllocationsBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/receivables/{id}/settle",
        "/v1/pay/receivables/s%201/settle",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .receivables()
                    .settle("s 1", &harness::sample("SettleReceivableBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/receivables/summary",
        "/v1/pay/receivables/summary",
        &[
            "organization_id=s 1",
            "external_client_id=s 1",
            "iam_person_id=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .receivables()
                    .summary()
                    .organization_id("s 1")
                    .external_client_id("s 1")
                    .iam_person_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/pay/receivables/{id}",
        "/v1/pay/receivables/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .receivables()
                    .update("s 1", &harness::sample("UpdateReceivableBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/receivables/{id}/series",
        "/v1/pay/receivables/s%201/series",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .receivables()
                    .update_series("s 1", &harness::sample("UpdateReceivableSeriesBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/reconciliations/dashboard",
        "/v1/pay/reconciliations/dashboard",
        &["bank_account_id=s 1", "from_date=s 1", "to_date=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .reconciliation()
                    .dashboard()
                    .bank_account_id("s 1")
                    .from_date("s 1")
                    .to_date("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/bank-statement-lines",
        "/v1/pay/bank-statement-lines",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .reconciliation()
                    .import(&harness::sample("ImportStatementBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/bank-statement-files",
        "/v1/pay/bank-statement-files",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .reconciliation()
                    .import_file(&harness::sample("ImportStatementFileBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/reconciliations",
        "/v1/pay/reconciliations",
        &["status=matched", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .reconciliation()
                    .list()
                    .status(ferrazio::pay::PayReconciliationStatus::from("matched"))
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
async fn calls_7() {
    let mut t = Contract::calls().await;
    t.call(
        "GET",
        "/v1/pay/bank-statement-lines",
        "/v1/pay/bank-statement-lines",
        &[
            "bank_account_id=s 1",
            "from_date=s 1",
            "to_date=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .reconciliation()
                    .list_lines()
                    .bank_account_id("s 1")
                    .from_date("s 1")
                    .to_date("s 1")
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
        "/v1/pay/reconciliations",
        "/v1/pay/reconciliations",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .reconciliation()
                    .match_reconciliation(&harness::sample("MatchReconciliationBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/bank-statement-lines/{id}/suggestions",
        "/v1/pay/bank-statement-lines/s%201/suggestions",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .reconciliation()
                    .reconciliation("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/pay/reconciliations/{id}",
        "/v1/pay/reconciliations/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .reconciliation()
                    .unmatch("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/pay/recurrence/subscriptions/{id}/plan",
        "/v1/pay/recurrence/subscriptions/s%201/plan",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .recorrencia()
                    .change_subscription_plan("s 1", &harness::sample("ChangeSubscriptionPlanBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/recurrence/subscriptions/{id}/periods/{period}/charge",
        "/v1/pay/recurrence/subscriptions/s%201/periods/s%201/charge",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .recorrencia()
                    .charge_subscription_cycle(
                        "s 1",
                        "s 1",
                        &harness::sample("ChargeSubscriptionCycleBody"),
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
        "/v1/pay/recurrence/plans",
        "/v1/pay/recurrence/plans",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .recorrencia()
                    .create_plan(&harness::sample("CreateRecurrencePlanBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/recurrence/subscriptions/{id}",
        "/v1/pay/recurrence/subscriptions/s%201",
        &["organization_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .recorrencia()
                    .get_subscription("s 1")
                    .organization_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/recurrence/plans",
        "/v1/pay/recurrence/plans",
        &[
            "organization_id=s 1",
            "status=active",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .recorrencia()
                    .list_plans()
                    .organization_id("s 1")
                    .status(ferrazio::pay::PayPlanStatus::from("active"))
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
        "/v1/pay/recurrence/subscriptions/{id}/periods",
        "/v1/pay/recurrence/subscriptions/s%201/periods",
        &["organization_id=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .recorrencia()
                    .list_subscription_cycles("s 1")
                    .organization_id("s 1")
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
        "/v1/pay/recurrence/subscriptions",
        "/v1/pay/recurrence/subscriptions",
        &[
            "organization_id=s 1",
            "plan_id=s 1",
            "status=active",
            "page_size=7",
            "page_token=s 1",
            "iam_person_id=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .recorrencia()
                    .list_subscriptions()
                    .organization_id("s 1")
                    .plan_id("s 1")
                    .status(ferrazio::pay::PaySubscriptionStatus::from("active"))
                    .page_size(7)
                    .page_token("s 1")
                    .iam_person_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/recurrence/subscriptions/{id}/cancellation",
        "/v1/pay/recurrence/subscriptions/s%201/cancellation",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .recorrencia()
                    .request_subscription_cancellation(
                        "s 1",
                        &harness::sample("RequestCancellationBody"),
                    )
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/pay/recurrence/subscriptions/{id}/cancellation",
        "/v1/pay/recurrence/subscriptions/s%201/cancellation",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .recorrencia()
                    .revoke_subscription_cancellation("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/pay/recurrence/plans/{id}/reminders",
        "/v1/pay/recurrence/plans/s%201/reminders",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .recorrencia()
                    .set_plan_reminders("s 1", &harness::sample("SetPlanRemindersBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/pay/recurrence/subscriptions/{id}/payment-method",
        "/v1/pay/recurrence/subscriptions/s%201/payment-method",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .recorrencia()
                    .set_subscription_payment_method(
                        "s 1",
                        &harness::sample("SetSubscriptionPaymentMethodBody"),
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
        "/v1/pay/recurrence/subscriptions/{id}/reminders",
        "/v1/pay/recurrence/subscriptions/s%201/reminders",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .recorrencia()
                    .set_subscription_reminders(
                        "s 1",
                        &harness::sample("SetSubscriptionRemindersBody"),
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
        "/v1/pay/recurrence/subscriptions/{id}/status",
        "/v1/pay/recurrence/subscriptions/s%201/status",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .recorrencia()
                    .set_subscription_status("s 1", &harness::sample("SetSubscriptionStatusBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/recurrence/plans/simulate",
        "/v1/pay/recurrence/plans/simulate",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .recorrencia()
                    .simulate_plan_schedule(&harness::sample("SimulatePlanScheduleBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/recurrence/subscriptions",
        "/v1/pay/recurrence/subscriptions",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .recorrencia()
                    .subscribe(&harness::sample("SubscribeBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/pay/role-payment-limits/{role_id}",
        "/v1/pay/role-payment-limits/s%201",
        &["organization_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .role_payment_limits()
                    .delete_one("s 1")
                    .organization_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/role-payment-limits",
        "/v1/pay/role-payment-limits",
        &["organization_id=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .role_payment_limits()
                    .list()
                    .organization_id("s 1")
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
        "/v1/pay/role-payment-limits",
        "/v1/pay/role-payment-limits",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .role_payment_limits()
                    .set(&harness::sample("SetRolePaymentLimitBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/tax-obligation-rules",
        "/v1/pay/tax-obligation-rules",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .tax_calendar()
                    .create_rule(&harness::sample("TaxObligationRuleBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/pay/tax-obligation-rules/{id}",
        "/v1/pay/tax-obligation-rules/s%201",
        &["organization_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .tax_calendar()
                    .delete_rule("s 1")
                    .organization_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/tax-obligations/{id}",
        "/v1/pay/tax-obligations/s%201",
        &["organization_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .tax_calendar()
                    .get_one("s 1")
                    .organization_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/tax-obligations",
        "/v1/pay/tax-obligations",
        &[
            "from=s 1",
            "to=s 1",
            "organization_id=s 1",
            "status=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .tax_calendar()
                    .list("s 1", "s 1")
                    .organization_id("s 1")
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
        "/v1/pay/tax-obligation-rules",
        "/v1/pay/tax-obligation-rules",
        &["organization_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .tax_calendar()
                    .list_rules()
                    .organization_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/pay/tax-obligations/{id}",
        "/v1/pay/tax-obligations/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .tax_calendar()
                    .update_one("s 1", &harness::sample("TaxObligationUpdateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/pay/tax-obligation-rules/{id}",
        "/v1/pay/tax-obligation-rules/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .tax_calendar()
                    .update_rule("s 1", &harness::sample("TaxObligationRuleBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/tax-rates",
        "/v1/pay/tax-rates",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .tax_rates()
                    .create(&harness::sample("CreateTaxRateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/pay/tax-rates/{id}",
        "/v1/pay/tax-rates/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .tax_rates()
                    .delete_one("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/tax-rates",
        "/v1/pay/tax-rates",
        &[
            "organization_id=s 1",
            "page_size=7",
            "page_token=s 1",
            "modality=mei",
            "tax_kind=iss",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .tax_rates()
                    .list()
                    .organization_id("s 1")
                    .page_size(7)
                    .page_token("s 1")
                    .modality(ferrazio::pay::PayTaxModality::from("mei"))
                    .tax_kind(ferrazio::pay::PayTaxKind::from("iss"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/cnpj-lookup/{cnpj}",
        "/v1/pay/cnpj-lookup/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .tax_rates()
                    .lookup_cnpj("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/simples-rate",
        "/v1/pay/simples-rate",
        &["anexo=i", "rbt12=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .tax_rates()
                    .simples_rate(ferrazio::pay::PaySimplesAnexo::from("i"), "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/simples-watch",
        "/v1/pay/simples-watch",
        &["organization_id=s 1", "anexo=i"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .tax_rates()
                    .simples_watch()
                    .organization_id("s 1")
                    .anexo(ferrazio::pay::PaySimplesAnexo::from("i"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/simples-watch/simulate",
        "/v1/pay/simples-watch/simulate",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .tax_rates()
                    .simulate_simples_hybrid(&harness::sample("SimulateSimplesHybridBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/pay/tax-rates/{id}",
        "/v1/pay/tax-rates/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .tax_rates()
                    .update("s 1", &harness::sample("UpdateTaxRateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/wallets/{wallet_id}/balance",
        "/v1/pay/wallets/s%201/balance",
        &[],
        &[],
        |fz| Box::pin(async move { fz.pay().wallets().balance("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/pay/financial-accounts/{account_id}/wallets",
        "/v1/pay/financial-accounts/s%201/wallets",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .wallets()
                    .create("s 1", &harness::sample("CreateWalletBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/financial-accounts/{account_id}/wallets",
        "/v1/pay/financial-accounts/s%201/wallets",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .wallets()
                    .list("s 1")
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
async fn calls_8() {
    let mut t = Contract::calls().await;
    t.call(
        "GET",
        "/v1/pay/wallets/all",
        "/v1/pay/wallets/all",
        &[],
        &[],
        |fz| Box::pin(async move { fz.pay().wallets().list_all_wallets().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/wallets/charge-beneficiaries",
        "/v1/pay/wallets/charge-beneficiaries",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.pay()
                    .wallets()
                    .list_charge_beneficiaries()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/pay/wallets/internal",
        "/v1/pay/wallets/internal",
        &[],
        &[],
        |fz| Box::pin(async move { fz.pay().wallets().list_internal().send().await.map(drop) }),
    )
    .await;
    t.finish();
}
