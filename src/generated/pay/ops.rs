//! Chamadas com parâmetros opcionais do módulo `pay`.
// Gerado por scripts/generate.ts. Não edite.

use super::{
    AccountingBalanceSheetDto, AccountingIncomeStatementDto, AccountingWorkingCapitalDto,
    AcquirerPinsDto, AcquirerReceivablesBoardDto, AcquiringPublicKeyDto, AgingReportDto,
    AllocationsListDto, ApprovalFlowsListDto, ApprovalInstancesListDto, AttachmentsListDto,
    BankAccountsListDto, BudgetPageDto, BusinessUnitsListDto, CashCycleDto, CashFlowForecastDto,
    CashFlowRealizedDto, CategoriesListDto, CategorySuggestionsDto, ChargeDto,
    ChargeInstructionsListDto, ChargeOverviewPageDto, ChargeReceivablesPageDto,
    ChargeTermsTemplatesListDto, ChartAccountTreeDto, ChartAccountsListDto, CommentsListDto,
    ContractPageDto, CostCenterTreeDto, CostCentersListDto, CreditPolicyLookupDto,
    DebtContractDetailDto, DebtContractPageDto, DebtPortfolioDto, DeleteAcquirerPinDto,
    DeleteChargeInstructionResultDto, DeleteMethodDiscountDto, DeleteRolePaymentLimitResultDto,
    DreCurrentDto, FinancialAccountsListDto, FinancialPositionDto, FiscalDispatchSchedulesListDto,
    FiscalPeriodsListDto, FiscalPlansListDto, FixedAssetListDto, GetFinancialSettingsDto,
    InstallmentPolicyViewDto, InstallmentQuoteDto, ListAcquiringOptionsDto, MethodDiscountsDto,
    OperationsListDto, PartyTermsDeletedDto, PartyTermsListDto, PartyTermsViewDto,
    PayAcquiringMethod, PayApprovalStatus, PayBudgetStatus, PayCategoryTarget, PayChargeModality,
    PayChargeStatus, PayFixedAssetStatus, PayOperationType, PayOrgScope, PayPayableStatus,
    PayPaymentLinkStatus, PayPlanStatus, PayReceivableStatus, PayReconciliationStatus,
    PaySavedCardStatus, PaySimplesAnexo, PaySubscriptionStatus, PayTaxKind, PayTaxModality,
    PayablesListDto, PaymentConditionsListDto, PaymentLinksListDto, PayoutPageDto, PayoutQuoteDto,
    PixMandateDto, ProfitCenterPageDto, ProfitCenterResultDto, ProfitCenterTreeDto,
    ProviderCurrenciesListDto, ProvidersListDto, ReceivablesListDto, RecipientsListDto,
    ReconciliationDashboardDto, ReconciliationsListDto, RecurrencePlansListDto, RefundChargeBody,
    RolePaymentLimitsListDto, SavedCardsListDto, SimplesWatchDto, SimulatePaidBody,
    SocioPaymentsListDto, SplitProfilesListDto, StatementLinesListDto, StatementResponseDto,
    SubscriptionCyclesListDto, SubscriptionDto, SubscriptionsListDto, TaxObligationDto,
    TaxObligationPageDto, TaxObligationRuleDeletedDto, TaxObligationRulesDto, TaxRatesListDto,
    TitleSummaryDto, WalletsListDto,
};
use crate::call::{operation, paginated};

operation! {
    /// Chamada de `pay().accounting().balance_sheet`.
    AccountingBalanceSheet -> AccountingBalanceSheetDto
}
impl AccountingBalanceSheet {
    /// Data de corte AAAA-MM-DD (default: hoje UTC)
    #[inline]
    pub fn as_of(mut self, as_of: &str) -> Self {
        self.0.set_query("as_of", &as_of);
        self
    }

    /// Organização
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Escopo (`own` default, `subtree`)
    #[inline]
    pub fn org_scope(mut self, org_scope: PayOrgScope) -> Self {
        self.0.set_query("org_scope", &org_scope);
        self
    }

    /// Moeda ISO 4217 (default BRL)
    #[inline]
    pub fn currency(mut self, currency: &str) -> Self {
        self.0.set_query("currency", &currency);
        self
    }
}

operation! {
    /// Chamada de `pay().accounting().income_statement`.
    AccountingIncomeStatement -> AccountingIncomeStatementDto
}
impl AccountingIncomeStatement {
    /// Organização
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Escopo (`own` default, `subtree`)
    #[inline]
    pub fn org_scope(mut self, org_scope: PayOrgScope) -> Self {
        self.0.set_query("org_scope", &org_scope);
        self
    }

    /// Moeda ISO 4217 (default BRL)
    #[inline]
    pub fn currency(mut self, currency: &str) -> Self {
        self.0.set_query("currency", &currency);
        self
    }
}

operation! {
    /// Chamada de `pay().accounting().working_capital`.
    AccountingWorkingCapital -> AccountingWorkingCapitalDto
}
impl AccountingWorkingCapital {
    /// Organização
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Escopo (`own` default, `subtree`)
    #[inline]
    pub fn org_scope(mut self, org_scope: PayOrgScope) -> Self {
        self.0.set_query("org_scope", &org_scope);
        self
    }

    /// Moeda ISO 4217 (default BRL)
    #[inline]
    pub fn currency(mut self, currency: &str) -> Self {
        self.0.set_query("currency", &currency);
        self
    }
}

operation! {
    /// Chamada de `pay().acquiring().acquirer_receivables`.
    AcquiringAcquirerReceivables -> AcquirerReceivablesBoardDto
}
impl AcquiringAcquirerReceivables {
    /// Organização (ausente = a da sessão, ou todas do tenant)
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Dias da agenda (1..90, default 30)
    #[inline]
    pub fn days(mut self, days: i32) -> Self {
        self.0.set_query("days", &days);
        self
    }
}

operation! {
    /// Chamada de `pay().acquiring().card_key_public`.
    AcquiringCardKeyPublic -> AcquiringPublicKeyDto
}
impl AcquiringCardKeyPublic {
    /// Parcelas escolhidas (ausente = à vista): o adquirente pode mudar com
    /// elas, e o token tem de nascer no que vai cobrar.
    #[inline]
    pub fn installments(mut self, installments: i32) -> Self {
        self.0.set_query("installments", &installments);
        self
    }
}

operation! {
    /// Chamada de `pay().acquiring().card_public_key`.
    AcquiringCardPublicKey -> AcquiringPublicKeyDto
}
impl AcquiringCardPublicKey {
    /// Método (default: card)
    #[inline]
    pub fn method(mut self, method: &str) -> Self {
        self.0.set_query("method", &method);
        self
    }

    /// Organização (roteamento org > tenant)
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Carteira beneficiária (resolve a conta conectada do direct charge)
    #[inline]
    pub fn beneficiary_wallet_id(mut self, beneficiary_wallet_id: &str) -> Self {
        self.0
            .set_query("beneficiary_wallet_id", &beneficiary_wallet_id);
        self
    }

    /// Valor da venda; com `installments`, a chave do adquirente que a emissão vai escolher
    #[inline]
    pub fn amount(mut self, amount: &str) -> Self {
        self.0.set_query("amount", &amount);
        self
    }

    /// Parcelas (1..=16); vai junto com `amount`
    #[inline]
    pub fn installments(mut self, installments: i32) -> Self {
        self.0.set_query("installments", &installments);
        self
    }
}

operation! {
    /// Chamada de `pay().acquiring().get_pix_mandate`.
    AcquiringGetPixMandate -> PixMandateDto
}
impl AcquiringGetPixMandate {
    /// Relê no adquirente antes
    #[inline]
    pub fn reread(mut self, reread: bool) -> Self {
        self.0.set_query("reread", &reread);
        self
    }
}

operation! {
    /// Chamada de `pay().acquiring().list_charges`.
    AcquiringListCharges -> ChargeOverviewPageDto
}
impl AcquiringListCharges {
    /// Organização (ausente = a da sessão, ou todas do tenant)
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// pix | boleto | card | crypto
    #[inline]
    pub fn method(mut self, method: PayAcquiringMethod) -> Self {
        self.0.set_query("method", &method);
        self
    }

    /// single | installments (só cartão)
    #[inline]
    pub fn modality(mut self, modality: PayChargeModality) -> Self {
        self.0.set_query("modality", &modality);
        self
    }

    /// Estado da cobrança
    #[inline]
    pub fn status(mut self, status: PayChargeStatus) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Adquirente
    #[inline]
    pub fn provider_id(mut self, provider_id: &str) -> Self {
        self.0.set_query("provider_id", &provider_id);
        self
    }

    /// Tamanho da página (1..200, default 50)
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
paginated!(AcquiringListCharges, ChargeOverviewPageDto, items);

operation! {
    /// Chamada de `pay().acquiring().list_payment_links`.
    AcquiringListPaymentLinks -> PaymentLinksListDto
}
impl AcquiringListPaymentLinks {
    /// Organização dona (vazio = tenant)
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Filtro por título
    #[inline]
    pub fn accounts_receivable_id(mut self, accounts_receivable_id: &str) -> Self {
        self.0
            .set_query("accounts_receivable_id", &accounts_receivable_id);
        self
    }

    /// Filtro: active | paid | expired | revoked | closed
    #[inline]
    pub fn status(mut self, status: PayPaymentLinkStatus) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Itens por página
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor da página seguinte
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(AcquiringListPaymentLinks, PaymentLinksListDto, items);

operation! {
    /// Chamada de `pay().acquiring().list_payouts`.
    AcquiringListPayouts -> PayoutPageDto
}
impl AcquiringListPayouts {
    /// Filtro por conta
    #[inline]
    pub fn financial_account_id(mut self, financial_account_id: &str) -> Self {
        self.0
            .set_query("financial_account_id", &financial_account_id);
        self
    }

    /// Tamanho da página (1..200)
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Token opaco da página
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(AcquiringListPayouts, PayoutPageDto, items);

operation! {
    /// Chamada de `pay().acquiring().list_receivables`.
    AcquiringListReceivables -> ChargeReceivablesPageDto
}
impl AcquiringListReceivables {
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
paginated!(AcquiringListReceivables, ChargeReceivablesPageDto, items);

operation! {
    /// Chamada de `pay().acquiring().list_recipients`.
    AcquiringListRecipients -> RecipientsListDto
}
impl AcquiringListRecipients {
    /// Filtra por conta financeira
    #[inline]
    pub fn financial_account_id(mut self, financial_account_id: &str) -> Self {
        self.0
            .set_query("financial_account_id", &financial_account_id);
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
paginated!(AcquiringListRecipients, RecipientsListDto, items);

operation! {
    /// Chamada de `pay().acquiring().list_saved_cards`.
    AcquiringListSavedCards -> SavedCardsListDto
}
impl AcquiringListSavedCards {
    /// Organização dona (vazio = tenant)
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Filtro: active | pending_authentication | revoked
    #[inline]
    pub fn status(mut self, status: PaySavedCardStatus) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Itens por página
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor da página seguinte
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(AcquiringListSavedCards, SavedCardsListDto, items);

operation! {
    /// Chamada de `pay().acquiring().list_split_profiles`.
    AcquiringListSplitProfiles -> SplitProfilesListDto
}
impl AcquiringListSplitProfiles {
    /// Filtra por organização
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Tamanho da página (1..100, default do serviço)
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

    /// Inclui os perfis pausados, na maior versão (padrão: só os ativos)
    #[inline]
    pub fn include_inactive(mut self, include_inactive: bool) -> Self {
        self.0.set_query("include_inactive", &include_inactive);
        self
    }
}
paginated!(AcquiringListSplitProfiles, SplitProfilesListDto, items);

operation! {
    /// Chamada de `pay().acquiring().quote`.
    AcquiringQuote -> PayoutQuoteDto
}
impl AcquiringQuote {
    /// Moeda ISO-4217 (padrão BRL)
    #[inline]
    pub fn currency(mut self, currency: &str) -> Self {
        self.0.set_query("currency", &currency);
        self
    }

    /// Valor a cotar (ausente = só as carteiras)
    #[inline]
    pub fn amount(mut self, amount: &str) -> Self {
        self.0.set_query("amount", &amount);
        self
    }

    /// Adquirente fixado
    #[inline]
    pub fn pinned_provider_id(mut self, pinned_provider_id: &str) -> Self {
        self.0.set_query("pinned_provider_id", &pinned_provider_id);
        self
    }
}

operation! {
    /// Chamada de `pay().acquiring().refund`.
    AcquiringRefund -> ChargeDto
}
impl AcquiringRefund {
    /// Corpo da requisição (opcional).
    #[inline]
    pub fn body(mut self, body: &RefundChargeBody) -> Self {
        self.0.set_json(body);
        self
    }

    /// Opcional, 1 a 128 caracteres ASCII visiveis, por cobranca e para sempre. Repetir o estorno com a mesma chave e o mesmo valor devolve a cobranca como o estorno a deixou, sem chamar o adquirente de novo. Sem chave, dois estornos parciais iguais sao dois estornos
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `pay().acquiring().simulate_paid`.
    AcquiringSimulatePaid -> ChargeDto
}
impl AcquiringSimulatePaid {
    /// Corpo da requisição (opcional).
    #[inline]
    pub fn body(mut self, body: &SimulatePaidBody) -> Self {
        self.0.set_json(body);
        self
    }
}

operation! {
    /// Chamada de `pay().approval_flows().list`.
    ApprovalFlowsList -> ApprovalFlowsListDto
}
impl ApprovalFlowsList {
    /// Filtro por organização
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Tamanho da página (0 = padrão da API)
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
paginated!(ApprovalFlowsList, ApprovalFlowsListDto, items);

operation! {
    /// Chamada de `pay().approval_instances().list`.
    ApprovalInstancesList -> ApprovalInstancesListDto
}
impl ApprovalInstancesList {
    /// Filtro por organização
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Filtro: pending|approved|rejected
    #[inline]
    pub fn status(mut self, status: PayApprovalStatus) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Tamanho da página (1..100, default 20)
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
paginated!(ApprovalInstancesList, ApprovalInstancesListDto, items);

operation! {
    /// Chamada de `pay().bank_accounts().list`.
    BankAccountsList -> BankAccountsListDto
}
impl BankAccountsList {
    /// Filtro por organização
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Tamanho da página (0/ausente = padrão da API)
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
paginated!(BankAccountsList, BankAccountsListDto, items);

operation! {
    /// Chamada de `pay().budgets().list`.
    BudgetsList -> BudgetPageDto
}
impl BudgetsList {
    /// Organização (ausente = a da sessão)
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// own (default) ou subtree
    #[inline]
    pub fn org_scope(mut self, org_scope: PayOrgScope) -> Self {
        self.0.set_query("org_scope", &org_scope);
        self
    }

    /// Ano
    #[inline]
    pub fn fiscal_year(mut self, fiscal_year: i32) -> Self {
        self.0.set_query("fiscal_year", &fiscal_year);
        self
    }

    /// draft, approved ou archived
    #[inline]
    pub fn status(mut self, status: PayBudgetStatus) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Tamanho da página (1..200, default 50)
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
paginated!(BudgetsList, BudgetPageDto, items);

operation! {
    /// Chamada de `pay().business_units().list`.
    BusinessUnitsList -> BusinessUnitsListDto
}
impl BusinessUnitsList {
    /// Filtro por organização
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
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
paginated!(BusinessUnitsList, BusinessUnitsListDto, items);

operation! {
    /// Chamada de `pay().categories().category`.
    CategoriesCategory -> CategorySuggestionsDto
}
impl CategoriesCategory {
    /// Descrição já digitada (até 500)
    #[inline]
    pub fn description(mut self, description: &str) -> Self {
        self.0.set_query("description", &description);
        self
    }
}

operation! {
    /// Chamada de `pay().categories().list`.
    CategoriesList -> CategoriesListDto
}
impl CategoriesList {
    /// Filtro por organização
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Tamanho da página (0/ausente = padrão da API)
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

    /// Filtro: payable | receivable | both
    #[inline]
    pub fn applies_to(mut self, applies_to: PayCategoryTarget) -> Self {
        self.0.set_query("applies_to", &applies_to);
        self
    }
}
paginated!(CategoriesList, CategoriesListDto, items);

operation! {
    /// Chamada de `pay().charge_instructions().delete_one`.
    ChargeInstructionsDeleteOne -> DeleteChargeInstructionResultDto
}
impl ChargeInstructionsDeleteOne {
    /// Organização dona (ausente = escopo tenant)
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }
}

operation! {
    /// Chamada de `pay().charge_instructions().list`.
    ChargeInstructionsList -> ChargeInstructionsListDto
}
impl ChargeInstructionsList {
    /// Filtro por organização
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Tamanho da página (0/ausente = default)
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
paginated!(ChargeInstructionsList, ChargeInstructionsListDto, items);

operation! {
    /// Chamada de `pay().charge_terms_templates().list`.
    ChargeTermsTemplatesList -> ChargeTermsTemplatesListDto
}
impl ChargeTermsTemplatesList {
    /// Filtro por organização
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Tamanho da página (0/ausente = default)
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
paginated!(ChargeTermsTemplatesList, ChargeTermsTemplatesListDto, items);

operation! {
    /// Chamada de `pay().chart_of_accounts().list`.
    ChartOfAccountsList -> ChartAccountsListDto
}
impl ChartOfAccountsList {
    /// Filtro por organização
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Tamanho da página (1..100, default 20)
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

    /// Inclui soft-deleted
    #[inline]
    pub fn include_inactive(mut self, include_inactive: bool) -> Self {
        self.0.set_query("include_inactive", &include_inactive);
        self
    }
}
paginated!(ChartOfAccountsList, ChartAccountsListDto, items);

operation! {
    /// Chamada de `pay().chart_of_accounts().tree`.
    ChartOfAccountsTree -> ChartAccountTreeDto
}
impl ChartOfAccountsTree {
    /// Filtro por organização
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }
}

operation! {
    /// Chamada de `pay().comments().list_on_payable`.
    CommentsListOnPayable -> CommentsListDto
}
impl CommentsListOnPayable {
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
paginated!(CommentsListOnPayable, CommentsListDto, items);

operation! {
    /// Chamada de `pay().comments().list_on_receivable`.
    CommentsListOnReceivable -> CommentsListDto
}
impl CommentsListOnReceivable {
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
paginated!(CommentsListOnReceivable, CommentsListDto, items);

operation! {
    /// Chamada de `pay().contracts().list`.
    ContractsList -> ContractPageDto
}
impl ContractsList {
    /// Organização (ausente = todas do escopo)
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Assinatura
    #[inline]
    pub fn subscription_id(mut self, subscription_id: &str) -> Self {
        self.0.set_query("subscription_id", &subscription_id);
        self
    }

    /// Tamanho da página (1..200, default 50)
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
paginated!(ContractsList, ContractPageDto, items);

operation! {
    /// Chamada de `pay().cost_centers().list`.
    CostCentersList -> CostCentersListDto
}
impl CostCentersList {
    /// Filtro
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Tamanho da página (1..100, default 20)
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

    /// Inclui deletados (default true)
    #[inline]
    pub fn include_deleted(mut self, include_deleted: bool) -> Self {
        self.0.set_query("include_deleted", &include_deleted);
        self
    }
}
paginated!(CostCentersList, CostCentersListDto, items);

operation! {
    /// Chamada de `pay().cost_centers().tree`.
    CostCentersTree -> CostCenterTreeDto
}
impl CostCentersTree {
    /// Filtro
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Inclui deletados (default true)
    #[inline]
    pub fn include_deleted(mut self, include_deleted: bool) -> Self {
        self.0.set_query("include_deleted", &include_deleted);
        self
    }
}

operation! {
    /// Chamada de `pay().credit_policy().get`.
    CreditPolicyGet -> CreditPolicyLookupDto
}
impl CreditPolicyGet {
    /// Organização dona (ausente = escopo tenant)
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }
}

operation! {
    /// Chamada de `pay().dashboards().cash_cycle`.
    DashboardsCashCycle -> CashCycleDto
}
impl DashboardsCashCycle {
    /// Organização
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Escopo (`own` default, `subtree`)
    #[inline]
    pub fn org_scope(mut self, org_scope: PayOrgScope) -> Self {
        self.0.set_query("org_scope", &org_scope);
        self
    }

    /// Início da janela de baixa YYYY-MM-DD (default: to_date − 90 dias)
    #[inline]
    pub fn from_date(mut self, from_date: &str) -> Self {
        self.0.set_query("from_date", &from_date);
        self
    }

    /// Fim da janela de baixa, inclusivo, YYYY-MM-DD (default: hoje UTC)
    #[inline]
    pub fn to_date(mut self, to_date: &str) -> Self {
        self.0.set_query("to_date", &to_date);
        self
    }

    /// Moeda ISO 4217
    #[inline]
    pub fn currency(mut self, currency: &str) -> Self {
        self.0.set_query("currency", &currency);
        self
    }
}

operation! {
    /// Chamada de `pay().dashboards().cash_flow_forecast`.
    DashboardsCashFlowForecast -> CashFlowForecastDto
}
impl DashboardsCashFlowForecast {
    /// Organização
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Escopo (`own` default, `subtree`)
    #[inline]
    pub fn org_scope(mut self, org_scope: PayOrgScope) -> Self {
        self.0.set_query("org_scope", &org_scope);
        self
    }

    /// Moeda ISO 4217
    #[inline]
    pub fn currency(mut self, currency: &str) -> Self {
        self.0.set_query("currency", &currency);
        self
    }
}

operation! {
    /// Chamada de `pay().dashboards().cash_flow_realized`.
    DashboardsCashFlowRealized -> CashFlowRealizedDto
}
impl DashboardsCashFlowRealized {
    /// Organização
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Escopo (`own` default, `subtree`)
    #[inline]
    pub fn org_scope(mut self, org_scope: PayOrgScope) -> Self {
        self.0.set_query("org_scope", &org_scope);
        self
    }

    /// Moeda ISO 4217
    #[inline]
    pub fn currency(mut self, currency: &str) -> Self {
        self.0.set_query("currency", &currency);
        self
    }
}

operation! {
    /// Chamada de `pay().dashboards().dre_current`.
    DashboardsDreCurrent -> DreCurrentDto
}
impl DashboardsDreCurrent {
    /// Organização
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Escopo (`own` default, `subtree`)
    #[inline]
    pub fn org_scope(mut self, org_scope: PayOrgScope) -> Self {
        self.0.set_query("org_scope", &org_scope);
        self
    }

    /// Moeda ISO 4217
    #[inline]
    pub fn currency(mut self, currency: &str) -> Self {
        self.0.set_query("currency", &currency);
        self
    }

    /// Mês YYYY-MM (default: mês corrente UTC)
    #[inline]
    pub fn month(mut self, month: &str) -> Self {
        self.0.set_query("month", &month);
        self
    }
}

operation! {
    /// Chamada de `pay().dashboards().payables_aging`.
    DashboardsPayablesAging -> AgingReportDto
}
impl DashboardsPayablesAging {
    /// Organização
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Escopo (`own` default, `subtree`)
    #[inline]
    pub fn org_scope(mut self, org_scope: PayOrgScope) -> Self {
        self.0.set_query("org_scope", &org_scope);
        self
    }

    /// Data base YYYY-MM-DD (default: hoje UTC)
    #[inline]
    pub fn reference_date(mut self, reference_date: &str) -> Self {
        self.0.set_query("reference_date", &reference_date);
        self
    }

    /// Moeda ISO 4217
    #[inline]
    pub fn currency(mut self, currency: &str) -> Self {
        self.0.set_query("currency", &currency);
        self
    }
}

operation! {
    /// Chamada de `pay().dashboards().position`.
    DashboardsPosition -> FinancialPositionDto
}
impl DashboardsPosition {
    /// Parâmetro `organization_id`.
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Escopo (`own` default, `subtree`)
    #[inline]
    pub fn org_scope(mut self, org_scope: PayOrgScope) -> Self {
        self.0.set_query("org_scope", &org_scope);
        self
    }

    /// Moeda ISO 4217
    #[inline]
    pub fn currency(mut self, currency: &str) -> Self {
        self.0.set_query("currency", &currency);
        self
    }
}

operation! {
    /// Chamada de `pay().dashboards().receivables_aging`.
    DashboardsReceivablesAging -> AgingReportDto
}
impl DashboardsReceivablesAging {
    /// Organização
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Escopo (`own` default, `subtree`)
    #[inline]
    pub fn org_scope(mut self, org_scope: PayOrgScope) -> Self {
        self.0.set_query("org_scope", &org_scope);
        self
    }

    /// Data base YYYY-MM-DD (default: hoje UTC)
    #[inline]
    pub fn reference_date(mut self, reference_date: &str) -> Self {
        self.0.set_query("reference_date", &reference_date);
        self
    }

    /// Moeda ISO 4217
    #[inline]
    pub fn currency(mut self, currency: &str) -> Self {
        self.0.set_query("currency", &currency);
        self
    }
}

operation! {
    /// Chamada de `pay().debts().create`.
    DebtsCreate -> DebtContractDetailDto
}
impl DebtsCreate {
    /// Opcional, 1 a 128 caracteres ASCII visíveis, vale 30 dias. Repetir a criação com a mesma chave devolve o contrato já criado, sem gravar outra dívida
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `pay().debts().list`.
    DebtsList -> DebtContractPageDto
}
impl DebtsList {
    /// Inclui os cancelados
    #[inline]
    pub fn include_cancelled(mut self, include_cancelled: bool) -> Self {
        self.0.set_query("include_cancelled", &include_cancelled);
        self
    }

    /// Tamanho da página (1..200, default 50)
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
paginated!(DebtsList, DebtContractPageDto, items);

operation! {
    /// Chamada de `pay().debts().portfolio`.
    DebtsPortfolio -> DebtPortfolioDto
}
impl DebtsPortfolio {
    /// Moeda ISO 4217 (default BRL)
    #[inline]
    pub fn currency(mut self, currency: &str) -> Self {
        self.0.set_query("currency", &currency);
        self
    }

    /// Capital próprio (sem ele, sem WACC)
    #[inline]
    pub fn equity(mut self, equity: &str) -> Self {
        self.0.set_query("equity", &equity);
        self
    }

    /// Custo do capital próprio, % ao ano (obrigatório com equity)
    #[inline]
    pub fn cost_of_equity_percent(mut self, cost_of_equity_percent: &str) -> Self {
        self.0
            .set_query("cost_of_equity_percent", &cost_of_equity_percent);
        self
    }

    /// Alíquota que os juros abatem, % (default 0)
    #[inline]
    pub fn tax_rate_percent(mut self, tax_rate_percent: &str) -> Self {
        self.0.set_query("tax_rate_percent", &tax_rate_percent);
        self
    }
}

operation! {
    /// Chamada de `pay().financial_accounts().list`.
    FinancialAccountsList -> FinancialAccountsListDto
}
impl FinancialAccountsList {
    /// Filtro por pessoa
    #[inline]
    pub fn iam_person_id(mut self, iam_person_id: &str) -> Self {
        self.0.set_query("iam_person_id", &iam_person_id);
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
paginated!(FinancialAccountsList, FinancialAccountsListDto, items);

operation! {
    /// Chamada de `pay().financial_settings().delete_discount`.
    FinancialSettingsDeleteDiscount -> DeleteMethodDiscountDto
}
impl FinancialSettingsDeleteDiscount {
    /// Escopo
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }
}

operation! {
    /// Chamada de `pay().financial_settings().delete_pin`.
    FinancialSettingsDeletePin -> DeleteAcquirerPinDto
}
impl FinancialSettingsDeletePin {
    /// Escopo
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }
}

operation! {
    /// Chamada de `pay().financial_settings().get`.
    FinancialSettingsGet -> GetFinancialSettingsDto
}
impl FinancialSettingsGet {
    /// Escopo da consulta (ausente = tenant)
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }
}

operation! {
    /// Chamada de `pay().financial_settings().get_policy`.
    FinancialSettingsGetPolicy -> InstallmentPolicyViewDto
}
impl FinancialSettingsGetPolicy {
    /// Escopo (ausente = organização da sessão, ou tenant)
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }
}

operation! {
    /// Chamada de `pay().financial_settings().list_acquiring_options`.
    FinancialSettingsListAcquiringOptions -> ListAcquiringOptionsDto
}
impl FinancialSettingsListAcquiringOptions {
    /// ISO-4217 (default BRL)
    #[inline]
    pub fn currency(mut self, currency: &str) -> Self {
        self.0.set_query("currency", &currency);
        self
    }

    /// Escopo (ausente = tenant)
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }
}

operation! {
    /// Chamada de `pay().financial_settings().list_discounts`.
    FinancialSettingsListDiscounts -> MethodDiscountsDto
}
impl FinancialSettingsListDiscounts {
    /// Escopo (ausente = organização da sessão, ou tenant)
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }
}

operation! {
    /// Chamada de `pay().financial_settings().list_pins`.
    FinancialSettingsListPins -> AcquirerPinsDto
}
impl FinancialSettingsListPins {
    /// Escopo
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }
}

operation! {
    /// Chamada de `pay().financial_settings().quote`.
    FinancialSettingsQuote -> InstallmentQuoteDto
}
impl FinancialSettingsQuote {
    /// ISO-4217 (default BRL)
    #[inline]
    pub fn currency(mut self, currency: &str) -> Self {
        self.0.set_query("currency", &currency);
        self
    }

    /// Teto de parcelas da venda
    #[inline]
    pub fn max_installments(mut self, max_installments: i32) -> Self {
        self.0.set_query("max_installments", &max_installments);
        self
    }

    /// Escopo
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }
}

operation! {
    /// Chamada de `pay().fiscal_dispatch().list`.
    FiscalDispatchList -> FiscalDispatchSchedulesListDto
}
impl FiscalDispatchList {
    /// Filtro por organização
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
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
paginated!(FiscalDispatchList, FiscalDispatchSchedulesListDto, items);

operation! {
    /// Chamada de `pay().fiscal_periods().list`.
    FiscalPeriodsList -> FiscalPeriodsListDto
}
impl FiscalPeriodsList {
    /// Filtro por organização
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Filtro por ano
    #[inline]
    pub fn year(mut self, year: i32) -> Self {
        self.0.set_query("year", &year);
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
paginated!(FiscalPeriodsList, FiscalPeriodsListDto, items);

operation! {
    /// Chamada de `pay().fiscal_plans().list`.
    FiscalPlansList -> FiscalPlansListDto
}
impl FiscalPlansList {
    /// Filtro por organização
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Tamanho da página (clampado na API)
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
paginated!(FiscalPlansList, FiscalPlansListDto, items);

operation! {
    /// Chamada de `pay().fixed_assets().list`.
    FixedAssetsList -> FixedAssetListDto
}
impl FixedAssetsList {
    /// Organização
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Escopo (`own` default, `subtree`)
    #[inline]
    pub fn org_scope(mut self, org_scope: PayOrgScope) -> Self {
        self.0.set_query("org_scope", &org_scope);
        self
    }

    /// `active` ou `disposed`
    #[inline]
    pub fn status(mut self, status: PayFixedAssetStatus) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Tamanho da página (1..200, default 50)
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
paginated!(FixedAssetsList, FixedAssetListDto, items);

operation! {
    /// Chamada de `pay().holding().list`.
    HoldingList -> SocioPaymentsListDto
}
impl HoldingList {
    /// Filtro por organização
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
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
paginated!(HoldingList, SocioPaymentsListDto, items);

operation! {
    /// Chamada de `pay().ledger().list_operations`.
    LedgerListOperations -> OperationsListDto
}
impl LedgerListOperations {
    /// Filtro por organização (inclui operações de escopo tenant)
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Filtro por carteira (alguma perna)
    #[inline]
    pub fn wallet_id(mut self, wallet_id: &str) -> Self {
        self.0.set_query("wallet_id", &wallet_id);
        self
    }

    /// Filtro por pessoa (qualquer carteira dela)
    #[inline]
    pub fn iam_person_id(mut self, iam_person_id: &str) -> Self {
        self.0.set_query("iam_person_id", &iam_person_id);
        self
    }

    /// Filtro por adquirente/provider
    #[inline]
    pub fn provider_id(mut self, provider_id: &str) -> Self {
        self.0.set_query("provider_id", &provider_id);
        self
    }

    /// Filtro por tipo (deposit, payout, manual_entry, …)
    #[inline]
    pub fn operation_type(mut self, operation_type: PayOperationType) -> Self {
        self.0.set_query("operation_type", &operation_type);
        self
    }

    /// Data inicial inclusiva (YYYY-MM-DD ou RFC3339)
    #[inline]
    pub fn from_date(mut self, from_date: &str) -> Self {
        self.0.set_query("from_date", &from_date);
        self
    }

    /// Data final inclusiva (YYYY-MM-DD ou RFC3339)
    #[inline]
    pub fn to_date(mut self, to_date: &str) -> Self {
        self.0.set_query("to_date", &to_date);
        self
    }

    /// Tamanho da página (0 = default 20, teto 500)
    #[inline]
    pub fn page_size(mut self, page_size: i64) -> Self {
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
paginated!(LedgerListOperations, OperationsListDto, items);

operation! {
    /// Chamada de `pay().ledger().wallet_statement`.
    LedgerWalletStatement -> StatementResponseDto
}
impl LedgerWalletStatement {
    /// Tamanho da página (0 = default 20, teto 500)
    #[inline]
    pub fn page_size(mut self, page_size: i64) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Legado: alias de page_size, que vence quando os dois vêm. Sai na próxima mudança que quebra do módulo
    #[inline]
    pub fn limit(mut self, limit: i64) -> Self {
        self.0.set_query("limit", &limit);
        self
    }

    /// Cursor opaco da página anterior
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }

    /// Só lançamentos de cobrança com este método: pix, boleto, card ou crypto
    #[inline]
    pub fn method(mut self, method: PayAcquiringMethod) -> Self {
        self.0.set_query("method", &method);
        self
    }

    /// Só lançamentos de cobrança nesta modalidade: single (uma parcela) ou installments
    #[inline]
    pub fn modality(mut self, modality: PayChargeModality) -> Self {
        self.0.set_query("modality", &modality);
        self
    }
}
paginated!(LedgerWalletStatement, StatementResponseDto, items);

operation! {
    /// Chamada de `pay().party_terms().delete_one`.
    PartyTermsDeleteOne -> PartyTermsDeletedDto
}
impl PartyTermsDeleteOne {
    /// Organização (ausente = a da sessão)
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }
}

operation! {
    /// Chamada de `pay().party_terms().get_one`.
    PartyTermsGetOne -> PartyTermsViewDto
}
impl PartyTermsGetOne {
    /// Organização (ausente = a da sessão)
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Moeda da posição de crédito (default BRL)
    #[inline]
    pub fn currency(mut self, currency: &str) -> Self {
        self.0.set_query("currency", &currency);
        self
    }
}

operation! {
    /// Chamada de `pay().party_terms().list`.
    PartyTermsList -> PartyTermsListDto
}
impl PartyTermsList {
    /// Organização (ausente = a da sessão)
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Tamanho da página (1..200, default 50)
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
paginated!(PartyTermsList, PartyTermsListDto, items);

operation! {
    /// Chamada de `pay().payables().get_allocations`.
    PayablesGetAllocations -> AllocationsListDto
}
impl PayablesGetAllocations {
    /// Tamanho da página (1..200, default 50)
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
paginated!(PayablesGetAllocations, AllocationsListDto, items);

operation! {
    /// Chamada de `pay().payables().list`.
    PayablesList -> PayablesListDto
}
impl PayablesList {
    /// Filtro
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Filtro status
    #[inline]
    pub fn status(mut self, status: PayPayableStatus) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Tamanho da página (1..100, default 20)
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

    /// Filtro pela pessoa dona do título (Snowflake decimal)
    #[inline]
    pub fn iam_person_id(mut self, iam_person_id: &str) -> Self {
        self.0.set_query("iam_person_id", &iam_person_id);
        self
    }

    /// Filtro pela série de parcelas (Snowflake decimal)
    #[inline]
    pub fn installment_group_id(mut self, installment_group_id: &str) -> Self {
        self.0
            .set_query("installment_group_id", &installment_group_id);
        self
    }
}
paginated!(PayablesList, PayablesListDto, items);

operation! {
    /// Chamada de `pay().payables().list_attachments`.
    PayablesListAttachments -> AttachmentsListDto
}
impl PayablesListAttachments {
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
paginated!(PayablesListAttachments, AttachmentsListDto, items);

operation! {
    /// Chamada de `pay().payables().summary`.
    PayablesSummary -> TitleSummaryDto
}
impl PayablesSummary {
    /// Filtro
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Filtro pela pessoa dona do título (Snowflake decimal)
    #[inline]
    pub fn iam_person_id(mut self, iam_person_id: &str) -> Self {
        self.0.set_query("iam_person_id", &iam_person_id);
        self
    }
}

operation! {
    /// Chamada de `pay().payment_conditions().list`.
    PaymentConditionsList -> PaymentConditionsListDto
}
impl PaymentConditionsList {
    /// Filtro por organização
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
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
paginated!(PaymentConditionsList, PaymentConditionsListDto, items);

operation! {
    /// Chamada de `pay().profit_centers().list`.
    ProfitCentersList -> ProfitCenterPageDto
}
impl ProfitCentersList {
    /// Organização (ausente = a da sessão)
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// own (default) ou subtree
    #[inline]
    pub fn org_scope(mut self, org_scope: PayOrgScope) -> Self {
        self.0.set_query("org_scope", &org_scope);
        self
    }

    /// Inclui os apagados
    #[inline]
    pub fn include_deleted(mut self, include_deleted: bool) -> Self {
        self.0.set_query("include_deleted", &include_deleted);
        self
    }

    /// Tamanho da página (1..200, default 50)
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
paginated!(ProfitCentersList, ProfitCenterPageDto, items);

operation! {
    /// Chamada de `pay().profit_centers().result`.
    ProfitCentersResult -> ProfitCenterResultDto
}
impl ProfitCentersResult {
    /// Organização (ausente = a da sessão)
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// own (default) ou subtree
    #[inline]
    pub fn org_scope(mut self, org_scope: PayOrgScope) -> Self {
        self.0.set_query("org_scope", &org_scope);
        self
    }

    /// Moeda ISO 4217 (default BRL)
    #[inline]
    pub fn currency(mut self, currency: &str) -> Self {
        self.0.set_query("currency", &currency);
        self
    }
}

operation! {
    /// Chamada de `pay().profit_centers().tree`.
    ProfitCentersTree -> ProfitCenterTreeDto
}
impl ProfitCentersTree {
    /// Organização (ausente = a da sessão)
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// own (default) ou subtree
    #[inline]
    pub fn org_scope(mut self, org_scope: PayOrgScope) -> Self {
        self.0.set_query("org_scope", &org_scope);
        self
    }

    /// Inclui os apagados
    #[inline]
    pub fn include_deleted(mut self, include_deleted: bool) -> Self {
        self.0.set_query("include_deleted", &include_deleted);
        self
    }
}

operation! {
    /// Chamada de `pay().providers().list`.
    ProvidersList -> ProvidersListDto
}
impl ProvidersList {
    /// Inclui inativos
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
paginated!(ProvidersList, ProvidersListDto, items);

operation! {
    /// Chamada de `pay().providers().list_currencies`.
    ProvidersListCurrencies -> ProviderCurrenciesListDto
}
impl ProvidersListCurrencies {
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
paginated!(ProvidersListCurrencies, ProviderCurrenciesListDto, items);

operation! {
    /// Chamada de `pay().receivables().get_allocations`.
    ReceivablesGetAllocations -> AllocationsListDto
}
impl ReceivablesGetAllocations {
    /// Tamanho da página (1..200, default 50)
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
paginated!(ReceivablesGetAllocations, AllocationsListDto, items);

operation! {
    /// Chamada de `pay().receivables().list`.
    ReceivablesList -> ReceivablesListDto
}
impl ReceivablesList {
    /// Filtro
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Filtro por status
    #[inline]
    pub fn status(mut self, status: PayReceivableStatus) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Tamanho da página (1..100, default 20)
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

    /// Filtro pelo seu identificador de cliente final (casa exato)
    #[inline]
    pub fn external_client_id(mut self, external_client_id: &str) -> Self {
        self.0.set_query("external_client_id", &external_client_id);
        self
    }

    /// Filtro pela pessoa dona do título (Snowflake decimal)
    #[inline]
    pub fn iam_person_id(mut self, iam_person_id: &str) -> Self {
        self.0.set_query("iam_person_id", &iam_person_id);
        self
    }

    /// Filtro pela série de parcelas (Snowflake decimal)
    #[inline]
    pub fn installment_group_id(mut self, installment_group_id: &str) -> Self {
        self.0
            .set_query("installment_group_id", &installment_group_id);
        self
    }
}
paginated!(ReceivablesList, ReceivablesListDto, items);

operation! {
    /// Chamada de `pay().receivables().list_attachments`.
    ReceivablesListAttachments -> AttachmentsListDto
}
impl ReceivablesListAttachments {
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
paginated!(ReceivablesListAttachments, AttachmentsListDto, items);

operation! {
    /// Chamada de `pay().receivables().summary`.
    ReceivablesSummary -> TitleSummaryDto
}
impl ReceivablesSummary {
    /// Filtro
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Filtro pelo seu identificador de cliente final (casa exato)
    #[inline]
    pub fn external_client_id(mut self, external_client_id: &str) -> Self {
        self.0.set_query("external_client_id", &external_client_id);
        self
    }

    /// Filtro pela pessoa dona do título (Snowflake decimal)
    #[inline]
    pub fn iam_person_id(mut self, iam_person_id: &str) -> Self {
        self.0.set_query("iam_person_id", &iam_person_id);
        self
    }
}

operation! {
    /// Chamada de `pay().reconciliation().dashboard`.
    ReconciliationDashboard -> ReconciliationDashboardDto
}
impl ReconciliationDashboard {
    /// Conta bancária
    #[inline]
    pub fn bank_account_id(mut self, bank_account_id: &str) -> Self {
        self.0.set_query("bank_account_id", &bank_account_id);
        self
    }

    /// Data inicial
    #[inline]
    pub fn from_date(mut self, from_date: &str) -> Self {
        self.0.set_query("from_date", &from_date);
        self
    }

    /// Data final
    #[inline]
    pub fn to_date(mut self, to_date: &str) -> Self {
        self.0.set_query("to_date", &to_date);
        self
    }
}

operation! {
    /// Chamada de `pay().reconciliation().list`.
    ReconciliationList -> ReconciliationsListDto
}
impl ReconciliationList {
    /// Filtro por status
    #[inline]
    pub fn status(mut self, status: PayReconciliationStatus) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Tamanho da página (1..100, default 20)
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
paginated!(ReconciliationList, ReconciliationsListDto, items);

operation! {
    /// Chamada de `pay().reconciliation().list_lines`.
    ReconciliationListLines -> StatementLinesListDto
}
impl ReconciliationListLines {
    /// Conta bancária
    #[inline]
    pub fn bank_account_id(mut self, bank_account_id: &str) -> Self {
        self.0.set_query("bank_account_id", &bank_account_id);
        self
    }

    /// Data inicial YYYY-MM-DD
    #[inline]
    pub fn from_date(mut self, from_date: &str) -> Self {
        self.0.set_query("from_date", &from_date);
        self
    }

    /// Data final YYYY-MM-DD
    #[inline]
    pub fn to_date(mut self, to_date: &str) -> Self {
        self.0.set_query("to_date", &to_date);
        self
    }

    /// Tamanho da página (1..100, default 20)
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
paginated!(ReconciliationListLines, StatementLinesListDto, items);

operation! {
    /// Chamada de `pay().recorrencia().get_subscription`.
    RecorrenciaGetSubscription -> SubscriptionDto
}
impl RecorrenciaGetSubscription {
    /// Organização dona (vazio = tenant)
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }
}

operation! {
    /// Chamada de `pay().recorrencia().list_plans`.
    RecorrenciaListPlans -> RecurrencePlansListDto
}
impl RecorrenciaListPlans {
    /// Organização dona (vazio = tenant)
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Filtro: active | archived
    #[inline]
    pub fn status(mut self, status: PayPlanStatus) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Itens por página
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor da página seguinte
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(RecorrenciaListPlans, RecurrencePlansListDto, items);

operation! {
    /// Chamada de `pay().recorrencia().list_subscription_cycles`.
    RecorrenciaListSubscriptionCycles -> SubscriptionCyclesListDto
}
impl RecorrenciaListSubscriptionCycles {
    /// Organização dona (vazio = tenant)
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Itens por página
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor da página seguinte
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(
    RecorrenciaListSubscriptionCycles,
    SubscriptionCyclesListDto,
    items
);

operation! {
    /// Chamada de `pay().recorrencia().list_subscriptions`.
    RecorrenciaListSubscriptions -> SubscriptionsListDto
}
impl RecorrenciaListSubscriptions {
    /// Organização dona (vazio = tenant)
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Filtro por plano
    #[inline]
    pub fn plan_id(mut self, plan_id: &str) -> Self {
        self.0.set_query("plan_id", &plan_id);
        self
    }

    /// Filtro: active | paused | canceled | past_due
    #[inline]
    pub fn status(mut self, status: PaySubscriptionStatus) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Itens por página
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor da página seguinte
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }

    /// Filtro pela pessoa assinante (Snowflake decimal)
    #[inline]
    pub fn iam_person_id(mut self, iam_person_id: &str) -> Self {
        self.0.set_query("iam_person_id", &iam_person_id);
        self
    }
}
paginated!(RecorrenciaListSubscriptions, SubscriptionsListDto, items);

operation! {
    /// Chamada de `pay().role_payment_limits().delete_one`.
    RolePaymentLimitsDeleteOne -> DeleteRolePaymentLimitResultDto
}
impl RolePaymentLimitsDeleteOne {
    /// Organização dona (ausente = escopo tenant)
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }
}

operation! {
    /// Chamada de `pay().role_payment_limits().list`.
    RolePaymentLimitsList -> RolePaymentLimitsListDto
}
impl RolePaymentLimitsList {
    /// Filtro por organização (ausente = escopo tenant)
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Tamanho da página (1..100, default 20)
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
paginated!(RolePaymentLimitsList, RolePaymentLimitsListDto, items);

operation! {
    /// Chamada de `pay().tax_calendar().delete_rule`.
    TaxCalendarDeleteRule -> TaxObligationRuleDeletedDto
}
impl TaxCalendarDeleteRule {
    /// Organização (ausente = a da sessão)
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }
}

operation! {
    /// Chamada de `pay().tax_calendar().get_one`.
    TaxCalendarGetOne -> TaxObligationDto
}
impl TaxCalendarGetOne {
    /// Organização (ausente = a da sessão)
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }
}

operation! {
    /// Chamada de `pay().tax_calendar().list`.
    TaxCalendarList -> TaxObligationPageDto
}
impl TaxCalendarList {
    /// Organização (ausente = a da sessão)
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// all (default), open, overdue, paid ou dismissed
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Tamanho da página (1..200, default 50)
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
paginated!(TaxCalendarList, TaxObligationPageDto, items);

operation! {
    /// Chamada de `pay().tax_calendar().list_rules`.
    TaxCalendarListRules -> TaxObligationRulesDto
}
impl TaxCalendarListRules {
    /// Organização (ausente = a da sessão)
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }
}

operation! {
    /// Chamada de `pay().tax_rates().list`.
    TaxRatesList -> TaxRatesListDto
}
impl TaxRatesList {
    /// Filtro por organização
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Tamanho da página (1..100, padrão da API)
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

    /// Filtro por modalidade
    #[inline]
    pub fn modality(mut self, modality: PayTaxModality) -> Self {
        self.0.set_query("modality", &modality);
        self
    }

    /// Filtro por imposto
    #[inline]
    pub fn tax_kind(mut self, tax_kind: PayTaxKind) -> Self {
        self.0.set_query("tax_kind", &tax_kind);
        self
    }
}
paginated!(TaxRatesList, TaxRatesListDto, items);

operation! {
    /// Chamada de `pay().tax_rates().simples_watch`.
    TaxRatesSimplesWatch -> SimplesWatchDto
}
impl TaxRatesSimplesWatch {
    /// Organização (vazio: a da sessão)
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Anexo (i..v) para incluir a alíquota efetiva
    #[inline]
    pub fn anexo(mut self, anexo: PaySimplesAnexo) -> Self {
        self.0.set_query("anexo", &anexo);
        self
    }
}

operation! {
    /// Chamada de `pay().wallets().list`.
    WalletsList -> WalletsListDto
}
impl WalletsList {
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
paginated!(WalletsList, WalletsListDto, items);
