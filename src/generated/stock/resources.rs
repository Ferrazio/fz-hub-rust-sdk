//! Rotas do módulo `stock`.
// Gerado por scripts/generate.ts. Não edite.

use super::ops;
use super::{
    AcceptReceiptDivergenceBody, AttachRemittanceDocumentBody, AwardQuotationBody, CancelBody,
    CancelPurchaseOrderBody, CancelSourcingBody, CancelSupplierReturnBody, CancelTransferOrderBody,
    ComputeAbcBody, ConfirmReservationBody, CreateBinBody, CreatePurchaseOrderBody,
    CreatePurchaseRequestBody, CreateQuotationBody, CreateReceiptBody, CreateSupplierReturnBody,
    CreateTransferOrderBody, CreateTransformationBody, CreateTransformationFromBomBody,
    CreateWarehouseBody, EmailPurchaseOrderBody, IssueSupplierReturnDocumentBody,
    LinkReceiptPurchaseOrderBody, OpenInventoryBody, OrderPurchaseRequestBody, PostInventoryBody,
    PostMovementBody, PostPosReturnBody, PostPosSaleBody, PostReceiptBody, PostSupplierReturnBody,
    PostTransformationBody, ProductionCancelOrder, ProductionCompleteOrder, ProductionCreateOrder,
    ProductionMrpRequest, ProductionOrder, ProductionReportOperation, ProductionRouting,
    ProductionRoutingDraft, ProductionUpdateOrder, ProductionWorkCenter, ProductionWorkCenterDraft,
    PurchaseAutomationBody, PurchaseMatchConfigBody, PutQuotationProposalBody, PutSupplierItemBody,
    ReceiveTransferOrderBody, RecordCostAdjustmentBody, RelocateBody, RemittanceConfigBody,
    ReserveBody, ReverseBody, SerialVehicleBody, SetAccountingBody, SetAcquisitionBody,
    SetBinLevelsBody, SetCostingBody, SetDfeIngestionBody, SetLotCustomValuesBody,
    SetReceiptExpensesBody, SetReplenishmentPolicyBody, SheetImportBody, SheetImportReportDto,
    StockAbcCurveDto, StockAccountingConfigDto, StockAcquisitionConfigDto, StockBinConsistencyDto,
    StockBinDto, StockBinLevelPageDto, StockConsistencyDto, StockCostAdjustmentDto,
    StockCostAdjustmentListDto, StockCostingConfigDto, StockDfeIngestionConfigDto,
    StockInventoryDto, StockLotCustomValuesDto, StockLotTraceDto, StockMovementDto,
    StockPosBatchDto, StockPurchaseAutomationDto, StockPurchaseMatchConfigDto,
    StockPurchaseOrderDto, StockPurchaseOrderListDto, StockPurchaseRequestDto,
    StockPurchaseRequestOrderedDto, StockQuotationAwardDto, StockQuotationDto, StockReceiptDto,
    StockReceiptItemDto, StockReceiptMatchDto, StockRemittanceConfigDto,
    StockReplenishmentPolicyDto, StockReservationCancelDto, StockReservationDto,
    StockSerialVehicleDto, StockSupplierItemDto, StockSupplierReturnDto,
    StockTransferOrderDetailDto, StockTransferOrderDto, StockTransformationDto, StockWarehouseDto,
    SubmitCountBody, SuggestCostAdjustmentPayableBody, TransferBody, TransformationReasonBody,
    UpdateBinBody, UpdateReceiptItemBody, UpdateWarehouseBody, WaiveRemittanceBody,
};
use crate::{Call, Ferrazio, RawResponse};
use reqwest::Method;

/// Rotas de `stock`. Acesso: `fz.stock()`.
#[derive(Debug, Clone)]
pub struct Stock(pub(crate) Ferrazio);

impl Stock {
    /// Rotas de `stock.accounting`.
    pub fn accounting(&self) -> Accounting {
        Accounting(self.0.clone())
    }

    /// Rotas de `stock.addressing`.
    pub fn addressing(&self) -> Addressing {
        Addressing(self.0.clone())
    }

    /// Rotas de `stock.audit`.
    pub fn audit(&self) -> Audit {
        Audit(self.0.clone())
    }

    /// Rotas de `stock.balances`.
    pub fn balances(&self) -> Balances {
        Balances(self.0.clone())
    }

    /// Rotas de `stock.costing`.
    pub fn costing(&self) -> Costing {
        Costing(self.0.clone())
    }

    /// Rotas de `stock.inventories`.
    pub fn inventories(&self) -> Inventories {
        Inventories(self.0.clone())
    }

    /// Rotas de `stock.lots`.
    pub fn lots(&self) -> Lots {
        Lots(self.0.clone())
    }

    /// Rotas de `stock.movements`.
    pub fn movements(&self) -> Movements {
        Movements(self.0.clone())
    }

    /// Rotas de `stock.pdv`.
    pub fn pdv(&self) -> Pdv {
        Pdv(self.0.clone())
    }

    /// Rotas de `stock.production`.
    pub fn production(&self) -> Production {
        Production(self.0.clone())
    }

    /// Rotas de `stock.purchasing`.
    pub fn purchasing(&self) -> Purchasing {
        Purchasing(self.0.clone())
    }

    /// Rotas de `stock.receipts`.
    pub fn receipts(&self) -> Receipts {
        Receipts(self.0.clone())
    }

    /// Rotas de `stock.receiving`.
    pub fn receiving(&self) -> Receiving {
        Receiving(self.0.clone())
    }

    /// Rotas de `stock.remittances`.
    pub fn remittances(&self) -> Remittances {
        Remittances(self.0.clone())
    }

    /// Rotas de `stock.replenishment`.
    pub fn replenishment(&self) -> Replenishment {
        Replenishment(self.0.clone())
    }

    /// Rotas de `stock.reservations`.
    pub fn reservations(&self) -> Reservations {
        Reservations(self.0.clone())
    }

    /// Rotas de `stock.supplier_returns`.
    pub fn supplier_returns(&self) -> SupplierReturns {
        SupplierReturns(self.0.clone())
    }

    /// Rotas de `stock.transfer_orders`.
    pub fn transfer_orders(&self) -> TransferOrders {
        TransferOrders(self.0.clone())
    }

    /// Rotas de `stock.transfers`.
    pub fn transfers(&self) -> Transfers {
        Transfers(self.0.clone())
    }

    /// Rotas de `stock.transformations`.
    pub fn transformations(&self) -> Transformations {
        Transformations(self.0.clone())
    }

    /// Rotas de `stock.warehouses`.
    pub fn warehouses(&self) -> Warehouses {
        Warehouses(self.0.clone())
    }
}

/// Rotas de `stock.accounting`. Acesso: `fz.stock().accounting()`.
#[derive(Debug, Clone)]
pub struct Accounting(pub(crate) Ferrazio);

impl Accounting {
    /// `GET /v1/stock/accounting` - a configuração vigente.
    ///
    /// Configuração contábil vigente do estoque: quais contas recebem entrada, saída e
    /// ajuste.
    ///
    /// É integração **interna** com a contabilidade, não evento de cliente. Tratá-la
    /// como evento exporia mecânica contábil em webhook e faria o razão depender de
    /// subscription.
    ///
    /// Rota: `GET /v1/stock/accounting`
    #[inline]
    pub fn get_accounting(&self) -> Call<StockAccountingConfigDto> {
        Call::json(&self.0, Method::GET, "/v1/stock/accounting", &[])
    }

    /// `GET /v1/stock/acquisition` - a política de custo de aquisição vigente.
    ///
    /// Diz o que entra no custo da mercadoria além do preço dela: frete, seguro e
    /// outras despesas do cabeçalho da nota, e quais tributos saem do custo por
    /// serem recuperáveis no regime do tenant.
    ///
    /// ⚠️ Quem nunca configurou recebe o default do **Simples Nacional** (sem
    /// crédito de tributo) e rateio **por valor**. É a escolha que erra menos: no
    /// regime que credita, deixar o tributo dentro do custo infla o CMV; no que
    /// não credita, tirá-lo some com uma despesa que a empresa pagou.
    ///
    /// Rota: `GET /v1/stock/acquisition`
    #[inline]
    pub fn get_acquisition(&self) -> Call<StockAcquisitionConfigDto> {
        Call::json(&self.0, Method::GET, "/v1/stock/acquisition", &[])
    }

    /// `GET /v1/stock/accounting/pending` - **a fila da E8**.
    ///
    /// Movimento contabilizável que ainda não virou lançamento no `pay`. Uma fila silenciosa é a forma de o
    /// estoque e o razão divergirem sem que ninguém perceba até o fechamento.
    ///
    /// Rota: `GET /v1/stock/accounting/pending`
    #[inline]
    pub fn list_pending_accounting(&self) -> ops::AccountingListPendingAccounting {
        ops::AccountingListPendingAccounting(Call::json(
            &self.0,
            Method::GET,
            "/v1/stock/accounting/pending",
            &[],
        ))
    }

    /// `PUT /v1/stock/accounting` - liga ou desliga a contabilização.
    ///
    /// Ligar
    /// pela metade produziria movimento marcado como pendente que nunca vira
    /// lançamento, e a fila da E8 cresceria sem que ninguém soubesse o porquê.
    ///
    /// Rota: `PUT /v1/stock/accounting`
    #[inline]
    pub fn set_accounting(&self, body: &SetAccountingBody) -> Call<StockAccountingConfigDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/stock/accounting", &[]);
        call.set_json(body);
        call
    }

    /// `PUT /v1/stock/acquisition` - muda o regime de crédito e o rateio padrão.
    ///
    /// ⚠️ Vale para as notas **futuras**. O custo de aquisição é congelado na
    /// efetivação, e recalcular o passado reescreveria o CMV de meses fechados sem
    /// um único lançamento novo.
    ///
    /// Rota: `PUT /v1/stock/acquisition`
    #[inline]
    pub fn set_acquisition(&self, body: &SetAcquisitionBody) -> Call<StockAcquisitionConfigDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/stock/acquisition", &[]);
        call.set_json(body);
        call
    }
}

/// Rotas de `stock.addressing`. Acesso: `fz.stock().addressing()`.
#[derive(Debug, Clone)]
pub struct Addressing(pub(crate) Ferrazio);

impl Addressing {
    /// `GET /v1/stock/consistency/bins` - a conferência da **E13**.
    ///
    /// Onde a soma das posições discorda do saldo do depósito. Só depósitos
    /// endereçados entram: num depósito sem endereçamento a soma das posições é
    /// zero por construção, e todo item apareceria como divergência.
    ///
    /// Rota: `GET /v1/stock/consistency/bins`
    #[inline]
    pub fn check_bin_consistency(&self) -> Call<StockBinConsistencyDto> {
        Call::json(&self.0, Method::GET, "/v1/stock/consistency/bins", &[])
    }

    /// `POST /v1/stock/bins` - cria uma posição.
    ///
    /// O `path` volta **derivado** do pai: caminho digitado é caminho que um dia
    /// discorda do `parent_id`, e a busca por prefixo passa a mentir sem dar erro.
    ///
    /// Rota: `POST /v1/stock/bins`
    #[inline]
    pub fn create_bin(&self, body: &CreateBinBody) -> Call<StockBinDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/stock/bins", &[]);
        call.set_json(body);
        call
    }

    /// `DELETE /v1/stock/warehouses/{id}/addressing` - **desliga** o endereçamento.
    ///
    /// O razão de posição é preservado: o histórico continua legível e o mapa para
    /// de ser exigido. Apagar as pernas faria a conferência de ontem mentir.
    ///
    /// - `id`: Id do depósito
    ///
    /// Rota: `DELETE /v1/stock/warehouses/{id}/addressing`
    #[inline]
    pub fn disable_addressing(&self, id: &str) -> Call<StockWarehouseDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/stock/warehouses/{id}/addressing",
            &[&id],
        )
    }

    /// `POST /v1/stock/warehouses/{id}/addressing` - **liga** o endereçamento.
    ///
    /// ⚠️ A posição `NAO-ENDERECADO` nasce e recebe **todo o saldo existente** na
    /// mesma transação. Sem isso, ligar repetiria o defeito do: o saldo
    /// antigo ficaria visível no depósito e impossível de baixar, porque nenhuma
    /// posição o teria.
    ///
    /// - `id`: Id do depósito
    ///
    /// Rota: `POST /v1/stock/warehouses/{id}/addressing`
    #[inline]
    pub fn enable_addressing(&self, id: &str) -> Call<StockWarehouseDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/warehouses/{id}/addressing",
            &[&id],
        )
    }

    /// `GET /v1/stock/bins/{id}` - uma posição.
    ///
    /// Devolve o caminho **derivado** (`/A/01`), a profundidade e o estado de
    /// bloqueio. `NotFound` fora da organização do escopo: a FK prova existência, e
    /// é a organização que prova posse.
    ///
    /// - `id`: Id da posição
    ///
    /// Rota: `GET /v1/stock/bins/{id}`
    #[inline]
    pub fn get_bin(&self, id: &str) -> Call<StockBinDto> {
        Call::json(&self.0, Method::GET, "/v1/stock/bins/{id}", &[&id])
    }

    /// `GET /v1/stock/bin-balances` - o mapa: quanto há de cada item em cada
    /// posição.
    ///
    /// ⚠️ **Derivado** da soma das pernas, nunca uma coluna: a mesma disciplina do
    /// saldo do depósito.
    ///
    /// Rota: `GET /v1/stock/bin-balances`
    #[inline]
    pub fn list_bin_balances(&self, warehouse_id: &str) -> ops::AddressingListBinBalances {
        let mut call = Call::json(&self.0, Method::GET, "/v1/stock/bin-balances", &[]);
        call.set_query("warehouse_id", &warehouse_id);
        ops::AddressingListBinBalances(call)
    }

    /// `GET /v1/stock/warehouses/{id}/bin-levels` - o vocabulário de níveis.
    ///
    /// Como a empresa chama cada profundidade da árvore: `1 → "Rua"`,
    /// `2 → "Prateleira"`. Vazio é legítimo, e a tela cai no rótulo genérico.
    ///
    /// - `id`: Id do depósito
    ///
    /// Rota: `GET /v1/stock/warehouses/{id}/bin-levels`
    #[inline]
    pub fn list_bin_levels(&self, id: &str) -> Call<StockBinLevelPageDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/stock/warehouses/{id}/bin-levels",
            &[&id],
        )
    }

    /// `GET /v1/stock/bin-movements` - o razão de posição.
    ///
    /// ⚠️ Não é `/v1/stock/movements`: aqui entram as colocações, as retiradas e as
    /// arrumações, e a arrumação **não é movimento de estoque**.
    ///
    /// Rota: `GET /v1/stock/bin-movements`
    #[inline]
    pub fn list_bin_movements(&self, warehouse_id: &str) -> ops::AddressingListBinMovements {
        let mut call = Call::json(&self.0, Method::GET, "/v1/stock/bin-movements", &[]);
        call.set_query("warehouse_id", &warehouse_id);
        ops::AddressingListBinMovements(call)
    }

    /// `GET /v1/stock/bins` - a árvore de posições de um depósito.
    ///
    /// `path_prefix` recorta a subárvore (`/A` traz a rua A inteira).
    ///
    /// Rota: `GET /v1/stock/bins`
    #[inline]
    pub fn list_bins(&self, warehouse_id: &str) -> ops::AddressingListBins {
        let mut call = Call::json(&self.0, Method::GET, "/v1/stock/bins", &[]);
        call.set_query("warehouse_id", &warehouse_id);
        ops::AddressingListBins(call)
    }

    /// `POST /v1/stock/relocations` - muda mercadoria de posição.
    ///
    /// Put-away, reposição de picking, arrumação. ⚠️ **Não é movimento de estoque**
    /// e não emite evento: nada mudou para quem observa o saldo do depósito, e um
    /// webhook por caixa arrumada seria ruído que ninguém consome. O que mudou é o
    /// mapa.
    ///
    /// Rota: `POST /v1/stock/relocations`
    #[inline]
    pub fn relocate_stock(&self, body: &RelocateBody) -> ops::AddressingRelocateStock {
        let mut call = Call::json(&self.0, Method::POST, "/v1/stock/relocations", &[]);
        call.set_json(body);
        ops::AddressingRelocateStock(call)
    }

    /// `PUT /v1/stock/warehouses/{id}/bin-levels` - o vocabulário de níveis.
    ///
    /// É o que faz a MESMA tela dizer "Rua A / Prateleira 01" numa empresa e
    /// "Armário 3 / Gaveta B" na outra, sem uma linha de código diferente.
    ///
    /// - `id`: Id do depósito
    ///
    /// Rota: `PUT /v1/stock/warehouses/{id}/bin-levels`
    #[inline]
    pub fn set_bin_levels(&self, id: &str, body: &SetBinLevelsBody) -> Call<StockBinLevelPageDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/stock/warehouses/{id}/bin-levels",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PATCH /v1/stock/bins/{id}` - altera uma posição. Manda o registro inteiro:
    /// campo ausente é gravado vazio.
    ///
    /// ⚠️ Renomear um nível reescreve o caminho da **subárvore inteira** na mesma
    /// transação. Sem essa cascata o filho apontaria para um pai que mudou de nome,
    /// e a consulta por prefixo devolveria menos do que existe, em silêncio.
    ///
    /// - `id`: Id da posição
    ///
    /// Rota: `PATCH /v1/stock/bins/{id}`
    #[inline]
    pub fn update_bin(&self, id: &str, body: &UpdateBinBody) -> Call<StockBinDto> {
        let mut call = Call::json(&self.0, Method::PATCH, "/v1/stock/bins/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `stock.audit`. Acesso: `fz.stock().audit()`.
#[derive(Debug, Clone)]
pub struct Audit(pub(crate) Ferrazio);

impl Audit {
    /// `GET /v1/stock/consistency` - **a conferência da E2**.
    ///
    /// `Σ camadas abertas` contra `Σ (quantidade × direção) dos movimentos`, por
    /// `variante × depósito`. Resposta com `is_consistent: true` e `items` vazio é
    /// o resultado normal.
    ///
    /// ⚠️ **Não corrige nada, de propósito.** Cada linha aqui é corrupção, e o
    /// caminho de correção é o inventário (`POST /v1/stock/inventories`), que
    /// deixa trilha e passa pelo motor de custeio. Um botão "acertar o saldo"
    /// apagaria a evidência da causa e mexeria no CMV junto.
    ///
    /// Rota: `GET /v1/stock/consistency`
    #[inline]
    pub fn check_consistency(&self) -> Call<StockConsistencyDto> {
        Call::json(&self.0, Method::GET, "/v1/stock/consistency", &[])
    }
}

/// Rotas de `stock.balances`. Acesso: `fz.stock().balances()`.
#[derive(Debug, Clone)]
pub struct Balances(pub(crate) Ferrazio);

impl Balances {
    /// `GET /v1/stock/balances/{variant_id}` - saldo de um SKU.
    ///
    /// Saldo de um SKU, somando as camadas abertas.
    ///
    /// Devolve quantidade **e** disponível: são coisas diferentes, porque reserva
    /// prende o disponível sem tirar o item do depósito nem do balanço.
    ///
    /// - `variant_id`: ID da variante (SKU)
    ///
    /// Rota: `GET /v1/stock/balances/{variant_id}`
    #[inline]
    pub fn get_balance(&self, variant_id: &str) -> ops::BalancesGetBalance {
        ops::BalancesGetBalance(Call::json(
            &self.0,
            Method::GET,
            "/v1/stock/balances/{variant_id}",
            &[&variant_id],
        ))
    }

    /// `GET /v1/stock/balances` - uma linha por `(variante, depósito)`.
    ///
    /// Uma linha por par `(variante, depósito)`, paginada por cursor opaco.
    ///
    /// Não soma depósitos: saldo consolidado esconde a informação que decide operação,
    /// que é onde a mercadoria está.
    ///
    /// Rota: `GET /v1/stock/balances`
    #[inline]
    pub fn list_balances(&self) -> ops::BalancesListBalances {
        ops::BalancesListBalances(Call::json(&self.0, Method::GET, "/v1/stock/balances", &[]))
    }
}

/// Rotas de `stock.costing`. Acesso: `fz.stock().costing()`.
#[derive(Debug, Clone)]
pub struct Costing(pub(crate) Ferrazio);

impl Costing {
    /// `GET /v1/stock/costing` - método vigente, resolvido em cascata
    /// **produto → tenant → default `average`**.
    ///
    /// Devolve o método de custeio em vigor (médio ou PEPS), resolvido em cascata:
    /// produto, depois tenant, e por último o default `average`.
    ///
    /// Ausência de `product_id` significa o default do tenant, **não** "todos os
    /// produtos": a rota responde uma configuração, não uma listagem.
    ///
    /// Rota: `GET /v1/stock/costing`
    #[inline]
    pub fn get_costing(&self) -> ops::CostingGetCosting {
        ops::CostingGetCosting(Call::json(&self.0, Method::GET, "/v1/stock/costing", &[]))
    }

    /// `PUT /v1/stock/costing` - **E6**: recusado com saldo em aberto.
    ///
    /// Trocar o método com movimento existente torna o CMV histórico
    /// irreproduzível: metade do histórico seguiu uma regra, metade outra, e não há
    /// marca no dado dizendo onde virou. O caminho legítimo é encerrar o saldo por
    /// inventário primeiro.
    ///
    /// Rota: `PUT /v1/stock/costing`
    #[inline]
    pub fn set_costing(&self, body: &SetCostingBody) -> Call<StockCostingConfigDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/stock/costing", &[]);
        call.set_json(body);
        call
    }
}

/// Rotas de `stock.inventories`. Acesso: `fz.stock().inventories()`.
#[derive(Debug, Clone)]
pub struct Inventories(pub(crate) Ferrazio);

impl Inventories {
    /// `POST /v1/stock/inventories/{id}/cancel` - encerra sem ajustar nada.
    ///
    /// Encerra a contagem sem gerar ajuste nenhum. O saldo continua exatamente como
    /// estava, e o depósito volta a aceitar um inventário novo.
    ///
    /// - `id`: ID do inventário
    ///
    /// Rota: `POST /v1/stock/inventories/{id}/cancel`
    #[inline]
    pub fn cancel_inventory(&self, id: &str, body: &CancelBody) -> Call<StockInventoryDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/inventories/{id}/cancel",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `GET /v1/stock/inventories/{id}` - a folha de contagem.
    ///
    /// A folha de contagem: cada linha com o saldo congelado na abertura, o que foi
    /// contado e a divergência resultante.
    ///
    /// - `id`: ID do inventário
    ///
    /// Rota: `GET /v1/stock/inventories/{id}`
    #[inline]
    pub fn get_inventory(&self, id: &str) -> Call<StockInventoryDto> {
        Call::json(&self.0, Method::GET, "/v1/stock/inventories/{id}", &[&id])
    }

    /// `GET /v1/stock/inventories` - os inventários do escopo.
    ///
    /// Devolve **cabeçalhos**, com `items` vazio: um inventário de depósito inteiro
    /// tem uma linha por SKU, e esta lista existe para escolher qual abrir.
    ///
    /// Rota: `GET /v1/stock/inventories`
    #[inline]
    pub fn list_inventories(&self) -> ops::InventoriesListInventories {
        ops::InventoriesListInventories(Call::json(
            &self.0,
            Method::GET,
            "/v1/stock/inventories",
            &[],
        ))
    }

    /// `POST /v1/stock/inventories` - abre a contagem.
    ///
    /// Abre a contagem e **congela o saldo do sistema em cada linha** naquele instante:
    /// é contra esse número congelado que a contagem será comparada, não contra o saldo
    /// de quando alguém apertar o botão de efetivar.
    ///
    /// O escopo pode ser o depósito inteiro ou um conjunto de variantes. Só existe um
    /// inventário aberto por depósito de cada vez, porque duas contagens simultâneas no
    /// mesmo lugar produziriam ajustes que se anulam.
    ///
    /// Em depósito endereçado a contagem é **por posição**: cada linha é uma prateleira,
    /// a sobra entra nela e a falta sai dela. `bin_path_prefix` limita a uma rua.
    ///
    /// Rota: `POST /v1/stock/inventories`
    #[inline]
    pub fn open_inventory(&self, body: &OpenInventoryBody) -> Call<StockInventoryDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/stock/inventories", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/stock/inventories/{id}/post` - as divergências viram **ajuste**.
    ///
    /// Efetiva a contagem: cada divergência entre contado e congelado vira um
    /// **movimento de ajuste**, com custo tratado pelo método de custeio vigente.
    ///
    /// É o único ponto do inventário que mexe em saldo, e é irreversível pelo caminho
    /// do inventário: corrigir depois exige movimento novo, que fica no extrato.
    ///
    /// - `id`: ID do inventário
    ///
    /// Rota: `POST /v1/stock/inventories/{id}/post`
    #[inline]
    pub fn post_inventory(
        &self,
        id: &str,
        body: &PostInventoryBody,
    ) -> ops::InventoriesPostInventory {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/inventories/{id}/post",
            &[&id],
        );
        call.set_json(body);
        ops::InventoriesPostInventory(call)
    }

    /// `POST /v1/stock/inventories/{id}/count` - grava a contagem.
    ///
    /// Não gera ajuste: só registra o que foi contado. O ajuste nasce na efetivação,
    /// e a separação existe para que contar e aprovar possam ser pessoas diferentes.
    ///
    /// - `id`: ID do inventário
    ///
    /// Rota: `POST /v1/stock/inventories/{id}/count`
    #[inline]
    pub fn submit_count(&self, id: &str, body: &SubmitCountBody) -> Call<StockInventoryDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/inventories/{id}/count",
            &[&id],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `stock.lots`. Acesso: `fz.stock().lots()`.
#[derive(Debug, Clone)]
pub struct Lots(pub(crate) Ferrazio);

impl Lots {
    /// `GET /v1/stock/serials/{id}/vehicle` - o veículo da peça.
    ///
    /// Os dados do grupo `veicProd` da série: chassi, cor, motor, anos. Peça sem
    /// veículo responde `registered = false`. A série de um depósito da empresa
    /// irmã responde 404.
    ///
    /// - `id`: ID da série (Snowflake)
    ///
    /// Rota: `GET /v1/stock/serials/{id}/vehicle`
    #[inline]
    pub fn get_serial_vehicle(&self, id: &str) -> Call<StockSerialVehicleDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/stock/serials/{id}/vehicle",
            &[&id],
        )
    }

    /// `GET /v1/stock/lots/expiring` - o que vence na janela pedida.
    ///
    /// ⚠️ `within_days = 0` significa **só os já vencidos**, e não "nenhum": é a
    /// pergunta que a tela de perdas faz. O default do query string é 0 por isso.
    ///
    /// Rota: `GET /v1/stock/lots/expiring`
    #[inline]
    pub fn list_expiring_lots(&self) -> ops::LotsListExpiringLots {
        ops::LotsListExpiringLots(Call::json(
            &self.0,
            Method::GET,
            "/v1/stock/lots/expiring",
            &[],
        ))
    }

    /// `GET /v1/stock/lots` - os lotes **com o saldo de cada um**.
    ///
    /// Lista os lotes com **o saldo de cada um**, não apenas o cadastro.
    ///
    /// É o que sustenta rastreabilidade e validade: sem saldo por lote, não dá para
    /// saber qual lote ainda existe no depósito nem qual vence primeiro.
    ///
    /// Rota: `GET /v1/stock/lots`
    #[inline]
    pub fn list_lots(&self) -> ops::LotsListLots {
        ops::LotsListLots(Call::json(&self.0, Method::GET, "/v1/stock/lots", &[]))
    }

    /// `GET /v1/stock/serials` - as peças serializadas.
    ///
    /// Lista as peças serializadas e o estado de cada uma.
    ///
    /// Serializado é o caso em que a unidade é única e precisa ser seguida
    /// individualmente, em vez de contada em quantidade.
    ///
    /// Rota: `GET /v1/stock/serials`
    #[inline]
    pub fn list_serials(&self) -> ops::LotsListSerials {
        ops::LotsListSerials(Call::json(&self.0, Method::GET, "/v1/stock/serials", &[]))
    }

    /// `PUT /v1/stock/serials/{id}/vehicle` - grava o veículo da peça, conferindo
    /// cada tag contra o leiaute da NF-e.
    ///
    /// - `id`: ID da série (Snowflake)
    ///
    /// Rota: `PUT /v1/stock/serials/{id}/vehicle`
    #[inline]
    pub fn put_serial_vehicle(
        &self,
        id: &str,
        body: &SerialVehicleBody,
    ) -> Call<StockSerialVehicleDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/stock/serials/{id}/vehicle",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PUT /v1/stock/lots/{id}/custom-values` - o formulário personalizado do lote.
    ///
    /// Grava os campos que o tenant declarou para lote ("temperatura de chegada",
    /// "número do laudo"). A **definição** é cadastro e vive no catálogo; só o valor
    /// preenchido é do estoque, porque o lote é do estoque.
    ///
    /// Substitui o conjunto inteiro: um campo que não vier no corpo é apagado.
    ///
    /// ⚠️ Campo obrigatório é exigido **aqui**, e nunca no movimento: o lote nasce
    /// sozinho na conferência de entrada, e exigir cadastro ali faria uma decisão de
    /// formulário parar a doca.
    ///
    /// - `id`: ID do lote
    ///
    /// Rota: `PUT /v1/stock/lots/{id}/custom-values`
    #[inline]
    pub fn set_lot_custom_values(
        &self,
        id: &str,
        body: &SetLotCustomValuesBody,
    ) -> Call<StockLotCustomValuesDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/stock/lots/{id}/custom-values",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PUT /v1/stock/serials/{id}/custom-values` - o formulário personalizado da
    /// peça serializada.
    ///
    /// Grava os campos que o tenant declarou para série ("quilometragem",
    /// "horímetro", "cor"). Mesmo corpo e mesma resposta do formulário do lote: a
    /// definição é do catálogo (escopo `serial`), o valor é do estoque.
    ///
    /// Substitui o conjunto inteiro: um campo que não vier no corpo é apagado. A
    /// peça que já saiu do estoque continua editável: o campo descreve a peça, não
    /// o movimento, e não alimenta documento fiscal.
    ///
    /// - `id`: ID da peça serializada
    ///
    /// Rota: `PUT /v1/stock/serials/{id}/custom-values`
    #[inline]
    pub fn set_serial_custom_values(
        &self,
        id: &str,
        body: &SetLotCustomValuesBody,
    ) -> Call<StockLotCustomValuesDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/stock/serials/{id}/custom-values",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `GET /v1/stock/lots/{id}/trace` - **para onde este lote foi**.
    ///
    /// É a resposta de um recall: o lote e todo movimento que o tocou, da entrada à
    /// saída. Não é paginado de propósito - um rastro pela metade é pior que nenhum,
    /// porque quem lê conclui que o resto não existe.
    ///
    /// - `id`: ID do lote
    ///
    /// Rota: `GET /v1/stock/lots/{id}/trace`
    #[inline]
    pub fn trace_lot(&self, id: &str) -> Call<StockLotTraceDto> {
        Call::json(&self.0, Method::GET, "/v1/stock/lots/{id}/trace", &[&id])
    }
}

/// Rotas de `stock.movements`. Acesso: `fz.stock().movements()`.
#[derive(Debug, Clone)]
pub struct Movements(pub(crate) Ferrazio);

impl Movements {
    /// `GET /v1/stock/movements/{id}` - com as alocações (procedência do CMV).
    ///
    /// Traz o movimento com as **alocações de custo**: de quais camadas cada pedaço da
    /// saída saiu e por qual custo unitário.
    ///
    /// É a procedência do CMV. Sem essas linhas, o custo da venda é um número sem como
    /// ser conferido depois.
    ///
    /// - `id`: ID do movimento
    ///
    /// Rota: `GET /v1/stock/movements/{id}`
    #[inline]
    pub fn get_movement(&self, id: &str) -> Call<StockMovementDto> {
        Call::json(&self.0, Method::GET, "/v1/stock/movements/{id}", &[&id])
    }

    /// `POST /v1/stock/opening-balance/import` - saldo inicial de uma planilha.
    ///
    /// Colunas: `sku` e `quantidade` (obrigatórias), `deposito` (código, vazia = o
    /// Principal), `custo_unitario`, `lote`, `validade`, `fabricacao` e `data`.
    /// Cada linha vira uma entrada pelo mesmo `PostMovement` da tela, com chave
    /// de idempotência por depósito, variante e lote. Com `dry_run`, só confere.
    ///
    /// Rota: `POST /v1/stock/opening-balance/import`
    #[inline]
    pub fn import_opening_balance(&self, body: &SheetImportBody) -> Call<SheetImportReportDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/opening-balance/import",
            &[],
        );
        call.set_json(body);
        call
    }

    /// `GET /v1/stock/movements` - histórico com keyset.
    ///
    /// Histórico de movimentos com paginação keyset por cursor opaco.
    ///
    /// É o extrato do estoque: cada linha é um fato que mexeu em saldo, com origem,
    /// depósito, variante e quantidade.
    ///
    /// Rota: `GET /v1/stock/movements`
    #[inline]
    pub fn list_movements(&self) -> ops::MovementsListMovements {
        ops::MovementsListMovements(Call::json(&self.0, Method::GET, "/v1/stock/movements", &[]))
    }

    /// `POST /v1/stock/movements` - entrada abre camada, saída consome sob trava.
    ///
    /// Movimento é o único jeito de o saldo mudar. Entrada abre uma **camada de
    /// custo** com quantidade e custo unitário próprios; saída consome camadas sob
    /// trava de linha, na ordem que o método de custeio manda, e devolve as alocações
    /// que formaram o custo daquela saída.
    ///
    /// Saldo é sempre a soma das camadas abertas, nunca uma coluna guardada: é o que
    /// impede saldo e custo de divergirem. Saída sem disponível suficiente é recusada
    /// com conflito, e a decisão acontece dentro da transação travada, porque decidir
    /// fora dela passa em qualquer teste sequencial e fura na primeira concorrência
    /// real.
    ///
    /// Rota: `POST /v1/stock/movements`
    #[inline]
    pub fn post_movement(&self, body: &PostMovementBody) -> ops::MovementsPostMovement {
        let mut call = Call::json(&self.0, Method::POST, "/v1/stock/movements", &[]);
        call.set_json(body);
        ops::MovementsPostMovement(call)
    }

    /// `POST /v1/stock/movements/{id}/reverse` - **E3**.
    ///
    /// Grava um movimento NOVO de sinal contrário apontando para o original.
    ///
    /// ⚠️ Exige `stock.delete`, e não `stock.create`. Estornar é o mais perto de
    /// apagar que o desenho permite, e a permissão de **desfazer** deve ser separada
    /// da de lançar: o balconista lança, o supervisor estorna.
    ///
    /// - `id`: ID do movimento a estornar
    ///
    /// Rota: `POST /v1/stock/movements/{id}/reverse`
    #[inline]
    pub fn reverse_movement(&self, id: &str, body: &ReverseBody) -> ops::MovementsReverseMovement {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/movements/{id}/reverse",
            &[&id],
        );
        call.set_json(body);
        ops::MovementsReverseMovement(call)
    }
}

/// Rotas de `stock.pdv`. Acesso: `fz.stock().pdv()`.
#[derive(Debug, Clone)]
pub struct Pdv(pub(crate) Ferrazio);

impl Pdv {
    /// `GET /v1/stock/pos/batches/{id}` - o lote e o que ele gerou.
    ///
    /// Leitura de conferência: o supervisor confere o cupom sem poder registrar
    /// venda nem devolução, por isso ela fica em `stock.read` e não numa das duas
    /// autoridades do caixa. Num lote de devolução vêm junto as linhas com o custo
    /// restaurado por saída.
    ///
    /// - `id`: Id do lote
    ///
    /// Rota: `GET /v1/stock/pos/batches/{id}`
    #[inline]
    pub fn get_pos_batch(&self, id: &str) -> Call<StockPosBatchDto> {
        Call::json(&self.0, Method::GET, "/v1/stock/pos/batches/{id}", &[&id])
    }

    /// `POST /v1/stock/pos/returns` - a mercadoria volta pelo custo que a saída
    /// tirou.
    ///
    /// ⚠️ Entrar pelo custo médio de hoje fecharia em quantidade e em partidas
    /// dobradas, e a diferença apareceria dentro do valor do estoque sem um
    /// lançamento que a explique.
    ///
    /// Rota: `POST /v1/stock/pos/returns`
    #[inline]
    pub fn post_pos_return(&self, body: &PostPosReturnBody) -> ops::PdvPostPosReturn {
        let mut call = Call::json(&self.0, Method::POST, "/v1/stock/pos/returns", &[]);
        call.set_json(body);
        ops::PdvPostPosReturn(call)
    }

    /// `POST /v1/stock/pos/sales` - baixa o cupom inteiro, numa transação só.
    ///
    /// A idempotência é por **documento**: reenviar a mesma venda devolve o mesmo
    /// lote sem gravar nada, e a mesma chave com corpo diferente é recusada.
    /// Devolver o primeiro lote em silêncio no segundo caso mostraria "venda
    /// registrada" para uma venda que não foi postada.
    ///
    /// Rota: `POST /v1/stock/pos/sales`
    #[inline]
    pub fn post_pos_sale(&self, body: &PostPosSaleBody) -> ops::PdvPostPosSale {
        let mut call = Call::json(&self.0, Method::POST, "/v1/stock/pos/sales", &[]);
        call.set_json(body);
        ops::PdvPostPosSale(call)
    }
}

/// Rotas de `stock.production`. Acesso: `fz.stock().production()`.
#[derive(Debug, Clone)]
pub struct Production(pub(crate) Ferrazio);

impl Production {
    /// `POST /v1/stock/production/orders/{id}/cancel` - cancela, com motivo.
    ///
    /// Vale para qualquer situação menos `done`. É recusado quando o encerramento
    /// já reservou a transformação, para não cancelar uma ordem que está virando
    /// estoque.
    ///
    /// - `id`: Id da ordem
    ///
    /// Rota: `POST /v1/stock/production/orders/{id}/cancel`
    #[inline]
    pub fn cancel_order(&self, id: &str, body: &ProductionCancelOrder) -> Call<ProductionOrder> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/production/orders/{id}/cancel",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/stock/production/orders/{id}/complete` - encerra a ordem.
    ///
    /// O encerramento é o único passo que mexe no estoque: vira uma transformação
    /// que consome as matérias e dá entrada no produto, com o custo das matérias.
    /// A ordem grava o id da transformação antes de criá-la, então repetir a
    /// chamada continua de onde a anterior parou, sem transformação duplicada.
    /// Quantidade boa zero é recusada.
    ///
    /// - `id`: Id da ordem
    ///
    /// Rota: `POST /v1/stock/production/orders/{id}/complete`
    #[inline]
    pub fn complete_order(
        &self,
        id: &str,
        body: &ProductionCompleteOrder,
    ) -> Call<ProductionOrder> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/production/orders/{id}/complete",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/stock/production/mrp/requests` - vira a sugestão escolhida
    /// numa requisição de compra.
    ///
    /// A requisição nasce com origem `mrp` e chave de idempotência e segue o caminho
    /// de qualquer requisição (cotação ou pedido direto). Como ela entra no já
    /// pedido, o MRP seguinte não sugere o mesmo item de novo. Pede também a
    /// permissão de criar requisição de compra.
    ///
    /// Rota: `POST /v1/stock/production/mrp/requests`
    #[inline]
    pub fn create_mrp_request(
        &self,
        body: &ProductionMrpRequest,
    ) -> ops::ProductionCreateMrpRequest {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/production/mrp/requests",
            &[],
        );
        call.set_json(body);
        ops::ProductionCreateMrpRequest(call)
    }

    /// `POST /v1/stock/production/orders` - cria a ordem a partir da ficha.
    ///
    /// A ordem é uma fotografia: as linhas da ficha e as operações do roteiro são
    /// copiadas na criação, e mudar a ficha ou o roteiro depois não mexe nela. A
    /// ordem nasce `planned`, com número sequencial por organização.
    ///
    /// Rota: `POST /v1/stock/production/orders`
    #[inline]
    pub fn create_order(&self, body: &ProductionCreateOrder) -> ops::ProductionCreateOrderCall {
        let mut call = Call::json(&self.0, Method::POST, "/v1/stock/production/orders", &[]);
        call.set_json(body);
        ops::ProductionCreateOrderCall(call)
    }

    /// `POST /v1/stock/production/routings` - cria um roteiro.
    ///
    /// Cada operação diz o centro, os minutos de preparação (uma vez por ordem) e os
    /// minutos por unidade. O código é único na organização.
    ///
    /// Rota: `POST /v1/stock/production/routings`
    #[inline]
    pub fn create_routing(&self, body: &ProductionRoutingDraft) -> Call<ProductionRouting> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/stock/production/routings", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/stock/production/work-centers` - cria um centro de trabalho.
    ///
    /// O código é único na organização. O custo por hora é informativo nesta fase:
    /// aparece no custo de conversão da ordem, mas não entra no custo do produto.
    ///
    /// Rota: `POST /v1/stock/production/work-centers`
    #[inline]
    pub fn create_work_center(
        &self,
        body: &ProductionWorkCenterDraft,
    ) -> Call<ProductionWorkCenter> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/production/work-centers",
            &[],
        );
        call.set_json(body);
        call
    }

    /// `GET /v1/stock/production/orders/{id}` - a ordem inteira.
    ///
    /// Traz as linhas copiadas da ficha, as operações com os totais apontados e,
    /// depois do encerramento, o custo total e o unitário do produto principal.
    ///
    /// - `id`: Id da ordem
    ///
    /// Rota: `GET /v1/stock/production/orders/{id}`
    #[inline]
    pub fn get_order(&self, id: &str) -> Call<ProductionOrder> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/stock/production/orders/{id}",
            &[&id],
        )
    }

    /// `GET /v1/stock/production/routings/{id}` - um roteiro.
    ///
    /// Devolve o roteiro com as operações em sequência.
    ///
    /// - `id`: Id do roteiro
    ///
    /// Rota: `GET /v1/stock/production/routings/{id}`
    #[inline]
    pub fn get_routing(&self, id: &str) -> Call<ProductionRouting> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/stock/production/routings/{id}",
            &[&id],
        )
    }

    /// `GET /v1/stock/production/orders` - lista as ordens de produção.
    ///
    /// Filtra por depósito, produto principal e situação (`planned`, `released`,
    /// `in_progress`, `done`, `cancelled`); `open_only` traz só as abertas.
    ///
    /// Rota: `GET /v1/stock/production/orders`
    #[inline]
    pub fn list_orders(&self) -> ops::ProductionListOrders {
        ops::ProductionListOrders(Call::json(
            &self.0,
            Method::GET,
            "/v1/stock/production/orders",
            &[],
        ))
    }

    /// `GET /v1/stock/production/routings` - lista os roteiros.
    ///
    /// Roteiro é a sequência de operações de um produto, cada uma num centro de
    /// trabalho. Os desativados só vêm com `include_inactive`.
    ///
    /// Rota: `GET /v1/stock/production/routings`
    #[inline]
    pub fn list_routings(&self) -> ops::ProductionListRoutings {
        ops::ProductionListRoutings(Call::json(
            &self.0,
            Method::GET,
            "/v1/stock/production/routings",
            &[],
        ))
    }

    /// `GET /v1/stock/production/work-centers` - lista os centros de trabalho.
    ///
    /// Centro de trabalho é onde uma operação do roteiro roda, com capacidade em
    /// minutos por dia e custo por hora. Os desativados só vêm com
    /// `include_inactive`.
    ///
    /// Rota: `GET /v1/stock/production/work-centers`
    #[inline]
    pub fn list_work_centers(&self) -> ops::ProductionListWorkCenters {
        ops::ProductionListWorkCenters(Call::json(
            &self.0,
            Method::GET,
            "/v1/stock/production/work-centers",
            &[],
        ))
    }

    /// `GET /v1/stock/production/mrp` - calcula o MRP de um depósito.
    ///
    /// Para cada componente das ordens abertas do depósito: necessidade bruta,
    /// disponível (saldo, a receber, já pedido e o que as próprias ordens vão
    /// produzir), segurança, necessidade líquida no lote da política e a data de
    /// compra. Traz também a carga dos centros contra a capacidade por dia. A
    /// explosão é de um nível.
    ///
    /// Rota: `GET /v1/stock/production/mrp`
    #[inline]
    pub fn plan_materials(&self) -> ops::ProductionPlanMaterials {
        ops::ProductionPlanMaterials(Call::json(
            &self.0,
            Method::GET,
            "/v1/stock/production/mrp",
            &[],
        ))
    }

    /// `POST /v1/stock/production/orders/{id}/release` - libera a ordem.
    ///
    /// Liberar trava o plano: a ordem vai para `released` e não aceita mais edição.
    /// O primeiro apontamento a leva para `in_progress`.
    ///
    /// - `id`: Id da ordem
    ///
    /// Rota: `POST /v1/stock/production/orders/{id}/release`
    #[inline]
    pub fn release_order(&self, id: &str) -> Call<ProductionOrder> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/production/orders/{id}/release",
            &[&id],
        )
    }

    /// `POST /v1/stock/production/orders/{id}/reports` - aponta uma operação.
    ///
    /// O apontamento registra quantidade boa, refugo, minutos gastos e se a operação
    /// terminou. Ele não mexe no estoque: só acumula os totais da operação e leva a
    /// ordem a `in_progress`.
    ///
    /// - `id`: Id da ordem
    ///
    /// Rota: `POST /v1/stock/production/orders/{id}/reports`
    #[inline]
    pub fn report_operation(
        &self,
        id: &str,
        body: &ProductionReportOperation,
    ) -> ops::ProductionReportOperationCall {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/production/orders/{id}/reports",
            &[&id],
        );
        call.set_json(body);
        ops::ProductionReportOperationCall(call)
    }

    /// `PUT /v1/stock/production/orders/{id}` - edita uma ordem planejada.
    ///
    /// Só a ordem `planned` aceita edição (quantidade e datas), e a versão enviada
    /// tem de ser a atual: versão velha responde 412, para não sobrescrever a
    /// mudança de outra pessoa.
    ///
    /// - `id`: Id da ordem
    ///
    /// Rota: `PUT /v1/stock/production/orders/{id}`
    #[inline]
    pub fn update_order(&self, id: &str, body: &ProductionUpdateOrder) -> Call<ProductionOrder> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/stock/production/orders/{id}",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PUT /v1/stock/production/routings/{id}` - reescreve o roteiro inteiro.
    ///
    /// A lista de operações é trocada inteira, numa transação. Ordens já criadas não
    /// mudam: cada uma guarda a própria cópia do roteiro.
    ///
    /// - `id`: Id do roteiro
    ///
    /// Rota: `PUT /v1/stock/production/routings/{id}`
    #[inline]
    pub fn update_routing(
        &self,
        id: &str,
        body: &ProductionRoutingDraft,
    ) -> Call<ProductionRouting> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/stock/production/routings/{id}",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PUT /v1/stock/production/work-centers/{id}` - reescreve um centro.
    ///
    /// Troca todos os campos de uma vez. Desativar não apaga: roteiros e ordens que
    /// já apontam para o centro continuam válidos.
    ///
    /// - `id`: Id do centro
    ///
    /// Rota: `PUT /v1/stock/production/work-centers/{id}`
    #[inline]
    pub fn update_work_center(
        &self,
        id: &str,
        body: &ProductionWorkCenterDraft,
    ) -> Call<ProductionWorkCenter> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/stock/production/work-centers/{id}",
            &[&id],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `stock.purchasing`. Acesso: `fz.stock().purchasing()`.
#[derive(Debug, Clone)]
pub struct Purchasing(pub(crate) Ferrazio);

impl Purchasing {
    /// `POST /v1/stock/receipts/{id}/accept-divergence`: aceita a divergência
    /// contra o pedido, com motivo, para liberar a efetivação.
    ///
    /// A conta a pagar desse recebimento não herda a aprovação do pedido.
    ///
    /// - `id`: Id do recebimento
    ///
    /// Rota: `POST /v1/stock/receipts/{id}/accept-divergence`
    #[inline]
    pub fn accept_receipt_divergence(
        &self,
        id: &str,
        body: &AcceptReceiptDivergenceBody,
    ) -> Call<StockReceiptMatchDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/receipts/{id}/accept-divergence",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/stock/quotations/{id}/award`: adjudica a cotação e gera um
    /// pedido em rascunho por fornecedor vencedor.
    ///
    /// Linha sem escolha fica com a proposta sugerida. Repetir devolve os mesmos
    /// pedidos.
    ///
    /// - `id`: Id da cotação
    ///
    /// Rota: `POST /v1/stock/quotations/{id}/award`
    #[inline]
    pub fn award_quotation(
        &self,
        id: &str,
        body: &AwardQuotationBody,
    ) -> Call<StockQuotationAwardDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/quotations/{id}/award",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/stock/purchase-orders/{id}/cancel`: cancela o pedido sem nada
    /// recebido. Com recebimento, encerre.
    ///
    /// Exige o motivo. Pedido com qualquer quantidade recebida devolve conflito:
    /// nesse caso, encerre.
    ///
    /// - `id`: Id do pedido
    ///
    /// Rota: `POST /v1/stock/purchase-orders/{id}/cancel`
    #[inline]
    pub fn cancel_purchase_order(
        &self,
        id: &str,
        body: &CancelPurchaseOrderBody,
    ) -> Call<StockPurchaseOrderDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/purchase-orders/{id}/cancel",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/stock/purchase-requests/{id}/cancel`: desiste da requisição
    /// aberta.
    ///
    /// Exige o motivo. Requisição em cotação, já pedida ou cancelada devolve
    /// conflito.
    ///
    /// - `id`: Id da requisição
    ///
    /// Rota: `POST /v1/stock/purchase-requests/{id}/cancel`
    #[inline]
    pub fn cancel_purchase_request(
        &self,
        id: &str,
        body: &CancelSourcingBody,
    ) -> Call<StockPurchaseRequestDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/purchase-requests/{id}/cancel",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/stock/quotations/{id}/cancel`: desiste da cotação; as
    /// requisições dela voltam a abertas.
    ///
    /// Exige o motivo. Cotação adjudicada ou já cancelada devolve conflito.
    ///
    /// - `id`: Id da cotação
    ///
    /// Rota: `POST /v1/stock/quotations/{id}/cancel`
    #[inline]
    pub fn cancel_quotation(&self, id: &str, body: &CancelSourcingBody) -> Call<StockQuotationDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/quotations/{id}/cancel",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/stock/purchase-orders/{id}/close`: encerra o pedido; o que faltou
    /// chegar deixa de contar como "a caminho" na reposição.
    ///
    /// O que já chegou continua valendo; só a quantidade pendente deixa de ser
    /// esperada.
    ///
    /// - `id`: Id do pedido
    ///
    /// Rota: `POST /v1/stock/purchase-orders/{id}/close`
    #[inline]
    pub fn close_purchase_order(&self, id: &str) -> Call<StockPurchaseOrderDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/purchase-orders/{id}/close",
            &[&id],
        )
    }

    /// `POST /v1/stock/purchase-orders`: o pedido, em rascunho.
    ///
    /// O total sai das linhas e é o valor que vai para a alçada na submissão.
    ///
    /// Rota: `POST /v1/stock/purchase-orders`
    #[inline]
    pub fn create_purchase_order(
        &self,
        body: &CreatePurchaseOrderBody,
    ) -> ops::PurchasingCreatePurchaseOrder {
        let mut call = Call::json(&self.0, Method::POST, "/v1/stock/purchase-orders", &[]);
        call.set_json(body);
        ops::PurchasingCreatePurchaseOrder(call)
    }

    /// `POST /v1/stock/purchase-requests`: a requisição, aberta.
    ///
    /// Até 200 linhas, uma por variante, com depósito de destino, data de
    /// necessidade e motivo. A chave de idempotência faz a repetição devolver a
    /// requisição já criada.
    ///
    /// Rota: `POST /v1/stock/purchase-requests`
    #[inline]
    pub fn create_purchase_request(
        &self,
        body: &CreatePurchaseRequestBody,
    ) -> ops::PurchasingCreatePurchaseRequest {
        let mut call = Call::json(&self.0, Method::POST, "/v1/stock/purchase-requests", &[]);
        call.set_json(body);
        ops::PurchasingCreatePurchaseRequest(call)
    }

    /// `POST /v1/stock/quotations`: a cotação, aberta, a partir de requisições
    /// e de linhas avulsas.
    ///
    /// As linhas vêm das requisições informadas e de itens avulsos; as requisições
    /// usadas passam a em cotação.
    ///
    /// Rota: `POST /v1/stock/quotations`
    #[inline]
    pub fn create_quotation(&self, body: &CreateQuotationBody) -> ops::PurchasingCreateQuotation {
        let mut call = Call::json(&self.0, Method::POST, "/v1/stock/quotations", &[]);
        call.set_json(body);
        ops::PurchasingCreateQuotation(call)
    }

    /// `DELETE /v1/stock/quotations/{id}/proposals/{proposal_id}`: retira a
    /// proposta da cotação aberta.
    ///
    /// Só na cotação aberta; a proposta some do mapa de preços.
    ///
    /// - `id`: Id da cotação
    /// - `proposal_id`: Id da proposta
    ///
    /// Rota: `DELETE /v1/stock/quotations/{id}/proposals/{proposal_id}`
    #[inline]
    pub fn delete_quotation_proposal(
        &self,
        id: &str,
        proposal_id: &str,
    ) -> Call<StockQuotationDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/stock/quotations/{id}/proposals/{proposal_id}",
            &[&id, &proposal_id],
        )
    }

    /// `DELETE /v1/stock/supplier-items/{id}`: remove a condição.
    ///
    /// A variante deixa de ter aquele fornecedor sugerido; pedidos já feitos não
    /// mudam.
    ///
    /// - `id`: Id da condição
    ///
    /// Rota: `DELETE /v1/stock/supplier-items/{id}`
    #[inline]
    pub fn delete_supplier_item(&self, id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/stock/supplier-items/{id}",
            &[&id],
        )
    }

    /// `POST /v1/stock/purchase-orders/{id}/email`: manda o pedido ao fornecedor
    /// por e-mail, com o PDF por link. O aprovado passa a enviado; reenviar não
    /// muda o estado.
    ///
    /// Até 10 destinatários somando a cópia, com resposta para o comprador e um
    /// recado opcional de até 500 caracteres.
    ///
    /// - `id`: Id do pedido
    ///
    /// Rota: `POST /v1/stock/purchase-orders/{id}/email`
    #[inline]
    pub fn email_purchase_order(
        &self,
        id: &str,
        body: &EmailPurchaseOrderBody,
    ) -> ops::PurchasingEmailPurchaseOrder {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/purchase-orders/{id}/email",
            &[&id],
        );
        call.set_json(body);
        ops::PurchasingEmailPurchaseOrder(call)
    }

    /// `GET /v1/stock/purchase-automation`: a compra automática da organização.
    ///
    /// Sem configuração gravada volta desligada (`mode = off`), com `updated_at`
    /// nulo. Ler é de quem lê pedido de compra; gravar tem permissão própria.
    ///
    /// Rota: `GET /v1/stock/purchase-automation`
    #[inline]
    pub fn get_purchase_automation(&self) -> Call<StockPurchaseAutomationDto> {
        Call::json(&self.0, Method::GET, "/v1/stock/purchase-automation", &[])
    }

    /// `GET /v1/stock/purchase-match-config`: as tolerâncias da conferência de 3
    /// vias. Sem configuração, 0% e 0%.
    ///
    /// As tolerâncias de preço e de quantidade valem para a conferência de nota,
    /// pedido e recebimento de todo o tenant.
    ///
    /// Rota: `GET /v1/stock/purchase-match-config`
    #[inline]
    pub fn get_purchase_match_config(&self) -> Call<StockPurchaseMatchConfigDto> {
        Call::json(&self.0, Method::GET, "/v1/stock/purchase-match-config", &[])
    }

    /// `GET /v1/stock/purchase-orders/{id}`: o pedido com as linhas.
    ///
    /// Aguardando alçada, a leitura consulta o financeiro e já devolve o pedido
    /// aprovado ou de volta ao rascunho.
    ///
    /// - `id`: Id do pedido
    ///
    /// Rota: `GET /v1/stock/purchase-orders/{id}`
    #[inline]
    pub fn get_purchase_order(&self, id: &str) -> Call<StockPurchaseOrderDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/stock/purchase-orders/{id}",
            &[&id],
        )
    }

    /// `GET /v1/stock/purchase-requests/{id}`: a requisição com as linhas.
    ///
    /// Inclui a situação, o depósito de destino e cada linha com variante e
    /// quantidade.
    ///
    /// - `id`: Id da requisição
    ///
    /// Rota: `GET /v1/stock/purchase-requests/{id}`
    #[inline]
    pub fn get_purchase_request(&self, id: &str) -> Call<StockPurchaseRequestDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/stock/purchase-requests/{id}",
            &[&id],
        )
    }

    /// `GET /v1/stock/quotations/{id}`: a cotação com linhas, propostas e o mapa
    /// de preços.
    ///
    /// O mapa de preços compara, item a item, o preço de cada fornecedor que cotou.
    ///
    /// - `id`: Id da cotação
    ///
    /// Rota: `GET /v1/stock/quotations/{id}`
    #[inline]
    pub fn get_quotation(&self, id: &str) -> Call<StockQuotationDto> {
        Call::json(&self.0, Method::GET, "/v1/stock/quotations/{id}", &[&id])
    }

    /// `GET /v1/stock/receipts/{id}/match`: a conferência de 3 vias do
    /// recebimento: nota, pedido e o que chegou.
    ///
    /// Para cada linha, compara quantidade e preço da nota, do pedido e do que foi
    /// conferido, contra as tolerâncias do tenant, e diz se bate.
    ///
    /// - `id`: Id do recebimento
    ///
    /// Rota: `GET /v1/stock/receipts/{id}/match`
    #[inline]
    pub fn get_receipt_match(&self, id: &str) -> Call<StockReceiptMatchDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/stock/receipts/{id}/match",
            &[&id],
        )
    }

    /// `PUT /v1/stock/receipts/{id}/purchase-order`: vincula o recebimento aberto
    /// ao pedido e casa as linhas pela variante. `null` desfaz.
    ///
    /// Só com o recebimento aberto. Linha sem par no pedido fica sem vínculo e
    /// aparece na conferência.
    ///
    /// - `id`: Id do recebimento
    ///
    /// Rota: `PUT /v1/stock/receipts/{id}/purchase-order`
    #[inline]
    pub fn link_receipt_purchase_order(
        &self,
        id: &str,
        body: &LinkReceiptPurchaseOrderBody,
    ) -> Call<StockReceiptMatchDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/stock/receipts/{id}/purchase-order",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `GET /v1/stock/purchase-orders`: os pedidos da organização, os mais novos
    /// primeiro.
    ///
    /// Paginado por cursor; filtra por situação e por fornecedor. As linhas e o que
    /// já chegou ficam no detalhe do pedido.
    ///
    /// Rota: `GET /v1/stock/purchase-orders`
    #[inline]
    pub fn list_purchase_orders(&self) -> ops::PurchasingListPurchaseOrders {
        ops::PurchasingListPurchaseOrders(Call::json(
            &self.0,
            Method::GET,
            "/v1/stock/purchase-orders",
            &[],
        ))
    }

    /// `GET /v1/stock/purchase-requests`: as requisições da organização, as mais
    /// novas primeiro.
    ///
    /// Paginado por cursor; filtra por situação e por depósito.
    ///
    /// Rota: `GET /v1/stock/purchase-requests`
    #[inline]
    pub fn list_purchase_requests(&self) -> ops::PurchasingListPurchaseRequests {
        ops::PurchasingListPurchaseRequests(Call::json(
            &self.0,
            Method::GET,
            "/v1/stock/purchase-requests",
            &[],
        ))
    }

    /// `GET /v1/stock/quotations`: as cotações da organização, as mais novas
    /// primeiro.
    ///
    /// Paginado por cursor; filtra por situação: aberta, adjudicada ou cancelada.
    ///
    /// Rota: `GET /v1/stock/quotations`
    #[inline]
    pub fn list_quotations(&self) -> ops::PurchasingListQuotations {
        ops::PurchasingListQuotations(Call::json(
            &self.0,
            Method::GET,
            "/v1/stock/quotations",
            &[],
        ))
    }

    /// `GET /v1/stock/receipts/{id}/purchase-orders`: os pedidos vivos do
    /// fornecedor da nota no depósito dela, para vincular.
    ///
    /// Pedido encerrado ou cancelado não aparece.
    ///
    /// - `id`: Id do recebimento
    ///
    /// Rota: `GET /v1/stock/receipts/{id}/purchase-orders`
    #[inline]
    pub fn list_receipt_purchase_orders(&self, id: &str) -> Call<StockPurchaseOrderListDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/stock/receipts/{id}/purchase-orders",
            &[&id],
        )
    }

    /// `GET /v1/stock/supplier-items`: as condições combinadas com fornecedores.
    ///
    /// Com `variant_id`, a página sai na ordem de escolha: vigentes antes das
    /// vencidas, a preferida, o menor preço e o menor prazo.
    ///
    /// Rota: `GET /v1/stock/supplier-items`
    #[inline]
    pub fn list_supplier_items(&self) -> ops::PurchasingListSupplierItems {
        ops::PurchasingListSupplierItems(Call::json(
            &self.0,
            Method::GET,
            "/v1/stock/supplier-items",
            &[],
        ))
    }

    /// `GET /v1/stock/supplier-scorecards`: a avaliação dos fornecedores no
    /// período.
    ///
    /// Pontualidade (última entrada contra a previsão), prazo real e prometido,
    /// recebimento com divergência, devolução, pedido vencido em aberto e
    /// dependência (único fornecedor da variante), com a nota de 0 a 100. Sem
    /// período, os últimos 180 dias; no máximo 731.
    ///
    /// Rota: `GET /v1/stock/supplier-scorecards`
    #[inline]
    pub fn list_supplier_scorecards(&self) -> ops::PurchasingListSupplierScorecards {
        ops::PurchasingListSupplierScorecards(Call::json(
            &self.0,
            Method::GET,
            "/v1/stock/supplier-scorecards",
            &[],
        ))
    }

    /// `POST /v1/stock/purchase-requests/{id}/order`: pedido direto, sem cotação.
    ///
    /// Gera o pedido em rascunho com as linhas da requisição e os preços
    /// informados. Repetir devolve o mesmo pedido.
    ///
    /// - `id`: Id da requisição
    ///
    /// Rota: `POST /v1/stock/purchase-requests/{id}/order`
    #[inline]
    pub fn order_purchase_request(
        &self,
        id: &str,
        body: &OrderPurchaseRequestBody,
    ) -> Call<StockPurchaseRequestOrderedDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/purchase-requests/{id}/order",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `GET /v1/stock/purchase-orders/{id}/pdf`: a folha do pedido em PDF.
    ///
    /// Gerado na hora a partir do pedido gravado; a resposta é o arquivo, não JSON.
    ///
    /// - `id`: Id do pedido
    ///
    /// Rota: `GET /v1/stock/purchase-orders/{id}/pdf`
    #[inline]
    pub fn purchase_order_pdf(&self, id: &str) -> Call<RawResponse> {
        Call::raw(
            &self.0,
            Method::GET,
            "/v1/stock/purchase-orders/{id}/pdf",
            &[&id],
        )
    }

    /// `PUT /v1/stock/purchase-automation`: liga, desliga e configura a compra
    /// automática do estoque baixo.
    ///
    /// Em `order`, cada aviso de reposição vira pedido em rascunho com o
    /// fornecedor preferido vigente do item (o que não tem vira requisição); com
    /// `auto_submit` o pedido vai sozinho à alçada do financeiro, e com
    /// `auto_send` o aprovado vai por e-mail ao endereço principal do fornecedor.
    /// Pedido acima de `max_order_amount` nasce em rascunho e não é submetido.
    ///
    /// Rota: `PUT /v1/stock/purchase-automation`
    #[inline]
    pub fn put_purchase_automation(
        &self,
        body: &PurchaseAutomationBody,
    ) -> Call<StockPurchaseAutomationDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/stock/purchase-automation", &[]);
        call.set_json(body);
        call
    }

    /// `PUT /v1/stock/purchase-match-config`: grava as tolerâncias do tenant.
    ///
    /// Os dois percentuais vão de 0 a 100. A conferência de 3 vias passa a usar os
    /// valores novos.
    ///
    /// Rota: `PUT /v1/stock/purchase-match-config`
    #[inline]
    pub fn put_purchase_match_config(
        &self,
        body: &PurchaseMatchConfigBody,
    ) -> Call<StockPurchaseMatchConfigDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/stock/purchase-match-config", &[]);
        call.set_json(body);
        call
    }

    /// `PUT /v1/stock/quotations/{id}/proposals`: grava a proposta de um
    /// fornecedor; repetir para o mesmo fornecedor substitui.
    ///
    /// Só na cotação aberta. A proposta traz preço por linha, prazo de entrega,
    /// parcelas, frete e validade; linha sem preço é linha que o fornecedor não
    /// cota, e proposta vencida não entra na sugestão.
    ///
    /// - `id`: Id da cotação
    ///
    /// Rota: `PUT /v1/stock/quotations/{id}/proposals`
    #[inline]
    pub fn put_quotation_proposal(
        &self,
        id: &str,
        body: &PutQuotationProposalBody,
    ) -> Call<StockQuotationDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/stock/quotations/{id}/proposals",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PUT /v1/stock/supplier-items`: grava a condição de um fornecedor para uma
    /// variante; repetir para o mesmo par substitui.
    ///
    /// Guarda preço por unidade base, prazo de entrega, quantidade mínima, validade
    /// e se é o preferido da variante; marcar um preferido desmarca o anterior.
    ///
    /// Rota: `PUT /v1/stock/supplier-items`
    #[inline]
    pub fn put_supplier_item(&self, body: &PutSupplierItemBody) -> Call<StockSupplierItemDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/stock/supplier-items", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/stock/purchase-orders/{id}/send`: marca o pedido aprovado como
    /// enviado ao fornecedor.
    ///
    /// Só o pedido aprovado passa a enviado. Use quando o pedido saiu por outro
    /// canal; pelo e-mail da plataforma a marcação é automática.
    ///
    /// - `id`: Id do pedido
    ///
    /// Rota: `POST /v1/stock/purchase-orders/{id}/send`
    #[inline]
    pub fn send_purchase_order(&self, id: &str) -> Call<StockPurchaseOrderDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/purchase-orders/{id}/send",
            &[&id],
        )
    }

    /// `POST /v1/stock/purchase-orders/{id}/submit`: manda o rascunho para a
    /// alçada do financeiro.
    ///
    /// Sem fluxo de aprovação que se aplique ao valor e ao centro de custo, o
    /// pedido sai aprovado na hora.
    ///
    /// - `id`: Id do pedido
    ///
    /// Rota: `POST /v1/stock/purchase-orders/{id}/submit`
    #[inline]
    pub fn submit_purchase_order(&self, id: &str) -> Call<StockPurchaseOrderDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/purchase-orders/{id}/submit",
            &[&id],
        )
    }
}

/// Rotas de `stock.receipts`. Acesso: `fz.stock().receipts()`.
#[derive(Debug, Clone)]
pub struct Receipts(pub(crate) Ferrazio);

impl Receipts {
    /// `POST /v1/stock/receipts/{id}/cancel` - encerra sem virar saldo.
    ///
    /// Encerra o recebimento sem virar saldo: o que estava conferido é descartado e
    /// nada é movimentado.
    ///
    /// Existe porque um recebimento aberto por engano precisa sair da fila de
    /// conferência sem deixar entrada falsa no estoque.
    ///
    /// - `id`: ID do recebimento
    ///
    /// Rota: `POST /v1/stock/receipts/{id}/cancel`
    #[inline]
    pub fn cancel_receipt(&self, id: &str, body: &CancelBody) -> Call<StockReceiptDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/receipts/{id}/cancel",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/stock/receipts/{id}/check` - declara a conferência encerrada.
    ///
    /// Não vira saldo: separa "terminei de conferir" de "aceito o que foi conferido"
    /// para que a segunda decisão possa ser de outra pessoa.
    ///
    /// - `id`: ID do recebimento
    ///
    /// Rota: `POST /v1/stock/receipts/{id}/check`
    #[inline]
    pub fn check_receipt(&self, id: &str) -> Call<StockReceiptDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/receipts/{id}/check",
            &[&id],
        )
    }

    /// `POST /v1/stock/receipts` - abre o recebimento (**sem** virar saldo).
    ///
    /// Abrir recebimento **não mexe em saldo**. O ciclo é abrir, conferir e efetivar,
    /// e só a efetivação vira estoque. É o oposto do que "a nota chegou, então o
    /// estoque subiu" sugere, e é deliberado: a nota diz o que o fornecedor afirma ter
    /// mandado; o que entrou é o que alguém contou na doca. A mesma nota
    /// recebida duas vezes no tenant responde conflito.
    ///
    /// Rota: `POST /v1/stock/receipts`
    #[inline]
    pub fn create_receipt(&self, body: &CreateReceiptBody) -> Call<StockReceiptDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/stock/receipts", &[]);
        call.set_json(body);
        call
    }

    /// `GET /v1/stock/receipts/{id}` - o recebimento com as linhas.
    ///
    /// Devolve o recebimento com as linhas, já interpretadas quando a origem foi uma
    /// nota, e com o que a conferência registrou até agora.
    ///
    /// - `id`: ID do recebimento
    ///
    /// Rota: `GET /v1/stock/receipts/{id}`
    #[inline]
    pub fn get_receipt(&self, id: &str) -> Call<StockReceiptDto> {
        Call::json(&self.0, Method::GET, "/v1/stock/receipts/{id}", &[&id])
    }

    /// `GET /v1/stock/receipts/{id}/cost-adjustments`: os documentos de custo
    /// posterior do recebimento.
    ///
    /// Vêm do mais antigo ao mais novo, no máximo 50 por recebimento.
    ///
    /// - `id`: ID do recebimento
    ///
    /// Rota: `GET /v1/stock/receipts/{id}/cost-adjustments`
    #[inline]
    pub fn list_cost_adjustments(&self, id: &str) -> Call<StockCostAdjustmentListDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/stock/receipts/{id}/cost-adjustments",
            &[&id],
        )
    }

    /// `GET /v1/stock/receipts` - a fila de conferência.
    ///
    /// A fila de conferência: recebimentos abertos e o estado de cada um, paginados
    /// por cursor opaco.
    ///
    /// Rota: `GET /v1/stock/receipts`
    #[inline]
    pub fn list_receipts(&self) -> ops::ReceiptsListReceipts {
        ops::ReceiptsListReceipts(Call::json(&self.0, Method::GET, "/v1/stock/receipts", &[]))
    }

    /// `POST /v1/stock/receipts/{id}/post` - **aqui a nota vira saldo**.
    ///
    /// Devolve o recebimento e os movimentos gerados. `suggest_payable` SUGERE o
    /// título a pagar no `pay` - não o cria: quem paga decide se
    /// paga, e um título nascido sozinho vira pagamento que ninguém aprovou.
    ///
    /// - `id`: ID do recebimento
    ///
    /// Rota: `POST /v1/stock/receipts/{id}/post`
    #[inline]
    pub fn post_receipt(&self, id: &str, body: &PostReceiptBody) -> ops::ReceiptsPostReceipt {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/receipts/{id}/post",
            &[&id],
        );
        call.set_json(body);
        ops::ReceiptsPostReceipt(call)
    }

    /// `POST /v1/stock/receipts/{id}/cost-adjustments`: o custo que chegou depois.
    ///
    /// CT-e do transportador, seguro ou abatimento que chega quando o recebimento
    /// já foi efetivado. O que ainda está em estoque (onde quer que esteja, depois
    /// de transferências) muda de custo; o que já saiu vai ao resultado como
    /// variação de custo de aquisição, sem reescrever o CMV já apurado.
    ///
    /// O mesmo documento (recebimento, tipo e referência) lançado de novo devolve
    /// o primeiro lançamento; com outro valor, é conflito.
    ///
    /// - `id`: ID do recebimento
    ///
    /// Rota: `POST /v1/stock/receipts/{id}/cost-adjustments`
    #[inline]
    pub fn record_cost_adjustment(
        &self,
        id: &str,
        body: &RecordCostAdjustmentBody,
    ) -> Call<StockCostAdjustmentDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/receipts/{id}/cost-adjustments",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PUT /v1/stock/receipts/{id}/expenses` - a despesa no **total da nota**.
    ///
    /// É o caminho de quem tem o frete no cabeçalho da NF-e e não por item. O total
    /// fica no cabeçalho e o rateio o distribui na efetivação; o que as linhas já
    /// declararam é respeitado, e só a diferença é rateada.
    ///
    /// - `id`: ID do recebimento
    ///
    /// Rota: `PUT /v1/stock/receipts/{id}/expenses`
    #[inline]
    pub fn set_receipt_expenses(
        &self,
        id: &str,
        body: &SetReceiptExpensesBody,
    ) -> Call<StockReceiptDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/stock/receipts/{id}/expenses",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/stock/receipts/{id}/cost-adjustments/{adjustment_id}/payable`:
    /// pede ao `pay` o título a pagar do documento posterior.
    ///
    /// O recebimento tem N títulos, um por documento: a mercadoria sai do próprio
    /// recebimento, o frete ao transportador e o seguro à seguradora saem daqui.
    /// Continua sendo sugestão, quem confirma e paga é o financeiro. Documento que
    /// já tem título devolve o mesmo, sem chamar o `pay` de novo.
    ///
    /// - `id`: ID do recebimento
    /// - `adjustment_id`: ID do documento de custo posterior
    ///
    /// Rota: `POST /v1/stock/receipts/{id}/cost-adjustments/{adjustment_id}/payable`
    #[inline]
    pub fn suggest_cost_adjustment_payable(
        &self,
        id: &str,
        adjustment_id: &str,
        body: &SuggestCostAdjustmentPayableBody,
    ) -> Call<StockCostAdjustmentDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/receipts/{id}/cost-adjustments/{adjustment_id}/payable",
            &[&id, &adjustment_id],
        );
        call.set_json(body);
        call
    }

    /// `PATCH /v1/stock/receipts/{id}/items/{item_id}` - a conferência de uma linha.
    ///
    /// ⚠️ `received_quantity` está na **unidade do fornecedor** já registrada na
    /// linha (a caixa da nota), e por isso não aceita `uom_id`: a linha já sabe qual
    /// é a unidade, e deixar o cliente redeclará-la abriria a porta para conferir em
    /// caixa uma linha que o fornecedor mandou em unidade.
    ///
    /// - `id`: ID do recebimento
    /// - `item_id`: ID da linha
    ///
    /// Rota: `PATCH /v1/stock/receipts/{id}/items/{item_id}`
    #[inline]
    pub fn update_receipt_item(
        &self,
        id: &str,
        item_id: &str,
        body: &UpdateReceiptItemBody,
    ) -> Call<StockReceiptItemDto> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/stock/receipts/{id}/items/{item_id}",
            &[&id, &item_id],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `stock.receiving`. Acesso: `fz.stock().receiving()`.
#[derive(Debug, Clone)]
pub struct Receiving(pub(crate) Ferrazio);

impl Receiving {
    /// `GET /v1/stock/dfe-ingestion` - a adesão vigente da organização.
    ///
    /// Adesão à abertura automática de recebimento a partir das notas que a
    /// distribuição DF-e trouxe. `is_enabled` falso quando nunca foi ligada.
    ///
    /// Rota: `GET /v1/stock/dfe-ingestion`
    #[inline]
    pub fn get_dfe_ingestion(&self) -> Call<StockDfeIngestionConfigDto> {
        Call::json(&self.0, Method::GET, "/v1/stock/dfe-ingestion", &[])
    }

    /// `GET /v1/stock/dfe-ingestion/pending` - as notas que ainda não viraram
    /// recebimento, e por quê.
    ///
    /// Duas respostas possíveis em `reason`, e elas pedem ações diferentes:
    ///
    /// - `summary_only`: a nota chegou como **resumo**, que não carrega os itens
    ///  por layout do Ambiente Nacional. Recebimento sem linha não é conferível;
    ///  o caminho é manifestar (`POST /v1/fiscal/dfe/documents/{id}/manifest`) e
    ///  baixar o documento completo (`.../download`), as duas no módulo fiscal.
    /// - `not_ingested`: a nota está completa e a varredura ainda não a
    ///  transformou em recebimento (adesão desligada, ou rodada ainda por vir).
    ///
    /// Rota: `GET /v1/stock/dfe-ingestion/pending`
    #[inline]
    pub fn list_pending_inbound_documents(&self) -> ops::ReceivingListPendingInboundDocuments {
        ops::ReceivingListPendingInboundDocuments(Call::json(
            &self.0,
            Method::GET,
            "/v1/stock/dfe-ingestion/pending",
            &[],
        ))
    }

    /// `PUT /v1/stock/dfe-ingestion` - liga ou desliga a entrada automática.
    ///
    /// ⚠️ Ligar exige o CNPJ interessado: a distribuição DF-e é por CNPJ, e sem ele
    /// não há como saber de qual empresa do grupo é a nota. O depósito é opcional e
    /// vazio significa o Principal da organização.
    ///
    /// Rota: `PUT /v1/stock/dfe-ingestion`
    #[inline]
    pub fn set_dfe_ingestion(
        &self,
        body: &SetDfeIngestionBody,
    ) -> Call<StockDfeIngestionConfigDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/stock/dfe-ingestion", &[]);
        call.set_json(body);
        call
    }
}

/// Rotas de `stock.remittances`. Acesso: `fz.stock().remittances()`.
#[derive(Debug, Clone)]
pub struct Remittances(pub(crate) Ferrazio);

impl Remittances {
    /// `POST /v1/stock/remittances/{id}/document` - vincula a NF-e da remessa.
    ///
    /// ⚠️ Permissão **própria** (`stock.remittance.document`), separada de
    /// `stock.update`: quem confere estoque não decide que uma remessa entre CNPJs
    /// está documentada. O `id` é o do movimento da perna de SAÍDA.
    ///
    /// - `id`: Id do movimento (perna de saída da remessa)
    ///
    /// Rota: `POST /v1/stock/remittances/{id}/document`
    #[inline]
    pub fn attach_remittance_document(
        &self,
        id: &str,
        body: &AttachRemittanceDocumentBody,
    ) -> Call<StockMovementDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/remittances/{id}/document",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `GET /v1/stock/remittances/pending` - remessas interempresa sem documento.
    ///
    /// Fila das remessas entre organizações que ainda não têm documento fiscal.
    ///
    /// Transferir entre organizações é remessa entre CNPJs: o ativo troca de balanço e
    /// exige nota. Enquanto a nota não é apontada, a pendência fica aqui, visível, em
    /// vez de virar um buraco silencioso entre duas empresas do grupo.
    ///
    /// Rota: `GET /v1/stock/remittances/pending`
    #[inline]
    pub fn list_pending_remittances(&self) -> ops::RemittancesListPendingRemittances {
        ops::RemittancesListPendingRemittances(Call::json(
            &self.0,
            Method::GET,
            "/v1/stock/remittances/pending",
            &[],
        ))
    }

    /// `POST /v1/stock/remittances/{id}/waive` - dispensa o documento, com motivo.
    ///
    /// ⚠️ Permissão **própria** (`stock.remittance.waive`) e diferente da de
    /// vincular: uma declara que a nota existe, a outra declara que ela não é
    /// necessária. A segunda é uma afirmação fiscal com consequência para a
    /// empresa, e não é a mesma autoridade de anexar um número que o `fiscal`
    /// confirma.
    ///
    /// - `id`: Id do movimento (perna de saída da remessa)
    ///
    /// Rota: `POST /v1/stock/remittances/{id}/waive`
    #[inline]
    pub fn waive_remittance_document(
        &self,
        id: &str,
        body: &WaiveRemittanceBody,
    ) -> Call<StockMovementDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/remittances/{id}/waive",
            &[&id],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `stock.replenishment`. Acesso: `fz.stock().replenishment()`.
#[derive(Debug, Clone)]
pub struct Replenishment(pub(crate) Ferrazio);

impl Replenishment {
    /// `POST /v1/stock/replenishment/abc` - tira uma nova fotografia da curva.
    ///
    /// ⚠️ É **fotografia**, não consulta ao vivo: curva recalculada a cada abertura
    /// de tela muda de resposta entre dois cliques, e ninguém decide política de
    /// compra sobre um número que se mexe.
    ///
    /// Rota: `POST /v1/stock/replenishment/abc`
    #[inline]
    pub fn compute_abc_curve(&self, body: &ComputeAbcBody) -> Call<StockAbcCurveDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/stock/replenishment/abc", &[]);
        call.set_json(body);
        call
    }

    /// `GET /v1/stock/replenishment/abc` - a última fotografia.
    ///
    /// `404` quando nunca foi calculada: "nunca calculei" e "calculei e não havia
    /// consumo" são respostas diferentes, e a tela oferece ações diferentes para as
    /// duas.
    ///
    /// Rota: `GET /v1/stock/replenishment/abc`
    #[inline]
    pub fn get_abc_curve(&self) -> ops::ReplenishmentGetAbcCurve {
        ops::ReplenishmentGetAbcCurve(Call::json(
            &self.0,
            Method::GET,
            "/v1/stock/replenishment/abc",
            &[],
        ))
    }

    /// `GET /v1/stock/replenishment/policies` - as políticas da organização.
    ///
    /// Uma linha por política. A que vem com `warehouse_id` nulo é o **default do
    /// tenant**: ela governa todo depósito que não tenha política própria, e a
    /// específica vence a default no depósito dela.
    ///
    /// Os campos apurados (`average_daily_demand`, `demand_days_with_stock`,
    /// `demand_stddev`, `computed_at`) vêm nulos enquanto a varredura nunca tiver
    /// apurado aquele item. ⚠️ Nulo é "nunca apurei", e zero seria "não sai nada":
    /// as duas levam a decisões opostas.
    ///
    /// Rota: `GET /v1/stock/replenishment/policies`
    #[inline]
    pub fn list_replenishment_policies(&self) -> ops::ReplenishmentListReplenishmentPolicies {
        ops::ReplenishmentListReplenishmentPolicies(Call::json(
            &self.0,
            Method::GET,
            "/v1/stock/replenishment/policies",
            &[],
        ))
    }

    /// `GET /v1/stock/replenishment/suggestions` - a fila de reposição.
    ///
    /// ⚠️ **Derivada a cada leitura** de política × saldo × reserva × recebimento
    /// em aberto. Não existe tabela de sugestões: ela ficaria velha no instante
    /// seguinte a qualquer movimento.
    ///
    /// ⚠️ A sugestão **para no pedido de compra** (portão P15): aponta item,
    /// depósito, quantidade e o porquê, e não emite pedido nenhum.
    ///
    /// Rota: `GET /v1/stock/replenishment/suggestions`
    #[inline]
    pub fn list_replenishment_suggestions(&self) -> ops::ReplenishmentListReplenishmentSuggestions {
        ops::ReplenishmentListReplenishmentSuggestions(Call::json(
            &self.0,
            Method::GET,
            "/v1/stock/replenishment/suggestions",
            &[],
        ))
    }

    /// `PUT /v1/stock/replenishment/policies` - cria ou atualiza a política.
    ///
    /// ⚠️ Sem `warehouse_id` grava o **default do tenant**, que vale para todo
    /// depósito sem política própria.
    ///
    /// Rota: `PUT /v1/stock/replenishment/policies`
    #[inline]
    pub fn set_replenishment_policy(
        &self,
        body: &SetReplenishmentPolicyBody,
    ) -> Call<StockReplenishmentPolicyDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/stock/replenishment/policies",
            &[],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `stock.reservations`. Acesso: `fz.stock().reservations()`.
#[derive(Debug, Clone)]
pub struct Reservations(pub(crate) Ferrazio);

impl Reservations {
    /// `DELETE /v1/stock/reservations/{id}` - devolve o disponível.
    ///
    /// Devolve o disponível imediatamente, sem mexer no saldo, porque a reserva nunca
    /// tinha mexido.
    ///
    /// É o caminho para o carrinho abandonado e para o pedido cancelado antes do
    /// faturamento.
    ///
    /// - `id`: ID da reserva
    ///
    /// Rota: `DELETE /v1/stock/reservations/{id}`
    #[inline]
    pub fn cancel_reservation(
        &self,
        id: &str,
        body: &CancelBody,
    ) -> Call<StockReservationCancelDto> {
        let mut call = Call::json(
            &self.0,
            Method::DELETE,
            "/v1/stock/reservations/{id}",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/stock/reservations/{id}/confirm` - a reserva vira **baixa**.
    ///
    /// Devolve o **movimento**, não a reserva: o que interessa a quem confirmou é o
    /// fato gravado, com o CMV apurado das camadas consumidas. Consumir a reserva e
    /// gravar a saída acontecem na MESMA transação, e é isso que impede a promessa
    /// de sobreviver à venda que ela existia para garantir.
    ///
    /// - `id`: ID da reserva
    ///
    /// Rota: `POST /v1/stock/reservations/{id}/confirm`
    #[inline]
    pub fn confirm_reservation(
        &self,
        id: &str,
        body: &ConfirmReservationBody,
    ) -> ops::ReservationsConfirmReservation {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/reservations/{id}/confirm",
            &[&id],
        );
        call.set_json(body);
        ops::ReservationsConfirmReservation(call)
    }

    /// `GET /v1/stock/reservations` - quem está prendendo a mercadoria.
    ///
    /// ⚠️ O `status` devolvido é o **gravado**. Reserva vencida só vira `expired`
    /// quando a faxina passa, e o disponível já a ignora por leitura: a tela de
    /// "reservas vivas" confere `expires_at` junto do estado, senão mostra como
    /// presa mercadoria que já voltou a estar à venda.
    ///
    /// Rota: `GET /v1/stock/reservations`
    #[inline]
    pub fn list_reservations(&self) -> ops::ReservationsListReservations {
        ops::ReservationsListReservations(Call::json(
            &self.0,
            Method::GET,
            "/v1/stock/reservations",
            &[],
        ))
    }

    /// `POST /v1/stock/reservations` - segura o disponível por um prazo.
    ///
    /// Reserva prende o **disponível**, não o saldo: o item continua no depósito e
    /// continua valendo dinheiro no balanço, mas não pode ser vendido duas vezes. Por
    /// isso a reserva não gera movimento nenhum; quem gera é a confirmação.
    ///
    /// É idempotente pela origem: repetir com o mesmo par `(origin_type, origin_ref)`
    /// devolve a mesma reserva em vez de criar outra. Sem disponível suficiente,
    /// responde conflito. O prazo é obrigatório, para que reserva esquecida não prenda
    /// estoque para sempre.
    ///
    /// Rota: `POST /v1/stock/reservations`
    #[inline]
    pub fn reserve(&self, body: &ReserveBody) -> Call<StockReservationDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/stock/reservations", &[]);
        call.set_json(body);
        call
    }
}

/// Rotas de `stock.supplier_returns`. Acesso: `fz.stock().supplier_returns()`.
#[derive(Debug, Clone)]
pub struct SupplierReturns(pub(crate) Ferrazio);

impl SupplierReturns {
    /// `POST /v1/stock/supplier-returns/{id}/document` - vincula a NF-e emitida.
    ///
    /// ⚠️ Permissão **própria** (`stock.return.document`), pelo mesmo motivo da
    /// remessa: quem devolve mercadoria não é necessariamente quem declara que a
    /// nota fiscal daquela devolução existe.
    ///
    /// - `id`: Id da devolução
    ///
    /// Rota: `POST /v1/stock/supplier-returns/{id}/document`
    #[inline]
    pub fn attach_supplier_return_document(
        &self,
        id: &str,
        body: &AttachRemittanceDocumentBody,
    ) -> Call<StockSupplierReturnDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/supplier-returns/{id}/document",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/stock/supplier-returns/{id}/cancel` - cancela um rascunho.
    ///
    /// Efetivada não volta atrás: a mercadoria saiu, e desfazer o documento não a
    /// traz de volta.
    ///
    /// - `id`: Id da devolução
    ///
    /// Rota: `POST /v1/stock/supplier-returns/{id}/cancel`
    #[inline]
    pub fn cancel_supplier_return(
        &self,
        id: &str,
        body: &CancelSupplierReturnBody,
    ) -> Call<StockSupplierReturnDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/supplier-returns/{id}/cancel",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/stock/supplier-returns` - abre a devolução, em rascunho.
    ///
    /// Cada linha aponta uma linha do recebimento, e o serviço resolve a **camada
    /// de custo** que ela criou. Nada sai do estoque aqui: a mercadoria só se move
    /// na efetivação.
    ///
    /// Rota: `POST /v1/stock/supplier-returns`
    #[inline]
    pub fn create_supplier_return(
        &self,
        body: &CreateSupplierReturnBody,
    ) -> Call<StockSupplierReturnDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/stock/supplier-returns", &[]);
        call.set_json(body);
        call
    }

    /// `GET /v1/stock/supplier-returns/{id}` - o documento com as linhas.
    ///
    /// Cada linha aponta a linha do recebimento devolvida e a camada de custo de
    /// origem: é ela, e não a fila do PEPS, que define por quanto a mercadoria sai.
    ///
    /// - `id`: Id da devolução
    ///
    /// Rota: `GET /v1/stock/supplier-returns/{id}`
    #[inline]
    pub fn get_supplier_return(&self, id: &str) -> Call<StockSupplierReturnDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/stock/supplier-returns/{id}",
            &[&id],
        )
    }

    /// `POST /v1/stock/supplier-returns/{id}/issue-document` - pede a NF-e de
    /// devolução ao módulo fiscal.
    ///
    /// O estoque manda o que só ele sabe (quais itens da nota de compra voltam e
    /// quanto, na unidade do fornecedor); o fiscal compõe o resto da nota de compra
    /// guardada: CFOP, tributos proporcionais, referência à chave de origem. Nota
    /// autorizada fecha a obrigação sozinha (`fiscal_status = issued`).
    ///
    /// Só vale para recebimento que veio de uma NF-e importada: sem a nota de
    /// compra não há o que referenciar, e a nota é emitida no módulo fiscal e
    /// vinculada. Repetir o pedido com a tentativa aberta reenvia a mesma chave e
    /// nunca gera outra nota.
    ///
    /// ⚠️ Permissão `stock.return.document`, a mesma de vincular: as duas fecham a
    /// obrigação com uma nota que a SEFAZ autorizou, só muda quem a emite. Dispensar
    /// continua com a sua (`stock.return.waive`), porque ali ninguém confere nada.
    ///
    /// - `id`: Id da devolução
    ///
    /// Rota: `POST /v1/stock/supplier-returns/{id}/issue-document`
    #[inline]
    pub fn issue_supplier_return_document(
        &self,
        id: &str,
        body: &IssueSupplierReturnDocumentBody,
    ) -> Call<StockSupplierReturnDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/supplier-returns/{id}/issue-document",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `GET /v1/stock/supplier-returns/pending` - a fila do que ainda deve NF-e.
    ///
    /// Só devolução **efetivada** aparece: rascunho não deve nota, porque a
    /// mercadoria ainda não saiu, e cobrar documento dele encheria a fila de
    /// trabalho que ninguém pode fazer.
    ///
    /// Rota: `GET /v1/stock/supplier-returns/pending`
    #[inline]
    pub fn list_pending_supplier_returns(&self) -> ops::SupplierReturnsListPendingSupplierReturns {
        ops::SupplierReturnsListPendingSupplierReturns(Call::json(
            &self.0,
            Method::GET,
            "/v1/stock/supplier-returns/pending",
            &[],
        ))
    }

    /// `GET /v1/stock/supplier-returns` - as devoluções da organização.
    ///
    /// Rascunhos e efetivadas, com o recorte por recebimento e por estado. A
    /// obrigação fiscal de cada documento vem no cabeçalho: quem precisa da fila de
    /// notas pendentes usa `/v1/stock/supplier-returns/pending`.
    ///
    /// Rota: `GET /v1/stock/supplier-returns`
    #[inline]
    pub fn list_supplier_returns(&self) -> ops::SupplierReturnsListSupplierReturns {
        ops::SupplierReturnsListSupplierReturns(Call::json(
            &self.0,
            Method::GET,
            "/v1/stock/supplier-returns",
            &[],
        ))
    }

    /// `POST /v1/stock/supplier-returns/{id}/post` - efetiva: a mercadoria sai.
    ///
    /// ⚠️ Permissão **própria** (`stock.return.post`), separada de criar: montar o
    /// rascunho não move nada, e efetivar tira mercadoria da prateleira por um
    /// caminho que não volta atrás.
    ///
    /// - `id`: Id da devolução
    ///
    /// Rota: `POST /v1/stock/supplier-returns/{id}/post`
    #[inline]
    pub fn post_supplier_return(
        &self,
        id: &str,
        body: &PostSupplierReturnBody,
    ) -> Call<StockSupplierReturnDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/supplier-returns/{id}/post",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/stock/supplier-returns/{id}/refresh-document` - consulta de novo
    /// a tentativa aberta.
    ///
    /// Nota em processamento ou fiscal que não respondeu deixam a tentativa em
    /// `requested`; esta chamada pergunta ao fiscal outra vez e aplica o desfecho.
    /// Sem tentativa aberta, devolve o documento como está.
    ///
    /// - `id`: Id da devolução
    ///
    /// Rota: `POST /v1/stock/supplier-returns/{id}/refresh-document`
    #[inline]
    pub fn refresh_supplier_return_document(&self, id: &str) -> Call<StockSupplierReturnDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/supplier-returns/{id}/refresh-document",
            &[&id],
        )
    }

    /// `POST /v1/stock/supplier-returns/{id}/waive` - dispensa o documento.
    ///
    /// ⚠️ Permissão **própria** (`stock.return.waive`) e diferente da de vincular:
    /// uma declara que a nota existe e é conferível contra a SEFAZ, a outra declara
    /// que ela não é necessária, e ninguém confere.
    ///
    /// - `id`: Id da devolução
    ///
    /// Rota: `POST /v1/stock/supplier-returns/{id}/waive`
    #[inline]
    pub fn waive_supplier_return_document(
        &self,
        id: &str,
        body: &WaiveRemittanceBody,
    ) -> Call<StockSupplierReturnDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/supplier-returns/{id}/waive",
            &[&id],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `stock.transfer_orders`. Acesso: `fz.stock().transfer_orders()`.
#[derive(Debug, Clone)]
pub struct TransferOrders(pub(crate) Ferrazio);

impl TransferOrders {
    /// `POST /v1/stock/transfer-orders/{id}/document`: vincula a NF-e de remessa
    /// à ordem inteira.
    ///
    /// O documento é conferido no `fiscal`: só nota **autorizada** fecha a
    /// obrigação, como no vínculo por perna da fila de remessas.
    ///
    /// - `id`: Id da ordem
    ///
    /// Rota: `POST /v1/stock/transfer-orders/{id}/document`
    #[inline]
    pub fn attach_transfer_order_document(
        &self,
        id: &str,
        body: &AttachRemittanceDocumentBody,
    ) -> Call<StockTransferOrderDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/transfer-orders/{id}/document",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/stock/transfer-orders/{id}/cancel`: cancela o rascunho.
    ///
    /// Despachada não se cancela: a mercadoria já saiu, e desfazê-la é uma ordem
    /// nova no sentido contrário.
    ///
    /// - `id`: Id da ordem
    ///
    /// Rota: `POST /v1/stock/transfer-orders/{id}/cancel`
    #[inline]
    pub fn cancel_transfer_order(
        &self,
        id: &str,
        body: &CancelTransferOrderBody,
    ) -> Call<StockTransferOrderDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/transfer-orders/{id}/cancel",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/stock/transfer-orders/cross-organization`: a ordem **entre
    /// empresas do grupo**.
    ///
    /// Mesmo corpo da rota acima, e outra operação: no despacho o ativo troca de
    /// balanço, as pernas nascem com lançamento pendente contra a conta interco e a
    /// perna de saída deve NF-e. Exige `stock.transfer-cross-org`.
    ///
    /// Rota: `POST /v1/stock/transfer-orders/cross-organization`
    #[inline]
    pub fn create_cross_org_transfer_order(
        &self,
        body: &CreateTransferOrderBody,
    ) -> ops::TransferOrdersCreateCrossOrgTransferOrder {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/transfer-orders/cross-organization",
            &[],
        );
        call.set_json(body);
        ops::TransferOrdersCreateCrossOrgTransferOrder(call)
    }

    /// `POST /v1/stock/transfer-orders`: monta a ordem, em rascunho, entre
    /// depósitos da mesma organização.
    ///
    /// Nada se move aqui: a mercadoria só sai no despacho.
    ///
    /// Rota: `POST /v1/stock/transfer-orders`
    #[inline]
    pub fn create_transfer_order(
        &self,
        body: &CreateTransferOrderBody,
    ) -> ops::TransferOrdersCreateTransferOrder {
        let mut call = Call::json(&self.0, Method::POST, "/v1/stock/transfer-orders", &[]);
        call.set_json(body);
        ops::TransferOrdersCreateTransferOrder(call)
    }

    /// `POST /v1/stock/transfer-orders/{id}/dispatch`: despacha: tudo sai da
    /// origem para o trânsito da organização que recebe, ou nada.
    ///
    /// Repetir numa ordem já despachada devolve a ordem sem mover nada.
    ///
    /// - `id`: Id da ordem
    ///
    /// Rota: `POST /v1/stock/transfer-orders/{id}/dispatch`
    #[inline]
    pub fn dispatch_transfer_order(&self, id: &str) -> Call<StockTransferOrderDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/transfer-orders/{id}/dispatch",
            &[&id],
        )
    }

    /// `GET /v1/stock/remittance-config`: série e ambiente da nota de remessa
    /// da organização.
    ///
    /// Sem configuração a resposta vem com `configured = false` e a emissão da
    /// nota de transferência é recusada: não existe padrão, porque homologação
    /// num tenant de produção geraria nota sem valor fiscal.
    ///
    /// Rota: `GET /v1/stock/remittance-config`
    #[inline]
    pub fn get_remittance_config(&self) -> Call<StockRemittanceConfigDto> {
        Call::json(&self.0, Method::GET, "/v1/stock/remittance-config", &[])
    }

    /// `GET /v1/stock/transfer-orders/{id}`: a ordem com as linhas e os
    /// recebimentos.
    ///
    /// Para a empresa que remete vem também a lista de tentativas de emissão da
    /// nota de transferência, com o motivo das que falharam.
    ///
    /// - `id`: Id da ordem
    ///
    /// Rota: `GET /v1/stock/transfer-orders/{id}`
    #[inline]
    pub fn get_transfer_order(&self, id: &str) -> Call<StockTransferOrderDetailDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/stock/transfer-orders/{id}",
            &[&id],
        )
    }

    /// `POST /v1/stock/transfer-orders/{id}/issue-document`: pede ao fiscal a
    /// NF-e de transferência da ordem.
    ///
    /// A tentativa é gravada antes da chamada, com chave determinística: repetir o
    /// clique com a tentativa aberta reenvia a mesma chave e não gera outra nota.
    /// Autorizada, a nota se vincula a todas as pernas de saída do despacho.
    ///
    /// - `id`: Id da ordem
    ///
    /// Rota: `POST /v1/stock/transfer-orders/{id}/issue-document`
    #[inline]
    pub fn issue_transfer_order_document(&self, id: &str) -> Call<StockTransferOrderDetailDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/transfer-orders/{id}/issue-document",
            &[&id],
        )
    }

    /// `GET /v1/stock/transfer-orders`: as ordens que a organização remete e as
    /// que ela recebe, as mais novas primeiro.
    ///
    /// Paginada por cursor. A ordem interempresa aparece para as duas empresas:
    /// quem remete e quem recebe.
    ///
    /// Rota: `GET /v1/stock/transfer-orders`
    #[inline]
    pub fn list_transfer_orders(&self) -> ops::TransferOrdersListTransferOrders {
        ops::TransferOrdersListTransferOrders(Call::json(
            &self.0,
            Method::GET,
            "/v1/stock/transfer-orders",
            &[],
        ))
    }

    /// `PUT /v1/stock/remittance-config`: grava a série e o ambiente.
    ///
    /// Cria ou troca a configuração da organização do contexto. A série vai de 0
    /// a 999; o CFOP, quando informado, vale para todas as linhas da remessa e
    /// substitui a regra automática do fiscal.
    ///
    /// Rota: `PUT /v1/stock/remittance-config`
    #[inline]
    pub fn put_remittance_config(
        &self,
        body: &RemittanceConfigBody,
    ) -> Call<StockRemittanceConfigDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/stock/remittance-config", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/stock/transfer-orders/{id}/receive`: recebe o que chegou, do
    /// trânsito para o destino. Sem linhas, recebe tudo o que falta.
    ///
    /// Só a organização que recebe. O que não chegou segue no trânsito, e a ordem
    /// fica `partially_received`.
    ///
    /// - `id`: Id da ordem
    ///
    /// Rota: `POST /v1/stock/transfer-orders/{id}/receive`
    #[inline]
    pub fn receive_transfer_order(
        &self,
        id: &str,
        body: &ReceiveTransferOrderBody,
    ) -> ops::TransferOrdersReceiveTransferOrder {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/transfer-orders/{id}/receive",
            &[&id],
        );
        call.set_json(body);
        ops::TransferOrdersReceiveTransferOrder(call)
    }

    /// `POST /v1/stock/transfer-orders/{id}/refresh-document`: consulta a
    /// tentativa aberta no fiscal.
    ///
    /// Com documento já devolvido, consulta o estado dele; sem, reenvia o pedido
    /// com a mesma chave de idempotência. Autorizada, a nota se vincula a todas as
    /// pernas de saída; sem tentativa aberta, devolve a ordem como está.
    ///
    /// - `id`: Id da ordem
    ///
    /// Rota: `POST /v1/stock/transfer-orders/{id}/refresh-document`
    #[inline]
    pub fn refresh_transfer_order_document(&self, id: &str) -> Call<StockTransferOrderDetailDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/transfer-orders/{id}/refresh-document",
            &[&id],
        )
    }

    /// `POST /v1/stock/transfer-orders/{id}/waive`: dispensa a nota da ordem
    /// inteira, com motivo.
    ///
    /// Todas as pernas de saída do despacho que deviam nota passam a dispensadas,
    /// numa escrita só. O motivo é obrigatório e fica na trilha.
    ///
    /// - `id`: Id da ordem
    ///
    /// Rota: `POST /v1/stock/transfer-orders/{id}/waive`
    #[inline]
    pub fn waive_transfer_order_document(
        &self,
        id: &str,
        body: &WaiveRemittanceBody,
    ) -> Call<StockTransferOrderDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/transfer-orders/{id}/waive",
            &[&id],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `stock.transfers`. Acesso: `fz.stock().transfers()`.
#[derive(Debug, Clone)]
pub struct Transfers(pub(crate) Ferrazio);

impl Transfers {
    /// `POST /v1/stock/transfers` - as **duas pernas** num commit só,
    /// **dentro da mesma organização**.
    ///
    /// Não gera resultado: o custo que sai da origem é exatamente o que entra no
    /// destino. A resposta devolve os dois movimentos porque os dois existem - o
    /// front precisa deles para mostrar origem e destino na mesma linha do extrato.
    ///
    /// Destino em outra organização é **recusado** aqui - use a rota
    /// `/cross-organization`, que exige permissão própria.
    ///
    /// Rota: `POST /v1/stock/transfers`
    #[inline]
    pub fn transfer(&self, body: &TransferBody) -> ops::TransfersTransfer {
        let mut call = Call::json(&self.0, Method::POST, "/v1/stock/transfers", &[]);
        call.set_json(body);
        ops::TransfersTransfer(call)
    }

    /// `POST /v1/stock/transfers/cross-organization` - remessa **entre empresas do
    /// grupo**.
    ///
    /// ⚠️ **Não é a mesma operação da rota acima**, apesar do corpo idêntico.
    /// `organization` é pessoa jurídica com CNPJ próprio: o ativo troca
    /// de balanço e a operação exige NF-e de transferência. O custo é preservado -
    /// o grupo move o próprio estoque, e inventar margem criaria lucro que não
    /// existe.
    ///
    /// As duas pernas compartilham `transfer_pair_id` com `organization_id`
    /// diferentes e nascem com lançamento contábil pendente contra a conta interco. A perna de saída nasce `fiscal_status = pending`: a NF-e de
    /// transferência é emitida no `fiscal` e fechada na fila de remessas por
    /// vínculo ou dispensa.
    ///
    /// Exige `stock.transfer-cross-org`, permissão separada de `stock.create`.
    ///
    /// Rota: `POST /v1/stock/transfers/cross-organization`
    #[inline]
    pub fn transfer_cross_organization(
        &self,
        body: &TransferBody,
    ) -> ops::TransfersTransferCrossOrganization {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/transfers/cross-organization",
            &[],
        );
        call.set_json(body);
        ops::TransfersTransferCrossOrganization(call)
    }
}

/// Rotas de `stock.transformations`. Acesso: `fz.stock().transformations()`.
#[derive(Debug, Clone)]
pub struct Transformations(pub(crate) Ferrazio);

impl Transformations {
    /// `POST /v1/stock/transformations/{id}/cancel` - cancela um rascunho.
    ///
    /// Efetivada não se cancela: a mercadoria mudou de forma, e desfazer o
    /// documento não a desfaz. Quem precisa desfazer usa `/reverse`, que é fato
    /// novo, com data e motivo próprios.
    ///
    /// - `id`: Id da transformação
    ///
    /// Rota: `POST /v1/stock/transformations/{id}/cancel`
    #[inline]
    pub fn cancel_transformation(
        &self,
        id: &str,
        body: &TransformationReasonBody,
    ) -> Call<StockTransformationDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/transformations/{id}/cancel",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/stock/transformations` - abre a ordem, em rascunho.
    ///
    /// Nada se move aqui: a matéria-prima só é consumida na efetivação, e é lá que
    /// o custo é apurado sob trava.
    ///
    /// Rota: `POST /v1/stock/transformations`
    #[inline]
    pub fn create_transformation(
        &self,
        body: &CreateTransformationBody,
    ) -> Call<StockTransformationDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/stock/transformations", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/stock/transformations/from-bom` - monta a ordem pela ficha técnica.
    ///
    /// A ficha é lida **uma vez**, aqui, e nunca mais: ela é cadastro e muda, a
    /// ordem é fato e não muda.
    ///
    /// Rota: `POST /v1/stock/transformations/from-bom`
    #[inline]
    pub fn create_transformation_from_bom(
        &self,
        body: &CreateTransformationFromBomBody,
    ) -> Call<StockTransformationDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/transformations/from-bom",
            &[],
        );
        call.set_json(body);
        call
    }

    /// `GET /v1/stock/transformations/{id}` - a ordem com as linhas.
    ///
    /// Num rascunho o custo de cada linha vem nulo: a matéria-prima ainda está na
    /// prateleira, e o custo só é apurado na efetivação, sob trava.
    ///
    /// - `id`: Id da transformação
    ///
    /// Rota: `GET /v1/stock/transformations/{id}`
    #[inline]
    pub fn get_transformation(&self, id: &str) -> Call<StockTransformationDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/stock/transformations/{id}",
            &[&id],
        )
    }

    /// `GET /v1/stock/transformations` - as ordens da organização.
    ///
    /// Rascunhos, efetivadas e canceladas, com recorte por depósito, por estado e
    /// por SKU citado em qualquer um dos dois lados.
    ///
    /// Rota: `GET /v1/stock/transformations`
    #[inline]
    pub fn list_transformations(&self) -> ops::TransformationsListTransformations {
        ops::TransformationsListTransformations(Call::json(
            &self.0,
            Method::GET,
            "/v1/stock/transformations",
            &[],
        ))
    }

    /// `POST /v1/stock/transformations/{id}/post` - efetiva.
    ///
    /// ⚠️ Permissão **própria** (`stock.transformation.post`), separada de criar:
    /// montar a ordem não move nada, e efetivar consome matéria-prima por um
    /// caminho que só o estorno desfaz.
    ///
    /// - `id`: Id da transformação
    ///
    /// Rota: `POST /v1/stock/transformations/{id}/post`
    #[inline]
    pub fn post_transformation(
        &self,
        id: &str,
        body: &PostTransformationBody,
    ) -> Call<StockTransformationDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/transformations/{id}/post",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/stock/transformations/{id}/reverse` - estorna uma efetivada.
    ///
    /// Estorna o **documento**, nunca uma perna: desfazer perna a perna devolveria
    /// a matéria-prima sem retirar o produto, e o estoque ficaria com as duas
    /// coisas ao mesmo tempo.
    ///
    /// ⚠️ Recusado quando parte do que a ordem produziu **já saiu do depósito**:
    /// desfazer aí retiraria do estoque mercadoria que já foi vendida.
    ///
    /// - `id`: Id da transformação
    ///
    /// Rota: `POST /v1/stock/transformations/{id}/reverse`
    #[inline]
    pub fn reverse_transformation(
        &self,
        id: &str,
        body: &TransformationReasonBody,
    ) -> Call<StockTransformationDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/stock/transformations/{id}/reverse",
            &[&id],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `stock.warehouses`. Acesso: `fz.stock().warehouses()`.
#[derive(Debug, Clone)]
pub struct Warehouses(pub(crate) Ferrazio);

impl Warehouses {
    /// `POST /v1/stock/warehouses`.
    ///
    /// Depósito pertence à **organização**, não ao tenant: uma empresa do grupo não
    /// enxerga o depósito da irmã, e acesso a outra organização é vínculo do membro,
    /// nunca parentesco na árvore. Matriz não vê filial por ser matriz.
    ///
    /// Cada organização tem o seu depósito Principal e pode ter quantos outros
    /// precisar.
    ///
    /// Rota: `POST /v1/stock/warehouses`
    #[inline]
    pub fn create_warehouse(&self, body: &CreateWarehouseBody) -> Call<StockWarehouseDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/stock/warehouses", &[]);
        call.set_json(body);
        call
    }

    /// `GET /v1/stock/warehouses` - cria o Principal se o tenant ainda não tem um.
    ///
    /// Lista os depósitos visíveis na organização da sessão. Se a organização ainda
    /// não tem nenhum, o Principal é criado aqui, para que nunca exista organização
    /// sem lugar onde guardar saldo.
    ///
    /// A listagem é paginada por cursor opaco.
    ///
    /// Rota: `GET /v1/stock/warehouses`
    #[inline]
    pub fn list_warehouses(&self) -> ops::WarehousesListWarehouses {
        ops::WarehousesListWarehouses(Call::json(
            &self.0,
            Method::GET,
            "/v1/stock/warehouses",
            &[],
        ))
    }

    /// `PATCH /v1/stock/warehouses/{id}` - renomeia, aposenta e aponta o centro de
    /// custo.
    ///
    /// ⚠️ **Reapontar o centro de custo não mexe em nada já lançado.** O razão usa a
    /// cópia congelada no movimento, então a mudança alcança só os PRÓXIMOS. É o
    /// comportamento certo: a alternativa reescreveria o custo de meses fechados por
    /// causa de uma edição de cadastro.
    ///
    /// ⚠️ **Aposentar não apaga saldo.** O depósito sai das listas de destino e
    /// continua respondendo por tudo que já passou por ele. Esconder a mercadoria
    /// que está lá dentro seria perder estoque na tela.
    ///
    /// O `code` não é alterável.
    ///
    /// - `id`: ID do depósito (Snowflake)
    ///
    /// Rota: `PATCH /v1/stock/warehouses/{id}`
    #[inline]
    pub fn update_warehouse(
        &self,
        id: &str,
        body: &UpdateWarehouseBody,
    ) -> Call<StockWarehouseDto> {
        let mut call = Call::json(&self.0, Method::PATCH, "/v1/stock/warehouses/{id}", &[&id]);
        call.set_json(body);
        call
    }
}
