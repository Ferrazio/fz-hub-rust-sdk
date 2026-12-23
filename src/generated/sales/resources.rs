//! Rotas do módulo `sales`.
// Gerado por scripts/generate.ts. Não edite.

use super::ops;
use super::{
    AddCashMovementBody, AddSalespersonBody, ApplyCouponBody, CancelOrderBody, CashSessionPrintDto,
    CloseCashSessionBody, CommissionPayoutBody, CouponDto, CouponOrderPreviewDto, CouponStatusBody,
    CreateCashTerminalBody, CreateCouponBody, CreateOrderBody, CreatePairingCodeBody,
    CreatePriceListBody, GenerateReceivablesBody, IssueFiscalDocumentBody, IssueReturnDocumentBody,
    LocalServerBatchBody, LocalServerBatchResultDto, LocalServerDto, LocalServerListDto,
    LocalServerPairBody, LocalServerPairedDto, LocalServerPairingCodeDto, LocalServerSeqDto,
    MarkPaidExternallyBody, OpenCashSessionBody, OrderItemBody, PublishCheckoutBody,
    RegisterCounterSaleBody, RegisterReturnBody, ReserveStockBody, RetryCashFinanceIssueBody,
    SalesCashFinanceIssueReason, SalesCashSessionDto, SalesCashTerminalDto,
    SalesCheckoutRevokedDto, SalesCommissionPayoutDto, SalesCommissionRuleDto,
    SalesCommissionRuleListDto, SalesCommissionStatementDto, SalesCounterSaleDto,
    SalesFinancialConfigBody, SalesFinancialConfigDto, SalesFiscalConfigBody, SalesFiscalConfigDto,
    SalesGoalBody, SalesGoalDto, SalesGoalProgressDto, SalesIndicatorsDto,
    SalesOrderCheckoutLinkDto, SalesOrderCheckoutLinkListDto, SalesOrderCommissionListDto,
    SalesOrderDto, SalesOrderFiscalDocumentListDto, SalesOrderMarginDto, SalesOrderParticipantsDto,
    SalesOrderReceivableListDto, SalesOrderReservationListDto, SalesOrderReturnDocumentListDto,
    SalesOrderReturnDto, SalesOrderReturnListDto, SalesPriceDto, SalesPriceListDto,
    SalesPriceRemovedDto, SalesRoleBody, SalesRoleDto, SalesVoucherSettingsDto,
    SalesVoucherStatementDto, SalespersonDto, SetCommissionRuleBody, SetParticipantsBody,
    SetPriceBody, UpdateCashTerminalBody, UpdateCouponBody, UpdateOrderBody, UpdateOrderItemBody,
    UpdatePriceListBody, UpdateSalespersonBody, UpdateVoucherSettingsBody,
};
use crate::{Call, Ferrazio};
use reqwest::Method;

/// Rotas de `sales`. Acesso: `fz.sales()`.
#[derive(Debug, Clone)]
pub struct Sales(pub(crate) Ferrazio);

impl Sales {
    /// Rotas de `sales.cash_register`.
    pub fn cash_register(&self) -> CashRegister {
        CashRegister(self.0.clone())
    }

    /// Rotas de `sales.commission`.
    pub fn commission(&self) -> Commission {
        Commission(self.0.clone())
    }

    /// Rotas de `sales.counter`.
    pub fn counter(&self) -> Counter {
        Counter(self.0.clone())
    }

    /// Rotas de `sales.coupons`.
    pub fn coupons(&self) -> Coupons {
        Coupons(self.0.clone())
    }

    /// Rotas de `sales.goals`.
    pub fn goals(&self) -> Goals {
        Goals(self.0.clone())
    }

    /// Rotas de `sales.indicators`.
    pub fn indicators(&self) -> Indicators {
        Indicators(self.0.clone())
    }

    /// Rotas de `sales.local_server`.
    pub fn local_server(&self) -> LocalServer {
        LocalServer(self.0.clone())
    }

    /// Rotas de `sales.money`.
    pub fn money(&self) -> Money {
        Money(self.0.clone())
    }

    /// Rotas de `sales.orders`.
    pub fn orders(&self) -> Orders {
        Orders(self.0.clone())
    }

    /// Rotas de `sales.price_lists`.
    pub fn price_lists(&self) -> PriceLists {
        PriceLists(self.0.clone())
    }

    /// Rotas de `sales.returns`.
    pub fn returns(&self) -> Returns {
        Returns(self.0.clone())
    }

    /// Rotas de `sales.team`.
    pub fn team(&self) -> Team {
        Team(self.0.clone())
    }

    /// Rotas de `sales.vouchers`.
    pub fn vouchers(&self) -> Vouchers {
        Vouchers(self.0.clone())
    }
}

/// Rotas de `sales.cash_register`. Acesso: `fz.sales().cash_register()`.
#[derive(Debug, Clone)]
pub struct CashRegister(pub(crate) Ferrazio);

impl CashRegister {
    /// `POST /v1/sales/cash-sessions/{id}/movements`: sangria ou suprimento.
    ///
    /// Registra a retirada ou o reforço de dinheiro na gaveta do turno aberto.
    /// Sangria acima do limite do terminal exige `supervisor_approved`, que só vale
    /// para quem tem `sales.cash_register.supervise`.
    ///
    /// - `id`: ID do turno (Snowflake)
    ///
    /// Rota: `POST /v1/sales/cash-sessions/{id}/movements`
    #[inline]
    pub fn add_cash_movement(
        &self,
        id: &str,
        body: &AddCashMovementBody,
        idempotency_key: &str,
    ) -> Call<SalesCashSessionDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/sales/cash-sessions/{id}/movements",
            &[&id],
        );
        call.set_json(body);
        call.set_header("idempotency-key", idempotency_key);
        call
    }

    /// `GET /v1/sales/pos-reports/reconciliation`: conferência de caixa (supervisor).
    ///
    /// Por turno fechado: esperado, contado e diferença por forma, com operador e
    /// quem fechou. Só `sales.cash_register.supervise`.
    ///
    /// Rota: `GET /v1/sales/pos-reports/reconciliation`
    #[inline]
    pub fn cash_reconciliation(&self) -> ops::CashRegisterCashReconciliation {
        ops::CashRegisterCashReconciliation(Call::json(
            &self.0,
            Method::GET,
            "/v1/sales/pos-reports/reconciliation",
            &[],
        ))
    }

    /// `GET /v1/sales/cash-sessions/{id}/print`: leitura X ou redução Z (supervisor).
    ///
    /// X com turno aberto, Z com turno fechado, com totais e formas do agregado.
    /// Só `sales.cash_register.supervise`: traz o esperado.
    ///
    /// - `id`: ID do turno (Snowflake)
    ///
    /// Rota: `GET /v1/sales/cash-sessions/{id}/print`
    #[inline]
    pub fn cash_session_print(&self, id: &str) -> Call<CashSessionPrintDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/sales/cash-sessions/{id}/print",
            &[&id],
        )
    }

    /// `POST /v1/sales/cash-sessions/{id}/close`: fechamento cego do turno.
    ///
    /// O operador informa o que contou por meio sem ver o esperado; o fechamento
    /// gera o relatório Z do turno.
    ///
    /// - `id`: ID do turno (Snowflake)
    ///
    /// Rota: `POST /v1/sales/cash-sessions/{id}/close`
    #[inline]
    pub fn close_cash_session(
        &self,
        id: &str,
        body: &CloseCashSessionBody,
        idempotency_key: &str,
    ) -> Call<SalesCashSessionDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/sales/cash-sessions/{id}/close",
            &[&id],
        );
        call.set_json(body);
        call.set_header("idempotency-key", idempotency_key);
        call
    }

    /// `POST /v1/sales/cash-terminals`: cadastra o caixa físico. A partir do
    /// primeiro terminal ativo, a venda de balcão da loja exige turno aberto.
    ///
    /// Cadastra o terminal com número, nome, depósito, série fiscal e os limites
    /// de sangria e de desconto acima dos quais o supervisor autoriza.
    ///
    /// Rota: `POST /v1/sales/cash-terminals`
    #[inline]
    pub fn create_cash_terminal(
        &self,
        body: &CreateCashTerminalBody,
    ) -> Call<SalesCashTerminalDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/sales/cash-terminals", &[]);
        call.set_json(body);
        call
    }

    /// `GET /v1/sales/cash-sessions/{id}`: o turno com movimentos e o relatório.
    ///
    /// Traz os movimentos e o relatório X do turno. O esperado da gaveta só sai
    /// para quem tem `sales.cash_register.supervise`; o operador conta às cegas.
    ///
    /// - `id`: ID do turno (Snowflake)
    ///
    /// Rota: `GET /v1/sales/cash-sessions/{id}`
    #[inline]
    pub fn get_cash_session(&self, id: &str) -> Call<SalesCashSessionDto> {
        Call::json(&self.0, Method::GET, "/v1/sales/cash-sessions/{id}", &[&id])
    }

    /// `GET /v1/sales/cash-terminals/{id}`: um terminal.
    ///
    /// Devolve o terminal da organização pelo id, ligado ou desligado.
    ///
    /// - `id`: ID do terminal (Snowflake)
    ///
    /// Rota: `GET /v1/sales/cash-terminals/{id}`
    #[inline]
    pub fn get_cash_terminal(&self, id: &str) -> Call<SalesCashTerminalDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/sales/cash-terminals/{id}",
            &[&id],
        )
    }

    /// `GET /v1/sales/cash-finance-issues`: o que nao chegou ao financeiro.
    ///
    /// Linhas do caixa que desistiram de lancar no `pay` (`dead`) ou turnos
    /// fechados sem a configuracao de carteiras (`no_config`), da loja do contexto.
    ///
    /// Rota: `GET /v1/sales/cash-finance-issues`
    #[inline]
    pub fn list_cash_finance_issues(
        &self,
        reason: SalesCashFinanceIssueReason,
    ) -> ops::CashRegisterListCashFinanceIssues {
        let mut call = Call::json(&self.0, Method::GET, "/v1/sales/cash-finance-issues", &[]);
        call.set_query("reason", &reason);
        ops::CashRegisterListCashFinanceIssues(call)
    }

    /// `GET /v1/sales/cash-sessions`: o histórico de turnos.
    ///
    /// Turnos da organização, paginados e filtráveis por terminal e status. O
    /// esperado da gaveta só sai para quem tem `sales.cash_register.supervise`.
    ///
    /// Rota: `GET /v1/sales/cash-sessions`
    #[inline]
    pub fn list_cash_sessions(&self) -> ops::CashRegisterListCashSessions {
        ops::CashRegisterListCashSessions(Call::json(
            &self.0,
            Method::GET,
            "/v1/sales/cash-sessions",
            &[],
        ))
    }

    /// `GET /v1/sales/cash-terminals`: os caixas da loja, com o turno aberto.
    ///
    /// Lista os terminais da organização com o turno aberto de cada um. Os
    /// desligados só vêm com `include_inactive`.
    ///
    /// Rota: `GET /v1/sales/cash-terminals`
    #[inline]
    pub fn list_cash_terminals(&self) -> ops::CashRegisterListCashTerminals {
        ops::CashRegisterListCashTerminals(Call::json(
            &self.0,
            Method::GET,
            "/v1/sales/cash-terminals",
            &[],
        ))
    }

    /// `POST /v1/sales/cash-sessions`: abre o turno do operador no terminal.
    ///
    /// Abre o turno com o troco inicial informado. O terminal precisa estar ativo e
    /// sem turno aberto.
    ///
    /// Rota: `POST /v1/sales/cash-sessions`
    #[inline]
    pub fn open_cash_session(
        &self,
        body: &OpenCashSessionBody,
        idempotency_key: &str,
    ) -> Call<SalesCashSessionDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/sales/cash-sessions", &[]);
        call.set_json(body);
        call.set_header("idempotency-key", idempotency_key);
        call
    }

    /// `GET /v1/sales/pos-reports/methods`: totais por forma de pagamento.
    ///
    /// Soma por forma de pagamento no período, com troco e cancelado.
    ///
    /// Rota: `GET /v1/sales/pos-reports/methods`
    #[inline]
    pub fn pos_methods(&self) -> ops::CashRegisterPosMethods {
        ops::CashRegisterPosMethods(Call::json(
            &self.0,
            Method::GET,
            "/v1/sales/pos-reports/methods",
            &[],
        ))
    }

    /// `GET /v1/sales/pos-reports/products`: vendas do caixa por produto ou categoria.
    ///
    /// Por variante ou por categoria (a do momento da venda), por dia, paginado por cursor.
    ///
    /// Rota: `GET /v1/sales/pos-reports/products`
    #[inline]
    pub fn pos_products(&self) -> ops::CashRegisterPosProducts {
        ops::CashRegisterPosProducts(Call::json(
            &self.0,
            Method::GET,
            "/v1/sales/pos-reports/products",
            &[],
        ))
    }

    /// `GET /v1/sales/pos-reports/summary`: resumo agregado do caixa.
    ///
    /// Soma os agregados gravados na transação da venda, do cancelamento e da devolução,
    /// agrupados por hora, dia, loja, terminal ou operador, paginado por cursor.
    ///
    /// Rota: `GET /v1/sales/pos-reports/summary`
    #[inline]
    pub fn pos_summary(&self) -> ops::CashRegisterPosSummary {
        ops::CashRegisterPosSummary(Call::json(
            &self.0,
            Method::GET,
            "/v1/sales/pos-reports/summary",
            &[],
        ))
    }

    /// `POST /v1/sales/cash-finance-issues/{id}/retry`: reprocessa a pendencia.
    ///
    /// Rele a configuracao atual de carteiras e devolve a linha (ou o turno) a
    /// fila do lancamento no `pay`.
    ///
    /// - `id`: Id da pendencia (Snowflake)
    ///
    /// Rota: `POST /v1/sales/cash-finance-issues/{id}/retry`
    #[inline]
    pub fn retry_cash_finance_issue(&self, id: &str, body: &RetryCashFinanceIssueBody) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::POST,
            "/v1/sales/cash-finance-issues/{id}/retry",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `GET /v1/sales/pos-reports/store-discrepancies`: pendencias da loja.
    ///
    /// Dia em que o que o servidor da loja disse nao bate com o que o hub
    /// recebeu, e operacao de operador sem a permissao na versao do feed que a
    /// loja tinha. So `sales.cash_register.supervise`.
    ///
    /// Rota: `GET /v1/sales/pos-reports/store-discrepancies`
    #[inline]
    pub fn store_discrepancies(&self) -> ops::CashRegisterStoreDiscrepancies {
        ops::CashRegisterStoreDiscrepancies(Call::json(
            &self.0,
            Method::GET,
            "/v1/sales/pos-reports/store-discrepancies",
            &[],
        ))
    }

    /// `PATCH /v1/sales/cash-terminals/{id}`: altera, liga ou desliga o terminal.
    ///
    /// Altera nome, série fiscal e limites, ou liga e desliga o terminal. O código
    /// não muda.
    ///
    /// - `id`: ID do terminal (Snowflake)
    ///
    /// Rota: `PATCH /v1/sales/cash-terminals/{id}`
    #[inline]
    pub fn update_cash_terminal(
        &self,
        id: &str,
        body: &UpdateCashTerminalBody,
    ) -> Call<SalesCashTerminalDto> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/sales/cash-terminals/{id}",
            &[&id],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `sales.commission`. Acesso: `fz.sales().commission()`.
#[derive(Debug, Clone)]
pub struct Commission(pub(crate) Ferrazio);

impl Commission {
    /// `DELETE /v1/sales/commission-rules/{id}`: apaga uma regra de comissão.
    ///
    /// Quem ficou sem ela segue o nível de cima. A comissão já lançada não muda.
    ///
    /// - `id`: ID da regra (Snowflake)
    ///
    /// Rota: `DELETE /v1/sales/commission-rules/{id}`
    #[inline]
    pub fn delete_commission_rule(&self, id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/sales/commission-rules/{id}",
            &[&id],
        )
    }

    /// `GET /v1/sales/commission-statement` - o extrato do período.
    ///
    /// Soma as linhas de comissão lançadas na confirmação das vendas do período, menos o devolvido dentro do alcance de cada linha e, na
    /// base `received`, só a fração já recebida, lida no `pay` na hora.
    ///
    /// Rota: `GET /v1/sales/commission-statement`
    #[inline]
    pub fn get_commission_statement(
        &self,
        from: &str,
        to: &str,
    ) -> ops::CommissionGetCommissionStatement {
        let mut call = Call::json(&self.0, Method::GET, "/v1/sales/commission-statement", &[]);
        call.set_query("from", &from);
        call.set_query("to", &to);
        ops::CommissionGetCommissionStatement(call)
    }

    /// `GET /v1/sales/commission-rules` - as regras de cada papel: a do tenant,
    /// as dos cargos e as das pessoas.
    ///
    /// A da pessoa ajusta a do cargo, que ajusta a do tenant.
    ///
    /// Rota: `GET /v1/sales/commission-rules`
    #[inline]
    pub fn list_commission_rules(&self) -> Call<SalesCommissionRuleListDto> {
        Call::json(&self.0, Method::GET, "/v1/sales/commission-rules", &[])
    }

    /// `GET /v1/sales/orders/{id}/commissions`: a comissão da venda.
    ///
    /// As linhas por pessoa e papel, congeladas na confirmação, com a base, o
    /// percentual e o bolo do papel.
    ///
    /// - `id`: ID da venda (Snowflake)
    ///
    /// Rota: `GET /v1/sales/orders/{id}/commissions`
    #[inline]
    pub fn list_order_commissions(&self, id: &str) -> Call<SalesOrderCommissionListDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/sales/orders/{id}/commissions",
            &[&id],
        )
    }

    /// `GET /v1/sales/commission/me`: a comissão de quem chama.
    ///
    /// Como vendedor e como executante, no período pedido, e a carteira de
    /// comissão no `pay` (saldo livre e o que o cartão ainda vai liberar, com
    /// a data). O membro é sempre o da sessão.
    ///
    /// Rota: `GET /v1/sales/commission/me`
    #[inline]
    pub fn my_commission_statement(
        &self,
        from: &str,
        to: &str,
    ) -> Call<SalesCommissionStatementDto> {
        let mut call = Call::json(&self.0, Method::GET, "/v1/sales/commission/me", &[]);
        call.set_query("from", &from);
        call.set_query("to", &to);
        call
    }

    /// `POST /v1/sales/orders/{id}/commissions/recalculate`: refaz a comissão.
    ///
    /// Só enquanto nenhum título da venda recebeu dinheiro; depois disso responde
    /// `412`.
    ///
    /// - `id`: ID da venda (Snowflake)
    ///
    /// Rota: `POST /v1/sales/orders/{id}/commissions/recalculate`
    #[inline]
    pub fn recalculate_order_commissions(&self, id: &str) -> Call<SalesOrderCommissionListDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/sales/orders/{id}/commissions/recalculate",
            &[&id],
        )
    }

    /// `POST /v1/sales/commission/me/payouts`: saque da carteira de comissão.
    ///
    /// Sempre de quem chama. O valor volta da carteira de comissão para a do
    /// lojista e o financeiro ganha uma conta a pagar à pessoa, com a conta
    /// bancária padrão do cadastro (mascarada) nas instruções; a conta passa pela
    /// alçada como qualquer conta a pagar.
    ///
    /// Rota: `POST /v1/sales/commission/me/payouts`
    #[inline]
    pub fn request_my_commission_payout(
        &self,
        body: &CommissionPayoutBody,
    ) -> Call<SalesCommissionPayoutDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/sales/commission/me/payouts",
            &[],
        );
        call.set_json(body);
        call
    }

    /// `PUT /v1/sales/commission-rules` - grava a regra de um papel num nível.
    /// Repetir o par papel e nível sobrescreve.
    ///
    /// O `set` define o percentual (0 a 100, até 4 casas) e os termos; o 6% dos
    /// executantes com `split` vira 3% para cada um de dois. `add` e `percent`
    /// ajustam o nível de cima e não levam termos.
    ///
    /// Rota: `PUT /v1/sales/commission-rules`
    #[inline]
    pub fn set_commission_rule(
        &self,
        body: &SetCommissionRuleBody,
    ) -> Call<SalesCommissionRuleDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/sales/commission-rules", &[]);
        call.set_json(body);
        call
    }
}

/// Rotas de `sales.counter`. Acesso: `fz.sales().counter()`.
#[derive(Debug, Clone)]
pub struct Counter(pub(crate) Ferrazio);

impl Counter {
    /// `GET /v1/sales/counter-sales/summary`: o caixa do período.
    ///
    /// Vendas, canceladas, total e troco, e o total por forma de pagamento. Os
    /// dias são de Brasília; a organização da sessão filtra como a lista de
    /// vendas.
    ///
    /// Rota: `GET /v1/sales/counter-sales/summary`
    #[inline]
    pub fn counter_summary(&self, from: &str, to: &str) -> ops::CounterCounterSummary {
        let mut call = Call::json(&self.0, Method::GET, "/v1/sales/counter-sales/summary", &[]);
        call.set_query("from", &from);
        call.set_query("to", &to);
        ops::CounterCounterSummary(call)
    }

    /// `GET /v1/sales/counter-sales/{id}`: a venda de balcão.
    ///
    /// Tudo o que o cupom não fiscal imprime, para reimprimir: linhas com GTIN e
    /// unidade, pagamentos com troco, cliente, vendedor e o andamento da baixa e
    /// do título.
    ///
    /// - `id`: ID da venda (Snowflake)
    ///
    /// Rota: `GET /v1/sales/counter-sales/{id}`
    #[inline]
    pub fn get_counter_sale(&self, id: &str) -> Call<SalesCounterSaleDto> {
        Call::json(&self.0, Method::GET, "/v1/sales/counter-sales/{id}", &[&id])
    }

    /// `POST /v1/sales/counter-sales`: registra a venda de balcão.
    ///
    /// Uma chamada só: a venda nasce confirmada, o estoque sai pelo lote do PDV e
    /// o título nasce pago por fora. Estoque fora do ar deixa a venda de pé com
    /// `stock_status = pending`; a mesma chamada (ou `retry`) termina. A nota é
    /// outro botão: `POST /v1/sales/orders/{id}/fiscal-documents`, que não dá
    /// saída de novo.
    ///
    /// Rota: `POST /v1/sales/counter-sales`
    #[inline]
    pub fn register_counter_sale(
        &self,
        body: &RegisterCounterSaleBody,
        idempotency_key: &str,
    ) -> Call<SalesCounterSaleDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/sales/counter-sales", &[]);
        call.set_json(body);
        call.set_header("idempotency-key", idempotency_key);
        call
    }

    /// `POST /v1/sales/counter-sales/{id}/retry`: retoma o que ficou pendente.
    ///
    /// Tenta de novo a baixa no estoque e, depois dela, o título pago. Sem nada
    /// pendente devolve a venda como está; a recusa do estoque agora cancela a
    /// venda e responde 412.
    ///
    /// - `id`: ID da venda (Snowflake)
    ///
    /// Rota: `POST /v1/sales/counter-sales/{id}/retry`
    #[inline]
    pub fn retry_counter_sale(&self, id: &str) -> Call<SalesCounterSaleDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/sales/counter-sales/{id}/retry",
            &[&id],
        )
    }
}

/// Rotas de `sales.coupons`. Acesso: `fz.sales().coupons()`.
#[derive(Debug, Clone)]
pub struct Coupons(pub(crate) Ferrazio);

impl Coupons {
    /// `POST /v1/sales/orders/{id}/coupon` - aplica o cupom.
    ///
    /// O resgate e o desconto no documento acontecem na **mesma transação**: cupom
    /// aplicado e total do documento não podem existir um sem o outro.
    ///
    /// ⚠️ **Um cupom por documento.** Trocar é remover e aplicar, explicitamente:
    /// substituir em silêncio faria o desconto da tela mudar sem ninguém pedir, e o
    /// resgate anterior ficaria consumindo teto para sempre.
    ///
    /// O valor concedido pode ser **menor** que o calculado, quando o teto por
    /// documento tinha menos saldo do que a campanha queria dar - a resposta traz o
    /// que de fato entrou no documento.
    ///
    /// - `id`: ID do documento (Snowflake)
    ///
    /// Rota: `POST /v1/sales/orders/{id}/coupon`
    #[inline]
    pub fn apply_coupon(&self, id: &str, body: &ApplyCouponBody) -> Call<SalesOrderDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/sales/orders/{id}/coupon",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/sales/coupons` - cria a campanha.
    ///
    /// ⚠️ Campanha **sem nenhum teto é um desconto aberto**: código vazado é o modo
    /// de falha normal do cupom, não a exceção, e são `max_redemptions` e os tetos
    /// por documento que impedem uma pessoa esvaziar a promoção sozinha.
    ///
    /// Rota: `POST /v1/sales/coupons`
    #[inline]
    pub fn create_coupon(&self, body: &CreateCouponBody) -> Call<CouponDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/sales/coupons", &[]);
        call.set_json(body);
        call
    }

    /// `GET /v1/sales/coupons/{id}` - a campanha por id **ou por código**.
    ///
    /// Aceita os dois porque a tela do operador procura pelo que o cliente digitou,
    /// e obrigá-la a resolver o id antes seria uma ida a mais para chegar na mesma
    /// linha. Um id é sempre numérico e um código nunca é.
    ///
    /// - `id`: ID da campanha, ou o CÓDIGO dela
    ///
    /// Rota: `GET /v1/sales/coupons/{id}`
    #[inline]
    pub fn get_coupon(&self, id: &str) -> Call<CouponDto> {
        Call::json(&self.0, Method::GET, "/v1/sales/coupons/{id}", &[&id])
    }

    /// `GET /v1/sales/coupons` - lista as campanhas do tenant.
    ///
    /// `status` ausente traz todas, inclusive as arquivadas: a campanha encerrada
    /// continua explicando o desconto que aparece num documento antigo.
    ///
    /// Os contadores de consumo (`redeemed_count`, `redeemed_amount`) vêm junto
    /// porque são o que diz se a campanha ainda tem vaga - eles não são relatório, e
    /// sim as colunas onde o teto global é imposto.
    ///
    /// Rota: `GET /v1/sales/coupons`
    #[inline]
    pub fn list_coupons(&self) -> ops::CouponsListCoupons {
        ops::CouponsListCoupons(Call::json(&self.0, Method::GET, "/v1/sales/coupons", &[]))
    }

    /// `GET /v1/sales/coupons/{id}/redemptions` - quem usou a campanha.
    ///
    /// A lista mostra o documento que consumiu e quanto foi concedido; o **documento
    /// do cliente não aparece**, nem em hash.
    ///
    /// - `id`: ID da campanha (Snowflake)
    ///
    /// Rota: `GET /v1/sales/coupons/{id}/redemptions`
    #[inline]
    pub fn list_redemptions(&self, id: &str) -> ops::CouponsListRedemptions {
        ops::CouponsListRedemptions(Call::json(
            &self.0,
            Method::GET,
            "/v1/sales/coupons/{id}/redemptions",
            &[&id],
        ))
    }

    /// `POST /v1/sales/orders/{id}/coupon/preview` - calcula **sem consumir**.
    ///
    /// Nada é gravado: nenhum teto anda, nenhum resgate nasce. É o que a tela chama
    /// enquanto a pessoa digita o código.
    ///
    /// - `id`: ID do documento (Snowflake)
    ///
    /// Rota: `POST /v1/sales/orders/{id}/coupon/preview`
    #[inline]
    pub fn preview_coupon(&self, id: &str, body: &ApplyCouponBody) -> Call<CouponOrderPreviewDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/sales/orders/{id}/coupon/preview",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `DELETE /v1/sales/orders/{id}/coupon` - tira o cupom do documento.
    ///
    /// Devolve os tetos consumidos e **restaura o desconto de linha** que um cupom
    /// exclusivo tinha suprimido - por isso as linhas nunca são reescritas quando o
    /// cupom entra: zerá-las perderia a negociação original.
    ///
    /// Remover onde não havia cupom é inofensivo.
    ///
    /// - `id`: ID do documento (Snowflake)
    ///
    /// Rota: `DELETE /v1/sales/orders/{id}/coupon`
    #[inline]
    pub fn remove_coupon(&self, id: &str) -> Call<SalesOrderDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/sales/orders/{id}/coupon",
            &[&id],
        )
    }

    /// `POST /v1/sales/coupons/{id}/status` - ativa, pausa ou arquiva.
    ///
    /// Pausar **para de aceitar e volta**; arquivar é terminal. Nenhum dos dois
    /// mexe em resgate já feito: o desconto que a pessoa recebeu não some porque a
    /// campanha acabou.
    ///
    /// - `id`: ID da campanha (Snowflake)
    ///
    /// Rota: `POST /v1/sales/coupons/{id}/status`
    #[inline]
    pub fn set_coupon_status(&self, id: &str, body: &CouponStatusBody) -> Call<CouponDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/sales/coupons/{id}/status",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PATCH /v1/sales/coupons/{id}` - ajusta vigência, tetos e alvos.
    ///
    /// O **valor** da campanha não está aqui de propósito: mudá-lo reescreveria o
    /// desconto de quem já recebeu o código.
    ///
    /// - `id`: ID da campanha (Snowflake)
    ///
    /// Rota: `PATCH /v1/sales/coupons/{id}`
    #[inline]
    pub fn update_coupon(&self, id: &str, body: &UpdateCouponBody) -> Call<CouponDto> {
        let mut call = Call::json(&self.0, Method::PATCH, "/v1/sales/coupons/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `sales.goals`. Acesso: `fz.sales().goals()`.
#[derive(Debug, Clone)]
pub struct Goals(pub(crate) Ferrazio);

impl Goals {
    /// `POST /v1/sales/goals`: cria uma meta.
    ///
    /// O alvo da empresa (`set`) e os ajustes do cargo e da pessoa (`add` ou
    /// `percent`), por faturamento, quantidade ou pedidos.
    ///
    /// Rota: `POST /v1/sales/goals`
    #[inline]
    pub fn create_goal(&self, body: &SalesGoalBody) -> Call<SalesGoalDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/sales/goals", &[]);
        call.set_json(body);
        call
    }

    /// `DELETE /v1/sales/goals/{id}`: apaga a meta.
    ///
    /// Só a que ainda não fechou período; a que já fechou se encerra pela data de
    /// fim.
    ///
    /// - `id`: ID da meta (Snowflake)
    ///
    /// Rota: `DELETE /v1/sales/goals/{id}`
    #[inline]
    pub fn delete_goal(&self, id: &str) -> Call<()> {
        Call::empty(&self.0, Method::DELETE, "/v1/sales/goals/{id}", &[&id])
    }

    /// `GET /v1/sales/goals/progress`: o painel de metas da equipe.
    ///
    /// Alvo efetivo, realizado, percentual e ritmo de cada pessoa no período, com
    /// os níveis aplicados. Período já fechado responde a fotografia do
    /// fechamento (`closed_at` preenchido), com o cargo da época.
    ///
    /// Rota: `GET /v1/sales/goals/progress`
    #[inline]
    pub fn goal_progress(&self, periodicity: &str, period: &str) -> ops::GoalsGoalProgress {
        let mut call = Call::json(&self.0, Method::GET, "/v1/sales/goals/progress", &[]);
        call.set_query("periodicity", &periodicity);
        call.set_query("period", &period);
        ops::GoalsGoalProgress(call)
    }

    /// `GET /v1/sales/goals`: o cadastro de metas.
    ///
    /// Metas da empresa, do cargo e da pessoa, com filtro por pessoa.
    ///
    /// Rota: `GET /v1/sales/goals`
    #[inline]
    pub fn list_goals(&self) -> ops::GoalsListGoals {
        ops::GoalsListGoals(Call::json(&self.0, Method::GET, "/v1/sales/goals", &[]))
    }

    /// `GET /v1/sales/goals/me`: as metas de quem chama.
    ///
    /// O mesmo painel, só da pessoa da sessão. O membro é sempre o da sessão.
    ///
    /// Rota: `GET /v1/sales/goals/me`
    #[inline]
    pub fn my_goal_progress(&self, periodicity: &str, period: &str) -> Call<SalesGoalProgressDto> {
        let mut call = Call::json(&self.0, Method::GET, "/v1/sales/goals/me", &[]);
        call.set_query("periodicity", &periodicity);
        call.set_query("period", &period);
        call
    }

    /// `PUT /v1/sales/goals/{id}`: troca a meta.
    ///
    /// Com um período já fechado, só a data de fim muda: o passado não se
    /// reescreve.
    ///
    /// - `id`: ID da meta (Snowflake)
    ///
    /// Rota: `PUT /v1/sales/goals/{id}`
    #[inline]
    pub fn update_goal(&self, id: &str, body: &SalesGoalBody) -> Call<SalesGoalDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/sales/goals/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `sales.indicators`. Acesso: `fz.sales().indicators()`.
#[derive(Debug, Clone)]
pub struct Indicators(pub(crate) Ferrazio);

impl Indicators {
    /// `GET /v1/sales/orders/{id}/margin`: a margem de uma venda.
    ///
    /// O preço de cada linha contra o CMV que o estoque apurou na saída dela.
    /// Serviço custa zero; mercadoria que ainda não saiu fica `pending`, fora
    /// das somas, e `complete` vem `false`.
    ///
    /// - `id`: ID da venda (Snowflake)
    ///
    /// Rota: `GET /v1/sales/orders/{id}/margin`
    #[inline]
    pub fn order_margin(&self, id: &str) -> Call<SalesOrderMarginDto> {
        Call::json(&self.0, Method::GET, "/v1/sales/orders/{id}/margin", &[&id])
    }

    /// `GET /v1/sales/indicators`: ticket médio e venda por período, vendedor e
    /// canal.
    ///
    /// Conta as vendas **confirmadas** no período (dias de Brasília); orçamento e
    /// venda cancelada não entram. O devolvido é o crédito das devoluções dessas
    /// vendas, em qualquer data. A organização da sessão filtra como a lista de
    /// vendas: as dela e as sem dono.
    ///
    /// Rota: `GET /v1/sales/indicators`
    #[inline]
    pub fn sales_indicators(
        &self,
        from: &str,
        to: &str,
        group_by: &str,
    ) -> Call<SalesIndicatorsDto> {
        let mut call = Call::json(&self.0, Method::GET, "/v1/sales/indicators", &[]);
        call.set_query("from", &from);
        call.set_query("to", &to);
        call.set_query("group_by", &group_by);
        call
    }
}

/// Rotas de `sales.local_server`. Acesso: `fz.sales().local_server()`.
#[derive(Debug, Clone)]
pub struct LocalServer(pub(crate) Ferrazio);

impl LocalServer {
    /// `POST /v1/sales/local-servers/pairing-codes`: gera o código de pareamento.
    ///
    /// Cria o servidor pendente com validade de 24 h. O código só aparece aqui.
    ///
    /// Rota: `POST /v1/sales/local-servers/pairing-codes`
    #[inline]
    pub fn create_pairing_code(
        &self,
        body: &CreatePairingCodeBody,
    ) -> Call<LocalServerPairingCodeDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/sales/local-servers/pairing-codes",
            &[],
        );
        call.set_json(body);
        call
    }

    /// `GET /v1/sales/local-servers`: os servidores da loja da organização.
    ///
    /// Lista pendentes, ativos e revogados, com o último contato.
    ///
    /// Rota: `GET /v1/sales/local-servers`
    #[inline]
    pub fn list_local_servers(&self) -> Call<LocalServerListDto> {
        Call::json(&self.0, Method::GET, "/v1/sales/local-servers", &[])
    }

    /// `GET /v1/sales/local-servers/nfce-conflicts`: notas de contingência da loja
    /// em conflito com o hub.
    ///
    /// A venda já tinha nota do hub ou o hub recusou a venda: cada linha diz o
    /// motivo e o que fazer.
    ///
    /// Rota: `GET /v1/sales/local-servers/nfce-conflicts`
    #[inline]
    pub fn list_nfce_conflicts(&self) -> ops::LocalServerListNfceConflicts {
        ops::LocalServerListNfceConflicts(Call::json(
            &self.0,
            Method::GET,
            "/v1/sales/local-servers/nfce-conflicts",
            &[],
        ))
    }

    /// `GET /v1/sales/local-servers/feed`: uma página de catálogo, preço, cliente
    /// ou operadores para o servidor da loja, assinada.
    ///
    /// O caminho com a query entra na assinatura como foi enviado. Só com o
    /// módulo pago da loja em `full` ou `read_only`.
    ///
    /// Rota: `GET /v1/sales/local-servers/feed` (pública)
    #[inline]
    pub fn local_server_feed(
        &self,
        collection: &str,
        x_fz_server: &str,
        x_fz_timestamp: &str,
        x_fz_nonce: &str,
        x_fz_signature: &str,
    ) -> ops::LocalServerLocalServerFeed {
        let mut call =
            Call::json(&self.0, Method::GET, "/v1/sales/local-servers/feed", &[]).public();
        call.set_query("collection", &collection);
        call.set_header("x-fz-server", x_fz_server);
        call.set_header("x-fz-timestamp", x_fz_timestamp);
        call.set_header("x-fz-nonce", x_fz_nonce);
        call.set_header("x-fz-signature", x_fz_signature);
        ops::LocalServerLocalServerFeed(call)
    }

    /// `GET /v1/sales/local-servers/seq`: a marca da última mudança de cada
    /// coleção do catálogo, assinada.
    ///
    /// A loja só lê o feed da coleção cuja marca mudou desde a última passada
    /// completa. Sem como resolver o módulo, `503`: a loja guarda a última
    /// confirmação e a deixa envelhecer, sem trava falsa.
    ///
    /// Rota: `GET /v1/sales/local-servers/seq` (pública)
    #[inline]
    pub fn local_server_seq(
        &self,
        x_fz_server: &str,
        x_fz_timestamp: &str,
        x_fz_nonce: &str,
        x_fz_signature: &str,
    ) -> Call<LocalServerSeqDto> {
        let mut call =
            Call::json(&self.0, Method::GET, "/v1/sales/local-servers/seq", &[]).public();
        call.set_header("x-fz-server", x_fz_server);
        call.set_header("x-fz-timestamp", x_fz_timestamp);
        call.set_header("x-fz-nonce", x_fz_nonce);
        call.set_header("x-fz-signature", x_fz_signature);
        call
    }

    /// `POST /v1/sales/local-servers/pair`: o servidor da loja troca o código de
    /// uso único pelo registro da sua chave pública.
    ///
    /// Sem sessão: a credencial é o código.
    ///
    /// Rota: `POST /v1/sales/local-servers/pair` (pública)
    #[inline]
    pub fn pair_local_server(&self, body: &LocalServerPairBody) -> Call<LocalServerPairedDto> {
        let mut call =
            Call::json(&self.0, Method::POST, "/v1/sales/local-servers/pair", &[]).public();
        call.set_json(body);
        call
    }

    /// `POST /v1/sales/local-servers/{id}/revoke`: revoga o servidor.
    ///
    /// A chave deixa de valer na hora; parear de novo exige outro código.
    ///
    /// - `id`: Id do servidor (Snowflake)
    ///
    /// Rota: `POST /v1/sales/local-servers/{id}/revoke`
    #[inline]
    pub fn revoke_local_server(&self, id: &str) -> Call<LocalServerDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/sales/local-servers/{id}/revoke",
            &[&id],
        )
    }

    /// `POST /v1/sales/local-servers/batches`: lote da fila de saída do servidor
    /// da loja, assinado.
    ///
    /// Idempotente pelo id do item: o item já aceito volta como `duplicate`.
    /// Só com o módulo pago da loja em `full`.
    ///
    /// Rota: `POST /v1/sales/local-servers/batches` (pública)
    #[inline]
    pub fn submit_local_server_batch(
        &self,
        body: &LocalServerBatchBody,
        x_fz_server: &str,
        x_fz_timestamp: &str,
        x_fz_nonce: &str,
        x_fz_signature: &str,
    ) -> Call<LocalServerBatchResultDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/sales/local-servers/batches",
            &[],
        )
        .public();
        call.set_json(body);
        call.set_header("x-fz-server", x_fz_server);
        call.set_header("x-fz-timestamp", x_fz_timestamp);
        call.set_header("x-fz-nonce", x_fz_nonce);
        call.set_header("x-fz-signature", x_fz_signature);
        call
    }
}

/// Rotas de `sales.money`. Acesso: `fz.sales().money()`.
#[derive(Debug, Clone)]
pub struct Money(pub(crate) Ferrazio);

impl Money {
    /// `POST /v1/sales/orders/{id}/receivables` - a venda vira dívida do cliente.
    ///
    /// **Idempotente**: a referência do título no `pay` é `fz:sale-{id}`, e
    /// repetir a chamada devolve as mesmas parcelas em vez de criar uma segunda
    /// dívida - inclusive quando a primeira tentativa expirou depois de o título já
    /// ter nascido do outro lado. Sem isso, o cliente seria cobrado
    /// duas vezes e nada nas telas mostraria a duplicata.
    ///
    /// ⚠️ **Uma venda, um título**: não há parcelamento, e isso é decisão de produto. Quando ele voltar, volta pelo motor de parcelas do `pay`, que rateia com resíduo de dono definido; a relação já é 1..N para
    /// que a volta seja uma adição, e não uma migração de dado de dinheiro.
    ///
    /// Recusa com `412` quando o documento ainda é orçamento (proposta não é dívida)
    /// ou quando falta a configuração financeira - e a recusa nomeia o que
    /// configurar.
    ///
    /// - `id`: ID do documento (Snowflake)
    ///
    /// Rota: `POST /v1/sales/orders/{id}/receivables`
    #[inline]
    pub fn generate_receivables(
        &self,
        id: &str,
        body: &GenerateReceivablesBody,
    ) -> Call<SalesOrderReceivableListDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/sales/orders/{id}/receivables",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `GET /v1/sales/financial-config` - em que carteira o dinheiro da venda entra.
    ///
    /// Nunca 404: tenant sem configuração recebe o registro desligado, com os campos
    /// vazios. É o estado inicial legítimo, e um 404 faria a tela de configuração
    /// precisar tratar "ainda não existe" como erro.
    ///
    /// Rota: `GET /v1/sales/financial-config`
    #[inline]
    pub fn get_financial_config(&self) -> Call<SalesFinancialConfigDto> {
        Call::json(&self.0, Method::GET, "/v1/sales/financial-config", &[])
    }

    /// `GET /v1/sales/fiscal-config` - em que ambiente e série a venda emite.
    ///
    /// Nunca 404: tenant sem configuração recebe o registro desligado, em
    /// homologação. É o estado inicial legítimo, e um 404 faria a tela precisar
    /// tratar "ainda não existe" como erro.
    ///
    /// Rota: `GET /v1/sales/fiscal-config`
    #[inline]
    pub fn get_fiscal_config(&self) -> Call<SalesFiscalConfigDto> {
        Call::json(&self.0, Method::GET, "/v1/sales/fiscal-config", &[])
    }

    /// `GET /v1/sales/orders/{id}/checkout` - o endereço corrente desta venda.
    ///
    /// ⚠️ **Vencido e superado aparecem**, com as marcas `expires_at` e
    /// `superseded_at`: esconder o que venceu faria a tela dizer "nunca publicado"
    /// para quem acabou de mandar um link ao cliente.
    ///
    /// ⚠️ Esta leitura **não diz se a cesta foi paga**: o dono desse fato é o
    /// `checkout`, e uma cópia aqui seria uma segunda verdade sobre o mesmo
    /// documento. Pago é o que o contas a receber da venda mostra.
    ///
    /// - `id`: ID do documento (Snowflake)
    ///
    /// Rota: `GET /v1/sales/orders/{id}/checkout`
    #[inline]
    pub fn get_order_checkout(&self, id: &str) -> Call<SalesOrderCheckoutLinkDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/sales/orders/{id}/checkout",
            &[&id],
        )
    }

    /// `POST /v1/sales/orders/{id}/fiscal-documents` - emite a nota da venda.
    ///
    /// **Idempotente**: a chave no `fiscal` é `fz:sale-{id}-invoice`, e repetir
    /// devolve o MESMO documento em vez de emitir a segunda nota. Sem isso, a
    /// reentrega do mesmo fato pelo barramento gastaria numeração fiscal e exigiria
    /// cancelamento manual na SEFAZ - que tem prazo, e passado o prazo não há mais
    /// cancelamento.
    ///
    /// ⚠️ **A resposta é a ACEITAÇÃO, não a autorização.** Neste ponto o número já
    /// foi alocado e o documento existe como rascunho; assinar e transmitir à SEFAZ
    /// é trabalho do worker do `fiscal`, e o resultado se acompanha lá.
    ///
    /// Recusa com `412` quando o documento ainda é orçamento, quando a emissão está
    /// desligada, quando algum item não tem perfil fiscal (a recusa nomeia o SKU) ou
    /// quando a NF-e não tem destinatário com endereço - e o que o `fiscal`
    /// recusar chega com o texto dele, porque cada recusa manda a pessoa para um
    /// cadastro diferente.
    ///
    /// - `id`: ID do documento (Snowflake)
    ///
    /// Rota: `POST /v1/sales/orders/{id}/fiscal-documents`
    #[inline]
    pub fn issue_fiscal_document(
        &self,
        id: &str,
        body: &IssueFiscalDocumentBody,
    ) -> Call<SalesOrderFiscalDocumentListDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/sales/orders/{id}/fiscal-documents",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `GET /v1/sales/orders/{id}/fiscal-documents` - a nota desta venda.
    ///
    /// Lista vazia significa **não emitida**, e é por isso que o documento de outro
    /// tenant responde `404` e não uma lista vazia.
    ///
    /// ⚠️ Estas linhas dizem o que foi ACEITO, nunca em que estado a nota está:
    /// autorizada, denegada, cancelada ou em contingência é pergunta para o
    /// `fiscal` (`GET /v1/fiscal/documents/{id}`), e uma cópia aqui mentiria
    /// sobre o fisco no primeiro cancelamento feito de lá.
    ///
    /// - `id`: ID do documento (Snowflake)
    ///
    /// Rota: `GET /v1/sales/orders/{id}/fiscal-documents`
    #[inline]
    pub fn list_fiscal_documents(&self, id: &str) -> Call<SalesOrderFiscalDocumentListDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/sales/orders/{id}/fiscal-documents",
            &[&id],
        )
    }

    /// `GET /v1/sales/orders/{id}/checkouts` - o histórico de endereços.
    ///
    /// Do mais recente ao mais antigo. Lista vazia significa **nunca publicado**, e
    /// é por isso que o documento de outro tenant responde `404` e não uma lista
    /// vazia.
    ///
    /// - `id`: ID do documento (Snowflake)
    ///
    /// Rota: `GET /v1/sales/orders/{id}/checkouts`
    #[inline]
    pub fn list_order_checkouts(&self, id: &str) -> Call<SalesOrderCheckoutLinkListDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/sales/orders/{id}/checkouts",
            &[&id],
        )
    }

    /// `GET /v1/sales/orders/{id}/receivables` - as parcelas desta venda.
    ///
    /// Lista vazia significa **não faturada**, e é por isso que o documento de outro
    /// tenant responde `404` e não uma lista vazia: vazio se leria como "esta venda
    /// ainda não gerou título".
    ///
    /// - `id`: ID do documento (Snowflake)
    ///
    /// Rota: `GET /v1/sales/orders/{id}/receivables`
    #[inline]
    pub fn list_receivables(&self, id: &str) -> Call<SalesOrderReceivableListDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/sales/orders/{id}/receivables",
            &[&id],
        )
    }

    /// `GET /v1/sales/orders/{id}/reservations` - o que esta venda tem separado.
    ///
    /// Lista vazia significa **não separada**, e é por isso que o documento de outro
    /// tenant responde `404` e não uma lista vazia.
    ///
    /// ⚠️ Estas linhas dizem o que foi RESERVADO, nunca se a reserva ainda está de
    /// pé: confirmada, cancelada ou expirada é pergunta para o `stock`, e uma
    /// cópia do estado aqui envelheceria no primeiro cancelamento feito de lá.
    ///
    /// - `id`: ID do documento (Snowflake)
    ///
    /// Rota: `GET /v1/sales/orders/{id}/reservations`
    #[inline]
    pub fn list_reservations(&self, id: &str) -> Call<SalesOrderReservationListDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/sales/orders/{id}/reservations",
            &[&id],
        )
    }

    /// `POST /v1/sales/orders/{id}/receivables/mark-paid-externally` - o cliente
    /// pagou fora e nós anotamos.
    ///
    /// Dinheiro, transferência avulsa, cheque: a baixa é lançada contra a **carteira
    /// de recebimento externo** da configuração - a conta de caixa ou banco do
    /// tenant. É ela que distingue no razão o que entrou pelo sistema do que entrou
    /// no caixa; apontá-la para a carteira de fronteira de um adquirente misturaria
    /// as duas coisas, e a conciliação do PSP passaria a ver entrada que adquirente
    /// nenhum produziu.
    ///
    /// **Idempotente por parcela**: repetir não move dinheiro de novo, e o que já
    /// está pago é pulado. A permissão é própria (`sales.receivable.settle-external`)
    /// porque a afirmação não é conferível por ninguém - ao contrário de uma baixa
    /// vinda do adquirente, aqui a única prova é a palavra de quem clicou.
    ///
    /// - `id`: ID do documento (Snowflake)
    ///
    /// Rota: `POST /v1/sales/orders/{id}/receivables/mark-paid-externally`
    #[inline]
    pub fn mark_paid_externally(
        &self,
        id: &str,
        body: &MarkPaidExternallyBody,
    ) -> Call<SalesOrderReceivableListDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/sales/orders/{id}/receivables/mark-paid-externally",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/sales/orders/{id}/checkout` - publica o endereço de pagamento.
    ///
    /// **Idempotente**: pedido com link **vivo** recebe o que já tem, sem publicar
    /// outro. Dois endereços para o mesmo orçamento seriam duas dívidas para o mesmo
    /// compromisso, e o cliente que recebesse os dois pagaria duas vezes sem nada
    /// acusar. Link novo só com `renew`, e ele supera o anterior.
    ///
    /// A ordem interna é **segurar a mercadoria, publicar, guardar o elo**: se a
    /// publicação viesse primeiro, a linha sem saldo deixaria no ar um endereço de
    /// pagamento para mercadoria que não existe.
    ///
    /// ⚠️ **Nada de dinheiro nasce aqui.** Título, cobrança e assinatura passam a
    /// existir quando o pagador paga: mil links gerados com dez vendas
    /// dariam 990 dívidas falsas no aging, cada uma indistinguível de uma real.
    ///
    /// - `id`: ID do documento (Snowflake)
    ///
    /// Rota: `POST /v1/sales/orders/{id}/checkout`
    #[inline]
    pub fn publish_order_checkout(
        &self,
        id: &str,
        body: &PublishCheckoutBody,
    ) -> Call<SalesOrderCheckoutLinkDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/sales/orders/{id}/checkout",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/sales/orders/{id}/reservations` - segura a mercadoria da venda.
    ///
    /// **Idempotente**: a referência da reserva no `stock` é
    /// `fz:sale-{id}-line-{id}`, e repetir devolve as mesmas reservas em vez de
    /// segurar a mercadoria de novo. Sem isso, a reentrega do mesmo fato pelo
    /// barramento derrubaria o disponível pelo dobro do que foi vendido, e nada nas
    /// telas mostraria a duplicata.
    ///
    /// ⚠️ **Ou reserva tudo, ou não reserva nada**: a primeira linha sem saldo
    /// interrompe. A alternativa (seguir reservando o que dá) produziria a separação
    /// parcial silenciosa, que é o pedido que parece pronto e chega incompleto na
    /// doca.
    ///
    /// Recusa com `412` quando o documento ainda é orçamento (proposta não segura
    /// mercadoria), quando o depósito pedido não existe, ou quando falta saldo - e a
    /// recusa vem com o texto do `stock`, porque "sem saldo" e "depósito
    /// inválido" mandam a pessoa para lugares diferentes.
    ///
    /// - `id`: ID do documento (Snowflake)
    ///
    /// Rota: `POST /v1/sales/orders/{id}/reservations`
    #[inline]
    pub fn reserve_stock(
        &self,
        id: &str,
        body: &ReserveStockBody,
    ) -> Call<SalesOrderReservationListDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/sales/orders/{id}/reservations",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `DELETE /v1/sales/orders/{id}/checkout` - mata o endereço corrente.
    ///
    /// Revoga a cesta no `checkout` e solta o que ela segurava no `stock`.
    ///
    /// `revoked: false` significa **não havia endereço vivo**, e não é erro: é a
    /// segunda vez que o mesmo cancelamento chega, e responder erro faria a tela
    /// mostrar falha para uma operação que atingiu exatamente o efeito pedido.
    ///
    /// ⚠️ A indisponibilidade do `checkout` **não** derruba a operação: o elo é
    /// superado do mesmo jeito e a cesta morre no prazo dela. O contrário deixaria o
    /// pedido com dois endereços correntes, que é o defeito que a superação existe
    /// para evitar.
    ///
    /// - `id`: ID do documento (Snowflake)
    ///
    /// Rota: `DELETE /v1/sales/orders/{id}/checkout`
    #[inline]
    pub fn revoke_order_checkout(&self, id: &str) -> Call<SalesCheckoutRevokedDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/sales/orders/{id}/checkout",
            &[&id],
        )
    }

    /// `PUT /v1/sales/financial-config` - liga ou desliga o faturamento.
    ///
    /// Ligar **exige a carteira de destino**: sem ela não há onde reconhecer a
    /// receita. Recusar aqui é o oposto de inventar uma carteira, que poria dinheiro
    /// de cliente onde ninguém escolheu. A origem do "pago por fora" não é
    /// configurável: é a fronteira do tenant, resolvida pelo `pay`.
    ///
    /// Rota: `PUT /v1/sales/financial-config`
    #[inline]
    pub fn set_financial_config(
        &self,
        body: &SalesFinancialConfigBody,
    ) -> Call<SalesFinancialConfigDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/sales/financial-config", &[]);
        call.set_json(body);
        call
    }

    /// `PUT /v1/sales/fiscal-config` - liga ou desliga a emissão da venda.
    ///
    /// ⚠️ **Ligar não emite nada ainda**: sem perfil fiscal no produto, cada venda é
    /// recusada nomeando o SKU que falta configurar. O perfil mora no `fiscal` e
    /// carrega NCM, CFOP, CST e alíquota; vendas manda o perfil e a quantidade.
    ///
    /// Rota: `PUT /v1/sales/fiscal-config`
    #[inline]
    pub fn set_fiscal_config(&self, body: &SalesFiscalConfigBody) -> Call<SalesFiscalConfigDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/sales/fiscal-config", &[]);
        call.set_json(body);
        call
    }
}

/// Rotas de `sales.orders`. Acesso: `fz.sales().orders()`.
#[derive(Debug, Clone)]
pub struct Orders(pub(crate) Ferrazio);

impl Orders {
    /// `POST /v1/sales/orders/{id}/items` - acrescenta uma linha.
    ///
    /// A resposta é o documento inteiro, com os totais já recalculados.
    ///
    /// Com `Idempotency-Key`, a repetição do timeout devolve o
    /// documento em vez de dobrar a linha.
    ///
    /// - `id`: ID do documento (Snowflake)
    ///
    /// Rota: `POST /v1/sales/orders/{id}/items`
    #[inline]
    pub fn add_item(&self, id: &str, body: &OrderItemBody) -> ops::OrdersAddItem {
        let mut call = Call::json(&self.0, Method::POST, "/v1/sales/orders/{id}/items", &[&id]);
        call.set_json(body);
        ops::OrdersAddItem(call)
    }

    /// `POST /v1/sales/orders/{id}/cancel` - encerra o documento.
    ///
    /// Cancelado é **terminal**: não volta a ser orçamento nem vira venda. O evento
    /// `sales.order.cancelled` sai na mesma transação.
    ///
    /// Orçamento cancela sempre. **Venda** cancela enquanto não produziu efeito que
    /// o serviço não sabe desfazer. Reserva viva **não** trava: o cancelamento a
    /// libera no `stock` logo depois de gravar, e a mercadoria volta ao
    /// disponível na hora em vez de esperar o TTL. Trava documento fiscal (a nota
    /// se cancela na SEFAZ primeiro) e trava mercadoria que já SAIU: aí o caminho
    /// de volta é devolução, não cancelamento. Título já gerado **não** trava: é
    /// referência, e cancelar ou estornar o título é decisão tomada no financeiro
    /// com a venda cancelada à vista.
    ///
    /// - `id`: ID do documento (Snowflake)
    ///
    /// Rota: `POST /v1/sales/orders/{id}/cancel`
    #[inline]
    pub fn cancel_order(&self, id: &str, body: &CancelOrderBody) -> Call<SalesOrderDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/sales/orders/{id}/cancel",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/sales/orders/{id}/confirm` - o orçamento vira venda.
    ///
    /// **Sem corpo.** Aceitar os dois do
    /// cliente deixaria antedatar um negócio e atribuí-lo a outra pessoa.
    ///
    /// Recusa com `412` quando o documento está cancelado, não tem cliente
    /// identificado (orçamento de balcão é legítimo; venda para desconhecido não
    /// é) ou não tem nenhuma linha. Documento que já é venda devolve `200` com a
    /// venda: quem perdeu a resposta e repete recebe o sucesso.
    ///
    /// ⚠️ Confirmar **não** reserva estoque nem gera título: são os pedidos
    /// `reservations` e `receivables`, e as referências que eles gravam derivam
    /// entregue e pago.
    ///
    /// - `id`: ID do documento (Snowflake)
    ///
    /// Rota: `POST /v1/sales/orders/{id}/confirm`
    #[inline]
    pub fn confirm_order(&self, id: &str) -> Call<SalesOrderDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/sales/orders/{id}/confirm",
            &[&id],
        )
    }

    /// `POST /v1/sales/orders` - cria o documento como **orçamento**.
    ///
    /// É por isso que criar um é uma operação inteiramente
    /// local, sem chamada a serviço nenhum.
    ///
    /// O preço de cada linha é resolvido agora e **congelado**: reajustar a tabela
    /// amanhã não muda o documento que o cliente recebeu hoje. Linha com
    /// `unit_price` no corpo é preço negociado e vence a tabela.
    ///
    /// **Pedido de marketplace** (`origin = marketplace`): exige
    /// `external_ref` (o id do pedido no provider) e é **idempotente** por ela -
    /// repetir devolve o documento já criado. Aceita `customer_snapshot` no lugar
    /// da pessoa do `iam`: o provider mascara o comprador até a nota exigir
    /// documento, e a pessoa nasce nesse momento.
    ///
    /// **Venda direta**: sem `external_ref`, a repetição segura é
    /// pelo cabeçalho `Idempotency-Key`. Sem ele, o timeout na criação deixa dois
    /// orçamentos.
    ///
    /// Rota: `POST /v1/sales/orders`
    #[inline]
    pub fn create_order(&self, body: &CreateOrderBody) -> ops::OrdersCreateOrder {
        let mut call = Call::json(&self.0, Method::POST, "/v1/sales/orders", &[]);
        call.set_json(body);
        ops::OrdersCreateOrder(call)
    }

    /// `GET /v1/sales/orders/{id}` - o documento com as linhas.
    ///
    /// `status` é `quote`, `sale` ou `cancelled`, e não há mais nenhum: **pago,
    /// faturado e entregue são derivados** de `receivable_count` (1..N títulos
    /// desde a ), `fiscal_document_count` e `reservation_count`. Guardá-los
    /// como status exigiria reescrevê-los na
    /// transação de toda baixa, em outro serviço, e o primeiro caminho esquecido
    /// faria o documento afirmar "pago" sobre dinheiro devolvido.
    ///
    /// - `id`: ID do documento (Snowflake)
    ///
    /// Rota: `GET /v1/sales/orders/{id}`
    #[inline]
    pub fn get_order(&self, id: &str) -> Call<SalesOrderDto> {
        Call::json(&self.0, Method::GET, "/v1/sales/orders/{id}", &[&id])
    }

    /// `GET /v1/sales/orders` - lista com keyset.
    ///
    /// A listagem devolve o documento **sem linhas**: um orçamento de 200 itens numa
    /// página de 20 seriam 4 mil linhas para desenhar uma tabela de cabeçalhos. Quem
    /// precisa das linhas chama `GET /v1/sales/orders/{id}`.
    ///
    /// Rota: `GET /v1/sales/orders`
    #[inline]
    pub fn list_orders(&self) -> ops::OrdersListOrders {
        ops::OrdersListOrders(Call::json(&self.0, Method::GET, "/v1/sales/orders", &[]))
    }

    /// `DELETE /v1/sales/orders/{id}/items/{item_id}` - remove uma linha.
    ///
    /// As linhas restantes **não** são renumeradas: o cliente já viu o documento com
    /// aqueles números, e reaproveitá-los faria a segunda via divergir da primeira.
    ///
    /// - `id`: ID do documento (Snowflake)
    /// - `item_id`: ID da linha (Snowflake)
    ///
    /// Rota: `DELETE /v1/sales/orders/{id}/items/{item_id}`
    #[inline]
    pub fn remove_item(&self, id: &str, item_id: &str) -> Call<SalesOrderDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/sales/orders/{id}/items/{item_id}",
            &[&id, &item_id],
        )
    }

    /// `PATCH /v1/sales/orders/{id}/items/{item_id}` - altera uma linha.
    ///
    /// `unit_price` ausente **mantém o preço congelado**. Repreçar é ato explícito:
    /// corrigir a quantidade de uma linha não pode arrastar para dentro do documento
    /// a tabela de hoje.
    ///
    /// - `id`: ID do documento (Snowflake)
    /// - `item_id`: ID da linha (Snowflake)
    ///
    /// Rota: `PATCH /v1/sales/orders/{id}/items/{item_id}`
    #[inline]
    pub fn update_item(
        &self,
        id: &str,
        item_id: &str,
        body: &UpdateOrderItemBody,
    ) -> Call<SalesOrderDto> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/sales/orders/{id}/items/{item_id}",
            &[&id, &item_id],
        );
        call.set_json(body);
        call
    }

    /// `PATCH /v1/sales/orders/{id}` - altera o **cabeçalho**.
    ///
    /// Cliente, vendedor, validade e observações. Não toca linhas: para isso existem
    /// as rotas de `items`, que recalculam os totais na mesma transação.
    ///
    /// - `id`: ID do documento (Snowflake)
    ///
    /// Rota: `PATCH /v1/sales/orders/{id}`
    #[inline]
    pub fn update_order(&self, id: &str, body: &UpdateOrderBody) -> Call<SalesOrderDto> {
        let mut call = Call::json(&self.0, Method::PATCH, "/v1/sales/orders/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `sales.price_lists`. Acesso: `fz.sales().price_lists()`.
#[derive(Debug, Clone)]
pub struct PriceLists(pub(crate) Ferrazio);

impl PriceLists {
    /// `POST /v1/sales/price-lists` - cria uma tabela de preço.
    ///
    /// A tabela é o que responde "quanto custa": o cadastro do produto não guarda
    /// preço, porque o mesmo SKU custa um valor no varejo e outro no atacado.
    ///
    /// A vigência é da TABELA, não do preço: é ela que entra ou sai de vigor. Marcar
    /// `is_default` desmarca a tabela padrão anterior do mesmo escopo, em vez de
    /// recusar a operação, porque foi isso que o operador quis dizer.
    ///
    /// Rota: `POST /v1/sales/price-lists`
    #[inline]
    pub fn create_price_list(&self, body: &CreatePriceListBody) -> Call<SalesPriceListDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/sales/price-lists", &[]);
        call.set_json(body);
        call
    }

    /// `GET /v1/sales/price-lists` - lista com keyset.
    ///
    /// Traz as tabelas do tenant. Por padrão só as ativas: a aposentada continua
    /// existindo para os documentos que a citam, mas não é oferecida para
    /// precificar nada novo.
    ///
    /// Rota: `GET /v1/sales/price-lists`
    #[inline]
    pub fn list_price_lists(&self) -> ops::PriceListsListPriceLists {
        ops::PriceListsListPriceLists(Call::json(
            &self.0,
            Method::GET,
            "/v1/sales/price-lists",
            &[],
        ))
    }

    /// `GET /v1/sales/price-lists/{id}/prices` - lista com keyset.
    ///
    /// - `id`: ID da tabela (Snowflake)
    ///
    /// Rota: `GET /v1/sales/price-lists/{id}/prices`
    #[inline]
    pub fn list_prices(&self, id: &str) -> ops::PriceListsListPrices {
        ops::PriceListsListPrices(Call::json(
            &self.0,
            Method::GET,
            "/v1/sales/price-lists/{id}/prices",
            &[&id],
        ))
    }

    /// `DELETE /v1/sales/price-lists/{id}/prices/{variant_id}`.
    ///
    /// Tira a variante da tabela.
    ///
    /// - `id`: ID da tabela (Snowflake)
    /// - `variant_id`: ID da variante/SKU (Snowflake)
    ///
    /// Rota: `DELETE /v1/sales/price-lists/{id}/prices/{variant_id}`
    #[inline]
    pub fn remove_price(&self, id: &str, variant_id: &str) -> Call<SalesPriceRemovedDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/sales/price-lists/{id}/prices/{variant_id}",
            &[&id, &variant_id],
        )
    }

    /// `PUT /v1/sales/price-lists/{id}/prices/{variant_id}` - define o preço.
    ///
    /// Idempotente: a segunda chamada com o mesmo par (tabela, variante) substitui
    /// o valor em vez de criar uma segunda linha.
    ///
    /// Precifica o **SKU** (`variant_id`), nunca o modelo: é a variante que tem
    /// saldo, é ela que é vendida, e duas variantes do mesmo modelo podem custar
    /// valores diferentes.
    ///
    /// - `id`: ID da tabela (Snowflake)
    /// - `variant_id`: ID da variante/SKU (Snowflake)
    ///
    /// Rota: `PUT /v1/sales/price-lists/{id}/prices/{variant_id}`
    #[inline]
    pub fn set_price(
        &self,
        id: &str,
        variant_id: &str,
        body: &SetPriceBody,
    ) -> Call<SalesPriceDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/sales/price-lists/{id}/prices/{variant_id}",
            &[&id, &variant_id],
        );
        call.set_json(body);
        call
    }

    /// `PATCH /v1/sales/price-lists/{id}`.
    ///
    /// Troca rótulo, vigência, padrão e atividade. Manda o registro inteiro: a
    /// vigência ausente é gravada vazia. **Não muda código nem moeda**: os
    /// dois são identidade da tabela, e trocá-los reinterpretaria em outra unidade
    /// todo preço já gravado nela. Quem precisa de outra moeda cria outra tabela.
    ///
    /// - `id`: ID da tabela (Snowflake)
    ///
    /// Rota: `PATCH /v1/sales/price-lists/{id}`
    #[inline]
    pub fn update_price_list(
        &self,
        id: &str,
        body: &UpdatePriceListBody,
    ) -> Call<SalesPriceListDto> {
        let mut call = Call::json(&self.0, Method::PATCH, "/v1/sales/price-lists/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `sales.returns`. Acesso: `fz.sales().returns()`.
#[derive(Debug, Clone)]
pub struct Returns(pub(crate) Ferrazio);

impl Returns {
    /// `GET /v1/sales/returns/{id}` - uma devolução.
    ///
    /// Inclui as linhas devolvidas e a situação da devolução.
    ///
    /// - `id`: ID da devolução (Snowflake)
    ///
    /// Rota: `GET /v1/sales/returns/{id}`
    #[inline]
    pub fn get_return(&self, id: &str) -> Call<SalesOrderReturnDto> {
        Call::json(&self.0, Method::GET, "/v1/sales/returns/{id}", &[&id])
    }

    /// `POST /v1/sales/returns/{id}/fiscal-documents` - emite a NF-e de devolução.
    ///
    /// `finNFe = 4`, referenciando a nota da venda, com o CFOP de devolução de
    /// cada linha. **Idempotente**: repetir devolve a mesma nota.
    ///
    /// - `id`: ID da devolução (Snowflake)
    ///
    /// Rota: `POST /v1/sales/returns/{id}/fiscal-documents`
    #[inline]
    pub fn issue_return_document(
        &self,
        id: &str,
        body: &IssueReturnDocumentBody,
    ) -> Call<SalesOrderReturnDocumentListDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/sales/returns/{id}/fiscal-documents",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `GET /v1/sales/returns/{id}/fiscal-documents` - a nota da devolução.
    ///
    /// A nota fiscal emitida para a devolução, com a situação dela.
    ///
    /// - `id`: ID da devolução (Snowflake)
    ///
    /// Rota: `GET /v1/sales/returns/{id}/fiscal-documents`
    #[inline]
    pub fn list_return_documents(&self, id: &str) -> Call<SalesOrderReturnDocumentListDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/sales/returns/{id}/fiscal-documents",
            &[&id],
        )
    }

    /// `GET /v1/sales/orders/{id}/returns` - as devoluções da venda, em ordem.
    ///
    /// Cada devolução traz as linhas devolvidas e o valor.
    ///
    /// - `id`: ID da venda (Snowflake)
    ///
    /// Rota: `GET /v1/sales/orders/{id}/returns`
    #[inline]
    pub fn list_returns(&self, id: &str) -> Call<SalesOrderReturnListDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/sales/orders/{id}/returns",
            &[&id],
        )
    }

    /// `POST /v1/sales/orders/{id}/returns` - registra uma devolução.
    ///
    /// Só a venda faturada aceita devolução. O crédito de cada linha é a parte
    /// proporcional do total efetivo, e a última devolução da linha fecha no
    /// resto, para a soma nunca passar do que foi cobrado.
    ///
    /// - `id`: ID da venda (Snowflake)
    ///
    /// Rota: `POST /v1/sales/orders/{id}/returns`
    #[inline]
    pub fn register_return(
        &self,
        id: &str,
        body: &RegisterReturnBody,
    ) -> ops::ReturnsRegisterReturn {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/sales/orders/{id}/returns",
            &[&id],
        );
        call.set_json(body);
        ops::ReturnsRegisterReturn(call)
    }
}

/// Rotas de `sales.team`. Acesso: `fz.sales().team()`.
#[derive(Debug, Clone)]
pub struct Team(pub(crate) Ferrazio);

impl Team {
    /// `POST /v1/sales/salespeople`: põe uma pessoa na equipe.
    ///
    /// Só quem está ativo na equipe entra como vendedor ou executante de um pedido.
    ///
    /// Rota: `POST /v1/sales/salespeople`
    #[inline]
    pub fn add_salesperson(&self, body: &AddSalespersonBody) -> Call<SalespersonDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/sales/salespeople", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/sales/roles`: cria um cargo comercial.
    ///
    /// O nome é único na organização. O cargo pode apontar para um cargo do RH, só
    /// como referência.
    ///
    /// Rota: `POST /v1/sales/roles`
    #[inline]
    pub fn create_role(&self, body: &SalesRoleBody) -> Call<SalesRoleDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/sales/roles", &[]);
        call.set_json(body);
        call
    }

    /// `DELETE /v1/sales/roles/{id}`: apaga o cargo sem vendedor ativo.
    ///
    /// Os inativos ficam sem cargo e as regras de comissão do cargo somem com ele.
    /// Com vendedor ativo no cargo responde `412`.
    ///
    /// - `id`: ID do cargo (Snowflake)
    ///
    /// Rota: `DELETE /v1/sales/roles/{id}`
    #[inline]
    pub fn delete_role(&self, id: &str) -> Call<()> {
        Call::empty(&self.0, Method::DELETE, "/v1/sales/roles/{id}", &[&id])
    }

    /// `GET /v1/sales/orders/{id}/participants`: quem vendeu e quem executa.
    ///
    /// Os participantes do documento por papel (`seller` e `executor`), que a
    /// comissão por papel usa na confirmação.
    ///
    /// - `id`: ID do documento (Snowflake)
    ///
    /// Rota: `GET /v1/sales/orders/{id}/participants`
    #[inline]
    pub fn get_participants(&self, id: &str) -> Call<SalesOrderParticipantsDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/sales/orders/{id}/participants",
            &[&id],
        )
    }

    /// `GET /v1/sales/roles`: os cargos comerciais.
    ///
    /// Cada cargo vem com quantos vendedores ativos ele tem. O cargo é o nível do
    /// meio da meta e da comissão, entre a empresa e a pessoa.
    ///
    /// Rota: `GET /v1/sales/roles`
    #[inline]
    pub fn list_roles(&self) -> ops::TeamListRoles {
        ops::TeamListRoles(Call::json(&self.0, Method::GET, "/v1/sales/roles", &[]))
    }

    /// `GET /v1/sales/salespeople`: a equipe comercial.
    ///
    /// Lista quem vende e quem executa, com cargo e situação. O nome da pessoa vem
    /// do `iam` na tela.
    ///
    /// Rota: `GET /v1/sales/salespeople`
    #[inline]
    pub fn list_salespeople(&self) -> ops::TeamListSalespeople {
        ops::TeamListSalespeople(Call::json(
            &self.0,
            Method::GET,
            "/v1/sales/salespeople",
            &[],
        ))
    }

    /// `PUT /v1/sales/orders/{id}/participants/{role}`: troca os participantes de um papel.
    ///
    /// Só entra quem está ativo na equipe. A comissão já lançada só muda pelo
    /// recalcular.
    ///
    /// - `id`: ID do documento (Snowflake)
    /// - `role`: seller | executor
    ///
    /// Rota: `PUT /v1/sales/orders/{id}/participants/{role}`
    #[inline]
    pub fn set_participants(
        &self,
        id: &str,
        role: &str,
        body: &SetParticipantsBody,
    ) -> Call<SalesOrderParticipantsDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/sales/orders/{id}/participants/{role}",
            &[&id, &role],
        );
        call.set_json(body);
        call
    }

    /// `PATCH /v1/sales/roles/{id}`: renomeia o cargo.
    ///
    /// Também troca a referência ao cargo do RH quando `hr_job_id` vem no corpo;
    /// ausente, a referência fica. Metas e regras de comissão do cargo seguem com
    /// ele.
    ///
    /// - `id`: ID do cargo (Snowflake)
    ///
    /// Rota: `PATCH /v1/sales/roles/{id}`
    #[inline]
    pub fn update_role(&self, id: &str, body: &SalesRoleBody) -> Call<SalesRoleDto> {
        let mut call = Call::json(&self.0, Method::PATCH, "/v1/sales/roles/{id}", &[&id]);
        call.set_json(body);
        call
    }

    /// `PATCH /v1/sales/salespeople/{member_id}`: troca o cargo ou desliga.
    ///
    /// Desligar não tira a pessoa dos pedidos em que já está, nem da comissão já
    /// lançada.
    ///
    /// - `member_id`: Membro (Snowflake)
    ///
    /// Rota: `PATCH /v1/sales/salespeople/{member_id}`
    #[inline]
    pub fn update_salesperson(
        &self,
        member_id: &str,
        body: &UpdateSalespersonBody,
    ) -> Call<SalespersonDto> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/sales/salespeople/{member_id}",
            &[&member_id],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `sales.vouchers`. Acesso: `fz.sales().vouchers()`.
#[derive(Debug, Clone)]
pub struct Vouchers(pub(crate) Ferrazio);

impl Vouchers {
    /// `GET /v1/sales/vouchers/{code}`: um vale pelo código.
    ///
    /// Traz o saldo, a validade e o extrato. É o que o caixa consulta antes de
    /// aceitar o vale.
    ///
    /// - `code`: Código do vale; hífens, espaços e caixa não importam
    ///
    /// Rota: `GET /v1/sales/vouchers/{code}`
    #[inline]
    pub fn get_voucher(&self, code: &str) -> Call<SalesVoucherStatementDto> {
        Call::json(&self.0, Method::GET, "/v1/sales/vouchers/{code}", &[&code])
    }

    /// `GET /v1/sales/voucher-settings`: a validade escolhida pela loja.
    ///
    /// Sem escolha, o vale não vence.
    ///
    /// Rota: `GET /v1/sales/voucher-settings`
    #[inline]
    pub fn get_voucher_settings(&self) -> Call<SalesVoucherSettingsDto> {
        Call::json(&self.0, Method::GET, "/v1/sales/voucher-settings", &[])
    }

    /// `GET /v1/sales/vouchers`: os vales-troca da loja.
    ///
    /// Do mais novo para o mais antigo, paginado por cursor. Vale de outra loja da
    /// mesma conta não aparece.
    ///
    /// Rota: `GET /v1/sales/vouchers`
    #[inline]
    pub fn list_vouchers(&self) -> ops::VouchersListVouchers {
        ops::VouchersListVouchers(Call::json(&self.0, Method::GET, "/v1/sales/vouchers", &[]))
    }

    /// `PUT /v1/sales/voucher-settings`: escolhe a validade dos vales.
    ///
    /// Vale para os próximos. O vale já emitido mantém a data que tem.
    ///
    /// Rota: `PUT /v1/sales/voucher-settings`
    #[inline]
    pub fn update_voucher_settings(
        &self,
        body: &UpdateVoucherSettingsBody,
    ) -> Call<SalesVoucherSettingsDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/sales/voucher-settings", &[]);
        call.set_json(body);
        call
    }
}
