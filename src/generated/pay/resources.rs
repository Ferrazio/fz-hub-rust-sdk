//! Rotas do módulo `pay`.
// Gerado por scripts/generate.ts. Não edite.

use super::ops;
use super::{
    AccountSessionDto, AccountingDreClassListDto, AccountingSetDreClassBody, AccountsPayableDto,
    AccountsReceivableDto, AcquirerPinDto, AcquiringPublicKeyDto, AllocationsListDto,
    AnticipateReceivableBody, ApplyChargesBody, ApprovalFlowDto, ApprovalInstanceDto,
    AttachFileBody, AttachmentDto, BankAccountDto, BankReconciliationDto, BudgetComparisonDto,
    BudgetCreateBody, BudgetDeletedDto, BudgetDetailDto, BudgetDto, BudgetLinesBody,
    BudgetUpdateBody, BusinessUnitDto, CancelPayableSeriesBody, CancelReceivableSeriesBody,
    CaptureChargeBody, CardIntentDto, CardIntentOutcomeDto, CategoryDto,
    ChangeSubscriptionPlanBody, ChargeDto, ChargeInstructionDto, ChargeReceivableDto,
    ChargeSubscriptionCycleBody, ChargeSubscriptionCycleDto, ChargeTermsTemplateDto,
    ChartAccountDto, CheckoutCardKeyDto, CloseFiscalPeriodRangeBody, ClosePortalSessionBody,
    ClosedPortalSessionDto, CnpjInfoDto, CompleteCardIntentBody, ConfirmPortalAccessBody,
    ConfirmPortalContactBody, ContractCreateBody, ContractDetailDto, ContractItemCreateBody,
    ContractItemDto, ContractItemUpdateBody, ContractReadjustApplyBody, ContractReadjustPreviewDto,
    ContractReadjustResultDto, ContractUpdateBody, CostCenterDto, CreateApprovalFlowBody,
    CreateBankAccountBody, CreateBusinessUnitBody, CreateCardIntentBody, CreateCategoryBody,
    CreateChargeBody, CreateChargeTermsTemplateBody, CreateChartAccountBody, CreateCommentBody,
    CreateCostCenterBody, CreateFinancialAccountBody, CreateFiscalDispatchScheduleBody,
    CreateFiscalPlanBody, CreatePayableBody, CreatePayableInstallmentBody,
    CreatePaymentConditionBody, CreatePaymentLinkBody, CreatePaymentLinkResponseDto,
    CreatePixMandateBody, CreateReceivableBody, CreateReceivableInstallmentBody,
    CreateReceivableSeriesBody, CreateRecurrencePlanBody, CreateSeriesBody, CreateSocioPaymentBody,
    CreateTaxRateBody, CreateWalletBody, CreatedChargeDto, CreditPolicyDto, DebtContractDetailDto,
    DebtCreateBody, DebtGenerateBody, DebtPayablesGeneratedDto, DebtScheduleDto, DebtSimulateBody,
    DecideBody, DeleteApprovalFlowResultDto, DeleteBankAccountResultDto,
    DeleteBusinessUnitResultDto, DeleteCategoryResultDto, DeleteChargeTermsTemplateResultDto,
    DeleteFiscalDispatchScheduleResultDto, DeleteFiscalPlanResultDto,
    DeletePaymentConditionResultDto, DeleteSocioPaymentResultDto, DeleteTaxRateResultDto,
    FinancialAccountDto, FinancialOperationDto, FinancialSettingsDto, FiscalDispatchScheduleDto,
    FiscalPeriodBody, FiscalPeriodDto, FiscalPlanDto, FixedAssetCreateBody, FixedAssetDeletedDto,
    FixedAssetDetailDto, FixedAssetDisposeBody, FixedAssetDisposeDto, FixedAssetRunBody,
    FixedAssetRunDto, FixedAssetUpdateBody, FullOperationDto, HolderAccountDto,
    ImportStatementBody, ImportStatementFileBody, ImportStatementResultDto, IndexRateListDto,
    IndexRatesBody, InstallmentPlanPayableResponseDto, InstallmentPlanReceivableResponseDto,
    InstallmentPolicyViewDto, InstallmentQuoteDto, InterestFineBody, IssueSandboxCardTokenBody,
    MatchReconciliationBody, MeasurementCreateBody, MeasurementDto, MeasurementListDto,
    MeasurementUpdateBody, MethodDiscountsDto, MigrateRecipientBody, PartyTermsBody,
    PartyTermsViewDto, PayAcquiringMethod, PayChargeModality, PayContractPriceIndex,
    PayDebtTermInput, PayPinMethod, PayPublicLinkBody, PaySeriesCanceledDto, PaySeriesUpdatedDto,
    PaySimplesAnexo, PaymentConditionDto, PayoutDto, PixAutomaticOfferDto, PixMandateDto,
    PlanScheduleSimulationDto, PortalAccessBody, PortalAccessChallengeDto, PortalAccountDto,
    PortalCancellationBody, PortalContactChallengeDto, PortalContactChangeBody, PortalNewCardBody,
    PortalNewCardDto, PortalPersonDto, PortalProfileBody, PortalSessionDto, PortalSettingsBody,
    PortalSettingsDto, PortalSubscriptionDto, PortalSubscriptionPaymentMethodBody,
    PortalSubscriptionRemindersBody, PortalTicketBody, PortalTicketDto, PostOperationBody,
    PowChallengeDto, PreviewInstallmentBody, PreviewInstallmentResponseDto, ProfitCenterAssignBody,
    ProfitCenterAssignmentDto, ProfitCenterCreateBody, ProfitCenterDeletedDto, ProfitCenterDto,
    ProfitCenterLinksDto, ProfitCenterUpdateBody, PublicCardIntentDto, PublicPaymentLinkDto,
    ReceivablesReleaseDto, RecipientDto, RecipientKycLinkDto, RecipientMigrationDto,
    ReconciliationSuggestionsDto, RecurrencePlanDto, RefundReceivableBody,
    RegisterPixKeyRecipientBody, RegisterRecipientBody, ReopenFiscalPeriodBody,
    RequestCancellationBody, RequestPayoutBody, ResolveApprovalFlowBody,
    ResolveApprovalFlowResultDto, ResolveFlowApproversResultDto, ReverseOperationBody,
    RevokePaymentLinkBody, RolePaymentLimitDto, SandboxAmountsDto, SandboxCardTokenDto,
    SandboxCatalogDto, SaveCardBody, SaveCardResponseDto, SavedCardActionBody, SavedCardDto,
    SeedDefaultChartBody, SeedDefaultChartResultDto, SetAcquirerPinBody, SetAllocationsBody,
    SetChargeInstructionBody, SetCreditPolicyBody, SetFinancialSettingsBody,
    SetInstallmentPolicyBody, SetMethodDiscountBody, SetPlanRemindersBody, SetRolePaymentLimitBody,
    SetSplitProfileActiveBody, SetSubscriptionPaymentMethodBody, SetSubscriptionRemindersBody,
    SetSubscriptionStatusBody, SettlePayableBody, SettleReceivableBody, SheetImportBody,
    SheetImportReportDto, SimplesHybridSimulationDto, SimplesRateDto, SimulateOutcomeRequest,
    SimulatePlanScheduleBody, SimulateSimplesHybridBody, SocioPaymentDto, SplitProfileDto,
    SplitProfileInputBody, SplitProfileVersionsDto, StatementFileImportDto, SubmitBody,
    SubmitHolderAccountBody, SubscribeBody, SubscriptionDto, SystemTotalsDto, TaxObligationDto,
    TaxObligationRuleBody, TaxObligationRuleViewDto, TaxObligationUpdateBody, TaxRateDto,
    TitleCommentDto, UpdateApprovalFlowBody, UpdateBankAccountBody, UpdateBusinessUnitBody,
    UpdateCategoryBody, UpdateChargeTermsTemplateBody, UpdateChartAccountBody, UpdateCommentBody,
    UpdateCostCenterBody, UpdateFinancialAccountBody, UpdatePayableBody,
    UpdatePaymentConditionBody, UpdateReceivableBody, UpdateReceivableSeriesBody, UpdateSeriesBody,
    UpdateTaxRateBody, UploadHolderDocumentBody, WalletBalanceDto, WalletDto,
    WalletsInternalListDto,
};
use crate::{Call, Ferrazio};
use reqwest::Method;

/// Rotas de `pay`. Acesso: `fz.pay()`.
#[derive(Debug, Clone)]
pub struct Pay(pub(crate) Ferrazio);

impl Pay {
    /// Rotas de `pay.accounting`.
    pub fn accounting(&self) -> Accounting {
        Accounting(self.0.clone())
    }

    /// Rotas de `pay.acquiring`.
    pub fn acquiring(&self) -> Acquiring {
        Acquiring(self.0.clone())
    }

    /// Rotas de `pay.approval_flows`.
    pub fn approval_flows(&self) -> ApprovalFlows {
        ApprovalFlows(self.0.clone())
    }

    /// Rotas de `pay.approval_instances`.
    pub fn approval_instances(&self) -> ApprovalInstances {
        ApprovalInstances(self.0.clone())
    }

    /// Rotas de `pay.bank_accounts`.
    pub fn bank_accounts(&self) -> BankAccounts {
        BankAccounts(self.0.clone())
    }

    /// Rotas de `pay.budgets`.
    pub fn budgets(&self) -> Budgets {
        Budgets(self.0.clone())
    }

    /// Rotas de `pay.business_units`.
    pub fn business_units(&self) -> BusinessUnits {
        BusinessUnits(self.0.clone())
    }

    /// Rotas de `pay.categories`.
    pub fn categories(&self) -> Categories {
        Categories(self.0.clone())
    }

    /// Rotas de `pay.charge_instructions`.
    pub fn charge_instructions(&self) -> ChargeInstructions {
        ChargeInstructions(self.0.clone())
    }

    /// Rotas de `pay.charge_terms_templates`.
    pub fn charge_terms_templates(&self) -> ChargeTermsTemplates {
        ChargeTermsTemplates(self.0.clone())
    }

    /// Rotas de `pay.chart_of_accounts`.
    pub fn chart_of_accounts(&self) -> ChartOfAccounts {
        ChartOfAccounts(self.0.clone())
    }

    /// Rotas de `pay.comments`.
    pub fn comments(&self) -> Comments {
        Comments(self.0.clone())
    }

    /// Rotas de `pay.contracts`.
    pub fn contracts(&self) -> Contracts {
        Contracts(self.0.clone())
    }

    /// Rotas de `pay.cost_centers`.
    pub fn cost_centers(&self) -> CostCenters {
        CostCenters(self.0.clone())
    }

    /// Rotas de `pay.credit_policy`.
    pub fn credit_policy(&self) -> CreditPolicy {
        CreditPolicy(self.0.clone())
    }

    /// Rotas de `pay.dashboards`.
    pub fn dashboards(&self) -> Dashboards {
        Dashboards(self.0.clone())
    }

    /// Rotas de `pay.debts`.
    pub fn debts(&self) -> Debts {
        Debts(self.0.clone())
    }

    /// Rotas de `pay.financial_accounts`.
    pub fn financial_accounts(&self) -> FinancialAccounts {
        FinancialAccounts(self.0.clone())
    }

    /// Rotas de `pay.financial_settings`.
    pub fn financial_settings(&self) -> FinancialSettings {
        FinancialSettings(self.0.clone())
    }

    /// Rotas de `pay.fiscal_dispatch`.
    pub fn fiscal_dispatch(&self) -> FiscalDispatch {
        FiscalDispatch(self.0.clone())
    }

    /// Rotas de `pay.fiscal_periods`.
    pub fn fiscal_periods(&self) -> FiscalPeriods {
        FiscalPeriods(self.0.clone())
    }

    /// Rotas de `pay.fiscal_plans`.
    pub fn fiscal_plans(&self) -> FiscalPlans {
        FiscalPlans(self.0.clone())
    }

    /// Rotas de `pay.fixed_assets`.
    pub fn fixed_assets(&self) -> FixedAssets {
        FixedAssets(self.0.clone())
    }

    /// Rotas de `pay.holding`.
    pub fn holding(&self) -> Holding {
        Holding(self.0.clone())
    }

    /// Rotas de `pay.ledger`.
    pub fn ledger(&self) -> Ledger {
        Ledger(self.0.clone())
    }

    /// Rotas de `pay.party_terms`.
    pub fn party_terms(&self) -> PartyTerms {
        PartyTerms(self.0.clone())
    }

    /// Rotas de `pay.payables`.
    pub fn payables(&self) -> Payables {
        Payables(self.0.clone())
    }

    /// Rotas de `pay.payment_conditions`.
    pub fn payment_conditions(&self) -> PaymentConditions {
        PaymentConditions(self.0.clone())
    }

    /// Rotas de `pay.portal`.
    pub fn portal(&self) -> Portal {
        Portal(self.0.clone())
    }

    /// Rotas de `pay.profit_centers`.
    pub fn profit_centers(&self) -> ProfitCenters {
        ProfitCenters(self.0.clone())
    }

    /// Rotas de `pay.providers`.
    pub fn providers(&self) -> Providers {
        Providers(self.0.clone())
    }

    /// Rotas de `pay.receivables`.
    pub fn receivables(&self) -> Receivables {
        Receivables(self.0.clone())
    }

    /// Rotas de `pay.reconciliation`.
    pub fn reconciliation(&self) -> Reconciliation {
        Reconciliation(self.0.clone())
    }

    /// Rotas de `pay.recorrencia`.
    pub fn recorrencia(&self) -> Recorrencia {
        Recorrencia(self.0.clone())
    }

    /// Rotas de `pay.role_payment_limits`.
    pub fn role_payment_limits(&self) -> RolePaymentLimits {
        RolePaymentLimits(self.0.clone())
    }

    /// Rotas de `pay.tax_calendar`.
    pub fn tax_calendar(&self) -> TaxCalendar {
        TaxCalendar(self.0.clone())
    }

    /// Rotas de `pay.tax_rates`.
    pub fn tax_rates(&self) -> TaxRates {
        TaxRates(self.0.clone())
    }

    /// Rotas de `pay.wallets`.
    pub fn wallets(&self) -> Wallets {
        Wallets(self.0.clone())
    }
}

/// Rotas de `pay.accounting`. Acesso: `fz.pay().accounting()`.
#[derive(Debug, Clone)]
pub struct Accounting(pub(crate) Ferrazio);

impl Accounting {
    /// Balanço patrimonial numa data.
    ///
    /// Ativo, passivo e patrimônio líquido pelo saldo das contas na data.
    ///
    /// Rota: `GET /v1/pay/accounting/balance-sheet`
    #[inline]
    pub fn balance_sheet(&self) -> ops::AccountingBalanceSheet {
        ops::AccountingBalanceSheet(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/accounting/balance-sheet",
            &[],
        ))
    }

    /// DRE gerencial com EBITDA de até 12 meses.
    ///
    /// Agrupa o razão pela classe da DRE de cada conta, mês a mês, até o EBITDA e o
    /// resultado.
    ///
    /// Rota: `GET /v1/pay/accounting/income-statement`
    #[inline]
    pub fn income_statement(
        &self,
        from_month: &str,
        to_month: &str,
    ) -> ops::AccountingIncomeStatement {
        let mut call = Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/accounting/income-statement",
            &[],
        );
        call.set_query("from_month", &from_month);
        call.set_query("to_month", &to_month);
        ops::AccountingIncomeStatement(call)
    }

    /// Plano de contas com a classe da DRE gravada e a efetiva de cada conta.
    ///
    /// A classe efetiva é a gravada ou, sem ela, a sugerida para a conta.
    ///
    /// Rota: `GET /v1/pay/accounting/dre-classes`
    #[inline]
    pub fn list_dre_classes(&self) -> Call<AccountingDreClassListDto> {
        Call::json(&self.0, Method::GET, "/v1/pay/accounting/dre-classes", &[])
    }

    /// Grava ou limpa a classe da DRE de uma conta; devolve o plano como ficou.
    ///
    /// Sem classe, a conta volta para a sugerida.
    ///
    /// - `account_id`: Conta contábil
    ///
    /// Rota: `PUT /v1/pay/accounting/dre-classes/{account_id}`
    #[inline]
    pub fn set_dre_class(
        &self,
        account_id: &str,
        body: &AccountingSetDreClassBody,
    ) -> Call<AccountingDreClassListDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/pay/accounting/dre-classes/{account_id}",
            &[&account_id],
        );
        call.set_json(body);
        call
    }

    /// Capital de giro com a NCG por finalidade, estoque e operação.
    ///
    /// Junta a DRE da janela com o PMR e o PMP dos títulos baixados nela.
    ///
    /// Rota: `GET /v1/pay/accounting/working-capital`
    #[inline]
    pub fn working_capital(
        &self,
        from_month: &str,
        to_month: &str,
    ) -> ops::AccountingWorkingCapital {
        let mut call = Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/accounting/working-capital",
            &[],
        );
        call.set_query("from_month", &from_month);
        call.set_query("to_month", &to_month);
        ops::AccountingWorkingCapital(call)
    }
}

/// Rotas de `pay.acquiring`. Acesso: `fz.pay().acquiring()`.
#[derive(Debug, Clone)]
pub struct Acquiring(pub(crate) Ferrazio);

impl Acquiring {
    /// Abre a sessão de **componentes embarcados** da sub-conta.
    ///
    /// Devolve o `client_secret` com que o front monta onboarding, pagamentos,
    /// contestações, banner de notificações e gerenciamento de conta - os cinco que
    /// a Managed Risk exige quando o lojista não tem Dashboard da Stripe.
    ///
    /// ⚠️ **A resposta é credencial, não dado de tela.** O segredo delega acesso
    /// àquela conta conectada pelo browser de quem o receber; a chave secreta do
    /// operador e o objeto de conta cru **nunca** saem daqui. Por isso a rota exige
    /// permissão própria (`pay.acquiring.recipient.session`) e o `pay` resolve a
    /// sub-conta **dentro do tenant** - id de outro tenant responde `404`.
    ///
    /// - `id`: Snowflake decimal da sub-conta
    ///
    /// Rota: `POST /v1/pay/recipients/{id}/account-session`
    #[inline]
    pub fn account_session(&self, id: &str) -> Call<AccountSessionDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/recipients/{id}/account-session",
            &[&id],
        )
    }

    /// Mostra onde está o dinheiro do lojista, por adquirente.
    ///
    /// O líquido que cada adquirente ainda vai repassar, a próxima liberação e a
    /// agenda dos próximos dias.
    ///
    /// Rota: `GET /v1/pay/acquirer-receivables`
    #[inline]
    pub fn acquirer_receivables(&self) -> ops::AcquiringAcquirerReceivables {
        ops::AcquiringAcquirerReceivables(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/acquirer-receivables",
            &[],
        ))
    }

    /// Tabela `centavos → desfecho` dos métodos assíncronos.
    ///
    /// Boleto e PIX não têm CVV, então o cenário sai dos centavos do valor: uma
    /// cobrança de `R$ 10,01` pede indisponibilidade do adquirente, e uma de
    /// `R$ 10,02` pede recusa de registro. Fora da tabela, o documento nasce
    /// normalmente.
    ///
    /// ⚠️ Isto vale **somente** onde há sandbox: em produção a rota não existe, e
    /// os centavos de um valor voltam a ser só um valor.
    ///
    /// Rota: `GET /v1/pay/sandbox/amounts`
    #[inline]
    pub fn amounts(&self) -> Call<SandboxAmountsDto> {
        Call::json(&self.0, Method::GET, "/v1/pay/sandbox/amounts", &[])
    }

    /// Antecipa uma parcela do cronograma de recebíveis de cartão: recebe o dinheiro
    /// no próximo dia útil em vez de esperar o prazo do adquirente.
    ///
    /// O adiantamento é feito por um parceiro financeiro do adquirente, que cobra
    /// uma tarifa por ele. A tarifa vem no corpo porque é o parceiro quem a informa
    /// no momento do pedido: ela muda por conta, por prazo e por parceiro.
    ///
    /// O prazo do adquirente **não é apagado**: a parcela passa a ter os dois, e a
    /// diferença entre eles é quantos dias foram comprados. Antecipar é
    /// irreversível e a tarifa não volta em estorno nem em chargeback.
    ///
    /// Nem todo adquirente antecipa. Quando o da cobrança não antecipa, o pedido é
    /// recusado citando o provedor, antes de qualquer coisa ser gravada.
    ///
    /// - `id`: Snowflake decimal da PARCELA do cronograma (não do título)
    ///
    /// Rota: `POST /v1/pay/card-receivables/{id}/anticipate`
    #[inline]
    pub fn anticipate_receivable(
        &self,
        id: &str,
        body: &AnticipateReceivableBody,
    ) -> Call<ChargeReceivableDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/card-receivables/{id}/anticipate",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Versiona um perfil: cria uma nova versão imutável (vN+1) e a torna ativa.
    ///
    /// Cria uma versão nova do perfil e a torna ativa; as versões anteriores são
    /// desativadas na mesma operação. Versão existente nunca é reescrita.
    ///
    /// O escopo segue o da versão anterior: a organização é sempre a da primeira
    /// versão, e `method` ausente herda o método da versão anterior. Alargar um
    /// perfil de um método para "qualquer método" é criar um perfil novo.
    ///
    /// A imutabilidade é o que sustenta a auditoria do dinheiro: a cobrança guarda a
    /// versão que usou, então mudar a regra hoje não reescreve como o valor foi
    /// dividido ontem.
    ///
    /// - `id`: Perfil
    ///
    /// Rota: `POST /v1/pay/split-profiles/{id}/versions`
    #[inline]
    pub fn bump(&self, id: &str, body: &SplitProfileInputBody) -> Call<SplitProfileDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/split-profiles/{id}/versions",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// O pagador desistiu na página. **Sem sessão.**
    ///
    /// O intent fica `canceled` e o desfecho traz a `redirect_url` de volta ao app.
    ///
    /// - `token`: Token opaco do intent
    ///
    /// Rota: `POST /v1/pay/public/card-intents/{token}/cancel` (pública)
    #[inline]
    pub fn cancel_card_intent_public(&self, token: &str) -> Call<CardIntentOutcomeDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/public/card-intents/{token}/cancel",
            &[&token],
        )
        .public()
    }

    /// Cancela a autorização de Pix Automático.
    ///
    /// Cancela no adquirente e aqui; as próximas parcelas param. Cancelar de novo
    /// devolve a autorização como ficou.
    ///
    /// - `id`: Autorização
    ///
    /// Rota: `POST /v1/pay/pix-automatic/mandates/{id}/cancel`
    #[inline]
    pub fn cancel_pix_mandate(&self, id: &str) -> Call<PixMandateDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/pix-automatic/mandates/{id}/cancel",
            &[&id],
        )
    }

    /// Captura (total ou parcial) uma cobrança de cartão **pré-autorizada**.
    ///
    /// Captura uma pré-autorização de cartão, no valor total ou em parte.
    ///
    /// Captura parcial libera o restante: o que não foi capturado deixa de estar
    /// reservado no limite do portador. Só vale para cobrança autorizada e ainda não
    /// capturada.
    ///
    /// - `id`: Snowflake decimal da cobrança
    ///
    /// Rota: `POST /v1/pay/charges/{id}/capture`
    #[inline]
    pub fn capture(&self, id: &str, body: &CaptureChargeBody) -> Call<ChargeDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/charges/{id}/capture",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// A chave com que a página tokeniza o cartão. **Sem sessão.**
    ///
    /// É a chave pública do adquirente que atende o intent.
    ///
    /// - `token`: Token opaco do intent
    ///
    /// Rota: `GET /v1/pay/public/card-intents/{token}/card-key` (pública)
    #[inline]
    pub fn card_intent_card_key_public(&self, token: &str) -> Call<AcquiringPublicKeyDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/public/card-intents/{token}/card-key",
            &[&token],
        )
        .public()
    }

    /// A chave com que o navegador tokeniza o cartão. **Sem sessão**.
    ///
    /// Publicável por definição; o que ela não pode é responder para link que não
    /// oferece cartão ou que já morreu. As parcelas vão junto porque o adquirente
    /// do à vista pode não ser o do parcelado.
    ///
    /// - `token`: Token opaco do link
    ///
    /// Rota: `GET /v1/pay/public/links/{token}/card-key` (pública)
    #[inline]
    pub fn card_key_public(&self, token: &str) -> ops::AcquiringCardKeyPublic {
        ops::AcquiringCardKeyPublic(
            Call::json(
                &self.0,
                Method::GET,
                "/v1/pay/public/links/{token}/card-key",
                &[&token],
            )
            .public(),
        )
    }

    /// Chave PÚBLICA do PSP roteado - o navegador tokeniza o cartão direto no PSP
    /// com ela; o PAN nunca passa pelo Ferrazio (PCI).
    ///
    /// Devolve a chave **pública** do adquirente que está roteado para cartão.
    ///
    /// O navegador tokeniza o cartão direto no adquirente com ela: o número do cartão
    /// nunca passa pelo Ferrazio, que é o que mantém o sistema fora do escopo mais caro
    /// de PCI. A chave é do dono da credencial daquele adquirente, e a rota pergunta ao
    /// adapter de quem ela é em vez de presumir. Adquirente sem chave configurada
    /// responde ausência, nunca uma chave vazia.
    ///
    /// Rota: `GET /v1/pay/acquiring/card-public-key`
    #[inline]
    pub fn card_public_key(&self) -> ops::AcquiringCardPublicKey {
        ops::AcquiringCardPublicKey(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/acquiring/card-public-key",
            &[],
        ))
    }

    /// Catálogo de cartões de teste e a tabela de cenários.
    ///
    /// É a documentação do sandbox devolvida pela própria API. Tabela de teste que
    /// vive só num arquivo de documentação envelhece em silêncio, e uma tabela
    /// errada é pior que tabela nenhuma: quem integra confia nela e conclui que a
    /// integração está certa quando não está.
    ///
    /// Rota: `GET /v1/pay/sandbox/cards`
    #[inline]
    pub fn cards(&self) -> Call<SandboxCatalogDto> {
        Call::json(&self.0, Method::GET, "/v1/pay/sandbox/cards", &[])
    }

    /// Conclui o intent com o token do adquirente. **Sem sessão.**
    ///
    /// Conforme o propósito, o serviço salva o cartão, faz a compra ou troca o
    /// meio de pagamento do Billing.
    ///
    /// - `token`: Token opaco do intent
    ///
    /// Rota: `POST /v1/pay/public/card-intents/{token}/complete` (pública)
    #[inline]
    pub fn complete_card_intent_public(
        &self,
        token: &str,
        body: &CompleteCardIntentBody,
    ) -> Call<CardIntentOutcomeDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/public/card-intents/{token}/complete",
            &[&token],
        )
        .public();
        call.set_json(body);
        call
    }

    /// Confirma o desfecho do desafio 3-D Secure.
    ///
    /// Quem decide se o desafio passou é o adquirente, nunca o navegador: o SDK dele
    /// devolve sucesso mesmo quando o emissor reprova, com o erro no corpo. Esta
    /// rota relê o estado na origem e grava o que ela disser.
    ///
    /// Se o portador fechar a aba e nunca voltar, o webhook do adquirente fecha o
    /// mesmo estado sozinho.
    ///
    /// - `id`: Snowflake do cartão salvo
    ///
    /// Rota: `POST /v1/pay/saved-cards/{id}/confirm`
    #[inline]
    pub fn confirm(&self, id: &str, body: &SavedCardActionBody) -> Call<SavedCardDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/saved-cards/{id}/confirm",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Confirma o intent depois do desafio 3-D Secure. **Sem sessão.**
    ///
    /// Só vale com um desafio pendente; o desfecho traz a `redirect_url`.
    ///
    /// - `token`: Token opaco do intent
    ///
    /// Rota: `POST /v1/pay/public/card-intents/{token}/confirm` (pública)
    #[inline]
    pub fn confirm_card_intent_public(&self, token: &str) -> Call<CardIntentOutcomeDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/public/card-intents/{token}/confirm",
            &[&token],
        )
        .public()
    }

    /// Cria o intent de cartão.
    ///
    /// A ação RBAC sai do `purpose`. O app abre a `hosted_url` no navegador do
    /// sistema; o número do cartão nunca passa pelo app.
    ///
    /// Rota: `POST /v1/pay/card-intents`
    #[inline]
    pub fn create_card_intent(&self, body: &CreateCardIntentBody) -> Call<CardIntentDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/card-intents", &[]);
        call.set_json(body);
        call
    }

    /// Cria uma cobrança (cash-in) num PSP e devolve o instrumento de pagamento.
    ///
    /// Emite a cobrança no adquirente e devolve o instrumento de pagamento pronto para
    /// o pagador: código Pix, linha do boleto ou o resultado do cartão.
    ///
    /// O cliente **não** escolhe adquirente nem perfil de split: o roteamento resolve
    /// isso pela capacidade do provedor, pela moeda, pelo método e pela preferência da
    /// organização, e a taxa aparece para o lojista como uma linha única. Valor abaixo
    /// do mínimo configurado e valor acima do teto do adquirente são recusados aqui,
    /// localmente, citando o provedor, em vez de virar recusa remota depois que o
    /// pagador já viu a cobrança.
    ///
    /// Em cartão a emissão é síncrona. Quando o emissor pede autenticação, a resposta
    /// traz o desafio 3-D Secure junto da cobrança: é credencial de uso único do
    /// checkout, não campo da cobrança, e por isso não reaparece em consultas
    /// posteriores. Quem grava o desfecho é o webhook, então a tela deve reler a
    /// cobrança depois do desafio.
    ///
    /// Rota: `POST /v1/pay/charges`
    #[inline]
    pub fn create_charge(&self, body: &CreateChargeBody) -> Call<CreatedChargeDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/charges", &[]);
        call.set_json(body);
        call
    }

    /// Publica o link de pagamento de um título a receber.
    ///
    /// A resposta traz o `token` e a `url` pronta (host da marca do tenant). Recriar
    /// o link de um título que já tem um com os MESMOS métodos devolve o mesmo, com
    /// `created = false` - um título, um endereço. Métodos diferentes respondem 409
    /// `payment_link_methods_differ`, nunca o link antigo em silêncio.
    ///
    /// Rota: `POST /v1/pay/payment-links`
    #[inline]
    pub fn create_payment_link(
        &self,
        body: &CreatePaymentLinkBody,
    ) -> Call<CreatePaymentLinkResponseDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/payment-links", &[]);
        call.set_json(body);
        call
    }

    /// Cria a autorização de Pix Automático de uma assinatura.
    ///
    /// A carteira e o contrato vêm da assinatura. Devolve o copia e cola que o
    /// pagador autoriza no banco; a partir dali a Ingot cobra cada parcela.
    ///
    /// Rota: `POST /v1/pay/pix-automatic/mandates`
    #[inline]
    pub fn create_pix_mandate(&self, body: &CreatePixMandateBody) -> Call<PixMandateDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/pix-automatic/mandates", &[]);
        call.set_json(body);
        call
    }

    /// Cadastra o recipient/sub-conta do beneficiário num adquirente.
    ///
    /// **O corpo depende do modelo de KYC do adquirente**: ver
    /// `RegisterRecipientBody`. Campo do modelo errado ⇒ `422`.
    ///
    /// O recipient nasce no status do funil de KYC do PSP (em geral `pending`);
    /// use o `refresh` para acompanhar até `active` - só então a emissão de
    /// cobranças com espelho de split é liberada naquele provedor.
    ///
    /// Rota: `POST /v1/pay/recipients`
    #[inline]
    pub fn create_recipient(&self, body: &RegisterRecipientBody) -> Call<RecipientDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/recipients", &[]);
        call.set_json(body);
        call
    }

    /// Cria um perfil de split (versão 1, ativa).
    ///
    /// Cria o perfil já na versão 1 e ativa.
    ///
    /// Perfil de split é a regra de divisão do dinheiro de uma cobrança. Há dois tipos
    /// com o mesmo nome: o do cliente, que ele configura porque o dinheiro é dele, e o
    /// do operador, que descreve custo do adquirente mais margem da plataforma e que o
    /// cliente nunca vê quebrado, enxergando uma linha única de tarifa.
    ///
    /// Rota: `POST /v1/pay/split-profiles`
    #[inline]
    pub fn create_split_profile(&self, body: &SplitProfileInputBody) -> Call<SplitProfileDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/split-profiles", &[]);
        call.set_json(body);
        call
    }

    /// Estado do intent, relido pelo app ao voltar do navegador.
    ///
    /// A ação exigida é a do propósito do próprio intent, conferida depois da
    /// leitura: quem não pode criar um intent daquele propósito não lê o estado.
    ///
    /// - `id`: Id do intent
    ///
    /// Rota: `GET /v1/pay/card-intents/{id}`
    #[inline]
    pub fn get_card_intent(&self, id: &str) -> Call<CardIntentDto> {
        Call::json(&self.0, Method::GET, "/v1/pay/card-intents/{id}", &[&id])
    }

    /// Consulta uma cobrança por id - polling de status do checkout síncrono.
    ///
    /// Tenant-scoped na API: id desconhecido ou de outro tenant devolve `404`, nunca confirma existência cruzada.
    ///
    /// - `id`: Snowflake decimal da cobrança
    ///
    /// Rota: `GET /v1/pay/charges/{id}`
    #[inline]
    pub fn get_charge(&self, id: &str) -> Call<ChargeDto> {
        Call::json(&self.0, Method::GET, "/v1/pay/charges/{id}", &[&id])
    }

    /// Estado gravado da conta do tenant no adquirente, sem chamar o adquirente.
    ///
    /// Lê apenas o registro local; 404 quando o tenant ainda não tem cadastro.
    ///
    /// Rota: `GET /v1/pay/acquiring/holder-account`
    #[inline]
    pub fn get_holder_account(&self) -> Call<HolderAccountDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/acquiring/holder-account",
            &[],
        )
    }

    /// Lê um saque, com o andamento de cada perna.
    ///
    /// Saque de outro tenant ou de outra organização é 404. A perna em
    /// `awaiting_transfer` espera o repasse da plataforma (bolsão); `stuck` está em
    /// verificação, com o saldo ainda reservado.
    ///
    /// - `id`: Saque
    ///
    /// Rota: `GET /v1/pay/payouts/{id}`
    #[inline]
    pub fn get_payout(&self, id: &str) -> Call<PayoutDto> {
        Call::json(&self.0, Method::GET, "/v1/pay/payouts/{id}", &[&id])
    }

    /// Diz se o tenant pode oferecer Pix Automático e por qual adquirente.
    ///
    /// Só é oferecido quando o adquirente habilitado declara o meio (hoje a Ingot).
    ///
    /// Rota: `GET /v1/pay/pix-automatic/offer`
    #[inline]
    pub fn get_pix_automatic_offer(&self) -> Call<PixAutomaticOfferDto> {
        Call::json(&self.0, Method::GET, "/v1/pay/pix-automatic/offer", &[])
    }

    /// Lê a autorização de Pix Automático.
    ///
    /// Com `reread=true` relê no adquirente e grava o que andou (aprovada,
    /// recusada, cancelada); sem ele devolve o que está guardado.
    ///
    /// - `id`: Autorização
    ///
    /// Rota: `GET /v1/pay/pix-automatic/mandates/{id}`
    #[inline]
    pub fn get_pix_mandate(&self, id: &str) -> ops::AcquiringGetPixMandate {
        ops::AcquiringGetPixMandate(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/pix-automatic/mandates/{id}",
            &[&id],
        ))
    }

    /// Consulta um recipient por id.
    ///
    /// Consulta um recebedor por id, dentro do escopo do tenant da sessão.
    ///
    /// - `id`: Snowflake decimal do recipient
    ///
    /// Rota: `GET /v1/pay/recipients/{id}`
    #[inline]
    pub fn get_recipient(&self, id: &str) -> Call<RecipientDto> {
        Call::json(&self.0, Method::GET, "/v1/pay/recipients/{id}", &[&id])
    }

    /// Recupera a versão ativa corrente de um perfil (tenant-scoped).
    ///
    /// Devolve a versão ativa corrente do perfil, dentro do escopo do tenant da sessão.
    ///
    /// Para ver exatamente a regra que foi aplicada a uma cobrança antiga, use a rota
    /// de versão: a ativa de hoje pode não ser a de então.
    ///
    /// - `id`: Perfil
    ///
    /// Rota: `GET /v1/pay/split-profiles/{id}`
    #[inline]
    pub fn get_split_profile(&self, id: &str) -> Call<SplitProfileDto> {
        Call::json(&self.0, Method::GET, "/v1/pay/split-profiles/{id}", &[&id])
    }

    /// Recupera uma versão exata de um perfil (a mesma fixada numa cobrança).
    ///
    /// Recupera uma versão exata do perfil, que é a mesma que ficou fixada numa
    /// cobrança.
    ///
    /// É a rota da conferência: com ela, o valor repassado a cada parte pode ser
    /// recalculado com a regra que valia no momento da emissão.
    ///
    /// - `id`: Perfil
    /// - `version`: Versão fixada
    ///
    /// Rota: `GET /v1/pay/split-profiles/{id}/versions/{version}`
    #[inline]
    pub fn get_version(&self, id: &str, version: i32) -> Call<SplitProfileDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/split-profiles/{id}/versions/{version}",
            &[&id, &version],
        )
    }

    /// Parcelas do cartão para o que falta pagar. **Sem sessão**.
    ///
    /// O valor é o saldo do título e a política é a do escopo do título, nunca do
    /// caller: o mesmo cálculo que o pagamento refaz.
    ///
    /// - `token`: Token opaco do link
    ///
    /// Rota: `GET /v1/pay/public/links/{token}/installments` (pública)
    #[inline]
    pub fn installments_public(&self, token: &str) -> Call<InstallmentQuoteDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/public/links/{token}/installments",
            &[&token],
        )
        .public()
    }

    /// Tokeniza um cartão de teste canônico.
    ///
    /// O token devolvido entra em `card_token` na emissão da cobrança como qualquer
    /// outro, e o cenário embutido decide o desfecho **independentemente de qual
    /// adquirente roteia a cobrança**. É essa a promessa do sandbox: trocar de
    /// integração não invalida o teste que já foi escrito.
    ///
    /// Rota: `POST /v1/pay/sandbox/card-tokens`
    #[inline]
    pub fn issue_token(&self, body: &IssueSandboxCardTokenBody) -> Call<SandboxCardTokenDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/sandbox/card-tokens", &[]);
        call.set_json(body);
        call
    }

    /// Pede ao adquirente o link em que o recebedor faz a **prova de vida**.
    ///
    /// A análise de cadastro do adquirente decide quando ela é necessária, e o aviso
    /// chega pelo webhook de recebedor. O documento e a selfie ficam entre a pessoa e
    /// o adquirente: nada disso passa pela plataforma. Permissão e segundo fator são
    /// os da sessão da sub-conta, porque o link age na conta do recebedor.
    ///
    /// - `id`: Snowflake decimal da sub-conta
    ///
    /// Rota: `POST /v1/pay/recipients/{id}/kyc-link`
    #[inline]
    pub fn kyc_link(&self, id: &str) -> Call<RecipientKycLinkDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/recipients/{id}/kyc-link",
            &[&id],
        )
    }

    /// Lista as cobranças por adquirente.
    ///
    /// Cada cobrança traz o adquirente que processou, a modalidade, a taxa
    /// descontada, o líquido do lojista e quanto já foi liberado ou ainda espera
    /// o repasse. O custo do adquirente e a margem da plataforma
    /// não saem daqui: são do operador.
    ///
    /// Rota: `GET /v1/pay/charges`
    #[inline]
    pub fn list_charges(&self) -> ops::AcquiringListCharges {
        ops::AcquiringListCharges(Call::json(&self.0, Method::GET, "/v1/pay/charges", &[]))
    }

    /// Lista os links de pagamento.
    ///
    /// Mostra o que o lojista publicou: a URL para reenviar, o estado (no ar, pago,
    /// vencido, revogado, encerrado), os métodos e as tentativas na janela
    /// corrente. Exige a mesma permissão de publicar.
    ///
    /// Rota: `GET /v1/pay/payment-links`
    #[inline]
    pub fn list_payment_links(&self) -> ops::AcquiringListPaymentLinks {
        ops::AcquiringListPaymentLinks(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/payment-links",
            &[],
        ))
    }

    /// Lista os saques do escopo, mais novos primeiro.
    ///
    /// Keyset por id; `financial_account_id` filtra por conta. Cada
    /// saque vem com as pernas e o andamento de cada uma no adquirente.
    ///
    /// Rota: `GET /v1/pay/payouts`
    #[inline]
    pub fn list_payouts(&self) -> ops::AcquiringListPayouts {
        ops::AcquiringListPayouts(Call::json(&self.0, Method::GET, "/v1/pay/payouts", &[]))
    }

    /// Lista o cronograma de recebíveis de uma cobrança de cartão:
    /// parcela, valores, data prevista de liberação e status.
    ///
    /// O cronograma de recebíveis da cobrança de cartão: uma linha por parcela, com
    /// valor, data prevista de liberação e situação.
    ///
    /// Venda no cartão não vira dinheiro na hora: o valor fica a liquidar numa conta
    /// transitória até a liberação. Este é o extrato dessa espera, e é o que explica a
    /// diferença entre o que foi vendido e o que já está disponível.
    ///
    /// - `id`: Snowflake decimal da cobrança
    ///
    /// Rota: `GET /v1/pay/charges/{id}/receivables`
    #[inline]
    pub fn list_receivables(&self, id: &str) -> ops::AcquiringListReceivables {
        ops::AcquiringListReceivables(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/charges/{id}/receivables",
            &[&id],
        ))
    }

    /// Lista recipients do tenant (pipeline de onboarding) com paginação por cursor.
    ///
    /// Lista os recebedores do tenant e em que ponto do onboarding cada um está.
    ///
    /// Recebedor é a contraparte que recebe parte do dinheiro de uma cobrança. Antes de
    /// estar aprovado no adquirente, ele existe aqui mas não pode receber repasse.
    ///
    /// Rota: `GET /v1/pay/recipients`
    #[inline]
    pub fn list_recipients(&self) -> ops::AcquiringListRecipients {
        ops::AcquiringListRecipients(Call::json(&self.0, Method::GET, "/v1/pay/recipients", &[]))
    }

    /// Lista os cartões salvos de um pagador.
    ///
    /// É o que a tela de adesão mostra para o pagador escolher com qual cartão a
    /// assinatura será paga. Só bandeira, quatro últimos dígitos e validade.
    ///
    /// Rota: `GET /v1/pay/saved-cards`
    #[inline]
    pub fn list_saved_cards(&self, iam_person_id: &str) -> ops::AcquiringListSavedCards {
        let mut call = Call::json(&self.0, Method::GET, "/v1/pay/saved-cards", &[]);
        call.set_query("iam_person_id", &iam_person_id);
        ops::AcquiringListSavedCards(call)
    }

    /// Lista perfis do tenant (versão ativa de cada um) com paginação por cursor.
    ///
    /// Lista os perfis do tenant, trazendo a versão ativa de cada um, com paginação por
    /// cursor opaco. Com `include_inactive=true`, os perfis pausados vêm também, na
    /// maior versão e com `is_active = false`, para a tela poder reativá-los.
    ///
    /// Rota: `GET /v1/pay/split-profiles`
    #[inline]
    pub fn list_split_profiles(&self) -> ops::AcquiringListSplitProfiles {
        ops::AcquiringListSplitProfiles(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/split-profiles",
            &[],
        ))
    }

    /// Lista o histórico de versões de um perfil (ordem decrescente de versão).
    ///
    /// Histórico de versões do perfil, da mais nova para a mais antiga.
    ///
    /// É a linha do tempo da regra de divisão, e o caminho para achar qual versão
    /// responde por uma cobrança específica.
    ///
    /// - `id`: Perfil
    ///
    /// Rota: `GET /v1/pay/split-profiles/{id}/versions`
    #[inline]
    pub fn list_versions(&self, id: &str) -> Call<SplitProfileVersionsDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/split-profiles/{id}/versions",
            &[&id],
        )
    }

    /// Migra a sub-conta do lojista neste adquirente: aposenta a atual e instala
    /// uma nova.
    ///
    /// ⚠️ **Não move cobrança nenhuma.** Em *direct charge* os objetos nascem
    /// dentro da conta conectada e ficam lá - depois disto o lojista tem **duas**
    /// contas: a antiga com todo o passado (viva, legível e estornável) e a nova
    /// com o futuro. A resposta traz as duas.
    /// Entre a migração e a confirmação **ele não emite** - é deliberado.
    ///
    /// - `id`: Snowflake decimal da sub-conta a aposentar
    ///
    /// Rota: `POST /v1/pay/recipients/{id}/migrate`
    #[inline]
    pub fn migrate(&self, id: &str, body: &MigrateRecipientBody) -> Call<RecipientMigrationDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/recipients/{id}/migrate",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Emite o instrumento do método escolhido. **Sem sessão.**
    ///
    /// Chamar duas vezes com o mesmo método devolve o mesmo instrumento: dois
    /// códigos vivos para uma dívida só seriam duas formas de pagá-la, e o pagador
    /// que pagasse os dois só descobriria depois.
    ///
    /// - `token`: Token opaco do link
    ///
    /// Rota: `POST /v1/pay/public/links/{token}/pay` (pública)
    #[inline]
    pub fn pay_public(&self, token: &str, body: &PayPublicLinkBody) -> Call<PublicPaymentLinkDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/public/links/{token}/pay",
            &[&token],
        )
        .public();
        call.set_json(body);
        call
    }

    /// Cota o saque: o que cada adquirente pode sacar e de onde sai o valor.
    ///
    /// Não grava nada. O plano é o mesmo que o pedido vai seguir: maior saldo
    /// primeiro, uma perna por adquirente.
    ///
    /// Rota: `GET /v1/pay/payouts/quote`
    #[inline]
    pub fn quote(&self, financial_account_id: &str) -> ops::AcquiringQuote {
        let mut call = Call::json(&self.0, Method::GET, "/v1/pay/payouts/quote", &[]);
        call.set_query("financial_account_id", &financial_account_id);
        ops::AcquiringQuote(call)
    }

    /// Re-consulta o status do recipient no PSP (polling do funil de KYC) e
    /// atualiza o registro - `active` destrava a emissão no provedor.
    ///
    /// Reconsulta a situação do recebedor no adquirente e atualiza o registro local.
    ///
    /// Quem decide a admissão é sempre o adquirente, nunca a plataforma: esta rota lê a
    /// decisão dele. Enquanto o cadastro não estiver ativo lá, a emissão naquele
    /// provedor continua bloqueada.
    ///
    /// - `id`: Snowflake decimal do recipient
    ///
    /// Rota: `POST /v1/pay/recipients/{id}/refresh`
    #[inline]
    pub fn refresh(&self, id: &str) -> Call<RecipientDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/recipients/{id}/refresh",
            &[&id],
        )
    }

    /// Relê no adquirente o estado do cadastro do tenant e grava.
    ///
    /// Consulta o adquirente e atualiza o registro; use depois de enviar documentos ou para conferir a abertura.
    ///
    /// Rota: `POST /v1/pay/acquiring/holder-account/refresh`
    #[inline]
    pub fn refresh_holder_account(&self) -> Call<HolderAccountDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/acquiring/holder-account/refresh",
            &[],
        )
    }

    /// Estorna (total ou parcial) ou cancela (void de pré-autorização) uma cobrança de cartão.
    ///
    /// Reversões contábeis pela costura do webhook: parcelas ainda "a liquidar" são
    /// consumidas (bruto volta à fronteira); parcelas já liberadas são revertidas.
    ///
    /// Com `amount`, o estorno é parcial: a cobrança **continua paga** pelo que não
    /// foi devolvido, e o valor pedido não pode passar do que resta a estornar. Só
    /// vale em adquirente que faz parcial, e nunca sobre pré-autorização, onde o
    /// comando é void e void é indivisível.
    ///
    /// Com `Idempotency-Key`, a repetição depois de um timeout é o mesmo estorno
    /// : o dinheiro não volta duas vezes ao pagador.
    ///
    /// - `id`: Snowflake decimal da cobrança
    ///
    /// Rota: `POST /v1/pay/charges/{id}/refund`
    #[inline]
    pub fn refund(&self, id: &str) -> ops::AcquiringRefund {
        ops::AcquiringRefund(Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/charges/{id}/refund",
            &[&id],
        ))
    }

    /// Cadastra a chave Pix de uma conta como recebedor do split.
    ///
    /// Vale para adquirente que paga o split por chave Pix (Ingot): não há KYC lá
    /// fora e o recebedor nasce ativo. Idempotente pelo conteúdo: reenviar a mesma
    /// chave para a mesma conta devolve o mesmo recebedor.
    ///
    /// Rota: `POST /v1/pay/recipients/pix-key`
    #[inline]
    pub fn register_pix_key_recipient(
        &self,
        body: &RegisterPixKeyRecipientBody,
    ) -> Call<RecipientDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/recipients/pix-key", &[]);
        call.set_json(body);
        call
    }

    /// Remove o recebedor por chave Pix de uma conta.
    ///
    /// Subconta com KYC no adquirente não sai por aqui: ela migra. Recebedor que já
    /// recebeu cobrança fica, porque o histórico aponta para ele.
    ///
    /// - `id`: Snowflake decimal do recebedor
    ///
    /// Rota: `DELETE /v1/pay/recipients/{id}/pix-key`
    #[inline]
    pub fn remove_pix_key_recipient(&self, id: &str) -> Call<RecipientDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/pay/recipients/{id}/pix-key",
            &[&id],
        )
    }

    /// Pede o saque do saldo para a conta bancária.
    ///
    /// A plataforma reparte o valor entre os adquirentes (ou usa o fixado), grava
    /// e reserva o saldo antes de chamar qualquer adquirente, e cada perna segue
    /// sozinha até o fim.
    ///
    /// Rota: `POST /v1/pay/payouts`
    #[inline]
    pub fn request(&self, body: &RequestPayoutBody) -> Call<PayoutDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/payouts", &[]);
        call.set_json(body);
        call
    }

    /// Resolve o token do intent. **Sem sessão.**
    ///
    /// Devolve só o que a página hospedada mostra: propósito, valor e validade.
    ///
    /// - `token`: Token opaco do intent
    ///
    /// Rota: `GET /v1/pay/public/card-intents/{token}` (pública)
    #[inline]
    pub fn resolve_card_intent_public(&self, token: &str) -> Call<PublicCardIntentDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/public/card-intents/{token}",
            &[&token],
        )
        .public()
    }

    /// Resolve o token do link e devolve o que há para pagar. **Sem sessão.**
    ///
    /// É também o mecanismo de acompanhamento: depois de pagar um PIX, a tela relê
    /// esta rota até o status virar `paid`. Quem grava esse desfecho é o webhook do
    /// adquirente, nunca a tela.
    ///
    /// - `token`: Token opaco do link
    ///
    /// Rota: `GET /v1/pay/public/links/{token}` (pública)
    #[inline]
    pub fn resolve_public(&self, token: &str) -> Call<PublicPaymentLinkDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/public/links/{token}",
            &[&token],
        )
        .public()
    }

    /// Tira o link do ar sem tocar no título.
    ///
    /// A dívida continua exatamente como estava e um link novo pode ser emitido em
    /// seguida. É a saída de quando o endereço vazou: sem ela, fechar aquela URL
    /// exigiria cancelar a cobrança.
    ///
    /// - `id`: Snowflake do link
    ///
    /// Rota: `POST /v1/pay/payment-links/{id}/revoke`
    #[inline]
    pub fn revoke_payment_link(&self, id: &str, body: &RevokePaymentLinkBody) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::POST,
            "/v1/pay/payment-links/{id}/revoke",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Revoga um cartão salvo.
    ///
    /// Desanexa a credencial no adquirente e marca o cartão como revogado. O
    /// histórico de cobranças que passaram por ele continua legível.
    ///
    /// Recusado enquanto uma assinatura viva ainda paga com o cartão: tirá-lo de
    /// baixo dela a deixaria incobrável sem nada dizer, e o pagador só descobriria
    /// pela cobrança que não veio. Troque o cartão da assinatura antes, ou encerre a
    /// assinatura.
    ///
    /// - `id`: Snowflake do cartão salvo
    ///
    /// Rota: `POST /v1/pay/saved-cards/{id}/revoke`
    #[inline]
    pub fn revoke_saved_card(&self, id: &str, body: &SavedCardActionBody) -> Call<SavedCardDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/saved-cards/{id}/revoke",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Guarda um cartão no cofre do adquirente.
    ///
    /// É o que torna assinatura por cartão cobrável: o token do navegador vive cerca
    /// de um minuto, e sem o cofre o ciclo seguinte não teria o que apresentar ao
    /// emissor.
    ///
    /// Quando o emissor exige desafio, o cartão nasce com autenticação pendente e a
    /// resposta traz o segredo do desafio. Nesse estado o cartão **não cobra**: é
    /// preciso concluir o desafio no navegador e confirmar.
    ///
    /// Rota: `POST /v1/pay/saved-cards`
    #[inline]
    pub fn save(&self, body: &SaveCardBody) -> Call<SaveCardResponseDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/saved-cards", &[]);
        call.set_json(body);
        call
    }

    /// Ativa ou pausa um perfil.
    ///
    /// Pausar (`is_active = false`) desliga TODAS as versões do perfil: ele deixa de
    /// ser aplicado. Ativar liga só a `version` pedida e desliga as outras, então um
    /// perfil tem no máximo uma versão valendo.
    ///
    /// Separado do versionamento de propósito: criar versão é escrever regra nova
    /// (e a nova substitui as anteriores), e ativar é escolher qual regra as
    /// próximas cobranças vão usar. Cobranças já emitidas não mudam.
    ///
    /// - `id`: Perfil
    ///
    /// Rota: `POST /v1/pay/split-profiles/{id}/active`
    #[inline]
    pub fn set_active(&self, id: &str, body: &SetSplitProfileActiveBody) -> Call<SplitProfileDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/split-profiles/{id}/active",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `[DEV-ONLY]` Simula um chargeback (disputa perdida) - mesmo efeito do
    /// webhook real: recebíveis consumidos, perda na perna liable da plataforma.
    ///
    /// Disponível apenas fora de produção. Produz o mesmo efeito do webhook real de
    /// disputa perdida: consome os recebíveis e lança a perda em quem responde por ela.
    ///
    /// Existe porque chargeback é o caminho mais caro de testar em produção e o mais
    /// fácil de errar em silêncio: sem poder provocá-lo, o efeito no razão só apareceria
    /// com dinheiro real de por meio.
    ///
    /// - `id`: Snowflake decimal da cobrança
    ///
    /// Rota: `POST /v1/pay/charges/{id}/simulate-chargeback`
    #[inline]
    pub fn simulate_chargeback(&self, id: &str) -> Call<ChargeDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/charges/{id}/simulate-chargeback",
            &[&id],
        )
    }

    /// `[DEV-ONLY]` Simula um desfecho NÃO-pago: `failed` (recusada pelo adquirente)
    /// ou `expired` (venceu sem pagamento).
    ///
    /// Mesmo gate do `simulate-paid`. Sem efeito contábil - uma cobrança pendente
    /// nunca postou no ledger. Uma cobrança PAGA não pode expirar: devolve `422`.
    ///
    /// - `id`: Snowflake decimal da cobrança
    ///
    /// Rota: `POST /v1/pay/charges/{id}/simulate-outcome`
    #[inline]
    pub fn simulate_outcome(&self, id: &str, body: &SimulateOutcomeRequest) -> Call<ChargeDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/charges/{id}/simulate-outcome",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `[DEV-ONLY]` Simula o pagamento de uma cobrança - fecha o loop do checkout PIX
    /// sem um PSP/banco real, reusando a MESMA liquidação do webhook de produção.
    ///
    /// Idempotente: re-simular uma cobrança já
    /// paga devolve-a sem reliquidar. Pix e boleto expirados, cancelados ou
    /// recusados aceitam o pagamento tardio, como o aviso real.
    ///
    /// - `id`: Snowflake decimal da cobrança
    ///
    /// Rota: `POST /v1/pay/charges/{id}/simulate-paid`
    #[inline]
    pub fn simulate_paid(&self, id: &str) -> ops::AcquiringSimulatePaid {
        ops::AcquiringSimulatePaid(Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/charges/{id}/simulate-paid",
            &[&id],
        ))
    }

    /// `[DEV-ONLY]` Libera TODOS os recebíveis pendentes da cobrança sem esperar o
    /// D+30 - fecha o loop de teste do cronograma (mesma rotina do job real).
    ///
    /// Disponível apenas fora de produção. Libera todos os recebíveis pendentes da
    /// cobrança sem esperar o prazo, usando a mesma rotina do processo real.
    ///
    /// Fecha o laço de teste do cronograma: emite, paga, libera e confere o razão sem
    /// precisar de trinta dias.
    ///
    /// - `id`: Snowflake decimal da cobrança
    ///
    /// Rota: `POST /v1/pay/charges/{id}/simulate-receivables-release`
    #[inline]
    pub fn simulate_receivables_release(&self, id: &str) -> Call<ReceivablesReleaseDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/charges/{id}/simulate-receivables-release",
            &[&id],
        )
    }

    /// Cadastra a empresa do tenant no adquirente e abre a conta.
    ///
    /// O IP do aceite é o de quem chama, como a API o viu.
    ///
    /// Rota: `POST /v1/pay/acquiring/holder-account`
    #[inline]
    pub fn submit_holder_account(&self, body: &SubmitHolderAccountBody) -> Call<HolderAccountDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/acquiring/holder-account",
            &[],
        );
        call.set_json(body);
        call
    }

    /// Envia um documento do KYC (PDF até 2 MB) e relê o estado.
    ///
    /// O documento segue ao adquirente e o estado gravado é atualizado com a resposta.
    ///
    /// Rota: `POST /v1/pay/acquiring/holder-account/documents`
    #[inline]
    pub fn upload_holder_document(
        &self,
        body: &UploadHolderDocumentBody,
    ) -> Call<HolderAccountDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/acquiring/holder-account/documents",
            &[],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `pay.approval_flows`. Acesso: `fz.pay().approval_flows()`.
#[derive(Debug, Clone)]
pub struct ApprovalFlows(pub(crate) Ferrazio);

impl ApprovalFlows {
    /// Resolve os aprovadores de um Fluxo de Aprovação (cargo → pessoas).
    ///
    /// Retorna `200 OK` com uma entrada por etapa. Para etapas por cargo, `member_ids`
    /// traz os titulares resolvidos; `role_unresolved == true` quando a expansão volta
    /// vazia (resolução adiada no bloco standalone).
    ///
    /// - `id`: Fluxo
    ///
    /// Rota: `GET /v1/pay/approval-flows/{id}/approvers`
    #[inline]
    pub fn approvers(&self, id: &str) -> Call<ResolveFlowApproversResultDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/approval-flows/{id}/approvers",
            &[&id],
        )
    }

    /// Cria um Fluxo de Aprovação.
    ///
    /// Retorna `201 Created` com o `ApprovalFlowDto`.
    ///
    /// Rota: `POST /v1/pay/approval-flows`
    #[inline]
    pub fn create(&self, body: &CreateApprovalFlowBody) -> Call<ApprovalFlowDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/approval-flows", &[]);
        call.set_json(body);
        call
    }

    /// Remove um Fluxo de Aprovação.
    ///
    /// Retorna `200 OK` com `{ deleted: bool }`.
    /// Retorna `404` se não encontrado no escopo do tenant.
    ///
    /// - `id`: Fluxo
    ///
    /// Rota: `DELETE /v1/pay/approval-flows/{id}`
    #[inline]
    pub fn delete_one(&self, id: &str) -> Call<DeleteApprovalFlowResultDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/pay/approval-flows/{id}",
            &[&id],
        )
    }

    /// Lista Fluxos de Aprovação do tenant com paginação por cursor.
    ///
    /// Retorna `200 OK` com `ApprovalFlowsListDto`.
    ///
    /// Rota: `GET /v1/pay/approval-flows`
    #[inline]
    pub fn list(&self) -> ops::ApprovalFlowsList {
        ops::ApprovalFlowsList(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/approval-flows",
            &[],
        ))
    }

    /// Resolve o Fluxo de Aprovação aplicável a um título.
    ///
    /// Retorna `200 OK` com `{ resolved, flow }`. Quando nenhum fluxo se aplica,
    /// `resolved == false` e `flow` é `null`. CC tem precedência sobre BU.
    ///
    /// Rota: `POST /v1/pay/approval-flows/resolve`
    #[inline]
    pub fn resolve(&self, body: &ResolveApprovalFlowBody) -> Call<ResolveApprovalFlowResultDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/approval-flows/resolve", &[]);
        call.set_json(body);
        call
    }

    /// Edita um Fluxo de Aprovação **preservando o id**. Permissão
    /// `pay.aprovacoes.fluxo.update`.
    ///
    /// Recriar era a única saída e quebrava o vínculo com instâncias já submetidas.
    ///
    /// - `id`: Fluxo de aprovação
    ///
    /// Rota: `PATCH /v1/pay/approval-flows/{id}`
    #[inline]
    pub fn update(&self, id: &str, body: &UpdateApprovalFlowBody) -> Call<ApprovalFlowDto> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/pay/approval-flows/{id}",
            &[&id],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `pay.approval_instances`. Acesso: `fz.pay().approval_instances()`.
#[derive(Debug, Clone)]
pub struct ApprovalInstances(pub(crate) Ferrazio);

impl ApprovalInstances {
    /// Registra uma decisão (approve/reject) numa etapa e avança a instância.
    ///
    /// Retorna `200 OK` com o `ApprovalInstanceDto` recarregado.
    ///
    /// - `step_instance_id`: Etapa da instância
    ///
    /// Rota: `POST /v1/pay/approval-steps/{step_instance_id}/decide`
    #[inline]
    pub fn decide(&self, step_instance_id: &str, body: &DecideBody) -> Call<ApprovalInstanceDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/approval-steps/{step_instance_id}/decide",
            &[&step_instance_id],
        );
        call.set_json(body);
        call
    }

    /// Consulta uma instância de aprovação por id (com etapas e decisões).
    ///
    /// Retorna `200 OK` com `ApprovalInstanceDto`. Retorna `404` se não encontrada no
    /// escopo do tenant.
    ///
    /// - `id`: Instância
    ///
    /// Rota: `GET /v1/pay/approval-instances/{id}`
    #[inline]
    pub fn get_one(&self, id: &str) -> Call<ApprovalInstanceDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/approval-instances/{id}",
            &[&id],
        )
    }

    /// Lista instâncias de aprovação do tenant (mais recentes primeiro) com paginação
    /// por cursor e filtro opcional de status.
    ///
    /// Retorna `200 OK` com `ApprovalInstancesListDto`.
    ///
    /// Rota: `GET /v1/pay/approval-instances`
    #[inline]
    pub fn list(&self) -> ops::ApprovalInstancesList {
        ops::ApprovalInstancesList(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/approval-instances",
            &[],
        ))
    }

    /// Submete um título a um Fluxo de Aprovação (cria a instância de execução).
    ///
    /// Retorna `201 Created` com o `ApprovalInstanceDto` (com as etapas
    /// materializadas).
    ///
    /// Rota: `POST /v1/pay/approval-instances`
    #[inline]
    pub fn submit(&self, body: &SubmitBody) -> Call<ApprovalInstanceDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/approval-instances", &[]);
        call.set_json(body);
        call
    }
}

/// Rotas de `pay.bank_accounts`. Acesso: `fz.pay().bank_accounts()`.
#[derive(Debug, Clone)]
pub struct BankAccounts(pub(crate) Ferrazio);

impl BankAccounts {
    /// Cadastra uma Conta bancária.
    ///
    /// Retorna `201 Created` com o `BankAccountDto`.
    ///
    /// Rota: `POST /v1/pay/bank-accounts`
    #[inline]
    pub fn create(&self, body: &CreateBankAccountBody) -> Call<BankAccountDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/bank-accounts", &[]);
        call.set_json(body);
        call
    }

    /// Arquiva uma Conta bancária (soft-delete).
    ///
    /// O extrato já importado continua listável - apagar de verdade deixaria o
    /// histórico da conciliação sem origem. Retorna `200 OK` com `{ deleted: bool }`.
    ///
    /// - `id`: Conta bancária
    ///
    /// Rota: `DELETE /v1/pay/bank-accounts/{id}`
    #[inline]
    pub fn delete_one(&self, id: &str) -> Call<DeleteBankAccountResultDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/pay/bank-accounts/{id}",
            &[&id],
        )
    }

    /// Lista Contas bancárias do tenant com paginação por cursor.
    ///
    /// Traz as contas da organização ativa **e** as de escopo tenant. Retorna
    /// `200 OK` com `BankAccountsListDto`.
    ///
    /// Rota: `GET /v1/pay/bank-accounts`
    #[inline]
    pub fn list(&self) -> ops::BankAccountsList {
        ops::BankAccountsList(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/bank-accounts",
            &[],
        ))
    }

    /// Atualiza uma Conta bancária (PATCH).
    ///
    /// Retorna `200 OK` com o `BankAccountDto` atualizado.
    /// Retorna `404` se não encontrada no escopo do tenant.
    ///
    /// - `id`: Conta bancária
    ///
    /// Rota: `PATCH /v1/pay/bank-accounts/{id}`
    #[inline]
    pub fn update(&self, id: &str, body: &UpdateBankAccountBody) -> Call<BankAccountDto> {
        let mut call = Call::json(&self.0, Method::PATCH, "/v1/pay/bank-accounts/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `pay.budgets`. Acesso: `fz.pay().budgets()`.
#[derive(Debug, Clone)]
pub struct Budgets(pub(crate) Ferrazio);

impl Budgets {
    /// Aprova um rascunho com linhas. O aprovado anterior da mesma organização,
    /// ano e moeda vira arquivado na mesma transação.
    ///
    /// Pede uma permissão própria, separada de editar.
    ///
    /// - `id`: Orçamento
    ///
    /// Rota: `POST /v1/pay/budgets/{id}/approve`
    #[inline]
    pub fn approve(&self, id: &str) -> Call<BudgetDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/budgets/{id}/approve",
            &[&id],
        )
    }

    /// Arquiva um aprovado sem pôr outro no lugar.
    ///
    /// O ano fica sem orçamento aprovado até outro rascunho ser aprovado.
    ///
    /// - `id`: Orçamento
    ///
    /// Rota: `POST /v1/pay/budgets/{id}/archive`
    #[inline]
    pub fn archive(&self, id: &str) -> Call<BudgetDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/budgets/{id}/archive",
            &[&id],
        )
    }

    /// Orçado x realizado por mês de qualquer versão do orçamento.
    ///
    /// O realizado é o razão por competência, na direção natural da conta, e sobe
    /// até a conta e o centro orçados mais próximos; o que não acha linha vem
    /// como `unbudgeted`. Desvio é realizado menos orçado.
    ///
    /// - `id`: Orçamento
    ///
    /// Rota: `GET /v1/pay/budgets/{id}/comparison`
    #[inline]
    pub fn comparison(&self, id: &str) -> Call<BudgetComparisonDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/budgets/{id}/comparison",
            &[&id],
        )
    }

    /// Cria um rascunho em branco, copiado de outro orçamento ou semeado pelo
    /// realizado de um ano com reajuste.
    ///
    /// A cópia passa pelas regras de hoje: conta apagada ou que virou ancestral
    /// de outra orçada recusa a cópia. O realizado sobe para a conta e o centro
    /// vivos mais próximos e é arredondado a 2 casas.
    ///
    /// Rota: `POST /v1/pay/budgets`
    #[inline]
    pub fn create(&self, body: &BudgetCreateBody) -> Call<BudgetDetailDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/budgets", &[]);
        call.set_json(body);
        call
    }

    /// Apaga um rascunho com as linhas.
    ///
    /// Aprovado e arquivado ficam no histórico.
    ///
    /// - `id`: Orçamento
    ///
    /// Rota: `DELETE /v1/pay/budgets/{id}`
    #[inline]
    pub fn delete_one(&self, id: &str) -> Call<BudgetDeletedDto> {
        Call::json(&self.0, Method::DELETE, "/v1/pay/budgets/{id}", &[&id])
    }

    /// Um orçamento com todas as linhas.
    ///
    /// Linhas em ordem de conta, centro e mês.
    ///
    /// - `id`: Orçamento
    ///
    /// Rota: `GET /v1/pay/budgets/{id}`
    #[inline]
    pub fn get_one(&self, id: &str) -> Call<BudgetDetailDto> {
        Call::json(&self.0, Method::GET, "/v1/pay/budgets/{id}", &[&id])
    }

    /// Orçamentos das organizações do escopo, do mais novo para o mais antigo.
    ///
    /// Filtra por ano e situação. Cada item traz a quantidade de linhas e os
    /// totais de receita e despesa.
    ///
    /// Rota: `GET /v1/pay/budgets`
    #[inline]
    pub fn list(&self) -> ops::BudgetsList {
        ops::BudgetsList(Call::json(&self.0, Method::GET, "/v1/pay/budgets", &[]))
    }

    /// Troca todas as linhas de um rascunho.
    ///
    /// Mandar a mesma lista de novo dá o mesmo resultado. Conta só de receita ou
    /// despesa, ativa; centro ativo; sem conta junto com ancestral orçada nem
    /// centro junto com ancestral na mesma conta; até 20 mil linhas.
    ///
    /// - `id`: Orçamento
    ///
    /// Rota: `PUT /v1/pay/budgets/{id}/lines`
    #[inline]
    pub fn put_lines(&self, id: &str, body: &BudgetLinesBody) -> Call<BudgetDetailDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/pay/budgets/{id}/lines", &[&id]);
        call.set_json(body);
        call
    }

    /// Renomeia ou troca a observação de um rascunho.
    ///
    /// Aprovado e arquivado não mudam: para revisar, crie uma cópia.
    ///
    /// - `id`: Orçamento
    ///
    /// Rota: `PATCH /v1/pay/budgets/{id}`
    #[inline]
    pub fn update_one(&self, id: &str, body: &BudgetUpdateBody) -> Call<BudgetDto> {
        let mut call = Call::json(&self.0, Method::PATCH, "/v1/pay/budgets/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `pay.business_units`. Acesso: `fz.pay().business_units()`.
#[derive(Debug, Clone)]
pub struct BusinessUnits(pub(crate) Ferrazio);

impl BusinessUnits {
    /// Cria uma Unidade de Negócio.
    ///
    /// Retorna `201 Created` com o `BusinessUnitDto`.
    ///
    /// Rota: `POST /v1/pay/business-units`
    #[inline]
    pub fn create(&self, body: &CreateBusinessUnitBody) -> Call<BusinessUnitDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/business-units", &[]);
        call.set_json(body);
        call
    }

    /// Remove uma Unidade de Negócio.
    ///
    /// Retorna `200 OK` com `{ deleted: bool }`.
    /// Retorna `404` se não encontrada no escopo do tenant.
    ///
    /// - `id`: Unidade
    ///
    /// Rota: `DELETE /v1/pay/business-units/{id}`
    #[inline]
    pub fn delete_one(&self, id: &str) -> Call<DeleteBusinessUnitResultDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/pay/business-units/{id}",
            &[&id],
        )
    }

    /// Lista Unidades de Negócio do tenant com paginação por cursor.
    ///
    /// Retorna `200 OK` com `BusinessUnitsListDto`.
    ///
    /// Rota: `GET /v1/pay/business-units`
    #[inline]
    pub fn list(&self) -> ops::BusinessUnitsList {
        ops::BusinessUnitsList(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/business-units",
            &[],
        ))
    }

    /// Atualiza uma Unidade de Negócio (PATCH).
    ///
    /// Retorna `200 OK` com o `BusinessUnitDto` atualizado.
    /// Retorna `404` se não encontrada no escopo do tenant.
    ///
    /// - `id`: Unidade
    ///
    /// Rota: `PATCH /v1/pay/business-units/{id}`
    #[inline]
    pub fn update(&self, id: &str, body: &UpdateBusinessUnitBody) -> Call<BusinessUnitDto> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/pay/business-units/{id}",
            &[&id],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `pay.categories`. Acesso: `fz.pay().categories()`.
#[derive(Debug, Clone)]
pub struct Categories(pub(crate) Ferrazio);

impl Categories {
    /// Categoria (e centro de custo) pelo histórico da pessoa.
    ///
    /// Lê os 100 títulos mais recentes do mesmo tipo para a mesma pessoa. Título
    /// cuja descrição tem palavra em comum com `description` pesa o dobro. Pessoa
    /// sem histórico devolve lista vazia.
    ///
    /// Rota: `GET /v1/pay/categories/suggestions`
    #[inline]
    pub fn category(&self, target: &str, person_id: &str) -> ops::CategoriesCategory {
        let mut call = Call::json(&self.0, Method::GET, "/v1/pay/categories/suggestions", &[]);
        call.set_query("target", &target);
        call.set_query("person_id", &person_id);
        ops::CategoriesCategory(call)
    }

    /// Cria uma Categoria de lançamento.
    ///
    /// Retorna `201 Created` com o `CategoryDto`.
    ///
    /// Rota: `POST /v1/pay/categories`
    #[inline]
    pub fn create(&self, body: &CreateCategoryBody) -> Call<CategoryDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/categories", &[]);
        call.set_json(body);
        call
    }

    /// Remove uma Categoria.
    ///
    /// Retorna `200 OK` com `{ deleted: bool }`.
    /// Retorna `404` se não encontrada no escopo do tenant.
    ///
    /// - `id`: Categoria
    ///
    /// Rota: `DELETE /v1/pay/categories/{id}`
    #[inline]
    pub fn delete_one(&self, id: &str) -> Call<DeleteCategoryResultDto> {
        Call::json(&self.0, Method::DELETE, "/v1/pay/categories/{id}", &[&id])
    }

    /// Lista Categorias do tenant com paginação por cursor.
    ///
    /// Retorna `200 OK` com `CategoriesListDto`.
    ///
    /// Rota: `GET /v1/pay/categories`
    #[inline]
    pub fn list(&self) -> ops::CategoriesList {
        ops::CategoriesList(Call::json(&self.0, Method::GET, "/v1/pay/categories", &[]))
    }

    /// Atualiza uma Categoria (PATCH).
    ///
    /// Retorna `200 OK` com o `CategoryDto` atualizado.
    /// Retorna `404` se não encontrada no escopo do tenant.
    ///
    /// - `id`: Categoria
    ///
    /// Rota: `PATCH /v1/pay/categories/{id}`
    #[inline]
    pub fn update(&self, id: &str, body: &UpdateCategoryBody) -> Call<CategoryDto> {
        let mut call = Call::json(&self.0, Method::PATCH, "/v1/pay/categories/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `pay.charge_instructions`. Acesso: `fz.pay().charge_instructions()`.
#[derive(Debug, Clone)]
pub struct ChargeInstructions(pub(crate) Ferrazio);

impl ChargeInstructions {
    /// Remove a Instrução de cobrança de uma forma de pagamento. O `{id}` da URL é
    /// a string da forma de cobrança (chave natural do upsert - não há Snowflake).
    /// Permissão `pay.configuracoes.instrucao-cobranca.manage`.
    ///
    /// Remove a instrução daquela forma de pagamento. Cobranças já emitidas mantêm o
    /// texto que receberam.
    ///
    /// O `{id}` da URL é a própria forma de cobrança, que é a chave natural do upsert:
    /// não existe Snowflake aqui.
    ///
    /// - `id`: Forma de cobrança (pix | boleto | bank_transfer | card | other)
    ///
    /// Rota: `DELETE /v1/pay/charge-instructions/{id}`
    #[inline]
    pub fn delete_one(&self, id: &str) -> ops::ChargeInstructionsDeleteOne {
        ops::ChargeInstructionsDeleteOne(Call::json(
            &self.0,
            Method::DELETE,
            "/v1/pay/charge-instructions/{id}",
            &[&id],
        ))
    }

    /// Lista as Instruções de cobrança do escopo (uma por forma de pagamento).
    /// Permissão `pay.configuracoes.instrucao-cobranca.read`.
    ///
    /// Lista as instruções do escopo, uma por forma de pagamento.
    ///
    /// A ausência de uma forma na lista significa que ela não tem instrução própria, e
    /// não que a forma esteja indisponível.
    ///
    /// Rota: `GET /v1/pay/charge-instructions`
    #[inline]
    pub fn list(&self) -> ops::ChargeInstructionsList {
        ops::ChargeInstructionsList(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/charge-instructions",
            &[],
        ))
    }

    /// Grava (upsert) a Instrução de cobrança de uma forma de pagamento. Permissão
    /// `pay.configuracoes.instrucao-cobranca.manage`.
    ///
    /// Grava, criando ou substituindo, a instrução de cobrança de uma forma de
    /// pagamento: o texto que o pagador lê no boleto ou no comprovante.
    ///
    /// É upsert pela forma de pagamento, então enviar duas vezes atualiza em vez de
    /// duplicar.
    ///
    /// Rota: `PUT /v1/pay/charge-instructions`
    #[inline]
    pub fn set(&self, body: &SetChargeInstructionBody) -> Call<ChargeInstructionDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/pay/charge-instructions", &[]);
        call.set_json(body);
        call
    }
}

/// Rotas de `pay.charge_terms_templates`. Acesso: `fz.pay().charge_terms_templates()`.
#[derive(Debug, Clone)]
pub struct ChargeTermsTemplates(pub(crate) Ferrazio);

impl ChargeTermsTemplates {
    /// Cria uma Condição de cobrança. Permissão
    /// `pay.configuracoes.condicoes-cobranca.manage`.
    ///
    /// Cria o modelo de condição de cobrança do tenant: multa, juros, desconto e
    /// carência que serão sugeridos na emissão.
    ///
    /// É molde, não regra viva: a emissão copia os valores para dentro da cobrança.
    ///
    /// Rota: `POST /v1/pay/charge-terms-templates`
    #[inline]
    pub fn create(&self, body: &CreateChargeTermsTemplateBody) -> Call<ChargeTermsTemplateDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/charge-terms-templates", &[]);
        call.set_json(body);
        call
    }

    /// Remove uma Condição de cobrança. Cobrança já emitida **não** é afetada - as
    /// condições foram copiadas na emissão. Permissão
    /// `pay.configuracoes.condicoes-cobranca.manage`.
    ///
    /// Remove o modelo do cadastro. Cobrança já emitida não é afetada: as condições
    /// foram copiadas na emissão e continuam valendo para ela.
    ///
    /// - `id`: Id da condição (Snowflake decimal)
    ///
    /// Rota: `DELETE /v1/pay/charge-terms-templates/{id}`
    #[inline]
    pub fn delete_one(&self, id: &str) -> Call<DeleteChargeTermsTemplateResultDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/pay/charge-terms-templates/{id}",
            &[&id],
        )
    }

    /// Lê uma Condição de cobrança por id (inclui as desativadas, para permitir
    /// reativar). Permissão `pay.configuracoes.condicoes-cobranca.read`.
    ///
    /// Lê um modelo por id, **incluindo os desativados**, para que reativar seja
    /// possível sem recadastrar.
    ///
    /// - `id`: Id da condição (Snowflake decimal)
    ///
    /// Rota: `GET /v1/pay/charge-terms-templates/{id}`
    #[inline]
    pub fn get_one(&self, id: &str) -> Call<ChargeTermsTemplateDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/charge-terms-templates/{id}",
            &[&id],
        )
    }

    /// Lista as Condições de cobrança do escopo (organização + tenant), ativas
    /// primeiro. Permissão `pay.configuracoes.condicoes-cobranca.read`.
    ///
    /// Lista os modelos do escopo, combinando os da organização com os do tenant e
    /// trazendo os ativos primeiro.
    ///
    /// A precedência é a mesma da emissão: o que a organização define prevalece sobre o
    /// padrão do tenant.
    ///
    /// Rota: `GET /v1/pay/charge-terms-templates`
    #[inline]
    pub fn list(&self) -> ops::ChargeTermsTemplatesList {
        ops::ChargeTermsTemplatesList(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/charge-terms-templates",
            &[],
        ))
    }

    /// Altera parcialmente uma Condição de cobrança. **Não** reescreve cobrança já
    /// emitida: os valores foram copiados na emissão. Permissão
    /// `pay.configuracoes.condicoes-cobranca.manage`.
    ///
    /// Atualização parcial do modelo. **Não** reescreve cobrança já emitida, porque os
    /// valores foram copiados no momento da emissão.
    ///
    /// É o que permite corrigir a política de amanhã sem alterar o que já foi
    /// combinado com o pagador ontem.
    ///
    /// - `id`: Id da condição (Snowflake decimal)
    ///
    /// Rota: `PATCH /v1/pay/charge-terms-templates/{id}`
    #[inline]
    pub fn update(
        &self,
        id: &str,
        body: &UpdateChargeTermsTemplateBody,
    ) -> Call<ChargeTermsTemplateDto> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/pay/charge-terms-templates/{id}",
            &[&id],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `pay.chart_of_accounts`. Acesso: `fz.pay().chart_of_accounts()`.
#[derive(Debug, Clone)]
pub struct ChartOfAccounts(pub(crate) Ferrazio);

impl ChartOfAccounts {
    /// Cria uma conta contábil no Plano de Contas.
    ///
    /// Retorna `201 Created` com o `ChartAccountDto`.
    /// Retorna `409 Conflict` se o `code` já existe no escopo.
    ///
    /// Rota: `POST /v1/pay/chart-of-accounts`
    #[inline]
    pub fn create(&self, body: &CreateChartAccountBody) -> Call<ChartAccountDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/chart-of-accounts", &[]);
        call.set_json(body);
        call
    }

    /// Remove uma conta contábil via soft-delete.
    ///
    /// A conta não é apagada fisicamente - é marcada como inativa. Contas com
    /// lançamentos existentes podem ser bloqueadas pela API. Retorna `204 No
    /// Content` em sucesso. Retorna `404` se não encontrada.
    ///
    /// - `id`: Conta contábil
    ///
    /// Rota: `DELETE /v1/pay/chart-of-accounts/{id}`
    #[inline]
    pub fn delete_one(&self, id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/pay/chart-of-accounts/{id}",
            &[&id],
        )
    }

    /// Lista contas contábeis do Plano de Contas com paginação por cursor.
    ///
    /// Retorna `200 OK` com `ChartAccountsListDto`.
    ///
    /// Rota: `GET /v1/pay/chart-of-accounts`
    #[inline]
    pub fn list(&self) -> ops::ChartOfAccountsList {
        ops::ChartOfAccountsList(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/chart-of-accounts",
            &[],
        ))
    }

    /// Provisiona o Plano de Contas padrão do Ferrazio no escopo indicado.
    ///
    /// Operação idempotente - pode ser chamada repetidamente sem duplicar contas.
    /// Em chamadas subsequentes `inserted` retorna `0`. Retorna `200 OK` com
    /// `SeedDefaultChartResultDto`. Não requer body (body vazio `{}` também aceito).
    ///
    /// Rota: `POST /v1/pay/chart-of-accounts/seed-default`
    #[inline]
    pub fn seed_default(&self, body: &SeedDefaultChartBody) -> Call<SeedDefaultChartResultDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/chart-of-accounts/seed-default",
            &[],
        );
        call.set_json(body);
        call
    }

    /// Retorna a árvore completa do Plano de Contas em formato plano ordenado por `code`.
    ///
    /// A hierarquia pode ser reconstruída pelo cliente via `parent_id`. Útil para
    /// popular selects e renderizar árvores na UI. Retorna `200 OK`.
    /// Para listagem paginada use `GET /v1/pay/chart-of-accounts`.
    ///
    /// Rota: `GET /v1/pay/chart-of-accounts/tree`
    #[inline]
    pub fn tree(&self) -> ops::ChartOfAccountsTree {
        ops::ChartOfAccountsTree(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/chart-of-accounts/tree",
            &[],
        ))
    }

    /// Atualiza parcialmente uma conta contábil (PATCH).
    ///
    /// Apenas `name` é mutável. Retorna `200 OK` com o `ChartAccountDto`
    /// atualizado. Retorna `404` se não encontrada no escopo do tenant.
    ///
    /// - `id`: Conta contábil
    ///
    /// Rota: `PATCH /v1/pay/chart-of-accounts/{id}`
    #[inline]
    pub fn update(&self, id: &str, body: &UpdateChartAccountBody) -> Call<ChartAccountDto> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/pay/chart-of-accounts/{id}",
            &[&id],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `pay.comments`. Acesso: `fz.pay().comments()`.
#[derive(Debug, Clone)]
pub struct Comments(pub(crate) Ferrazio);

impl Comments {
    /// Cria um comentário num título a pagar.
    ///
    /// Cria um comentário no título a pagar. É colaboração entre pessoas do tenant
    /// sobre aquele título, e fica junto do registro em vez de se perder em conversa
    /// fora do sistema.
    ///
    /// - `id`: ID do título a pagar
    ///
    /// Rota: `POST /v1/pay/payables/{id}/comments`
    #[inline]
    pub fn create_on_payable(&self, id: &str, body: &CreateCommentBody) -> Call<TitleCommentDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/payables/{id}/comments",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Cria um comentário num título a receber.
    ///
    /// Cria um comentário no título a receber. Mesma mecânica do lado a pagar, com o
    /// escopo do título de cobrança.
    ///
    /// - `id`: ID do título a receber
    ///
    /// Rota: `POST /v1/pay/receivables/{id}/comments`
    #[inline]
    pub fn create_on_receivable(
        &self,
        id: &str,
        body: &CreateCommentBody,
    ) -> Call<TitleCommentDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/receivables/{id}/comments",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Lista comentários de um título a pagar (keyset-paginado).
    ///
    /// Lista os comentários do título a pagar, paginados por cursor opaco, na ordem em
    /// que a discussão aconteceu.
    ///
    /// - `id`: ID do título a pagar
    ///
    /// Rota: `GET /v1/pay/payables/{id}/comments`
    #[inline]
    pub fn list_on_payable(&self, id: &str) -> ops::CommentsListOnPayable {
        ops::CommentsListOnPayable(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/payables/{id}/comments",
            &[&id],
        ))
    }

    /// Lista comentários de um título a receber (keyset-paginado).
    ///
    /// Lista os comentários do título a receber, paginados por cursor opaco.
    ///
    /// - `id`: ID do título a receber
    ///
    /// Rota: `GET /v1/pay/receivables/{id}/comments`
    #[inline]
    pub fn list_on_receivable(&self, id: &str) -> ops::CommentsListOnReceivable {
        ops::CommentsListOnReceivable(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/receivables/{id}/comments",
            &[&id],
        ))
    }

    /// Edita o conteúdo de um comentário num título financeiro.
    ///
    /// Edita o conteúdo de um comentário existente.
    ///
    /// Edição é do autor sobre o próprio texto: não muda o título comentado nem move o
    /// comentário para outro registro.
    ///
    /// - `id`: ID do comentário
    ///
    /// Rota: `PATCH /v1/pay/comments/{id}`
    #[inline]
    pub fn update_comment(&self, id: &str, body: &UpdateCommentBody) -> Call<TitleCommentDto> {
        let mut call = Call::json(&self.0, Method::PATCH, "/v1/pay/comments/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `pay.contracts`. Acesso: `fz.pay().contracts()`.
#[derive(Debug, Clone)]
pub struct Contracts(pub(crate) Ferrazio);

impl Contracts {
    /// Inclui um item medível no contrato.
    ///
    /// O item tem descrição, unidade e preço unitário (até 4 casas) e passa a
    /// poder entrar nas linhas dos boletins de medição.
    ///
    /// - `id`: Contrato
    ///
    /// Rota: `POST /v1/pay/contracts/{id}/items`
    #[inline]
    pub fn add_item(&self, id: &str, body: &ContractItemCreateBody) -> Call<ContractItemDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/contracts/{id}/items",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Aplica o reajuste de um aniversário que já chegou.
    ///
    /// Sem as taxas da janela o reajuste fica pendente e a emissão segue com o
    /// valor antigo até a tabela ser completada.
    ///
    /// - `id`: Contrato
    ///
    /// Rota: `POST /v1/pay/contracts/{id}/readjust`
    #[inline]
    pub fn apply_readjust(
        &self,
        id: &str,
        body: &ContractReadjustApplyBody,
    ) -> Call<ContractReadjustResultDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/contracts/{id}/readjust",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Aprova o boletim: congela o preço de cada linha e o total.
    ///
    /// Pede uma permissão própria, separada de editar.
    ///
    /// - `id`: Contrato
    /// - `measurement_id`: Boletim
    ///
    /// Rota: `POST /v1/pay/contracts/{id}/measurements/{measurement_id}/approve`
    #[inline]
    pub fn approve_measurement(&self, id: &str, measurement_id: &str) -> Call<MeasurementDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/contracts/{id}/measurements/{measurement_id}/approve",
            &[&id, &measurement_id],
        )
    }

    /// Cria o contrato de uma assinatura.
    ///
    /// Uma assinatura tem no máximo um contrato. Plano fixo exige valor; plano
    /// apurado não aceita valor. O valor do contrato substitui o do plano a partir
    /// do próximo ciclo emitido.
    ///
    /// Rota: `POST /v1/pay/contracts`
    #[inline]
    pub fn create(&self, body: &ContractCreateBody) -> Call<ContractDetailDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/contracts", &[]);
        call.set_json(body);
        call
    }

    /// Abre o boletim de um mês (um por mês), em rascunho.
    ///
    /// As linhas dizem item e quantidade medida. Mês que já tem boletim responde
    /// `409`; enquanto em rascunho, o boletim pode ser trocado inteiro.
    ///
    /// - `id`: Contrato
    ///
    /// Rota: `POST /v1/pay/contracts/{id}/measurements`
    #[inline]
    pub fn create_measurement(
        &self,
        id: &str,
        body: &MeasurementCreateBody,
    ) -> Call<MeasurementDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/contracts/{id}/measurements",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Um boletim com as linhas e o total.
    ///
    /// Em rascunho, o preço de cada linha é o atual do item; depois da aprovação,
    /// é o que ficou congelado nela.
    ///
    /// - `id`: Contrato
    /// - `measurement_id`: Boletim
    ///
    /// Rota: `GET /v1/pay/contracts/{id}/measurements/{measurement_id}`
    #[inline]
    pub fn get_measurement(&self, id: &str, measurement_id: &str) -> Call<MeasurementDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/contracts/{id}/measurements/{measurement_id}",
            &[&id, &measurement_id],
        )
    }

    /// Um contrato com itens e os últimos eventos.
    ///
    /// Traz os termos vigentes, os itens medíveis e o histórico mais recente.
    /// Contrato de organização fora do alcance do chamador responde `404`, como
    /// se não existisse.
    ///
    /// - `id`: Contrato
    ///
    /// Rota: `GET /v1/pay/contracts/{id}`
    #[inline]
    pub fn get_one(&self, id: &str) -> Call<ContractDetailDto> {
        Call::json(&self.0, Method::GET, "/v1/pay/contracts/{id}", &[&id])
    }

    /// Contratos das organizações do escopo, do mais novo para o mais antigo.
    ///
    /// Filtra por organização ou por assinatura e pagina por cursor
    /// (`page_token`). Sem `organization_id`, traz todas as organizações que o
    /// chamador alcança.
    ///
    /// Rota: `GET /v1/pay/contracts`
    #[inline]
    pub fn list(&self) -> ops::ContractsList {
        ops::ContractsList(Call::json(&self.0, Method::GET, "/v1/pay/contracts", &[]))
    }

    /// Boletins de medição do contrato, sem as linhas.
    ///
    /// Um boletim por mês medido. As linhas e o total de cada um vêm no detalhe
    /// do boletim.
    ///
    /// - `id`: Contrato
    ///
    /// Rota: `GET /v1/pay/contracts/{id}/measurements`
    #[inline]
    pub fn list_measurements(&self, id: &str) -> Call<MeasurementListDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/contracts/{id}/measurements",
            &[&id],
        )
    }

    /// Meses gravados de um índice (IPCA, IGP-M ou INPC) num intervalo.
    ///
    /// A tabela é do tenant: quem administra grava a variação mensal publicada.
    ///
    /// Rota: `GET /v1/pay/index-rates`
    #[inline]
    pub fn list_rates(
        &self,
        index: PayContractPriceIndex,
        from: &str,
        to: &str,
    ) -> Call<IndexRateListDto> {
        let mut call = Call::json(&self.0, Method::GET, "/v1/pay/index-rates", &[]);
        call.set_query("index", &index);
        call.set_query("from", &from);
        call.set_query("to", &to);
        call
    }

    /// Registra a não renovação do contrato.
    ///
    /// Dentro do aviso prévio o contrato acaba no fim do termo corrente; fora
    /// dele, no fim do termo seguinte.
    ///
    /// - `id`: Contrato
    ///
    /// Rota: `POST /v1/pay/contracts/{id}/non-renewal`
    #[inline]
    pub fn non_renewal(&self, id: &str) -> Call<ContractDetailDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/contracts/{id}/non-renewal",
            &[&id],
        )
    }

    /// Calcula o reajuste do próximo aniversário sem gravar nada.
    ///
    /// `missing` lista os meses da janela que faltam na tabela do índice.
    ///
    /// - `id`: Contrato
    ///
    /// Rota: `POST /v1/pay/contracts/{id}/readjust/preview`
    #[inline]
    pub fn preview_readjust(&self, id: &str) -> Call<ContractReadjustPreviewDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/contracts/{id}/readjust/preview",
            &[&id],
        )
    }

    /// Grava meses de um índice de reajuste (IPCA, IGP-M ou INPC).
    ///
    /// Mês repetido troca o valor. O reajuste que estava pendente por falta de
    /// taxa não se aplica sozinho: entra no próximo ciclo ou ao reajustar à mão.
    ///
    /// Rota: `PUT /v1/pay/index-rates`
    #[inline]
    pub fn put_rates(&self, body: &IndexRatesBody) -> Call<IndexRateListDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/pay/index-rates", &[]);
        call.set_json(body);
        call
    }

    /// Altera ou inativa um item do contrato.
    ///
    /// Boletim já aprovado guarda o preço que valia na aprovação; o rascunho usa
    /// o preço vivo do item, então a mudança alcança os rascunhos abertos.
    ///
    /// - `id`: Contrato
    /// - `item_id`: Item
    ///
    /// Rota: `PATCH /v1/pay/contracts/{id}/items/{item_id}`
    #[inline]
    pub fn update_item(
        &self,
        id: &str,
        item_id: &str,
        body: &ContractItemUpdateBody,
    ) -> Call<ContractItemDto> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/pay/contracts/{id}/items/{item_id}",
            &[&id, &item_id],
        );
        call.set_json(body);
        call
    }

    /// Troca a observação e as linhas de um boletim em rascunho.
    ///
    /// As linhas enviadas substituem todas as anteriores. Boletim já aprovado não
    /// muda e responde `412`.
    ///
    /// - `id`: Contrato
    /// - `measurement_id`: Boletim
    ///
    /// Rota: `PUT /v1/pay/contracts/{id}/measurements/{measurement_id}`
    #[inline]
    pub fn update_measurement(
        &self,
        id: &str,
        measurement_id: &str,
        body: &MeasurementUpdateBody,
    ) -> Call<MeasurementDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/pay/contracts/{id}/measurements/{measurement_id}",
            &[&id, &measurement_id],
        );
        call.set_json(body);
        call
    }

    /// Troca os termos do contrato (aditivo).
    ///
    /// Vale a partir do próximo ciclo emitido; ciclo já emitido não muda. Número
    /// de contrato repetido ou duas alterações ao mesmo tempo respondem `409`.
    ///
    /// - `id`: Contrato
    ///
    /// Rota: `PUT /v1/pay/contracts/{id}`
    #[inline]
    pub fn update_one(&self, id: &str, body: &ContractUpdateBody) -> Call<ContractDetailDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/pay/contracts/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `pay.cost_centers`. Acesso: `fz.pay().cost_centers()`.
#[derive(Debug, Clone)]
pub struct CostCenters(pub(crate) Ferrazio);

impl CostCenters {
    /// Cria um Centro de Custo.
    ///
    /// Retorna `201 Created` com o `CostCenterDto`.
    /// Retorna `409 Conflict` se o `code` já existe no escopo.
    ///
    /// Rota: `POST /v1/pay/cost-centers`
    #[inline]
    pub fn create(&self, body: &CreateCostCenterBody) -> Call<CostCenterDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/cost-centers", &[]);
        call.set_json(body);
        call
    }

    /// Remove um Centro de Custo via soft-delete.
    ///
    /// Retorna `204 No Content` em sucesso.
    /// Retorna `404` se não encontrado no escopo do tenant.
    ///
    /// - `id`: Centro
    ///
    /// Rota: `DELETE /v1/pay/cost-centers/{id}`
    #[inline]
    pub fn delete_one(&self, id: &str) -> Call<()> {
        Call::empty(&self.0, Method::DELETE, "/v1/pay/cost-centers/{id}", &[&id])
    }

    /// Lista Centros de Custo do tenant com paginação por cursor.
    ///
    /// Retorna `200 OK` com `CostCentersListDto`.
    ///
    /// Rota: `GET /v1/pay/cost-centers`
    #[inline]
    pub fn list(&self) -> ops::CostCentersList {
        ops::CostCentersList(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/cost-centers",
            &[],
        ))
    }

    /// Retorna a árvore completa de Centros de Custo em formato plano ordenado por `code`.
    ///
    /// A hierarquia pode ser reconstruída pelo cliente via `parent_id`. Retorna `200 OK`.
    /// Para listagem paginada use `GET /v1/pay/cost-centers`.
    ///
    /// Rota: `GET /v1/pay/cost-centers/tree`
    #[inline]
    pub fn tree(&self) -> ops::CostCentersTree {
        ops::CostCentersTree(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/cost-centers/tree",
            &[],
        ))
    }

    /// Atualiza o nome de um Centro de Custo (PATCH).
    ///
    /// Retorna `200 OK` com o `CostCenterDto` atualizado.
    /// Retorna `404` se não encontrado no escopo do tenant.
    ///
    /// - `id`: Centro
    ///
    /// Rota: `PATCH /v1/pay/cost-centers/{id}`
    #[inline]
    pub fn update(&self, id: &str, body: &UpdateCostCenterBody) -> Call<CostCenterDto> {
        let mut call = Call::json(&self.0, Method::PATCH, "/v1/pay/cost-centers/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `pay.credit_policy`. Acesso: `fz.pay().credit_policy()`.
#[derive(Debug, Clone)]
pub struct CreditPolicy(pub(crate) Ferrazio);

impl CreditPolicy {
    /// Consulta a Política de crédito do escopo. `found=false` = sem política (sem trava).
    /// Requer `pay.configuracoes.politica-credito.read`.
    ///
    /// Consulta a política em vigor no escopo.
    ///
    /// `found = false` significa **sem política**, ou seja sem trava de crédito: é
    /// resposta legítima e diferente de erro. Ler isso como falha faria a tela mostrar
    /// problema onde há apenas ausência de restrição.
    ///
    /// Rota: `GET /v1/pay/credit-policy`
    #[inline]
    pub fn get(&self) -> ops::CreditPolicyGet {
        ops::CreditPolicyGet(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/credit-policy",
            &[],
        ))
    }

    /// Define (upsert) a Política de crédito do escopo.
    /// Requer `pay.configuracoes.politica-credito.manage`.
    ///
    /// Grava, criando ou substituindo, a política de crédito do escopo: os limites que
    /// decidem se um cliente pode comprar a prazo.
    ///
    /// É configuração do escopo, não do cliente individual: o que muda por cliente é o
    /// saldo em aberto avaliado contra ela.
    ///
    /// Rota: `PUT /v1/pay/credit-policy`
    #[inline]
    pub fn set(&self, body: &SetCreditPolicyBody) -> Call<CreditPolicyDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/pay/credit-policy", &[]);
        call.set_json(body);
        call
    }
}

/// Rotas de `pay.dashboards`. Acesso: `fz.pay().dashboards()`.
#[derive(Debug, Clone)]
pub struct Dashboards(pub(crate) Ferrazio);

impl Dashboards {
    /// Ciclo financeiro - PMR, PMP e a diferenca entre eles.
    ///
    /// Rota: `GET /v1/pay/dashboards/cash-cycle`
    #[inline]
    pub fn cash_cycle(&self) -> ops::DashboardsCashCycle {
        ops::DashboardsCashCycle(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/dashboards/cash-cycle",
            &[],
        ))
    }

    /// Fluxo de Caixa Previsto (AR/AP em aberto, próximos N dias).
    ///
    /// Rota: `GET /v1/pay/dashboards/cash-flow-forecast`
    #[inline]
    pub fn cash_flow_forecast(
        &self,
        from_date: &str,
        to_date: &str,
    ) -> ops::DashboardsCashFlowForecast {
        let mut call = Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/dashboards/cash-flow-forecast",
            &[],
        );
        call.set_query("from_date", &from_date);
        call.set_query("to_date", &to_date);
        ops::DashboardsCashFlowForecast(call)
    }

    /// Fluxo de Caixa Realizado (janela ≤ 31 dias).
    ///
    /// Rota: `GET /v1/pay/dashboards/cash-flow-realized`
    #[inline]
    pub fn cash_flow_realized(
        &self,
        from_date: &str,
        to_date: &str,
    ) -> ops::DashboardsCashFlowRealized {
        let mut call = Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/dashboards/cash-flow-realized",
            &[],
        );
        call.set_query("from_date", &from_date);
        call.set_query("to_date", &to_date);
        ops::DashboardsCashFlowRealized(call)
    }

    /// DRE simples do mês corrente (revenue − expense = result).
    ///
    /// Rota: `GET /v1/pay/dashboards/dre-current`
    #[inline]
    pub fn dre_current(&self) -> ops::DashboardsDreCurrent {
        ops::DashboardsDreCurrent(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/dashboards/dre-current",
            &[],
        ))
    }

    /// Aging Report de Contas a Pagar (envelhecimento do AP em aberto).
    ///
    /// Rota: `GET /v1/pay/dashboards/payables-aging`
    #[inline]
    pub fn payables_aging(&self) -> ops::DashboardsPayablesAging {
        ops::DashboardsPayablesAging(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/dashboards/payables-aging",
            &[],
        ))
    }

    /// Snapshot de posição financeira (caixa + AR aberto + AP aberto = líquido).
    ///
    /// Rota: `GET /v1/pay/dashboards/position`
    #[inline]
    pub fn position(&self) -> ops::DashboardsPosition {
        ops::DashboardsPosition(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/dashboards/position",
            &[],
        ))
    }

    /// Aging Report de Contas a Receber (envelhecimento do AR em aberto).
    ///
    /// Rota: `GET /v1/pay/dashboards/receivables-aging`
    #[inline]
    pub fn receivables_aging(&self) -> ops::DashboardsReceivablesAging {
        ops::DashboardsReceivablesAging(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/dashboards/receivables-aging",
            &[],
        ))
    }
}

/// Rotas de `pay.debts`. Acesso: `fz.pay().debts()`.
#[derive(Debug, Clone)]
pub struct Debts(pub(crate) Ferrazio);

impl Debts {
    /// Cancela um contrato sem título vivo (nenhum gerado, ou todos cancelados).
    ///
    /// Com algum título vivo a resposta é 412: cancele os títulos em contas a
    /// pagar antes. O contrato cancelado continua legível e sai da posição.
    ///
    /// - `id`: Contrato de dívida
    ///
    /// Rota: `POST /v1/pay/debts/{id}/cancel`
    #[inline]
    pub fn cancel(&self, id: &str) -> Call<DebtContractDetailDto> {
        Call::json(&self.0, Method::POST, "/v1/pay/debts/{id}/cancel", &[&id])
    }

    /// Cadastra um contrato e grava o cronograma (nenhum título nasce aqui).
    ///
    /// O cronograma sai dos termos (principal, taxa, sistema de amortização,
    /// parcelas e datas) e fica gravado junto do contrato. Os títulos a pagar só
    /// nascem depois, sob pedido, em `POST /v1/pay/debts/{id}/payables`.
    ///
    /// Rota: `POST /v1/pay/debts`
    #[inline]
    pub fn create(&self, body: &DebtCreateBody) -> ops::DebtsCreate {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/debts", &[]);
        call.set_json(body);
        ops::DebtsCreate(call)
    }

    /// Gera os títulos a pagar (amortização e juros) das parcelas que vencem até
    /// `through`; parcela com título vivo fica como está, título cancelado é
    /// substituído.
    ///
    /// Cada parcela gera dois títulos (amortização e juros) pelo mesmo caminho da
    /// tela de contas a pagar: credor, categoria, período fechado e alçada. A
    /// chave de idempotência é por parcela, então repetir o pedido ou retomar uma
    /// geração interrompida devolve os títulos que já existem.
    ///
    /// - `id`: Contrato de dívida
    ///
    /// Rota: `POST /v1/pay/debts/{id}/payables`
    #[inline]
    pub fn generate_payables(
        &self,
        id: &str,
        body: &DebtGenerateBody,
    ) -> Call<DebtPayablesGeneratedDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/debts/{id}/payables", &[&id]);
        call.set_json(body);
        call
    }

    /// Lê um contrato com as parcelas e a posição de hoje.
    ///
    /// A posição (saldo devedor, juros a vencer, atraso) é calculada na hora a
    /// partir dos títulos. Contrato fora da vista da sessão responde 404.
    ///
    /// - `id`: Contrato de dívida
    ///
    /// Rota: `GET /v1/pay/debts/{id}`
    #[inline]
    pub fn get_one(&self, id: &str) -> Call<DebtContractDetailDto> {
        Call::json(&self.0, Method::GET, "/v1/pay/debts/{id}", &[&id])
    }

    /// Lista os contratos da sessão (mais novos primeiro).
    ///
    /// Sessão presa a uma organização vê só os contratos dela. Os cancelados ficam
    /// de fora, a menos que `include_cancelled` seja verdadeiro.
    ///
    /// Rota: `GET /v1/pay/debts`
    #[inline]
    pub fn list(&self) -> ops::DebtsList {
        ops::DebtsList(Call::json(&self.0, Method::GET, "/v1/pay/debts", &[]))
    }

    /// Posição consolidada de uma moeda: saldo devedor, custo médio ponderado da
    /// dívida e, com o capital próprio informado, o WACC.
    ///
    /// Soma os contratos ativos da moeda pedida. O WACC só sai com `equity` e
    /// `cost_of_equity_percent`; `tax_rate_percent` desconta o benefício fiscal dos
    /// juros. Acima de 2000 contratos ativos a resposta é 412.
    ///
    /// Rota: `GET /v1/pay/debts/portfolio`
    #[inline]
    pub fn portfolio(&self) -> ops::DebtsPortfolio {
        ops::DebtsPortfolio(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/debts/portfolio",
            &[],
        ))
    }

    /// Cronograma de um contrato sem gravar nada.
    ///
    /// Usa as mesmas regras do cadastro, para conferir parcelas e juros antes de
    /// criar o contrato. Taxa anual vira a mensal equivalente composta.
    ///
    /// Rota: `POST /v1/pay/debts/simulate`
    #[inline]
    pub fn simulate(&self, body: &DebtSimulateBody) -> Call<DebtScheduleDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/debts/simulate", &[]);
        call.set_json(body);
        call
    }

    /// Troca o prazo (parcelas e primeiro vencimento) e refaz o cronograma com o
    /// mesmo principal, taxa e sistema.
    ///
    /// Só antes do primeiro título gerado: depois dele a resposta é 412
    /// (`debt_has_payables`). Contrato cancelado também é 412 (`debt_cancelled`).
    ///
    /// - `id`: Contrato de dívida
    ///
    /// Rota: `PUT /v1/pay/debts/{id}/term`
    #[inline]
    pub fn update_term(&self, id: &str, body: &PayDebtTermInput) -> Call<DebtContractDetailDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/pay/debts/{id}/term", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `pay.financial_accounts`. Acesso: `fz.pay().financial_accounts()`.
#[derive(Debug, Clone)]
pub struct FinancialAccounts(pub(crate) Ferrazio);

impl FinancialAccounts {
    /// Fecha uma conta gráfica (transição para status `closed`).
    ///
    /// Operação irreversível - a API rejeita wallets ativas na conta.
    /// Retorna `204 No Content` em sucesso.
    /// Retorna `404` se a conta não existir ou não pertencer ao tenant.
    ///
    /// - `id`: Conta gráfica
    ///
    /// Rota: `DELETE /v1/pay/financial-accounts/{id}`
    #[inline]
    pub fn close(&self, id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/pay/financial-accounts/{id}",
            &[&id],
        )
    }

    /// Cria uma nova conta gráfica financeira.
    ///
    /// Retorna `201 Created` com o `FinancialAccountDto`.
    /// Retorna `409 Conflict` se viola unicidade de conta padrão.
    ///
    /// Rota: `POST /v1/pay/financial-accounts`
    #[inline]
    pub fn create(&self, body: &CreateFinancialAccountBody) -> Call<FinancialAccountDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/financial-accounts", &[]);
        call.set_json(body);
        call
    }

    /// Recupera uma conta gráfica pelo Snowflake.
    ///
    /// Retorna `200 OK` com `FinancialAccountDto`.
    /// Retorna `404 Not Found` se não existir ou não pertencer ao tenant.
    ///
    /// - `id`: Conta gráfica
    ///
    /// Rota: `GET /v1/pay/financial-accounts/{id}`
    #[inline]
    pub fn get_one(&self, id: &str) -> Call<FinancialAccountDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/financial-accounts/{id}",
            &[&id],
        )
    }

    /// Lista contas gráficas do tenant com paginação por cursor (keyset).
    ///
    /// Retorna `200 OK` com `FinancialAccountsListDto`.
    ///
    /// Rota: `GET /v1/pay/financial-accounts`
    #[inline]
    pub fn list(&self) -> ops::FinancialAccountsList {
        ops::FinancialAccountsList(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/financial-accounts",
            &[],
        ))
    }

    /// Atualiza parcialmente uma conta gráfica (PATCH).
    ///
    /// Apenas `name` e `is_default` são mutáveis. Retorna `200 OK` com o
    /// `FinancialAccountDto` atualizado. Retorna `404` se não encontrada.
    ///
    /// - `id`: Conta gráfica
    ///
    /// Rota: `PATCH /v1/pay/financial-accounts/{id}`
    #[inline]
    pub fn update(&self, id: &str, body: &UpdateFinancialAccountBody) -> Call<FinancialAccountDto> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/pay/financial-accounts/{id}",
            &[&id],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `pay.financial_settings`. Acesso: `fz.pay().financial_settings()`.
#[derive(Debug, Clone)]
pub struct FinancialSettings(pub(crate) Ferrazio);

impl FinancialSettings {
    /// Remove o desconto de um meio de pagamento.
    ///
    /// O meio deixa de ter desconto no escopo; a regra do tenant, se houver, volta
    /// a valer para a organização.
    ///
    /// Rota: `DELETE /v1/pay/financial-settings/method-discounts`
    #[inline]
    pub fn delete_discount(&self, method: PayPinMethod) -> ops::FinancialSettingsDeleteDiscount {
        let mut call = Call::json(
            &self.0,
            Method::DELETE,
            "/v1/pay/financial-settings/method-discounts",
            &[],
        );
        call.set_query("method", &method);
        ops::FinancialSettingsDeleteDiscount(call)
    }

    /// Remove a fixação de um adquirente.
    ///
    /// O método e a modalidade voltam a ser escolhidos pelo menor custo.
    ///
    /// Rota: `DELETE /v1/pay/financial-settings/acquirer-pins`
    #[inline]
    pub fn delete_pin(
        &self,
        method: PayPinMethod,
        modality: PayChargeModality,
    ) -> ops::FinancialSettingsDeletePin {
        let mut call = Call::json(
            &self.0,
            Method::DELETE,
            "/v1/pay/financial-settings/acquirer-pins",
            &[],
        );
        call.set_query("method", &method);
        call.set_query("modality", &modality);
        ops::FinancialSettingsDeletePin(call)
    }

    /// Consulta a Configuração financeira de atraso resolvida para o escopo
    /// (org→tenant). `found = false` quando nenhum escopo tem configuração.
    /// Permissão `pay.configuracoes.config-financeira.read`.
    ///
    /// Devolve a configuração **já resolvida** para o escopo, aplicando a precedência
    /// organização sobre tenant, para que o cliente não reimplemente a cascata.
    ///
    /// `found = false` significa que nenhum dos escopos tem configuração.
    ///
    /// Rota: `GET /v1/pay/financial-settings`
    #[inline]
    pub fn get(&self) -> ops::FinancialSettingsGet {
        ops::FinancialSettingsGet(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/financial-settings",
            &[],
        ))
    }

    /// Lê a política de parcelamento do escopo e a que vale nas vendas.
    ///
    /// Sem política gravada o parcelamento fica desligado (só à vista): um lojista
    /// que nunca configurou não passa a pagar a taxa de 12x sem saber.
    ///
    /// Rota: `GET /v1/pay/financial-settings/installments`
    #[inline]
    pub fn get_policy(&self) -> ops::FinancialSettingsGetPolicy {
        ops::FinancialSettingsGetPolicy(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/financial-settings/installments",
            &[],
        ))
    }

    /// Lista os adquirentes que o lojista pode escolher para o método, com a tarifa
    /// de cada um - escolher adquirente é escolher custo, então o preço
    /// vem junto. Permissão `pay.configuracoes.config-financeira.read`.
    ///
    /// Lista os adquirentes que o lojista pode escolher para aquele método de
    /// pagamento, com a tarifa de cada um.
    ///
    /// O preço vem junto porque escolher adquirente é escolher custo, e uma lista sem
    /// tarifa faria a escolha parecer indiferente.
    ///
    /// Rota: `GET /v1/pay/financial-settings/acquiring-options`
    #[inline]
    pub fn list_acquiring_options(
        &self,
        method: PayAcquiringMethod,
    ) -> ops::FinancialSettingsListAcquiringOptions {
        let mut call = Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/financial-settings/acquiring-options",
            &[],
        );
        call.set_query("method", &method);
        ops::FinancialSettingsListAcquiringOptions(call)
    }

    /// Lê o desconto por meio de pagamento do escopo e o que vale nas vendas.
    ///
    /// Uma regra por meio. Meio sem regra não tem desconto.
    ///
    /// Rota: `GET /v1/pay/financial-settings/method-discounts`
    #[inline]
    pub fn list_discounts(&self) -> ops::FinancialSettingsListDiscounts {
        ops::FinancialSettingsListDiscounts(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/financial-settings/method-discounts",
            &[],
        ))
    }

    /// Lista os adquirentes fixados no escopo.
    ///
    /// Uma linha por método e modalidade. Sem fixação o motor escolhe pelo menor
    /// custo.
    ///
    /// Rota: `GET /v1/pay/financial-settings/acquirer-pins`
    #[inline]
    pub fn list_pins(&self) -> ops::FinancialSettingsListPins {
        ops::FinancialSettingsListPins(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/financial-settings/acquirer-pins",
            &[],
        ))
    }

    /// Cota as opções de parcelamento de uma venda no cartão.
    ///
    /// Usa a mesma conta que a emissão refaz: teto efetivo, quem limitou, total e
    /// valor de cada parcela, com o repasse da taxa quando a política manda.
    ///
    /// Rota: `GET /v1/pay/financial-settings/installments/quote`
    #[inline]
    pub fn quote(&self, amount: &str) -> ops::FinancialSettingsQuote {
        let mut call = Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/financial-settings/installments/quote",
            &[],
        );
        call.set_query("amount", &amount);
        ops::FinancialSettingsQuote(call)
    }

    /// Grava (upsert) a Configuração financeira de atraso do escopo - override da
    /// organização sobre o tenant. Permissão
    /// `pay.configuracoes.config-financeira.manage`.
    ///
    /// Grava a configuração de atraso do escopo: multa, juros e carência aplicados a
    /// título vencido.
    ///
    /// A organização sobrepõe o tenant. Gravar na organização não altera o padrão do
    /// tenant, e é isso que permite uma filial ter política própria sem quebrar o resto
    /// do grupo.
    ///
    /// Rota: `PUT /v1/pay/financial-settings`
    #[inline]
    pub fn set(&self, body: &SetFinancialSettingsBody) -> Call<FinancialSettingsDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/pay/financial-settings", &[]);
        call.set_json(body);
        call
    }

    /// Grava o desconto de um meio de pagamento.
    ///
    /// Tipos: percentual, a cada R$ X R$ Y off, ou valor fixo, com teto e compra
    /// mínima opcionais, e a escolha de somar com o cupom ou valer o maior. A base
    /// são os produtos (sem frete). Vale para as vendas novas.
    ///
    /// Rota: `PUT /v1/pay/financial-settings/method-discounts`
    #[inline]
    pub fn set_discount(&self, body: &SetMethodDiscountBody) -> Call<MethodDiscountsDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/pay/financial-settings/method-discounts",
            &[],
        );
        call.set_json(body);
        call
    }

    /// Fixa um adquirente para um método e modalidade.
    ///
    /// Modalidade `single` ou `installments` (esta só no cartão). A fixação vence
    /// o menor custo.
    ///
    /// Rota: `PUT /v1/pay/financial-settings/acquirer-pins`
    #[inline]
    pub fn set_pin(&self, body: &SetAcquirerPinBody) -> Call<AcquirerPinDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/pay/financial-settings/acquirer-pins",
            &[],
        );
        call.set_json(body);
        call
    }

    /// Grava a política de parcelamento do escopo.
    ///
    /// Campos: ligado, teto de parcelas, valor mínimo por parcela e a partir de
    /// qual parcela o comprador paga a taxa. Vale para as vendas novas.
    ///
    /// Rota: `PUT /v1/pay/financial-settings/installments`
    #[inline]
    pub fn set_policy(&self, body: &SetInstallmentPolicyBody) -> Call<InstallmentPolicyViewDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/pay/financial-settings/installments",
            &[],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `pay.fiscal_dispatch`. Acesso: `fz.pay().fiscal_dispatch()`.
#[derive(Debug, Clone)]
pub struct FiscalDispatch(pub(crate) Ferrazio);

impl FiscalDispatch {
    /// Cria uma Agenda de envio ao contador.
    ///
    /// Cria a agenda de envio de documentos fiscais ao contador: o que enviar, para
    /// quem e em que periodicidade.
    ///
    /// Rota: `POST /v1/pay/fiscal-dispatch-schedules`
    #[inline]
    pub fn create(
        &self,
        body: &CreateFiscalDispatchScheduleBody,
    ) -> Call<FiscalDispatchScheduleDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/fiscal-dispatch-schedules",
            &[],
        );
        call.set_json(body);
        call
    }

    /// Remove uma Agenda de envio ao contador.
    ///
    /// Remove a agenda. Envios já feitos continuam registrados; o que para é a
    /// programação dos próximos.
    ///
    /// - `id`: Agenda de envio
    ///
    /// Rota: `DELETE /v1/pay/fiscal-dispatch-schedules/{id}`
    #[inline]
    pub fn delete_one(&self, id: &str) -> Call<DeleteFiscalDispatchScheduleResultDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/pay/fiscal-dispatch-schedules/{id}",
            &[&id],
        )
    }

    /// Lista Agendas de envio do tenant com paginação por cursor.
    ///
    /// Lista as agendas de envio do tenant com paginação por cursor opaco.
    ///
    /// Rota: `GET /v1/pay/fiscal-dispatch-schedules`
    #[inline]
    pub fn list(&self) -> ops::FiscalDispatchList {
        ops::FiscalDispatchList(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/fiscal-dispatch-schedules",
            &[],
        ))
    }
}

/// Rotas de `pay.fiscal_periods`. Acesso: `fz.pay().fiscal_periods()`.
#[derive(Debug, Clone)]
pub struct FiscalPeriods(pub(crate) Ferrazio);

impl FiscalPeriods {
    /// Fecha a competência de um mês para a organização (upsert idempotente).
    ///
    /// Retorna `200 OK` com o `FiscalPeriodDto`.
    ///
    /// Rota: `POST /v1/pay/fiscal-periods/close`
    #[inline]
    pub fn close(&self, body: &FiscalPeriodBody) -> Call<FiscalPeriodDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/fiscal-periods/close", &[]);
        call.set_json(body);
        call
    }

    /// Fecha a competência de um intervalo de datas arbitrário (período flexível).
    ///
    /// Retorna `200 OK` com o `FiscalPeriodDto` (com `name`/`start_date`/`end_date`
    /// preenchidos).
    ///
    /// Rota: `POST /v1/pay/fiscal-periods/range`
    #[inline]
    pub fn close_range(&self, body: &CloseFiscalPeriodRangeBody) -> Call<FiscalPeriodDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/fiscal-periods/range", &[]);
        call.set_json(body);
        call
    }

    /// Lista períodos fiscais do escopo com paginação por cursor (mais recentes primeiro).
    ///
    /// Retorna `200 OK` com
    /// `FiscalPeriodsListDto`.
    ///
    /// Rota: `GET /v1/pay/fiscal-periods`
    #[inline]
    pub fn list(&self) -> ops::FiscalPeriodsList {
        ops::FiscalPeriodsList(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/fiscal-periods",
            &[],
        ))
    }

    /// Reabre um período fechado, mensal ou por intervalo (permissão restrita, RBAC).
    ///
    /// Retorna `200 OK` com o `FiscalPeriodDto`. Retorna `404` se o período nunca
    /// foi fechado no escopo.
    ///
    /// Rota: `POST /v1/pay/fiscal-periods/reopen`
    #[inline]
    pub fn reopen(&self, body: &ReopenFiscalPeriodBody) -> Call<FiscalPeriodDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/fiscal-periods/reopen", &[]);
        call.set_json(body);
        call
    }
}

/// Rotas de `pay.fiscal_plans`. Acesso: `fz.pay().fiscal_plans()`.
#[derive(Debug, Clone)]
pub struct FiscalPlans(pub(crate) Ferrazio);

impl FiscalPlans {
    /// Cria um Plano fiscal.
    ///
    /// Cria o plano fiscal do tenant: regime tributário e impostos ativos, com
    /// vigência.
    ///
    /// A vigência é o ponto: mudança de regime não reescreve o passado, ela começa a
    /// valer a partir de uma data.
    ///
    /// Rota: `POST /v1/pay/fiscal-plans`
    #[inline]
    pub fn create(&self, body: &CreateFiscalPlanBody) -> Call<FiscalPlanDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/fiscal-plans", &[]);
        call.set_json(body);
        call
    }

    /// Remove um Plano fiscal.
    ///
    /// Remove um plano fiscal do cadastro. O que já foi calculado sob ele não é
    /// recalculado.
    ///
    /// - `id`: Plano fiscal
    ///
    /// Rota: `DELETE /v1/pay/fiscal-plans/{id}`
    #[inline]
    pub fn delete_one(&self, id: &str) -> Call<DeleteFiscalPlanResultDto> {
        Call::json(&self.0, Method::DELETE, "/v1/pay/fiscal-plans/{id}", &[&id])
    }

    /// Lista Planos fiscais do tenant com paginação por cursor.
    ///
    /// Lista os planos fiscais do tenant com paginação por cursor opaco, incluindo os
    /// de vigência encerrada, que são o que explica o cálculo de períodos anteriores.
    ///
    /// Rota: `GET /v1/pay/fiscal-plans`
    #[inline]
    pub fn list(&self) -> ops::FiscalPlansList {
        ops::FiscalPlansList(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/fiscal-plans",
            &[],
        ))
    }
}

/// Rotas de `pay.fixed_assets`. Acesso: `fz.pay().fixed_assets()`.
#[derive(Debug, Clone)]
pub struct FixedAssets(pub(crate) Ferrazio);

impl FixedAssets {
    /// Cadastra um bem. Não lança a aquisição.
    ///
    /// Grava código, datas de aquisição e de início de uso, custo, residual, vida
    /// útil em meses, as contas do bem, da depreciação acumulada e da despesa e o
    /// centro de custo. A depreciação começa no mês do início de uso.
    ///
    /// Rota: `POST /v1/pay/fixed-assets`
    #[inline]
    pub fn create(&self, body: &FixedAssetCreateBody) -> Call<FixedAssetDetailDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/fixed-assets", &[]);
        call.set_json(body);
        call
    }

    /// Apaga um bem que ainda não tem mês lançado.
    ///
    /// Bem com qualquer mês lançado não apaga: baixe-o.
    ///
    /// - `id`: Bem
    ///
    /// Rota: `DELETE /v1/pay/fixed-assets/{id}`
    #[inline]
    pub fn delete_one(&self, id: &str) -> Call<FixedAssetDeletedDto> {
        Call::json(&self.0, Method::DELETE, "/v1/pay/fixed-assets/{id}", &[&id])
    }

    /// Baixa um bem: lança os meses que faltam e leva o valor contábil restante
    /// para a conta de despesa informada.
    ///
    /// O bem passa a baixado e não deprecia mais. O lançamento da baixa sai na data
    /// informada.
    ///
    /// - `id`: Bem
    ///
    /// Rota: `POST /v1/pay/fixed-assets/{id}/dispose`
    #[inline]
    pub fn dispose(&self, id: &str, body: &FixedAssetDisposeBody) -> Call<FixedAssetDisposeDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/fixed-assets/{id}/dispose",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Um bem com os meses lançados.
    ///
    /// Cada mês lançado traz o valor depreciado e o lançamento contábil que o
    /// gravou.
    ///
    /// - `id`: Bem
    ///
    /// Rota: `GET /v1/pay/fixed-assets/{id}`
    #[inline]
    pub fn get_one(&self, id: &str) -> Call<FixedAssetDetailDto> {
        Call::json(&self.0, Method::GET, "/v1/pay/fixed-assets/{id}", &[&id])
    }

    /// Lista os bens, mais novos primeiro.
    ///
    /// Paginado por cursor; filtra por situação (ativo ou baixado) e pela
    /// organização, só ela ou a subárvore. Cada bem traz a depreciação lançada até
    /// agora.
    ///
    /// Rota: `GET /v1/pay/fixed-assets`
    #[inline]
    pub fn list(&self) -> ops::FixedAssetsList {
        ops::FixedAssetsList(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/fixed-assets",
            &[],
        ))
    }

    /// Lança a depreciação pendente de todos os bens ativos até o mês pedido.
    /// Repetir não duplica; período fechado vira `skipped`.
    ///
    /// Devolve os meses lançados, os pulados com o motivo e a soma. Quando o teto
    /// da rodada para antes do fim, `more_pending` vem verdadeiro: rode de novo.
    ///
    /// Rota: `POST /v1/pay/fixed-assets/depreciation-runs`
    #[inline]
    pub fn run_depreciation(&self, body: &FixedAssetRunBody) -> Call<FixedAssetRunDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/fixed-assets/depreciation-runs",
            &[],
        );
        call.set_json(body);
        call
    }

    /// Edita um bem. Cronograma só antes do primeiro mês lançado.
    ///
    /// Campo ausente fica como está. Nome e código mudam sempre; datas, custo,
    /// residual, vida útil e contas só antes do primeiro mês lançado.
    ///
    /// - `id`: Bem
    ///
    /// Rota: `PATCH /v1/pay/fixed-assets/{id}`
    #[inline]
    pub fn update(&self, id: &str, body: &FixedAssetUpdateBody) -> Call<FixedAssetDetailDto> {
        let mut call = Call::json(&self.0, Method::PATCH, "/v1/pay/fixed-assets/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `pay.holding`. Acesso: `fz.pay().holding()`.
#[derive(Debug, Clone)]
pub struct Holding(pub(crate) Ferrazio);

impl Holding {
    /// Cria um Pagamento a sócio.
    ///
    /// Registra um pagamento a sócio: pró-labore, distribuição de lucros ou remessa à
    /// holding.
    ///
    /// São naturezas distintas de propósito, porque cada uma tem tratamento tributário
    /// e contábil próprio, e tratá-las como uma retirada genérica esconde exatamente a
    /// diferença que o contador precisa ver.
    ///
    /// Rota: `POST /v1/pay/socio-payments`
    #[inline]
    pub fn create(&self, body: &CreateSocioPaymentBody) -> Call<SocioPaymentDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/socio-payments", &[]);
        call.set_json(body);
        call
    }

    /// Remove um Pagamento a sócio.
    ///
    /// Remove o registro de pagamento a sócio.
    ///
    /// Remover o registro não desfaz lançamento já efetuado no razão: estorno de
    /// lançamento é operação do ledger, não deste cadastro.
    ///
    /// - `id`: Pagamento a sócio
    ///
    /// Rota: `DELETE /v1/pay/socio-payments/{id}`
    #[inline]
    pub fn delete_one(&self, id: &str) -> Call<DeleteSocioPaymentResultDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/pay/socio-payments/{id}",
            &[&id],
        )
    }

    /// Lista Pagamentos a sócio do tenant com paginação por cursor.
    ///
    /// Lista os pagamentos a sócio do tenant com paginação por cursor opaco.
    ///
    /// Rota: `GET /v1/pay/socio-payments`
    #[inline]
    pub fn list(&self) -> ops::HoldingList {
        ops::HoldingList(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/socio-payments",
            &[],
        ))
    }
}

/// Rotas de `pay.ledger`. Acesso: `fz.pay().ledger()`.
#[derive(Debug, Clone)]
pub struct Ledger(pub(crate) Ferrazio);

impl Ledger {
    /// Detalhe completo de uma operação - todas as pernas (inclui wallets externas).
    ///
    /// Devolve a operação com **todas as pernas**, inclusive as de carteiras externas.
    ///
    /// É a visão que fecha: em partidas dobradas, uma operação só é conferível quando
    /// todas as pernas estão à vista, e esconder a perna externa faria a soma parecer
    /// errada sem que houvesse erro.
    ///
    /// - `id`: ID da operação
    ///
    /// Rota: `GET /v1/pay/operations/{id}`
    #[inline]
    pub fn get_operation(&self, id: &str) -> Call<FullOperationDto> {
        Call::json(&self.0, Method::GET, "/v1/pay/operations/{id}", &[&id])
    }

    /// Lista as operações financeiras do tenant com paginação por cursor e filtros.
    ///
    /// Ordem
    /// decrescente por id (mais recentes primeiro). Filtros opcionais: organização
    /// (as operações de escopo tenant - org `NULL`, ex. liquidações de PSP - sempre
    /// entram), carteira, pessoa, adquirente, tipo e intervalo de datas. Cada item
    /// traz agregados de exibição (valor movimentado, moeda, nº de pernas).
    /// Retorna `200 OK`.
    ///
    /// Rota: `GET /v1/pay/operations`
    #[inline]
    pub fn list_operations(&self) -> ops::LedgerListOperations {
        ops::LedgerListOperations(Call::json(&self.0, Method::GET, "/v1/pay/operations", &[]))
    }

    /// Lança uma operação financeira no ledger de dupla entrada.
    ///
    /// Retorna `201 Created` com o `FinancialOperationDto`, criado agora ou já
    /// lançado pela mesma `idempotency_key`. Retorna `412 Precondition Failed` em
    /// saldo insuficiente ou transição de estado inválida e `422` se as entradas
    /// não somam zero.
    ///
    /// Rota: `POST /v1/pay/operations`
    #[inline]
    pub fn post_operation(&self, body: &PostOperationBody) -> Call<FinancialOperationDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/operations", &[]);
        call.set_json(body);
        call
    }

    /// Estorna uma operação financeira existente.
    ///
    /// Cria uma nova `FinancialOperation` com entradas invertidas (créditos viram
    /// débitos e vice-versa). A operação original deve estar em status `success`.
    /// Retorna `201 Created` com o `FinancialOperationDto` do estorno.
    /// Retorna `404` se a operação original não existir.
    /// Retorna `412` se a operação não estiver em `success`.
    ///
    /// - `id`: Operação original
    ///
    /// Rota: `POST /v1/pay/operations/{id}/reverse`
    #[inline]
    pub fn reverse_operation(
        &self,
        id: &str,
        body: &ReverseOperationBody,
    ) -> Call<FinancialOperationDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/operations/{id}/reverse",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Retorna o total de entradas, saídas e saldo líquido por moeda no tenant.
    ///
    /// Visão administrativa - mostra a posição agregada de todas as wallets do
    /// tenant agrupada por moeda ISO 4217. Retorna `200 OK` com `SystemTotalsDto`.
    ///
    /// Rota: `GET /v1/pay/system-totals`
    #[inline]
    pub fn system_totals(&self) -> Call<SystemTotalsDto> {
        Call::json(&self.0, Method::GET, "/v1/pay/system-totals", &[])
    }

    /// Retorna o extrato (lançamentos com saldo corrente) de uma wallet, paginado
    /// por cursor.
    ///
    /// Linhas são retornadas em ordem decrescente de `id` (mais recentes primeiro);
    /// o cursor avança para o passado. `running_balance` em cada linha representa o
    /// saldo acumulado calculado via window function pela API - independe da
    /// página. Retorna `200 OK` com `StatementResponseDto` (`next_page_token` vazio
    /// = última página). Retorna `404` se a wallet não existir ou não pertencer ao
    /// tenant.
    ///
    /// - `wallet_id`: Wallet
    ///
    /// Rota: `GET /v1/pay/wallets/{wallet_id}/statement`
    #[inline]
    pub fn wallet_statement(&self, wallet_id: &str) -> ops::LedgerWalletStatement {
        ops::LedgerWalletStatement(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/wallets/{wallet_id}/statement",
            &[&wallet_id],
        ))
    }
}

/// Rotas de `pay.party_terms`. Acesso: `fz.pay().party_terms()`.
#[derive(Debug, Clone)]
pub struct PartyTerms(pub(crate) Ferrazio);

impl PartyTerms {
    /// Apaga a ficha do escopo; a da empresa volta a valer, se houver.
    ///
    /// Sem nenhuma ficha, valem a política de crédito e os prazos padrão.
    ///
    /// - `person_id`: Pessoa
    ///
    /// Rota: `DELETE /v1/pay/party-terms/{person_id}`
    #[inline]
    pub fn delete_one(&self, person_id: &str) -> ops::PartyTermsDeleteOne {
        ops::PartyTermsDeleteOne(Call::json(
            &self.0,
            Method::DELETE,
            "/v1/pay/party-terms/{person_id}",
            &[&person_id],
        ))
    }

    /// A ficha que vale para a pessoa e a posição de crédito dela.
    ///
    /// A posição de crédito soma o que está em aberto, o maior atraso e quanto
    /// ainda cabe no limite, e diz se um título novo seria aceito agora.
    ///
    /// - `person_id`: Pessoa
    ///
    /// Rota: `GET /v1/pay/party-terms/{person_id}`
    #[inline]
    pub fn get_one(&self, person_id: &str) -> ops::PartyTermsGetOne {
        ops::PartyTermsGetOne(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/party-terms/{person_id}",
            &[&person_id],
        ))
    }

    /// Fichas que valem no escopo, uma por pessoa, em ordem de pessoa.
    ///
    /// A ficha guarda limite e bloqueio de crédito do cliente, prazo de vencimento
    /// da venda, condição de pagamento e prazo de entrega do fornecedor. Paginado
    /// por cursor.
    ///
    /// Rota: `GET /v1/pay/party-terms`
    #[inline]
    pub fn list(&self) -> ops::PartyTermsList {
        ops::PartyTermsList(Call::json(&self.0, Method::GET, "/v1/pay/party-terms", &[]))
    }

    /// Grava a ficha da pessoa no escopo, trocando a anterior inteira.
    ///
    /// O escopo é a empresa ou uma organização; a da organização prevalece sobre a
    /// da empresa.
    ///
    /// - `person_id`: Pessoa
    ///
    /// Rota: `PUT /v1/pay/party-terms/{person_id}`
    #[inline]
    pub fn put_one(&self, person_id: &str, body: &PartyTermsBody) -> Call<PartyTermsViewDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/pay/party-terms/{person_id}",
            &[&person_id],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `pay.payables`. Acesso: `fz.pay().payables()`.
#[derive(Debug, Clone)]
pub struct Payables(pub(crate) Ferrazio);

impl Payables {
    /// Aplica encargos (multa/juros/desconto) a um título a pagar.
    ///
    /// Recalcula `amount = original_amount + interest + fine − discount`.
    /// Retorna `200 OK` com o `AccountsPayableDto` atualizado.
    ///
    /// - `id`: Title
    ///
    /// Rota: `POST /v1/pay/payables/{id}/apply-charges`
    #[inline]
    pub fn apply_charges(&self, id: &str, body: &ApplyChargesBody) -> Call<AccountsPayableDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/payables/{id}/apply-charges",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Linka (idempotente) um arquivo do cofre a um título a pagar.
    ///
    /// Vincula um arquivo do cofre ao título. O arquivo continua sendo do
    /// `archive`; aqui nasce só o vínculo.
    ///
    /// É idempotente: anexar o mesmo arquivo duas vezes não duplica o vínculo. O anexo
    /// fica marcado como gerenciado, e é por isso que a remoção comum dele no cofre é
    /// recusada: apagar o comprovante deixaria o título sem lastro.
    ///
    /// - `id`: ID do título a pagar
    ///
    /// Rota: `POST /v1/pay/payables/{id}/attachments`
    #[inline]
    pub fn attach(&self, id: &str, body: &AttachFileBody) -> Call<AttachmentDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/payables/{id}/attachments",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Cancela um título a pagar (transição para status `canceled`).
    ///
    /// Só é permitido em títulos com status `open` ou `overdue`.
    /// Retorna `204 No Content` em sucesso.
    ///
    /// - `id`: Title
    ///
    /// Rota: `POST /v1/pay/payables/{id}/cancel`
    #[inline]
    pub fn cancel(&self, id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::POST,
            "/v1/pay/payables/{id}/cancel",
            &[&id],
        )
    }

    /// Cancela em lote as parcelas `open`/`overdue` do grupo de parcelas ou da
    /// série do título a pagar âncora.
    ///
    /// Retorna `{ "canceled_count": N, "canceled_ids": [...] }`. Parcelas pagas,
    /// parcialmente pagas ou já canceladas ficam como estão. Cada parcela passa
    /// pelo mesmo cancelamento do título avulso.
    ///
    /// - `id`: ID de qualquer parcela do grupo (âncora)
    ///
    /// Rota: `POST /v1/pay/payables/{id}/series/cancel`
    #[inline]
    pub fn cancel_series(
        &self,
        id: &str,
        body: &CancelPayableSeriesBody,
    ) -> Call<PaySeriesCanceledDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/payables/{id}/series/cancel",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Cria um novo título a pagar com status inicial `open`.
    ///
    /// Retorna `201 Created` com o `AccountsPayableDto`.
    ///
    /// Rota: `POST /v1/pay/payables`
    #[inline]
    pub fn create(&self, body: &CreatePayableBody) -> Call<AccountsPayableDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/payables", &[]);
        call.set_json(body);
        call
    }

    /// Cria uma série de pagamentos recorrente: N títulos a pagar de valor fixo.
    ///
    /// Retorna `201 Created` com o grupo + os títulos gerados.
    ///
    /// Rota: `POST /v1/pay/payables/series`
    #[inline]
    pub fn create_series(
        &self,
        body: &CreateSeriesBody,
    ) -> Call<InstallmentPlanPayableResponseDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/payables/series", &[]);
        call.set_json(body);
        call
    }

    /// Desvincula (hard-delete do link) um anexo - não toca o blob no cofre.
    ///
    /// Remove o vínculo entre o anexo e o título, e apenas isso: o arquivo continua no
    /// cofre.
    ///
    /// A separação é deliberada. Desanexar é decisão financeira, apagar é decisão
    /// documental, e juntar as duas faria um clique no título destruir prova guardada.
    ///
    /// - `id`: ID do anexo (link)
    ///
    /// Rota: `DELETE /v1/pay/attachments/{id}`
    #[inline]
    pub fn detach(&self, id: &str) -> Call<()> {
        Call::empty(&self.0, Method::DELETE, "/v1/pay/attachments/{id}", &[&id])
    }

    /// Lê o plano de rateio de um título a pagar (keyset-paginado).
    ///
    /// Lê o rateio em vigor do título, paginado por cursor opaco.
    ///
    /// É o que explica em quais centros de custo aquele valor vai cair quando o título
    /// for baixado.
    ///
    /// - `id`: ID do título a pagar
    ///
    /// Rota: `GET /v1/pay/payables/{id}/allocations`
    #[inline]
    pub fn get_allocations(&self, id: &str) -> ops::PayablesGetAllocations {
        ops::PayablesGetAllocations(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/payables/{id}/allocations",
            &[&id],
        ))
    }

    /// Recupera um título a pagar pelo Snowflake (tenant-scoped).
    ///
    /// Retorna `200 OK` com `AccountsPayableDto`.
    ///
    /// - `id`: Title
    ///
    /// Rota: `GET /v1/pay/payables/{id}`
    #[inline]
    pub fn get_one(&self, id: &str) -> Call<AccountsPayableDto> {
        Call::json(&self.0, Method::GET, "/v1/pay/payables/{id}", &[&id])
    }

    /// `POST /v1/pay/payables/import` - títulos a pagar em aberto de uma planilha.
    ///
    /// Rota: `POST /v1/pay/payables/import`
    #[inline]
    pub fn import_open(&self, body: &SheetImportBody) -> Call<SheetImportReportDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/payables/import", &[]);
        call.set_json(body);
        call
    }

    /// Cria N parcelas de um título a pagar numa única transação.
    ///
    /// Cria as N parcelas do título numa única transação: ou todas nascem, ou nenhuma
    /// nasce.
    ///
    /// O atômico é o ponto. Metade de um parcelamento gravado é pior que nenhum, porque
    /// o saldo devedor fica errado e ninguém percebe olhando uma parcela isolada.
    ///
    /// Rota: `POST /v1/pay/payables/installment-plan`
    #[inline]
    pub fn installment_plan(
        &self,
        body: &CreatePayableInstallmentBody,
    ) -> Call<InstallmentPlanPayableResponseDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/payables/installment-plan",
            &[],
        );
        call.set_json(body);
        call
    }

    /// Lista títulos a pagar do tenant com paginação por cursor.
    ///
    /// Retorna `200 OK` com `PayablesListDto`.
    ///
    /// Rota: `GET /v1/pay/payables`
    #[inline]
    pub fn list(&self) -> ops::PayablesList {
        ops::PayablesList(Call::json(&self.0, Method::GET, "/v1/pay/payables", &[]))
    }

    /// Lista os anexos de um título a pagar (keyset-paginado).
    ///
    /// Lista os anexos do título, paginados por cursor opaco.
    ///
    /// Devolve o vínculo e os metadados; os bytes continuam saindo pelas rotas do
    /// cofre, que aplicam a ACL do arquivo.
    ///
    /// - `id`: ID do título a pagar
    ///
    /// Rota: `GET /v1/pay/payables/{id}/attachments`
    #[inline]
    pub fn list_attachments(&self, id: &str) -> ops::PayablesListAttachments {
        ops::PayablesListAttachments(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/payables/{id}/attachments",
            &[&id],
        ))
    }

    /// Pré-visualiza o plano de parcelas (não persiste). Permite à UI editar antes de salvar.
    ///
    /// Calcula o cronograma a partir do total, da moeda e da configuração enviados, e
    /// devolve as parcelas sem gravar nada.
    ///
    /// Existe para a tela poder ajustar antes de salvar: o usuário vê datas e valores,
    /// muda a condição, e só então confirma. Como não lê nem grava, é a única rota de
    /// parcelamento que não depende de um título existir.
    ///
    /// Rota: `POST /v1/pay/installments/preview`
    #[inline]
    pub fn preview_installment(
        &self,
        body: &PreviewInstallmentBody,
    ) -> Call<PreviewInstallmentResponseDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/installments/preview", &[]);
        call.set_json(body);
        call
    }

    /// Define/substitui (replace-whole-set) o rateio de um título a pagar.
    ///
    /// Substitui o plano de rateio inteiro, não faz merge: o conjunto enviado passa a
    /// ser o rateio do título.
    ///
    /// É substituição por decisão de desenho, porque rateio parcial mesclado com o
    /// anterior produz distribuição que ninguém escreveu e cuja soma não fecha.
    ///
    /// - `id`: ID do título a pagar
    ///
    /// Rota: `PUT /v1/pay/payables/{id}/allocations`
    #[inline]
    pub fn set_allocations(&self, id: &str, body: &SetAllocationsBody) -> Call<AllocationsListDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/pay/payables/{id}/allocations",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Realiza a baixa (pagamento) de um título a pagar.
    ///
    /// Cria uma `FinancialOperation` no ledger e atualiza `paid_amount` no título.
    /// Retorna `201 Created` com o `FinancialOperationDto` da baixa.
    /// Retorna `412` se o status não aceita baixa e `422` com valor acima do saldo.
    ///
    /// - `id`: Title
    ///
    /// Rota: `POST /v1/pay/payables/{id}/settle`
    #[inline]
    pub fn settle(&self, id: &str, body: &SettlePayableBody) -> Call<FinancialOperationDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/payables/{id}/settle",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Resumo da lista de títulos a pagar: contagem por status (base das abas) e
    /// saldo em aberto por moeda, contados no servidor.
    ///
    /// Mesmo escopo da listagem, sem status nem paginação. O valor em aberto vai
    /// como decimal em texto.
    ///
    /// Rota: `GET /v1/pay/payables/summary`
    #[inline]
    pub fn summary(&self) -> ops::PayablesSummary {
        ops::PayablesSummary(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/payables/summary",
            &[],
        ))
    }

    /// Atualiza parcialmente um título a pagar (PATCH).
    ///
    /// Retorna `200 OK` com o `AccountsPayableDto` atualizado.
    /// Retorna `404` se não encontrado. Retorna `412` se o status não permite update
    /// ou se a nova `posting_date` cai num período fechado. Retorna `400` se o
    /// vencimento efetivo ficar antes da emissão.
    ///
    /// - `id`: Title
    ///
    /// Rota: `PATCH /v1/pay/payables/{id}`
    #[inline]
    pub fn update(&self, id: &str, body: &UpdatePayableBody) -> Call<AccountsPayableDto> {
        let mut call = Call::json(&self.0, Method::PATCH, "/v1/pay/payables/{id}", &[&id]);
        call.set_json(body);
        call
    }

    /// Atualiza em lote parcelas `open`/`overdue` da mesma série.
    ///
    /// Retorna `{ "updated_count": N }` com o número de parcelas efetivamente atualizadas.
    /// Parcelas já pagas (`paid`/`partial`/`canceled`) são ignoradas.
    ///
    /// - `id`: ID de qualquer parcela da série (âncora)
    ///
    /// Rota: `POST /v1/pay/payables/{id}/series`
    #[inline]
    pub fn update_series(&self, id: &str, body: &UpdateSeriesBody) -> Call<PaySeriesUpdatedDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/payables/{id}/series",
            &[&id],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `pay.payment_conditions`. Acesso: `fz.pay().payment_conditions()`.
#[derive(Debug, Clone)]
pub struct PaymentConditions(pub(crate) Ferrazio);

impl PaymentConditions {
    /// Cria uma Condição de pagamento. Permissão
    /// `pay.configuracoes.condicao-pagamento.create`.
    ///
    /// Cria uma condição de pagamento do tenant: o padrão de vencimentos em dias e os
    /// percentuais de cada parcela.
    ///
    /// É o molde que o parcelamento usa para propor datas e valores.
    ///
    /// Rota: `POST /v1/pay/payment-conditions`
    #[inline]
    pub fn create(&self, body: &CreatePaymentConditionBody) -> Call<PaymentConditionDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/payment-conditions", &[]);
        call.set_json(body);
        call
    }

    /// Remove uma Condição de pagamento. Permissão
    /// `pay.configuracoes.condicao-pagamento.delete`.
    ///
    /// Remove a condição do cadastro.
    ///
    /// Títulos já parcelados com ela não mudam: as parcelas foram gravadas na criação e
    /// não dependem mais do molde.
    ///
    /// - `id`: Condição de pagamento
    ///
    /// Rota: `DELETE /v1/pay/payment-conditions/{id}`
    #[inline]
    pub fn delete_one(&self, id: &str) -> Call<DeletePaymentConditionResultDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/pay/payment-conditions/{id}",
            &[&id],
        )
    }

    /// Lista Condições de pagamento do tenant com paginação por cursor. Permissão
    /// `pay.configuracoes.condicao-pagamento.read`.
    ///
    /// Lista as condições de pagamento do tenant com paginação por cursor opaco.
    ///
    /// Rota: `GET /v1/pay/payment-conditions`
    #[inline]
    pub fn list(&self) -> ops::PaymentConditionsList {
        ops::PaymentConditionsList(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/payment-conditions",
            &[],
        ))
    }

    /// Edita uma Condição de pagamento **preservando o id**. Permissão
    /// `pay.configuracoes.condicao-pagamento.update`.
    ///
    /// Antes disto, corrigir um nome exigia apagar e recriar - e o id novo não é o
    /// que os títulos já emitidos referenciam.
    ///
    /// - `id`: Condição de pagamento
    ///
    /// Rota: `PATCH /v1/pay/payment-conditions/{id}`
    #[inline]
    pub fn update(&self, id: &str, body: &UpdatePaymentConditionBody) -> Call<PaymentConditionDto> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/pay/payment-conditions/{id}",
            &[&id],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `pay.portal`. Acesso: `fz.pay().portal()`.
#[derive(Debug, Clone)]
pub struct Portal(pub(crate) Ferrazio);

impl Portal {
    /// Um cartão **novo** passa a pagar os próximos ciclos.
    ///
    /// 🚨 **O PAN não passa por aqui**: o que chega é o token de uso
    /// único criado no navegador com a chave de `GET.../card-key`.
    ///
    /// ⚠️ **Guardar não é apontar.** Cartão cobrável: guarda e reaponta a
    /// assinatura, numa operação só - guardar sem apontar deixaria o assinante com
    /// um cartão novo na conta e a mensalidade ainda saindo do antigo. Cartão que
    /// voltou com desafio: guarda, devolve o `client_secret` e **não** reaponta; a
    /// página completa o desafio e chama `PUT.../card` com o `saved_card_id`.
    ///
    /// - `id`: Snowflake da assinatura
    ///
    /// Rota: `POST /v1/pay/public/portal/subscriptions/{id}/cards` (pública)
    #[inline]
    pub fn add_portal_subscription_card(
        &self,
        id: &str,
        body: &PortalNewCardBody,
        x_portal_session: &str,
    ) -> Call<PortalNewCardDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/public/portal/subscriptions/{id}/cards",
            &[&id],
        )
        .public();
        call.set_json(body);
        call.set_header("x-portal-session", x_portal_session);
        call
    }

    /// Fecha a sessão do portal. **Sem sessão de operador**: o portão é o token.
    ///
    /// Rota: `POST /v1/pay/public/portal/logout` (pública)
    #[inline]
    pub fn close_portal_session(
        &self,
        body: &ClosePortalSessionBody,
    ) -> Call<ClosedPortalSessionDto> {
        let mut call =
            Call::json(&self.0, Method::POST, "/v1/pay/public/portal/logout", &[]).public();
        call.set_json(body);
        call
    }

    /// Passo 2: o código confere e a sessão nasce, com escopo `manage`.
    ///
    /// ⚠️ **Escopo cheio, igual ao do handoff.** Um portal que mostra o cancelamento
    /// e não deixa cancelar devolveria o assinante ao telefone do lojista, que é o
    /// que esta porta existe para evitar. Trocar o canal de recuperação continua
    /// pedindo o código do, mandado ao canal **antigo**: entrar por posse
    /// não é poder mudar de dono.
    ///
    /// Rota: `POST /v1/pay/public/portal/access/verify` (pública)
    #[inline]
    pub fn confirm_portal_access(&self, body: &ConfirmPortalAccessBody) -> Call<PortalSessionDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/public/portal/access/verify",
            &[],
        )
        .public();
        call.set_json(body);
        call
    }

    /// Passo 2: o código confere, o canal troca e o endereço **antigo** é avisado.
    ///
    /// ⚠️ **Um motivo só para todo desfecho negativo do código** (`challenge_failed`):
    /// errado, vencido, já usado, de outra sessão, de outro canal ou emitido para
    /// outro valor. Separar "vencido" de "errado" conta a quem chuta que aquele
    /// código existiu.
    ///
    /// Rota: `PUT /v1/pay/public/portal/contact` (pública)
    #[inline]
    pub fn confirm_portal_contact_change(
        &self,
        body: &ConfirmPortalContactBody,
        x_portal_session: &str,
    ) -> Call<()> {
        let mut call =
            Call::empty(&self.0, Method::PUT, "/v1/pay/public/portal/contact", &[]).public();
        call.set_json(body);
        call.set_header("x-portal-session", x_portal_session);
        call
    }

    /// Troca o bilhete pela sessão do portal. **Servidor-a-servidor**.
    ///
    /// ⚠️ O bilhete vale **uma vez** e por 60 segundos.
    ///
    /// - `ticket`: Bilhete opaco de uso único
    ///
    /// Rota: `POST /v1/pay/portal/handoff/{ticket}`
    #[inline]
    pub fn exchange_portal_ticket(&self, ticket: &str) -> Call<PortalSessionDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/portal/handoff/{ticket}",
            &[&ticket],
        )
    }

    /// A conta que a sessão do portal abre.
    ///
    /// Cadastro, assinaturas e cartões numa resposta só, porque é assim que a
    /// primeira tela do portal os mostra: três rotas fariam a página emitir três
    /// requisições com o mesmo token e falhar pela metade quando uma delas caísse.
    ///
    /// 🚨 **A pessoa sai da sessão, nunca do pedido.**
    ///
    /// Rota: `GET /v1/pay/public/portal/account` (pública)
    #[inline]
    pub fn get_portal_account(&self, x_portal_session: &str) -> Call<PortalAccountDto> {
        let mut call =
            Call::json(&self.0, Method::GET, "/v1/pay/public/portal/account", &[]).public();
        call.set_header("x-portal-session", x_portal_session);
        call
    }

    /// Lê o opt-in do portal deste tenant.
    ///
    /// Tenant que nunca ligou o portal não tem linha gravada e a resposta é
    /// `is_enabled = false` com `enabled_at` nulo: a tela do lojista mostra o
    /// desligado sem precisar tratar 404, e nenhum bilhete é emitido enquanto isso.
    ///
    /// Rota: `GET /v1/pay/portal/settings`
    #[inline]
    pub fn get_portal_settings(&self) -> Call<PortalSettingsDto> {
        Call::json(&self.0, Method::GET, "/v1/pay/portal/settings", &[])
    }

    /// Emite o desafio de prova de trabalho da entrada do portal. **Sem sessão.**
    ///
    /// A porta do assinante é anônima por construção: qualquer pessoa
    /// digita um e-mail e a plataforma manda um código para o endereço do cadastro.
    /// Sem custo do lado de fora, uma lista de endereços vira uma varredura que faz
    /// a plataforma mandar e-mail para gente que nunca pediu nada.
    ///
    /// 🚨 **O escopo é a rota, e não um campo do corpo.** Desafio emitido aqui só
    /// se gasta aqui, e o emitido no checkout só lá: sem isso, a defesa mediria o
    /// custo da porta errada.
    ///
    /// Rota: `POST /v1/pay/public/portal/challenge` (pública)
    #[inline]
    pub fn issue_portal_pow_challenge(&self) -> Call<PowChallengeDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/public/portal/challenge",
            &[],
        )
        .public()
    }

    /// Emite o bilhete que abre o portal de **uma** pessoa.
    ///
    /// 🚨 **Portal desligado e pessoa de outro tenant devolvem a MESMA recusa.**
    /// Dizer "o portal está desligado" a quem apresenta uma chave roubada conta que
    /// o alvo seria válido se estivesse ligado, e "esta pessoa não é sua" confirma
    /// quais ids existem em outro lugar.
    ///
    /// Rota: `POST /v1/pay/portal/tickets`
    #[inline]
    pub fn issue_portal_ticket(&self, body: &PortalTicketBody) -> Call<PortalTicketDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/portal/tickets", &[]);
        call.set_json(body);
        call
    }

    /// Publica a chave com que o navegador tokeniza um cartão **novo**.
    ///
    /// 🚨 **A carteira sai da assinatura, nunca do pedido.** É ela que decide em
    /// qual conta conectada a credencial nasce, e é contra essa mesma conta que todo
    /// ciclo vai cobrar: um token criado no contexto errado é recusado lá dentro com
    /// `Invalid token id`, e a página mostraria recusa do emissor num cartão bom.
    ///
    /// ⚠️ **Escopo `manage`, embora a chave seja publicável**: pedi-la só faz
    /// sentido antes de uma escrita, e responder a qualquer sessão diria a quem só
    /// tem leitura qual adquirente o lojista usa.
    ///
    /// - `id`: Snowflake da assinatura
    ///
    /// Rota: `GET /v1/pay/public/portal/subscriptions/{id}/card-key` (pública)
    #[inline]
    pub fn portal_subscription_card_key(
        &self,
        id: &str,
        x_portal_session: &str,
    ) -> Call<CheckoutCardKeyDto> {
        let mut call = Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/public/portal/subscriptions/{id}/card-key",
            &[&id],
        )
        .public();
        call.set_header("x-portal-session", x_portal_session);
        call
    }

    /// Passo 1 da entrada por posse: manda o código ao e-mail do **cadastro**.
    ///
    /// O handoff só existe quando a API do lojista está de
    /// pé e tem a pessoa logada na loja dele. Fora disso o assinante não tem porta
    /// nenhuma: é ele quem paga a assinatura todo mês e é ele quem não consegue
    /// cancelá-la. Esta é a porta dele.
    ///
    /// 🚨 **O código vai ao endereço do cadastro, e nunca ao que foi digitado.**
    /// Mandá-lo ao valor do corpo deixaria qualquer um receber o próprio desafio e
    /// entrar como outra pessoa.
    ///
    /// Rota: `POST /v1/pay/public/portal/access` (pública)
    #[inline]
    pub fn request_portal_access(&self, body: &PortalAccessBody) -> Call<PortalAccessChallengeDto> {
        let mut call =
            Call::json(&self.0, Method::POST, "/v1/pay/public/portal/access", &[]).public();
        call.set_json(body);
        call
    }

    /// O assinante pede para sair.
    ///
    /// ⚠️ **Não encerra agora**: vale na próxima emissão, e até lá ele usa o que já
    /// pagou. A resposta traz a assinatura já atualizada, com
    /// `cancellation_effective_on` preenchido - sem isso a tela mostraria `active` a
    /// quem acabou de cancelar, e ele cancelaria de novo.
    ///
    /// - `id`: Snowflake da assinatura
    ///
    /// Rota: `POST /v1/pay/public/portal/subscriptions/{id}/cancellation` (pública)
    #[inline]
    pub fn request_portal_cancellation(
        &self,
        id: &str,
        body: &PortalCancellationBody,
        x_portal_session: &str,
    ) -> Call<PortalSubscriptionDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/public/portal/subscriptions/{id}/cancellation",
            &[&id],
        )
        .public();
        call.set_json(body);
        call.set_header("x-portal-session", x_portal_session);
        call
    }

    /// Passo 1 da troca de e-mail ou telefone: manda o código ao canal **antigo**.
    ///
    /// 🚨 **O código nunca vai para o `new_value`.**
    ///
    /// Rota: `POST /v1/pay/public/portal/contact/step-up` (pública)
    #[inline]
    pub fn request_portal_contact_change(
        &self,
        body: &PortalContactChangeBody,
        x_portal_session: &str,
    ) -> Call<PortalContactChallengeDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/public/portal/contact/step-up",
            &[],
        )
        .public();
        call.set_json(body);
        call.set_header("x-portal-session", x_portal_session);
        call
    }

    /// Ele mudou de ideia antes da data.
    ///
    /// Desfaz o pedido de cancelamento enquanto a assinatura ainda está no ar, e
    /// devolve a assinatura já sem ele. Depois da data não há o que desfazer: a
    /// resposta é `subscription_change_rejected`, e não um segundo cancelamento.
    ///
    /// - `id`: Snowflake da assinatura
    ///
    /// Rota: `DELETE /v1/pay/public/portal/subscriptions/{id}/cancellation` (pública)
    #[inline]
    pub fn revoke_portal_cancellation(
        &self,
        id: &str,
        x_portal_session: &str,
    ) -> Call<PortalSubscriptionDto> {
        let mut call = Call::json(
            &self.0,
            Method::DELETE,
            "/v1/pay/public/portal/subscriptions/{id}/cancellation",
            &[&id],
        )
        .public();
        call.set_header("x-portal-session", x_portal_session);
        call
    }

    /// Liga ou desliga o portal deste tenant.
    ///
    /// ⚠️ **Desligado por padrão, e a razão é o alcance**: tenant que não ligou não
    /// tem superfície. O aviso de risco na tela de ativação **não transfere risco**:
    /// se vazar dado de assinante, quem responde é a plataforma, com aviso lido ou
    /// não.
    ///
    /// Rota: `PUT /v1/pay/portal/settings`
    #[inline]
    pub fn set_portal_settings(&self, body: &PortalSettingsBody) -> Call<PortalSettingsDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/pay/portal/settings", &[]);
        call.set_json(body);
        call
    }

    /// Outro meio, ou outro cartão salvo dele, passa a pagar os próximos ciclos.
    ///
    /// ⚠️ **Em `card`, escolhe entre os cartões que já existem** (os mesmos que
    /// saem na conta): cartão novo é o `POST.../cards`, que guarda e já aponta.
    ///
    /// - `id`: Snowflake da assinatura
    ///
    /// Rota: `PUT /v1/pay/public/portal/subscriptions/{id}/payment-method` (pública)
    #[inline]
    pub fn set_portal_subscription_payment_method(
        &self,
        id: &str,
        body: &PortalSubscriptionPaymentMethodBody,
        x_portal_session: &str,
    ) -> Call<PortalSubscriptionDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/pay/public/portal/subscriptions/{id}/payment-method",
            &[&id],
        )
        .public();
        call.set_json(body);
        call.set_header("x-portal-session", x_portal_session);
        call
    }

    /// Liga ou desliga o lembrete de pagamento da assinatura, por canal.
    ///
    /// ⚠️ **Só os canais que vierem no corpo mudam**: corpo vazio devolve a
    /// assinatura como está, sem aviso nem trilha.
    ///
    /// - `id`: Snowflake da assinatura
    ///
    /// Rota: `PUT /v1/pay/public/portal/subscriptions/{id}/reminders` (pública)
    #[inline]
    pub fn set_portal_subscription_reminders(
        &self,
        id: &str,
        body: &PortalSubscriptionRemindersBody,
        x_portal_session: &str,
    ) -> Call<PortalSubscriptionDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/pay/public/portal/subscriptions/{id}/reminders",
            &[&id],
        )
        .public();
        call.set_json(body);
        call.set_header("x-portal-session", x_portal_session);
        call
    }

    /// Corrige **nome e endereço** do cadastro.
    ///
    /// 🚨 **Mas entra na trilha e avisa o e-mail do cadastro**: o nome é
    /// o que o atendimento usa para reconhecer a pessoa, e o endereço é para onde a
    /// mercadoria vai. Quem entrou como se fosse outra pessoa muda os dois antes de
    /// fazer o resto, e o aviso é o que devolve ao titular a chance de perceber.
    ///
    /// Rota: `PUT /v1/pay/public/portal/profile` (pública)
    #[inline]
    pub fn update_portal_profile(
        &self,
        body: &PortalProfileBody,
        x_portal_session: &str,
    ) -> Call<PortalPersonDto> {
        let mut call =
            Call::json(&self.0, Method::PUT, "/v1/pay/public/portal/profile", &[]).public();
        call.set_json(body);
        call.set_header("x-portal-session", x_portal_session);
        call
    }
}

/// Rotas de `pay.profit_centers`. Acesso: `fz.pay().profit_centers()`.
#[derive(Debug, Clone)]
pub struct ProfitCenters(pub(crate) Ferrazio);

impl ProfitCenters {
    /// Cria um centro.
    ///
    /// O código é único por organização e não muda depois. Numa sessão do tenant
    /// inteiro, sem `organization_id`, o centro nasce compartilhado por todas as
    /// organizações. O pai precisa estar no mesmo escopo.
    ///
    /// Rota: `POST /v1/pay/profit-centers`
    #[inline]
    pub fn create(&self, body: &ProfitCenterCreateBody) -> Call<ProfitCenterDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/profit-centers", &[]);
        call.set_json(body);
        call
    }

    /// Apaga (soft-delete); o passado continua atribuído ao centro.
    ///
    /// Com filho ativo a resposta é 412: apague ou mova os filhos antes. Os
    /// lançamentos já atribuídos seguem contando para o centro no resultado.
    ///
    /// - `id`: Centro de lucro
    ///
    /// Rota: `DELETE /v1/pay/profit-centers/{id}`
    #[inline]
    pub fn delete_one(&self, id: &str) -> Call<ProfitCenterDeletedDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/pay/profit-centers/{id}",
            &[&id],
        )
    }

    /// Centro de lucro de origem de um centro de custo.
    ///
    /// `profit_center` ausente quando o centro de custo não tem origem.
    ///
    /// - `id`: Centro de custo
    ///
    /// Rota: `GET /v1/pay/cost-centers/{id}/profit-center`
    #[inline]
    pub fn get_cost_center_origin(&self, id: &str) -> Call<ProfitCenterAssignmentDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/cost-centers/{id}/profit-center",
            &[&id],
        )
    }

    /// Lê um centro.
    ///
    /// Centro fora da vista da sessão responde 404, como se não existisse. O
    /// apagado continua legível.
    ///
    /// - `id`: Centro de lucro
    ///
    /// Rota: `GET /v1/pay/profit-centers/{id}`
    #[inline]
    pub fn get_one(&self, id: &str) -> Call<ProfitCenterDto> {
        Call::json(&self.0, Method::GET, "/v1/pay/profit-centers/{id}", &[&id])
    }

    /// Centro de lucro de um título a receber.
    ///
    /// Mostra só o vínculo direto do título; ausente quando ele segue o centro de
    /// custo.
    ///
    /// - `id`: Título a receber
    ///
    /// Rota: `GET /v1/pay/receivables/{id}/profit-center`
    #[inline]
    pub fn get_receivable_center(&self, id: &str) -> Call<ProfitCenterAssignmentDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/receivables/{id}/profit-center",
            &[&id],
        )
    }

    /// O que o centro junta: centros de custo de origem e títulos ligados.
    ///
    /// Serve para conferir o alcance de uma mudança antes de apagar ou de trocar
    /// vínculos: lista os centros de custo que têm este como origem e conta os
    /// títulos a receber ligados direto a ele.
    ///
    /// - `id`: Centro de lucro
    ///
    /// Rota: `GET /v1/pay/profit-centers/{id}/links`
    #[inline]
    pub fn links(&self, id: &str) -> Call<ProfitCenterLinksDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/profit-centers/{id}/links",
            &[&id],
        )
    }

    /// Lista os centros do escopo (os da organização e os compartilhados).
    ///
    /// Sessão presa a uma organização vê os dela e os compartilhados do tenant;
    /// com `org_scope=subtree` entram as organizações abaixo. Apagados só com
    /// `include_deleted`.
    ///
    /// Rota: `GET /v1/pay/profit-centers`
    #[inline]
    pub fn list(&self) -> ops::ProfitCentersList {
        ops::ProfitCentersList(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/profit-centers",
            &[],
        ))
    }

    /// DRE aberta por centro de lucro, numa janela de competência de até 366 dias.
    ///
    /// Cada centro traz o que foi atribuído direto a ele e o total com os
    /// descendentes. O vínculo do título a receber vence o do centro de custo, o
    /// que não tem vínculo cai em `unassigned`, e `grand_total` fecha com a DRE do
    /// período.
    ///
    /// Rota: `GET /v1/pay/profit-centers/result`
    #[inline]
    pub fn result(&self, from_date: &str, to_date: &str) -> ops::ProfitCentersResult {
        let mut call = Call::json(&self.0, Method::GET, "/v1/pay/profit-centers/result", &[]);
        call.set_query("from_date", &from_date);
        call.set_query("to_date", &to_date);
        ops::ProfitCentersResult(call)
    }

    /// Troca o centro de lucro de origem de um centro de custo. Vale para o
    /// passado: os lançamentos já feitos com o centro de custo passam a contar
    /// para o centro de lucro novo.
    ///
    /// Corpo com `profit_center_id` nulo tira o vínculo. O centro de lucro precisa
    /// estar ativo e no escopo da organização do centro de custo.
    ///
    /// - `id`: Centro de custo
    ///
    /// Rota: `PUT /v1/pay/cost-centers/{id}/profit-center`
    #[inline]
    pub fn set_cost_center_origin(
        &self,
        id: &str,
        body: &ProfitCenterAssignBody,
    ) -> Call<ProfitCenterAssignmentDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/pay/cost-centers/{id}/profit-center",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Liga um título a receber a um centro de lucro; vence o vínculo do centro
    /// de custo e vale para a baixa já feita.
    ///
    /// Corpo com `profit_center_id` nulo tira o vínculo direto, e o título volta a
    /// seguir o centro de custo. O centro precisa estar ativo e no escopo do título.
    ///
    /// - `id`: Título a receber
    ///
    /// Rota: `PUT /v1/pay/receivables/{id}/profit-center`
    #[inline]
    pub fn set_receivable_center(
        &self,
        id: &str,
        body: &ProfitCenterAssignBody,
    ) -> Call<ProfitCenterAssignmentDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/pay/receivables/{id}/profit-center",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// A árvore inteira do escopo, em ordem de código.
    ///
    /// Sem paginação: devolve todos os centros do escopo de uma vez para a tela
    /// montar a árvore. Acima de 5000 centros a resposta é 412.
    ///
    /// Rota: `GET /v1/pay/profit-centers/tree`
    #[inline]
    pub fn tree(&self) -> ops::ProfitCentersTree {
        ops::ProfitCentersTree(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/profit-centers/tree",
            &[],
        ))
    }

    /// Renomeia ou troca o ID personalizado (o código é imutável).
    ///
    /// Campo ausente fica como está; `external_code` vazio limpa. Centro
    /// compartilhado só muda numa sessão do tenant inteiro.
    ///
    /// - `id`: Centro de lucro
    ///
    /// Rota: `PATCH /v1/pay/profit-centers/{id}`
    #[inline]
    pub fn update_one(&self, id: &str, body: &ProfitCenterUpdateBody) -> Call<ProfitCenterDto> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/pay/profit-centers/{id}",
            &[&id],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `pay.providers`. Acesso: `fz.pay().providers()`.
#[derive(Debug, Clone)]
pub struct Providers(pub(crate) Ferrazio);

impl Providers {
    /// Lista os adquirentes do catálogo global com paginação por cursor.
    ///
    /// Por padrão retorna apenas ativos; passe `?include_inactive=true` para
    /// incluir adquirentes desativados. Retorna `200 OK` com `ProvidersListDto`.
    ///
    /// Rota: `GET /v1/pay/providers`
    #[inline]
    pub fn list(&self) -> ops::ProvidersList {
        ops::ProvidersList(Call::json(&self.0, Method::GET, "/v1/pay/providers", &[]))
    }

    /// Lista as moedas habilitadas para um adquirente com paginação por cursor.
    ///
    /// Retorna `200 OK` com `ProviderCurrenciesListDto`. Usado para validar
    /// combinações `(provider, currency)` antes de criar wallets.
    ///
    /// - `provider_id`: Adquirente
    ///
    /// Rota: `GET /v1/pay/providers/{provider_id}/currencies`
    #[inline]
    pub fn list_currencies(&self, provider_id: &str) -> ops::ProvidersListCurrencies {
        ops::ProvidersListCurrencies(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/providers/{provider_id}/currencies",
            &[&provider_id],
        ))
    }
}

/// Rotas de `pay.receivables`. Acesso: `fz.pay().receivables()`.
#[derive(Debug, Clone)]
pub struct Receivables(pub(crate) Ferrazio);

impl Receivables {
    /// Aplica encargos (juros, multa, desconto) a um título a receber.
    ///
    /// Atualiza os campos de encargo sem realizar a baixa. O campo `amount` é
    /// recalculado pela API. Retorna `200 OK` com o `AccountsReceivableDto`.
    ///
    /// - `id`: Title
    ///
    /// Rota: `POST /v1/pay/receivables/{id}/interest-fine`
    #[inline]
    pub fn apply_interest_fine(
        &self,
        id: &str,
        body: &InterestFineBody,
    ) -> Call<AccountsReceivableDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/receivables/{id}/interest-fine",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Linka (idempotente) um arquivo do cofre a um título a receber.
    ///
    /// Vincula um arquivo do cofre ao título a receber. O arquivo continua sendo do
    /// `archive`; aqui nasce só o vínculo, e anexar duas vezes o mesmo arquivo não
    /// duplica.
    ///
    /// O anexo passa a ser gerenciado, e por isso a remoção comum dele no cofre é
    /// recusada: apagar o comprovante deixaria o título sem lastro.
    ///
    /// - `id`: ID do título a receber
    ///
    /// Rota: `POST /v1/pay/receivables/{id}/attachments`
    #[inline]
    pub fn attach(&self, id: &str, body: &AttachFileBody) -> Call<AttachmentDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/receivables/{id}/attachments",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Cancela um título a receber (transição para status `canceled`).
    ///
    /// Só é permitido em títulos com status `open` ou `overdue`.
    /// Retorna `204 No Content` em sucesso.
    ///
    /// - `id`: Title
    ///
    /// Rota: `POST /v1/pay/receivables/{id}/cancel`
    #[inline]
    pub fn cancel(&self, id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::POST,
            "/v1/pay/receivables/{id}/cancel",
            &[&id],
        )
    }

    /// Cancela em lote as parcelas `open`/`overdue` do grupo de parcelas ou da
    /// série do título a receber âncora.
    ///
    /// Retorna `{ "canceled_count": N, "canceled_ids": [...] }`. Parcelas pagas,
    /// parcialmente pagas ou já canceladas ficam como estão. Cada parcela passa
    /// pelo mesmo cancelamento do título avulso.
    ///
    /// - `id`: ID de qualquer parcela do grupo (âncora)
    ///
    /// Rota: `POST /v1/pay/receivables/{id}/series/cancel`
    #[inline]
    pub fn cancel_series(
        &self,
        id: &str,
        body: &CancelReceivableSeriesBody,
    ) -> Call<PaySeriesCanceledDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/receivables/{id}/series/cancel",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Cria um novo título a receber com status inicial `open`.
    ///
    /// Retorna `201 Created` com o `AccountsReceivableDto`.
    ///
    /// Rota: `POST /v1/pay/receivables`
    #[inline]
    pub fn create(&self, body: &CreateReceivableBody) -> Call<AccountsReceivableDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/receivables", &[]);
        call.set_json(body);
        call
    }

    /// Cria uma série de cobranças recorrente: N títulos a receber de valor fixo.
    ///
    /// Retorna `201 Created` com o grupo + os títulos gerados.
    ///
    /// Rota: `POST /v1/pay/receivables/series`
    #[inline]
    pub fn create_series(
        &self,
        body: &CreateReceivableSeriesBody,
    ) -> Call<InstallmentPlanReceivableResponseDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/receivables/series", &[]);
        call.set_json(body);
        call
    }

    /// Lê o plano de rateio de um título a receber (keyset-paginado).
    ///
    /// Lê o rateio em vigor do título a receber, paginado por cursor opaco.
    ///
    /// É o que diz em quais centros de resultado a receita vai cair quando o título for
    /// baixado.
    ///
    /// - `id`: ID do título a receber
    ///
    /// Rota: `GET /v1/pay/receivables/{id}/allocations`
    #[inline]
    pub fn get_allocations(&self, id: &str) -> ops::ReceivablesGetAllocations {
        ops::ReceivablesGetAllocations(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/receivables/{id}/allocations",
            &[&id],
        ))
    }

    /// Recupera um título a receber pelo Snowflake (tenant-scoped).
    ///
    /// Retorna `200 OK` com `AccountsReceivableDto`.
    ///
    /// - `id`: Title
    ///
    /// Rota: `GET /v1/pay/receivables/{id}`
    #[inline]
    pub fn get_one(&self, id: &str) -> Call<AccountsReceivableDto> {
        Call::json(&self.0, Method::GET, "/v1/pay/receivables/{id}", &[&id])
    }

    /// `POST /v1/pay/receivables/import` - títulos a receber em aberto de uma planilha.
    ///
    /// Rota: `POST /v1/pay/receivables/import`
    #[inline]
    pub fn import_open(&self, body: &SheetImportBody) -> Call<SheetImportReportDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/receivables/import", &[]);
        call.set_json(body);
        call
    }

    /// Cria N parcelas de um título a receber numa única transação.
    ///
    /// Cria as N parcelas do título a receber numa única transação: ou todas nascem, ou
    /// nenhuma nasce.
    ///
    /// Parcelamento gravado pela metade deixa o valor a receber errado sem que nenhuma
    /// parcela isolada pareça errada.
    ///
    /// Rota: `POST /v1/pay/receivables/installment-plan`
    #[inline]
    pub fn installment_plan(
        &self,
        body: &CreateReceivableInstallmentBody,
    ) -> Call<InstallmentPlanReceivableResponseDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/receivables/installment-plan",
            &[],
        );
        call.set_json(body);
        call
    }

    /// Lista títulos a receber do tenant com paginação por cursor.
    ///
    /// Retorna `200 OK` com `ReceivablesListDto`.
    ///
    /// Rota: `GET /v1/pay/receivables`
    #[inline]
    pub fn list(&self) -> ops::ReceivablesList {
        ops::ReceivablesList(Call::json(&self.0, Method::GET, "/v1/pay/receivables", &[]))
    }

    /// Lista os anexos de um título a receber (keyset-paginado).
    ///
    /// Lista os anexos do título a receber, paginados por cursor opaco. Os bytes
    /// continuam saindo pelas rotas do cofre, que aplicam a ACL do arquivo.
    ///
    /// - `id`: ID do título a receber
    ///
    /// Rota: `GET /v1/pay/receivables/{id}/attachments`
    #[inline]
    pub fn list_attachments(&self, id: &str) -> ops::ReceivablesListAttachments {
        ops::ReceivablesListAttachments(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/receivables/{id}/attachments",
            &[&id],
        ))
    }

    /// Estorna (devolve) um título a receber já pago.
    ///
    /// Só permitido em status `paid`. Cria uma `FinancialOperation` de estorno no
    /// ledger e transiciona o título para `refunded`. Retorna `201 Created` com o
    /// `FinancialOperationDto` do estorno.
    /// Retorna `412` se o status != `paid`.
    ///
    /// - `id`: Title
    ///
    /// Rota: `POST /v1/pay/receivables/{id}/refund`
    #[inline]
    pub fn refund(&self, id: &str, body: &RefundReceivableBody) -> Call<FinancialOperationDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/receivables/{id}/refund",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Define/substitui (replace-whole-set) o rateio de um título a receber.
    ///
    /// Substitui o plano de rateio inteiro, não faz merge: o conjunto enviado passa a
    /// ser o rateio do título.
    ///
    /// Mesclar rateio novo com o anterior produziria uma distribuição que ninguém
    /// escreveu e cuja soma não fecha.
    ///
    /// - `id`: ID do título a receber
    ///
    /// Rota: `PUT /v1/pay/receivables/{id}/allocations`
    #[inline]
    pub fn set_allocations(&self, id: &str, body: &SetAllocationsBody) -> Call<AllocationsListDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/pay/receivables/{id}/allocations",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Realiza a baixa (pagamento) de um título a receber.
    ///
    /// Cria uma `FinancialOperation` no ledger e atualiza `paid_amount` no título.
    /// Pagamentos parciais transitam para `partial`; total quita para `paid`.
    /// Retorna `201 Created` com o `FinancialOperationDto` da baixa.
    /// Retorna `412` se o status não aceita baixa e `422` com `amount > saldo`.
    ///
    /// - `id`: Title
    ///
    /// Rota: `POST /v1/pay/receivables/{id}/settle`
    #[inline]
    pub fn settle(&self, id: &str, body: &SettleReceivableBody) -> Call<FinancialOperationDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/receivables/{id}/settle",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Resumo da lista de títulos a receber: contagem por status e saldo em
    /// aberto por moeda, contados no servidor.
    ///
    /// Mesmo escopo da listagem, sem status nem paginação. O valor em aberto vai
    /// como decimal em texto.
    ///
    /// Rota: `GET /v1/pay/receivables/summary`
    #[inline]
    pub fn summary(&self) -> ops::ReceivablesSummary {
        ops::ReceivablesSummary(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/receivables/summary",
            &[],
        ))
    }

    /// Atualiza parcialmente um título a receber (PATCH).
    ///
    /// Retorna `200 OK` com o `AccountsReceivableDto` atualizado.
    /// Retorna `404` se não encontrado. Retorna `412` se o status não permite update.
    ///
    /// - `id`: Title
    ///
    /// Rota: `PATCH /v1/pay/receivables/{id}`
    #[inline]
    pub fn update(&self, id: &str, body: &UpdateReceivableBody) -> Call<AccountsReceivableDto> {
        let mut call = Call::json(&self.0, Method::PATCH, "/v1/pay/receivables/{id}", &[&id]);
        call.set_json(body);
        call
    }

    /// Atualiza em lote parcelas `open`/`overdue` da mesma série.
    ///
    /// Retorna `{ "updated_count": N }`. Parcelas já pagas, parcialmente pagas ou
    /// canceladas são ignoradas: mudar o valor delas reescreveria dinheiro que já
    /// entrou.
    ///
    /// - `id`: ID de qualquer parcela da série (âncora)
    ///
    /// Rota: `POST /v1/pay/receivables/{id}/series`
    #[inline]
    pub fn update_series(
        &self,
        id: &str,
        body: &UpdateReceivableSeriesBody,
    ) -> Call<PaySeriesUpdatedDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/receivables/{id}/series",
            &[&id],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `pay.reconciliation`. Acesso: `fz.pay().reconciliation()`.
#[derive(Debug, Clone)]
pub struct Reconciliation(pub(crate) Ferrazio);

impl Reconciliation {
    /// Retorna o sumário do estado de conciliação bancária por período.
    ///
    /// Esta precedência garante que esta rota não colide com `DELETE /{id}` mesmo
    /// compartilhando o mesmo nível de path. Ver comentário em `routes`.
    ///
    /// Retorna `200 OK` com `ReconciliationDashboardDto` contendo contagens de
    /// `unreconciled`, `reconciled` e `divergent`.
    ///
    /// Rota: `GET /v1/pay/reconciliations/dashboard`
    #[inline]
    pub fn dashboard(&self) -> ops::ReconciliationDashboard {
        ops::ReconciliationDashboard(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/reconciliations/dashboard",
            &[],
        ))
    }

    /// Importa linhas de extrato bancário para conciliação.
    ///
    /// Operação idempotente por `external_id` - linhas com ID externo já visto
    /// para a mesma conta bancária são puladas. Retorna `200 OK` com
    /// `ImportStatementResultDto` contendo `inserted` e `skipped`.
    ///
    /// Rota: `POST /v1/pay/bank-statement-lines`
    #[inline]
    pub fn import(&self, body: &ImportStatementBody) -> Call<ImportStatementResultDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/bank-statement-lines", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/pay/bank-statement-files` - importa o arquivo de extrato do banco.
    ///
    /// OFX (1.x SGML ou 2.x XML) ou CNAB 240 de extrato (serviço 04). Primeiro com
    /// `dry_run: true` para a prévia; depois sem, para gravar. Reimportar o mesmo
    /// arquivo não duplica: as linhas já vistas voltam em `skipped`.
    ///
    /// Rota: `POST /v1/pay/bank-statement-files`
    #[inline]
    pub fn import_file(&self, body: &ImportStatementFileBody) -> Call<StatementFileImportDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/bank-statement-files", &[]);
        call.set_json(body);
        call
    }

    /// Lista conciliações bancárias do tenant com paginação por cursor.
    ///
    /// Retorna `200 OK` com `ReconciliationsListDto`.
    ///
    /// Rota: `GET /v1/pay/reconciliations`
    #[inline]
    pub fn list(&self) -> ops::ReconciliationList {
        ops::ReconciliationList(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/reconciliations",
            &[],
        ))
    }

    /// Lista linhas de extrato bancário importadas com paginação por cursor.
    ///
    /// Retorna `200 OK` com `StatementLinesListDto`.
    ///
    /// Rota: `GET /v1/pay/bank-statement-lines`
    #[inline]
    pub fn list_lines(&self) -> ops::ReconciliationListLines {
        ops::ReconciliationListLines(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/bank-statement-lines",
            &[],
        ))
    }

    /// Cria uma conciliação vinculando linha de extrato a lançamento interno.
    ///
    /// O operador vincula manualmente uma `BankStatementLine` a um `LedgerEntry`
    /// (`ledger_entry_id`) ou a um grupo deles (`ledger_entry_ids`, ou as
    /// operações que o compõem em `financial_operation_ids`).
    /// Retorna `201 Created` com o `BankReconciliationDto`.
    /// Retorna `409 Conflict` se a linha já tem um `matched` ativo ou o par
    /// `(bank_statement_line_id, ledger_entry_id)` está duplicado.
    ///
    /// Rota: `POST /v1/pay/reconciliations`
    #[inline]
    pub fn match_reconciliation(
        &self,
        body: &MatchReconciliationBody,
    ) -> Call<BankReconciliationDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/reconciliations", &[]);
        call.set_json(body);
        call
    }

    /// Lançamentos do razão que podem ser o par de uma linha do extrato.
    ///
    /// Só entra candidato com sinal forte (id externo, valor igual ou documento
    /// igual), no mesmo sentido da linha, até 7 dias antes ou depois e ainda não
    /// conciliado. Nada é gravado: para conciliar, `POST /v1/pay/reconciliations`.
    ///
    /// - `id`: Linha do extrato
    ///
    /// Rota: `GET /v1/pay/bank-statement-lines/{id}/suggestions`
    #[inline]
    pub fn reconciliation(&self, id: &str) -> Call<ReconciliationSuggestionsDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/bank-statement-lines/{id}/suggestions",
            &[&id],
        )
    }

    /// Remove uma conciliação bancária (desvincular linha de extrato e lançamento).
    ///
    /// ROUTING: `DELETE /reconciliations/{id}` - o segmento `{id}` aqui captura
    /// um Snowflake numérico, não a string `"dashboard"` (que seria resolvida
    /// pela rota literal de `GET /reconciliations/dashboard` com método diferente).
    /// Retorna `204 No Content` em sucesso.
    /// Retorna `404` se a conciliação não existir no tenant.
    ///
    /// - `id`: Conciliação
    ///
    /// Rota: `DELETE /v1/pay/reconciliations/{id}`
    #[inline]
    pub fn unmatch(&self, id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/pay/reconciliations/{id}",
            &[&id],
        )
    }
}

/// Rotas de `pay.recorrencia`. Acesso: `fz.pay().recorrencia()`.
#[derive(Debug, Clone)]
pub struct Recorrencia(pub(crate) Ferrazio);

impl Recorrencia {
    /// Move a assinatura para outro plano.
    ///
    /// A troca vale do **próximo ciclo**: o `subscription_id`, a vigência e a data
    /// da próxima cobrança são preservados, e ciclo já emitido não é reescrito - ele
    /// guarda o valor congelado do plano de quando saiu.
    ///
    /// É a alternativa ao contorno de cancelar e reassinar, que perde a
    /// continuidade da assinatura e, dependendo do dia, cobra dois ciclos ou nenhum.
    ///
    /// - `id`: Snowflake da assinatura
    ///
    /// Rota: `PATCH /v1/pay/recurrence/subscriptions/{id}/plan`
    #[inline]
    pub fn change_subscription_plan(
        &self,
        id: &str,
        body: &ChangeSubscriptionPlanBody,
    ) -> Call<SubscriptionDto> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/pay/recurrence/subscriptions/{id}/plan",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Cobra de novo o ciclo em aberto de uma assinatura inadimplente.
    ///
    /// Reapresenta, pelo meio atual, o saldo do título do ciclo de uma assinatura
    /// `past_due`. Não emite ciclo novo nem cobra período fora do calendário: ciclo
    /// que não é o em aberto, título já pago ou cobrança ainda viva devolvem
    /// `skipped`, sem cobrar.
    ///
    /// - `id`: Snowflake da assinatura
    /// - `period`: Período do ciclo (YYYY-MM-DD)
    ///
    /// Rota: `POST /v1/pay/recurrence/subscriptions/{id}/periods/{period}/charge`
    #[inline]
    pub fn charge_subscription_cycle(
        &self,
        id: &str,
        period: &str,
        body: &ChargeSubscriptionCycleBody,
    ) -> Call<ChargeSubscriptionCycleDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/recurrence/subscriptions/{id}/periods/{period}/charge",
            &[&id, &period],
        );
        call.set_json(body);
        call
    }

    /// Cria um plano de recorrência.
    ///
    /// O plano guarda o **o quê**: valor, moeda, periodicidade e as regras do ciclo.
    /// Quem decide **quando** o ciclo vence é o agendador, que só olha data e nunca
    /// regra de negócio.
    ///
    /// A separação é o desenho: mover a decisão de valor para o agendador faria o
    /// serviço temporal precisar entender cobrança, e mover a decisão de data para o
    /// plano faria cada plano reimplementar calendário.
    ///
    /// Rota: `POST /v1/pay/recurrence/plans`
    #[inline]
    pub fn create_plan(&self, body: &CreateRecurrencePlanBody) -> Call<RecurrencePlanDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/recurrence/plans", &[]);
        call.set_json(body);
        call
    }

    /// Detalhe de uma assinatura.
    ///
    /// Status, próxima emissão, método, cupom, pedido de cancelamento e fim do
    /// compromisso, sem varrer a lista.
    ///
    /// - `id`: Snowflake da assinatura
    ///
    /// Rota: `GET /v1/pay/recurrence/subscriptions/{id}`
    #[inline]
    pub fn get_subscription(&self, id: &str) -> ops::RecorrenciaGetSubscription {
        ops::RecorrenciaGetSubscription(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/recurrence/subscriptions/{id}",
            &[&id],
        ))
    }

    /// Lista planos de recorrência.
    ///
    /// Lista os planos de recorrência do tenant, paginados por cursor opaco.
    ///
    /// Rota: `GET /v1/pay/recurrence/plans`
    #[inline]
    pub fn list_plans(&self) -> ops::RecorrenciaListPlans {
        ops::RecorrenciaListPlans(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/recurrence/plans",
            &[],
        ))
    }

    /// Ciclos de uma assinatura.
    ///
    /// Cada ciclo traz o título, a última cobrança e, quando o adquirente não
    /// recebeu o pedido, desde quando a cobrança está adiada.
    ///
    /// - `id`: Snowflake da assinatura
    ///
    /// Rota: `GET /v1/pay/recurrence/subscriptions/{id}/periods`
    #[inline]
    pub fn list_subscription_cycles(&self, id: &str) -> ops::RecorrenciaListSubscriptionCycles {
        ops::RecorrenciaListSubscriptionCycles(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/recurrence/subscriptions/{id}/periods",
            &[&id],
        ))
    }

    /// Lista assinaturas.
    ///
    /// Lista as assinaturas com paginação por cursor opaco.
    ///
    /// É por aqui que se vê quem está em qual plano e em que ponto do ciclo cada um
    /// está.
    ///
    /// Rota: `GET /v1/pay/recurrence/subscriptions`
    #[inline]
    pub fn list_subscriptions(&self) -> ops::RecorrenciaListSubscriptions {
        ops::RecorrenciaListSubscriptions(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/recurrence/subscriptions",
            &[],
        ))
    }

    /// Registra o pedido de cancelamento do assinante.
    ///
    /// A assinatura **continua ativa** até a próxima emissão: é o período que o
    /// cliente já pagou, e é a janela em que ele pode voltar atrás. No dia em que o
    /// ciclo nasceria, o lote encerra o contrato sem cobrar e publica
    /// `pay.subscription.canceled`.
    ///
    /// Idempotente: pedir duas vezes devolve a mesma data e não manda um segundo
    /// aviso.
    ///
    /// - `id`: Snowflake da assinatura
    ///
    /// Rota: `POST /v1/pay/recurrence/subscriptions/{id}/cancellation`
    #[inline]
    pub fn request_subscription_cancellation(
        &self,
        id: &str,
        body: &RequestCancellationBody,
    ) -> Call<SubscriptionDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/recurrence/subscriptions/{id}/cancellation",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Desfaz o pedido de cancelamento - o cliente reativou a tempo.
    ///
    /// Só vale enquanto a data de efeito não chegou. Depois dela a assinatura está
    /// `canceled`, e voltar é assinar de novo.
    ///
    /// - `id`: Snowflake da assinatura
    ///
    /// Rota: `DELETE /v1/pay/recurrence/subscriptions/{id}/cancellation`
    #[inline]
    pub fn revoke_subscription_cancellation(&self, id: &str) -> Call<SubscriptionDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/pay/recurrence/subscriptions/{id}/cancellation",
            &[&id],
        )
    }

    /// Troca a régua de aviso de um plano vivo.
    ///
    /// Quais avisos saem (emissão, antes, no dia, depois) e a quantos dias do
    /// vencimento. É a única mudança que o plano aceita além do status: preço e
    /// calendário seguem congelados. Vale para todos os assinantes
    /// do plano, da próxima varredura em diante.
    ///
    /// - `id`: Snowflake do plano
    ///
    /// Rota: `PATCH /v1/pay/recurrence/plans/{id}/reminders`
    #[inline]
    pub fn set_plan_reminders(
        &self,
        id: &str,
        body: &SetPlanRemindersBody,
    ) -> Call<RecurrencePlanDto> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/pay/recurrence/plans/{id}/reminders",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Troca o método que paga os ciclos de uma assinatura.
    ///
    /// Generaliza a troca de cartão: num plano de vários métodos, quem
    /// entrou no boleto passa ao PIX ou ao cartão sem cancelar e reassinar. Vale do
    /// próximo ciclo; o título já emitido segue com o instrumento dele. Continua
    /// sendo a saída para o cartão que venceu, foi perdido ou foi trocado pelo
    /// banco: é `card` com outro cartão.
    ///
    /// - `id`: Snowflake da assinatura
    ///
    /// Rota: `PATCH /v1/pay/recurrence/subscriptions/{id}/payment-method`
    #[inline]
    pub fn set_subscription_payment_method(
        &self,
        id: &str,
        body: &SetSubscriptionPaymentMethodBody,
    ) -> Call<SubscriptionDto> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/pay/recurrence/subscriptions/{id}/payment-method",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Grava em quais canais o assinante aceita lembrete de pagamento, a pedido
    /// dele.
    ///
    /// Vale para os quatro avisos de lembrar de pagar (emissão, antes, no dia e
    /// depois). Falha de cobrança e pagamento confirmado saem sempre. O evento
    /// continua saindo para o webhook: quem obedece é a hidratação, que entrega o
    /// contato do canal desligado vazio.
    ///
    /// - `id`: Snowflake da assinatura
    ///
    /// Rota: `PATCH /v1/pay/recurrence/subscriptions/{id}/reminders`
    #[inline]
    pub fn set_subscription_reminders(
        &self,
        id: &str,
        body: &SetSubscriptionRemindersBody,
    ) -> Call<SubscriptionDto> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/pay/recurrence/subscriptions/{id}/reminders",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Pausa, retoma ou cancela uma assinatura.
    ///
    /// Cancelar é **terminal**: uma assinatura cancelada não volta a emitir ciclo,
    /// e reativar exige assinar de novo.
    ///
    /// - `id`: Snowflake da assinatura
    ///
    /// Rota: `PATCH /v1/pay/recurrence/subscriptions/{id}/status`
    #[inline]
    pub fn set_subscription_status(
        &self,
        id: &str,
        body: &SetSubscriptionStatusBody,
    ) -> Call<SubscriptionDto> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/pay/recurrence/subscriptions/{id}/status",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Simula a agenda de cobrança de uma adesão.
    ///
    /// Responde "se alguém assinar neste dia, quando e quanto paga": o que a adesão
    /// cobra no ato e os próximos ciclos, com faturamento, período coberto,
    /// vencimento já ajustado para dia útil e valor. Serve a um plano existente ou
    /// a um rascunho, para o lojista ver a conta antes de criar o plano.
    ///
    /// Não cria nada. A conta é a mesma que a emissão faz, então o que a tela
    /// mostra é o que o assinante recebe. Com `trial_coupon_code`, os dias do cupom
    /// entram no teste pelas mesmas recusas da adesão, sem consumir nada; o teto
    /// por documento só é conferido quando `iam_person_id` vem junto. Cupom de
    /// desconto ainda não entra: ele é decidido ciclo a ciclo na emissão.
    ///
    /// Rota: `POST /v1/pay/recurrence/plans/simulate`
    #[inline]
    pub fn simulate_plan_schedule(
        &self,
        body: &SimulatePlanScheduleBody,
    ) -> Call<PlanScheduleSimulationDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/recurrence/plans/simulate",
            &[],
        );
        call.set_json(body);
        call
    }

    /// Adere um pagador a um plano de recorrência (cria a assinatura).
    ///
    /// Cria a assinatura, que é o vínculo entre um pagador e um plano.
    ///
    /// É a assinatura, não o plano, que gera cobrança: o plano é o molde, e cada
    /// assinatura tem o próprio ciclo, com data de início e situação próprias.
    ///
    /// Rota: `POST /v1/pay/recurrence/subscriptions`
    #[inline]
    pub fn subscribe(&self, body: &SubscribeBody) -> Call<SubscriptionDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/recurrence/subscriptions",
            &[],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `pay.role_payment_limits`. Acesso: `fz.pay().role_payment_limits()`.
#[derive(Debug, Clone)]
pub struct RolePaymentLimits(pub(crate) Ferrazio);

impl RolePaymentLimits {
    /// Remove a alçada de pagamento de um cargo no escopo.
    /// Requer `pay.configuracoes.alcada.manage`.
    ///
    /// Remove a alçada daquele cargo no escopo, que volta a não ter teto próprio
    /// definido aqui.
    ///
    /// - `role_id`: Cargo no `iam`
    ///
    /// Rota: `DELETE /v1/pay/role-payment-limits/{role_id}`
    #[inline]
    pub fn delete_one(&self, role_id: &str) -> ops::RolePaymentLimitsDeleteOne {
        ops::RolePaymentLimitsDeleteOne(Call::json(
            &self.0,
            Method::DELETE,
            "/v1/pay/role-payment-limits/{role_id}",
            &[&role_id],
        ))
    }

    /// Lista as alçadas de pagamento configuradas no escopo, com paginação por
    /// cursor. Requer `pay.configuracoes.alcada.read`.
    ///
    /// Lista as alçadas configuradas no escopo, com paginação por cursor opaco.
    ///
    /// Cargo ausente da lista não tem alçada configurada, o que é diferente de ter
    /// alçada zero.
    ///
    /// Rota: `GET /v1/pay/role-payment-limits`
    #[inline]
    pub fn list(&self) -> ops::RolePaymentLimitsList {
        ops::RolePaymentLimitsList(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/role-payment-limits",
            &[],
        ))
    }

    /// Define (upsert por `role_id`) a alçada de pagamento de um cargo.
    /// Requer `pay.configuracoes.alcada.manage`.
    ///
    /// Define a alçada de pagamento de um cargo: até quanto quem ocupa aquele cargo
    /// pode aprovar sozinho.
    ///
    /// É upsert por cargo, então enviar duas vezes atualiza. Alçada é limite de valor
    /// por papel, e não substitui a permissão de RBAC: o usuário precisa poder aprovar
    /// e estar dentro do teto.
    ///
    /// Rota: `PUT /v1/pay/role-payment-limits`
    #[inline]
    pub fn set(&self, body: &SetRolePaymentLimitBody) -> Call<RolePaymentLimitDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/pay/role-payment-limits", &[]);
        call.set_json(body);
        call
    }
}

/// Rotas de `pay.tax_calendar`. Acesso: `fz.pay().tax_calendar()`.
#[derive(Debug, Clone)]
pub struct TaxCalendar(pub(crate) Ferrazio);

impl TaxCalendar {
    /// Cria uma regra própria da organização (até 50).
    ///
    /// A regra diz a periodicidade, como o vencimento é contado, a política de dia
    /// não útil e a antecedência do aviso. As ocorrências são geradas na próxima
    /// consulta do calendário.
    ///
    /// Rota: `POST /v1/pay/tax-obligation-rules`
    #[inline]
    pub fn create_rule(&self, body: &TaxObligationRuleBody) -> Call<TaxObligationRuleViewDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/tax-obligation-rules", &[]);
        call.set_json(body);
        call
    }

    /// Apaga uma regra própria e as ocorrências em aberto dela. Regra do catálogo
    /// não sai: desligue com `active = false`.
    ///
    /// Ocorrências pagas ou dispensadas da regra apagada continuam no histórico.
    ///
    /// - `id`: Regra
    ///
    /// Rota: `DELETE /v1/pay/tax-obligation-rules/{id}`
    #[inline]
    pub fn delete_rule(&self, id: &str) -> ops::TaxCalendarDeleteRule {
        ops::TaxCalendarDeleteRule(Call::json(
            &self.0,
            Method::DELETE,
            "/v1/pay/tax-obligation-rules/{id}",
            &[&id],
        ))
    }

    /// Uma ocorrência do calendário.
    ///
    /// Inclui a regra de origem, o valor da guia, o pagamento e a observação.
    ///
    /// - `id`: Ocorrência
    ///
    /// Rota: `GET /v1/pay/tax-obligations/{id}`
    #[inline]
    pub fn get_one(&self, id: &str) -> ops::TaxCalendarGetOne {
        ops::TaxCalendarGetOne(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/tax-obligations/{id}",
            &[&id],
        ))
    }

    /// Calendário de obrigações da organização numa janela de até dois anos, em
    /// ordem de vencimento. Gera na hora as ocorrências que faltam.
    ///
    /// Filtra por situação e é paginado por cursor. Cada ocorrência traz
    /// competência, vencimento, valor, se está atrasada e o último aviso dado.
    ///
    /// Rota: `GET /v1/pay/tax-obligations`
    #[inline]
    pub fn list(&self, from: &str, to: &str) -> ops::TaxCalendarList {
        let mut call = Call::json(&self.0, Method::GET, "/v1/pay/tax-obligations", &[]);
        call.set_query("from", &from);
        call.set_query("to", &to);
        ops::TaxCalendarList(call)
    }

    /// Regras de vencimento da organização: as do catálogo do regime e as
    /// próprias, com o próximo vencimento de cada.
    ///
    /// As do catálogo vêm do regime tributário da organização; as próprias são
    /// criadas pela própria organização.
    ///
    /// Rota: `GET /v1/pay/tax-obligation-rules`
    #[inline]
    pub fn list_rules(&self) -> ops::TaxCalendarListRules {
        ops::TaxCalendarListRules(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/tax-obligation-rules",
            &[],
        ))
    }

    /// Marca a ocorrência como paga, dispensada ou de volta em aberto, e grava
    /// valor e observação.
    ///
    /// Sem dia de pagamento, marcar como paga usa hoje. Vencimento e competência
    /// vêm da regra e não mudam aqui.
    ///
    /// - `id`: Ocorrência
    ///
    /// Rota: `PATCH /v1/pay/tax-obligations/{id}`
    #[inline]
    pub fn update_one(&self, id: &str, body: &TaxObligationUpdateBody) -> Call<TaxObligationDto> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/pay/tax-obligations/{id}",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Edita uma regra, do catálogo ou própria. Editar a do catálogo a dá por
    /// conferida; as ocorrências em aberto passam a seguir o vencimento novo.
    ///
    /// Ocorrências pagas ou dispensadas não mudam.
    ///
    /// - `id`: Regra
    ///
    /// Rota: `PUT /v1/pay/tax-obligation-rules/{id}`
    #[inline]
    pub fn update_rule(
        &self,
        id: &str,
        body: &TaxObligationRuleBody,
    ) -> Call<TaxObligationRuleViewDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/pay/tax-obligation-rules/{id}",
            &[&id],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `pay.tax_rates`. Acesso: `fz.pay().tax_rates()`.
#[derive(Debug, Clone)]
pub struct TaxRates(pub(crate) Ferrazio);

impl TaxRates {
    /// Cria uma Alíquota fiscal.
    ///
    /// Cria uma alíquota fiscal do tenant. O tenant vem do contexto da sessão, nunca
    /// do corpo.
    ///
    /// Rota: `POST /v1/pay/tax-rates`
    #[inline]
    pub fn create(&self, body: &CreateTaxRateBody) -> Call<TaxRateDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/tax-rates", &[]);
        call.set_json(body);
        call
    }

    /// Remove uma Alíquota.
    ///
    /// Remove a alíquota do cadastro do tenant.
    ///
    /// O histórico já calculado com ela não é alterado: remover a regra não reescreve o
    /// passado.
    ///
    /// - `id`: Alíquota
    ///
    /// Rota: `DELETE /v1/pay/tax-rates/{id}`
    #[inline]
    pub fn delete_one(&self, id: &str) -> Call<DeleteTaxRateResultDto> {
        Call::json(&self.0, Method::DELETE, "/v1/pay/tax-rates/{id}", &[&id])
    }

    /// Lista Alíquotas do tenant com paginação por cursor.
    ///
    /// Lista as alíquotas do tenant com paginação por cursor opaco.
    ///
    /// Rota: `GET /v1/pay/tax-rates`
    #[inline]
    pub fn list(&self) -> ops::TaxRatesList {
        ops::TaxRatesList(Call::json(&self.0, Method::GET, "/v1/pay/tax-rates", &[]))
    }

    /// Consulta um CNPJ na Receita (CNAEs + dados cadastrais) para pré-preencher cadastro.
    ///
    /// Consulta o CNPJ na fonte pública e devolve dados cadastrais e CNAEs.
    ///
    /// Serve para pré-preencher cadastro em vez de exigir digitação: o cliente confirma
    /// o que veio. É consulta, não cadastro, e não grava nada no tenant.
    ///
    /// - `cnpj`: CNPJ (com ou sem máscara)
    ///
    /// Rota: `GET /v1/pay/cnpj-lookup/{cnpj}`
    #[inline]
    pub fn lookup_cnpj(&self, cnpj: &str) -> Call<CnpjInfoDto> {
        Call::json(&self.0, Method::GET, "/v1/pay/cnpj-lookup/{cnpj}", &[&cnpj])
    }

    /// Calcula a faixa + alíquota efetiva do Simples Nacional a partir do RBT12.
    ///
    /// Calcula a faixa e a alíquota efetiva do Simples Nacional a partir da receita
    /// bruta dos últimos doze meses.
    ///
    /// A efetiva não é a nominal da tabela: ela desconta a parcela a deduzir da faixa,
    /// e usar a nominal superestima o imposto justamente nas faixas em que a diferença
    /// pesa mais.
    ///
    /// Rota: `GET /v1/pay/simples-rate`
    #[inline]
    pub fn simples_rate(&self, anexo: PaySimplesAnexo, rbt12: &str) -> Call<SimplesRateDto> {
        let mut call = Call::json(&self.0, Method::GET, "/v1/pay/simples-rate", &[]);
        call.set_query("anexo", &anexo);
        call.set_query("rbt12", &rbt12);
        call
    }

    /// Vigia do limite do Simples Nacional da organização.
    ///
    /// Mostra o RBT12 e a receita do ano tirados do razão, a projeção até dezembro
    /// pela média dos últimos três meses, a faixa e em que nível a empresa está
    /// diante do sublimite estadual de R$ 3,6 milhões e do teto de R$ 4,8 milhões.
    ///
    /// A conta é refeita na hora; o aviso por evento (`pay.simples.limit_alerted`)
    /// sai da varredura diária, só quando o nível ou a faixa sobem.
    ///
    /// Rota: `GET /v1/pay/simples-watch`
    #[inline]
    pub fn simples_watch(&self) -> ops::TaxRatesSimplesWatch {
        ops::TaxRatesSimplesWatch(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/simples-watch",
            &[],
        ))
    }

    /// Simula o mês no Simples puro e no Simples com CBS pelo regime regular.
    ///
    /// A partir de 2027 a empresa do Simples pode recolher a CBS por fora para que o
    /// cliente empresa tome o crédito integral. O simulador compara o imposto do mês
    /// e o crédito do cliente nos dois modos. É estimativa: a parte de PIS e Cofins
    /// dentro do DAS vem de uma tabela aproximada, e o IBS fica de fora.
    ///
    /// Rota: `POST /v1/pay/simples-watch/simulate`
    #[inline]
    pub fn simulate_simples_hybrid(
        &self,
        body: &SimulateSimplesHybridBody,
    ) -> Call<SimplesHybridSimulationDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/pay/simples-watch/simulate", &[]);
        call.set_json(body);
        call
    }

    /// Atualiza uma Alíquota (PATCH).
    ///
    /// Atualização parcial: só os campos presentes no corpo mudam.
    ///
    /// Alíquota alterada vale para o cálculo dali em diante; o que já foi calculado e
    /// gravado não é reprocessado por esta rota.
    ///
    /// - `id`: Alíquota
    ///
    /// Rota: `PATCH /v1/pay/tax-rates/{id}`
    #[inline]
    pub fn update(&self, id: &str, body: &UpdateTaxRateBody) -> Call<TaxRateDto> {
        let mut call = Call::json(&self.0, Method::PATCH, "/v1/pay/tax-rates/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `pay.wallets`. Acesso: `fz.pay().wallets()`.
#[derive(Debug, Clone)]
pub struct Wallets(pub(crate) Ferrazio);

impl Wallets {
    /// Retorna o saldo atual derivado de uma wallet.
    ///
    /// O saldo é calculado pela API como `SUM` de todos os lançamentos
    /// (créditos − débitos) no ledger desta wallet.
    /// Retorna `200 OK` com `WalletBalanceDto`.
    /// Retorna `404` se a wallet não existir ou não pertencer ao tenant.
    ///
    /// - `wallet_id`: Wallet
    ///
    /// Rota: `GET /v1/pay/wallets/{wallet_id}/balance`
    #[inline]
    pub fn balance(&self, wallet_id: &str) -> Call<WalletBalanceDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/wallets/{wallet_id}/balance",
            &[&wallet_id],
        )
    }

    /// Cria uma wallet subordinada a uma conta gráfica.
    ///
    /// Retorna `201 Created` com o `WalletDto`.
    /// Retorna `400` se o par `(provider_id, currency)` não está habilitado ou a
    /// conta não existe. Retorna `409` se a combinação `(conta, moeda, adquirente)`
    /// já existe.
    ///
    /// - `account_id`: Conta gráfica dona
    ///
    /// Rota: `POST /v1/pay/financial-accounts/{account_id}/wallets`
    #[inline]
    pub fn create(&self, account_id: &str, body: &CreateWalletBody) -> Call<WalletDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/pay/financial-accounts/{account_id}/wallets",
            &[&account_id],
        );
        call.set_json(body);
        call
    }

    /// Lista as wallets de uma conta gráfica com paginação por cursor.
    ///
    /// Retorna `200 OK` com `WalletsListDto`.
    ///
    /// - `account_id`: Conta gráfica dona
    ///
    /// Rota: `GET /v1/pay/financial-accounts/{account_id}/wallets`
    #[inline]
    pub fn list(&self, account_id: &str) -> ops::WalletsList {
        ops::WalletsList(Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/financial-accounts/{account_id}/wallets",
            &[&account_id],
        ))
    }

    /// Como `list_internal`, mas devolve **todas** as wallets do tenant (não só as
    /// internas): inclui as de recebedor/beneficiário e cliente. Usado pelo Extrato
    /// (para o usuário escolher a carteira do lojista) e pelo resolvedor de nomes
    /// (para o split exibir o nome da conta, não o id cru). Ordenado por papel
    /// (recebedores primeiro, tubulação - taxa/externo - por último).
    ///
    /// Devolve **todas** as carteiras do tenant, e não só as internas: entram também as
    /// de recebedor e as de cliente.
    ///
    /// Serve a dois usos que precisam do conjunto completo: o extrato, onde o usuário
    /// escolhe a carteira do lojista, e a resolução de nomes, que faz o split mostrar o
    /// nome da conta em vez do id cru. A ordem é por papel, com recebedores primeiro e
    /// as carteiras de tubulação, como taxa e externo, por último.
    ///
    /// Rota: `GET /v1/pay/wallets/all`
    #[inline]
    pub fn list_all_wallets(&self) -> Call<WalletsInternalListDto> {
        Call::json(&self.0, Method::GET, "/v1/pay/wallets/all", &[])
    }

    /// Wallets ELEGÍVEIS a receber uma cobrança PIX - só **recebedores** (role
    /// `beneficiary`/`customer`). O cliente **nunca** pode cobrar direto
    /// numa carteira de taxa ou de lucro - ela só recebe por **rateio do settlement**.
    /// Usado pelos checkouts de cobrança; as demais telas usam `list_internal`.
    ///
    /// Deduplicado por `(conta, moeda)`: desde o R2 uma conta tem uma wallet POR
    /// ADQUIRENTE, mas o seletor não pode revelar o PSP (regra da plataforma) nem
    /// listar a mesma conta N vezes: o checkout emite via `beneficiary_person_id`
    /// e a API resolve a wallet do provedor roteado na emissão.
    ///
    /// ⚠️ Quem recebe é decidido pelo **papel**, e não por `is_internal`
    /// : é a mesma régua de `pick_account` na emissão
    /// (`EnsureWalletForPerson`), que escolhe a conta `beneficiary`/`customer` sem
    /// olhar a flag. A conta de recebimento criada por `POST /financial-accounts`
    /// sem o campo nasce `is_internal: false`, e filtrar por ela aqui deixava essa
    /// conta fora da lista enquanto a emissão a aceitava.
    ///
    /// Rota: `GET /v1/pay/wallets/charge-beneficiaries`
    #[inline]
    pub fn list_charge_beneficiaries(&self) -> Call<WalletsInternalListDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/pay/wallets/charge-beneficiaries",
            &[],
        )
    }

    /// Lista consolidada de TODAS as wallets internas do tenant numa só resposta.
    ///
    /// Rota: `GET /v1/pay/wallets/internal`
    #[inline]
    pub fn list_internal(&self) -> Call<WalletsInternalListDto> {
        Call::json(&self.0, Method::GET, "/v1/pay/wallets/internal", &[])
    }
}
