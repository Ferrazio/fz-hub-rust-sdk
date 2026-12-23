//! Rotas do módulo `marketplace`.
// Gerado por scripts/generate.ts. Não edite.

use super::ops;
use super::{
    AnswerMarketplaceFoodDisputeBody, CancelMarketplaceOrderBody, CancelMarketplaceProjectionBody,
    CompleteMarketplaceAuthorizationBody, ConfirmMarketplaceShipmentBody, CopyListingPhotosBody,
    CopyListingPhotosResultDto, CreateAndLinkVariantBody, CreateAndLinkVariantResultDto,
    CreateMarketplaceAccountBody, FoodMenuDto, FoodMenuSectionBody, FoodMenuSectionDto,
    FoodMenuSectionItemsBody, FoodMenuStateDto, LinkMarketplaceFoodStoreBody,
    LinkMarketplaceVariantBody, MarketplaceAccountDto, MarketplaceAccountPolicyDto,
    MarketplaceCategoryAttributesDto, MarketplaceCategoryPredictionsDto,
    MarketplaceFoodCancellationReasonsDto, MarketplaceFoodDisputeDto, MarketplaceFoodDisputesDto,
    MarketplaceFoodFinanceSyncDto, MarketplaceFoodPayoutOperationsDto, MarketplaceFoodStoreDto,
    MarketplaceFoodStorePauseDto, MarketplaceListingDto, MarketplaceListingVariantDto,
    MarketplaceOrderDto, MarketplaceOrderFinancialsDto, MarketplaceOrderInvoicesDto,
    MarketplaceProvidersDto, MarketplacePublishDraftBody, MarketplacePublishDraftDto,
    MarketplaceSellableDto, MarketplaceSettlementDto, MarketplaceSettlementResidueDto,
    MarketplaceShipmentsDto, MarketplaceSyncOperationDto, MarketplaceVariantPolicyDeletedDto,
    MarketplaceVariantPolicyDto, PauseMarketplaceFoodStoreBody, PredictMarketplaceCategoryBody,
    ResolveMarketplaceOrderLineBody, SendMarketplaceFoodCommandBody,
    SetMarketplaceFoodStoreConfirmMethodBody, SetMarketplaceFoodStoreHoursBody,
    SetMarketplaceFoodStorePresenceBody, SetMarketplaceVariantPolicyBody, SheetImportBody,
    SheetImportReportDto, UpdateMarketplaceAccountPolicyBody, UpdateMarketplaceListingBody,
};
use crate::{Call, Ferrazio};
use reqwest::Method;

/// Rotas de `marketplace`. Acesso: `fz.marketplace()`.
#[derive(Debug, Clone)]
pub struct Marketplace(pub(crate) Ferrazio);

impl Marketplace {
    /// Rotas de `marketplace.food_menu`.
    pub fn food_menu(&self) -> FoodMenu {
        FoodMenu(self.0.clone())
    }

    /// Responde a disputa do cliente: aceitar, recusar com motivo ou oferecer uma
    /// das alternativas.
    ///
    /// ⚠️ A resposta é gravada antes de ir ao provider, e só a disputa aberta,
    /// sem outra resposta em voo e dentro do prazo, aceita uma. Sem resposta, o
    /// provider aplica `timeout_action` no fim do prazo.
    ///
    /// - `id`: Id do pedido
    /// - `dispute_id`: Id da disputa
    ///
    /// Rota: `POST /v1/marketplace/orders/{id}/food/disputes/{dispute_id}/answer`
    #[inline]
    pub fn answer_food_dispute(
        &self,
        id: &str,
        dispute_id: &str,
        body: &AnswerMarketplaceFoodDisputeBody,
    ) -> Call<MarketplaceFoodDisputeDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/marketplace/orders/{id}/food/disputes/{dispute_id}/answer",
            &[&id, &dispute_id],
        );
        call.set_json(body);
        call
    }

    /// Tenta anexar ao provider as notas autorizadas do pedido, agora.
    ///
    /// Nota ainda não autorizada continua `pending`; provider sem anexo de nota
    /// responde `unsupported` na linha, e não erro. Com `delivered_manually` a
    /// nota entregue pelo painel do canal passa a `attached`.
    ///
    /// - `id`: Id do pedido
    ///
    /// Rota: `POST /v1/marketplace/orders/{id}/invoices/attach`
    #[inline]
    pub fn attach_order_invoice(&self, id: &str) -> ops::AttachOrderInvoice {
        ops::AttachOrderInvoice(Call::json(
            &self.0,
            Method::POST,
            "/v1/marketplace/orders/{id}/invoices/attach",
            &[&id],
        ))
    }

    /// Callback público do provider. **Sem sessão.**
    ///
    /// Quem prova a conta é o `state` de uso único. Ao app vai só `status` e
    /// `account_id` ou `code` do erro: nunca o `code` do provider, token ou `state`.
    ///
    /// Rota: `GET /v1/marketplace/authorize/callback` (pública)
    #[inline]
    pub fn authorization_callback(&self) -> ops::AuthorizationCallback {
        ops::AuthorizationCallback(
            Call::raw(
                &self.0,
                Method::GET,
                "/v1/marketplace/authorize/callback",
                &[],
            )
            .public(),
        )
    }

    /// Pede ao canal o cancelamento do pedido de varejo pelo vendedor.
    ///
    /// ⚠️ O `200` é o canal aceitando o pedido, não o pedido cancelado: o
    /// protocolo vai ao histórico e o status muda na leitura seguinte. A venda e
    /// a reserva saem pelo caminho de sempre do pedido cancelado.
    ///
    /// - `id`: Id do pedido
    ///
    /// Rota: `POST /v1/marketplace/orders/{id}/cancel`
    #[inline]
    pub fn cancel_order_at_provider(
        &self,
        id: &str,
        body: &CancelMarketplaceOrderBody,
    ) -> Call<MarketplaceOrderDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/marketplace/orders/{id}/cancel",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Desfaz a projeção e marca o pedido como `skipped`.
    ///
    /// ⚠️ Venda com nota autorizada não cancela por aqui: cancele a nota no
    /// fiscal antes.
    ///
    /// - `id`: Id do pedido
    ///
    /// Rota: `POST /v1/marketplace/orders/{id}/project/cancel`
    #[inline]
    pub fn cancel_order_projection(
        &self,
        id: &str,
        body: &CancelMarketplaceProjectionBody,
    ) -> Call<MarketplaceOrderDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/marketplace/orders/{id}/project/cancel",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Termina a autorização com o `code` que o provider devolveu.
    ///
    /// ⚠️ O `state` inválido, vencido ou de outra conta responde com **a mesma**
    /// mensagem: distinguir os três diria a quem tenta se um `state` alheio existe.
    ///
    /// - `id`: Id da conta
    ///
    /// Rota: `POST /v1/marketplace/accounts/{id}/authorize/complete`
    #[inline]
    pub fn complete_authorization(
        &self,
        id: &str,
        body: &CompleteMarketplaceAuthorizationBody,
    ) -> Call<MarketplaceAccountDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/marketplace/accounts/{id}/authorize/complete",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Confirma o dinheiro recebido do entregador do provider.
    ///
    /// No pedido pago em espécie e entregue pelo entregador da 99Food, a loja
    /// confirma que recebeu o dinheiro dele (o `payConfirm`): sem isso o
    /// entregador não vê o endereço do cliente. Repetir reconfirma, sem erro.
    ///
    /// - `id`: Id do pedido
    ///
    /// Rota: `POST /v1/marketplace/orders/{id}/food/cash-received`
    #[inline]
    pub fn confirm_food_cash(&self, id: &str) -> Call<MarketplaceOrderDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/marketplace/orders/{id}/food/cash-received",
            &[&id],
        )
    }

    /// Confirma ao canal que o pedido de varejo saiu, com transportadora e
    /// rastreio.
    ///
    /// O histórico do pedido ganha a intenção antes da chamada e o desfecho
    /// depois. O status muda quando o pedido é relido do canal.
    ///
    /// - `id`: Id do pedido
    ///
    /// Rota: `POST /v1/marketplace/orders/{id}/shipment/confirm`
    #[inline]
    pub fn confirm_order_shipment(
        &self,
        id: &str,
        body: &ConfirmMarketplaceShipmentBody,
    ) -> Call<MarketplaceOrderDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/marketplace/orders/{id}/shipment/confirm",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Copia as fotos do anúncio para o produto do catálogo.
    ///
    /// Baixa ao cofre a foto que ainda não foi baixada e anexa ao produto a que
    /// ele ainda não tem, na ordem do anúncio. A foto já anexada não se repete,
    /// então chamar de novo só completa o que ficou `pending`.
    ///
    /// - `id`: Id do anuncio
    ///
    /// Rota: `POST /v1/marketplace/listings/{id}/photos/copy`
    #[inline]
    pub fn copy_listing_photos(
        &self,
        id: &str,
        body: &CopyListingPhotosBody,
    ) -> Call<CopyListingPhotosResultDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/marketplace/listings/{id}/photos/copy",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Cadastra uma conta.
    ///
    /// Ela nasce `pending`: cadastrada e **sem credencial**. Quem a autoriza é a
    /// pessoa no navegador, em `/authorize`; nenhum token entra por este corpo.
    ///
    /// Rota: `POST /v1/marketplace/accounts`
    #[inline]
    pub fn create_account(&self, body: &CreateMarketplaceAccountBody) -> ops::CreateAccount {
        let mut call = Call::json(&self.0, Method::POST, "/v1/marketplace/accounts", &[]);
        call.set_json(body);
        ops::CreateAccount(call)
    }

    /// Cadastra no catálogo o produto simples da variação e vincula, numa
    /// operação só.
    ///
    /// Se o vínculo falha, o produto criado é arquivado e o erro do vínculo
    /// volta: o catálogo não fica com produto sem dono. A mesma chave tenta de
    /// novo depois da falha.
    ///
    /// - `id`: Id do anuncio
    /// - `variant_id`: Id da variacao do anuncio
    ///
    /// Rota: `POST /v1/marketplace/listings/{id}/variants/{variant_id}/create-and-link`
    #[inline]
    pub fn create_and_link_variant(
        &self,
        id: &str,
        variant_id: &str,
        body: &CreateAndLinkVariantBody,
        idempotency_key: &str,
    ) -> Call<CreateAndLinkVariantResultDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/marketplace/listings/{id}/variants/{variant_id}/create-and-link",
            &[&id, &variant_id],
        );
        call.set_json(body);
        call.set_header("idempotency-key", idempotency_key);
        call
    }

    /// Cria um rascunho de anúncio a partir de uma variante do catálogo.
    ///
    /// Nada vai ao provider aqui. O rascunho é editável até `/queue`.
    ///
    /// - `id`: Id da conta
    ///
    /// Rota: `POST /v1/marketplace/accounts/{id}/drafts`
    #[inline]
    pub fn create_draft(&self, id: &str, body: &MarketplacePublishDraftBody) -> ops::CreateDraft {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/marketplace/accounts/{id}/drafts",
            &[&id],
        );
        call.set_json(body);
        ops::CreateDraft(call)
    }

    /// Apaga a folga própria de uma variante.
    ///
    /// A variante volta a usar a folga da política da conta, e o vendável dela é
    /// recalculado. Apagar o que não existe devolve `deleted = false`, sem erro.
    ///
    /// - `id`: Id da conta
    /// - `catalog_variant_id`: Variante do catalogo
    ///
    /// Rota: `DELETE /v1/marketplace/accounts/{id}/variant-policies/{catalog_variant_id}`
    #[inline]
    pub fn delete_variant_policy(
        &self,
        id: &str,
        catalog_variant_id: &str,
    ) -> Call<MarketplaceVariantPolicyDeletedDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/marketplace/accounts/{id}/variant-policies/{catalog_variant_id}",
            &[&id, &catalog_variant_id],
        )
    }

    /// Desconecta a conta e apaga a credencial.
    ///
    /// A linha fica, com o histórico e os anúncios: ela é o registro de que aquela
    /// loja um dia foi nossa. Reconectar a mesma loja é uma conta **nova**.
    ///
    /// - `id`: Id da conta
    ///
    /// Rota: `DELETE /v1/marketplace/accounts/{id}`
    #[inline]
    pub fn disconnect_account(&self, id: &str) -> ops::DisconnectAccount {
        ops::DisconnectAccount(Call::json(
            &self.0,
            Method::DELETE,
            "/v1/marketplace/accounts/{id}",
            &[&id],
        ))
    }

    /// Encerra a pausa antes do fim.
    ///
    /// A pausa que o provider já não tem conta como encerrada.
    ///
    /// - `id`: Id da conta
    /// - `pause_id`: Id da pausa
    ///
    /// Rota: `POST /v1/marketplace/accounts/{id}/store/pauses/{pause_id}/end`
    #[inline]
    pub fn end_food_store_pause(
        &self,
        id: &str,
        pause_id: &str,
    ) -> Call<MarketplaceFoodStorePauseDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/marketplace/accounts/{id}/store/pauses/{pause_id}/end",
            &[&id, &pause_id],
        )
    }

    /// Uma conta pelo id.
    ///
    /// Conta de outro tenant responde **404**, nunca 403: distinguir os dois
    /// confirmaria a existência de uma loja alheia.
    ///
    /// - `id`: Id da conta
    ///
    /// Rota: `GET /v1/marketplace/accounts/{id}`
    #[inline]
    pub fn get_account(&self, id: &str) -> Call<MarketplaceAccountDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/marketplace/accounts/{id}",
            &[&id],
        )
    }

    /// Um rascunho de anúncio.
    ///
    /// Depois de `published`, `listing_id` aponta o anúncio espelhado.
    ///
    /// - `id`: Id do rascunho
    ///
    /// Rota: `GET /v1/marketplace/drafts/{id}`
    #[inline]
    pub fn get_draft(&self, id: &str) -> Call<MarketplacePublishDraftDto> {
        Call::json(&self.0, Method::GET, "/v1/marketplace/drafts/{id}", &[&id])
    }

    /// As operações de baixa dos pedidos que uma transferência paga.
    ///
    /// É o atalho da conciliação do crédito da semana no extrato: a lista vai em
    /// `financial_operation_ids` de `POST /v1/pay/reconciliations`, e o `pay`
    /// acha o crédito de cada baixa. `pending_count` e `debit_count` explicam a
    /// soma que não fecha. Não chama o provider nem o `pay`.
    ///
    /// - `id`: Id da conta
    /// - `payout_id`: Id da transferencia
    ///
    /// Rota: `GET /v1/marketplace/accounts/{id}/payouts/{payout_id}/operations`
    #[inline]
    pub fn get_food_payout_operations(
        &self,
        id: &str,
        payout_id: &str,
    ) -> Call<MarketplaceFoodPayoutOperationsDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/marketplace/accounts/{id}/payouts/{payout_id}/operations",
            &[&id, &payout_id],
        )
    }

    /// A loja de delivery da conta.
    ///
    /// Não chama o provider: mostra o último status lido (o worker relê a cada
    /// cinco minutos; `POST /store/refresh` relê agora).
    ///
    /// - `id`: Id da conta
    ///
    /// Rota: `GET /v1/marketplace/accounts/{id}/store`
    #[inline]
    pub fn get_food_store(&self, id: &str) -> Call<MarketplaceFoodStoreDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/marketplace/accounts/{id}/store",
            &[&id],
        )
    }

    /// Um anúncio pelo id.
    ///
    /// Devolve o anúncio com todas as variações e, em cada uma, o vínculo com a
    /// variante do catálogo (origem e confiança) quando existe. É a leitura que a
    /// tela de vínculo usa; a fila "sem SKU" é a listagem com `unlinked_only`.
    ///
    /// - `id`: Id do anuncio
    ///
    /// Rota: `GET /v1/marketplace/listings/{id}`
    #[inline]
    pub fn get_listing(&self, id: &str) -> Call<MarketplaceListingDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/marketplace/listings/{id}",
            &[&id],
        )
    }

    /// Um pedido com as linhas, o comprador e o estado da projeção.
    ///
    /// `sale_id` aponta a venda em `/v1/sales/{id}` quando projetado; a linha
    /// traz a `reservation_id` do `stock` e a `catalog_variant_id` resolvida.
    ///
    /// - `id`: Id do pedido
    ///
    /// Rota: `GET /v1/marketplace/orders/{id}`
    #[inline]
    pub fn get_order(&self, id: &str) -> Call<MarketplaceOrderDto> {
        Call::json(&self.0, Method::GET, "/v1/marketplace/orders/{id}", &[&id])
    }

    /// O dinheiro do pedido: bruto, tarifas, líquido e devoluções.
    ///
    /// Antes do repasse as tarifas são as **esperadas** (a comissão que o
    /// provider anuncia no pedido); o repasse real as substitui.
    ///
    /// - `id`: Id do pedido
    ///
    /// Rota: `GET /v1/marketplace/orders/{id}/financials`
    #[inline]
    pub fn get_order_financials(&self, id: &str) -> Call<MarketplaceOrderFinancialsDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/marketplace/orders/{id}/financials",
            &[&id],
        )
    }

    /// A política da conta: o que compõe o vendável e o que é automático.
    ///
    /// Toda conta nasce com uma política padrão (nenhum depósito, folga zero,
    /// nenhuma automação ligada), então a rota nunca responde 404 por "política
    /// inexistente": só por conta inexistente ou de outro tenant.
    ///
    /// - `id`: Id da conta
    ///
    /// Rota: `GET /v1/marketplace/accounts/{id}/policy`
    #[inline]
    pub fn get_policy(&self, id: &str) -> Call<MarketplaceAccountPolicyDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/marketplace/accounts/{id}/policy",
            &[&id],
        )
    }

    /// A linha do vendável de uma variação do anúncio.
    ///
    /// `desired_quantity` é o que o módulo quer no provider; `pushed_quantity` é
    /// o que o provider confirmou por último. Diferentes = divergência em curso.
    ///
    /// - `variant_id`: Id da variacao do anuncio
    ///
    /// Rota: `GET /v1/marketplace/sellable/{variant_id}`
    #[inline]
    pub fn get_sellable(&self, variant_id: &str) -> Call<MarketplaceSellableDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/marketplace/sellable/{variant_id}",
            &[&variant_id],
        )
    }

    /// Um repasse com as linhas (venda, tarifa, frete, estorno).
    ///
    /// `receivable_id` é o título do `pay` que a baixa liquidou;
    /// `settlement_operation_id` é a operação da baixa.
    ///
    /// - `id`: Id do repasse
    ///
    /// Rota: `GET /v1/marketplace/settlements/{id}`
    #[inline]
    pub fn get_settlement(&self, id: &str) -> Call<MarketplaceSettlementDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/marketplace/settlements/{id}",
            &[&id],
        )
    }

    /// O uso do módulo no mês: contas por provider e status, pedidos por conta.
    ///
    /// Mede, não cobra: o preço do módulo é decisão comercial.
    ///
    /// Rota: `GET /v1/marketplace/usage`
    #[inline]
    pub fn get_usage(&self) -> ops::GetUsage {
        ops::GetUsage(Call::json(
            &self.0,
            Method::GET,
            "/v1/marketplace/usage",
            &[],
        ))
    }

    /// Importa o DE/PARA da conta de uma planilha.
    ///
    /// Colunas: `codigo` (código Ferrazio `FZ-...`, SKU ou código de barras) e
    /// `anuncio` (id do anúncio no marketplace), obrigatórias, e `variacao` (id da
    /// variação ou SKU do vendedor lá; vazia só para anúncio de uma variação).
    /// Cada linha grava o mesmo vínculo manual da tela. Com `dry_run`, só confere.
    ///
    /// - `id`: Id da conta
    ///
    /// Rota: `POST /v1/marketplace/accounts/{id}/links/import`
    #[inline]
    pub fn import_links(&self, id: &str, body: &SheetImportBody) -> Call<SheetImportReportDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/marketplace/accounts/{id}/links/import",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Enfileira a importação dos anúncios da conta.
    ///
    /// Responde na hora com a operação; quem trabalha é o worker. Chamar duas
    /// vezes enquanto a primeira roda devolve a mesma operação.
    ///
    /// - `id`: Id da conta
    ///
    /// Rota: `POST /v1/marketplace/accounts/{id}/listings/import`
    #[inline]
    pub fn import_listings(&self, id: &str) -> Call<MarketplaceSyncOperationDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/marketplace/accounts/{id}/listings/import",
            &[&id],
        )
    }

    /// Emite a nota da venda projetada, fora da automação (`auto_invoice`).
    ///
    /// O anexo ao provider é outro passo: acontece sozinho quando a SEFAZ
    /// autoriza, ou por `/invoices/attach`. O pedido de entrega que chegou sem
    /// CPF leva o documento que a loja pegou com o cliente em `buyer_document`.
    ///
    /// - `id`: Id do pedido
    ///
    /// Rota: `POST /v1/marketplace/orders/{id}/invoices`
    #[inline]
    pub fn issue_order_invoice(&self, id: &str) -> ops::IssueOrderInvoice {
        ops::IssueOrderInvoice(Call::json(
            &self.0,
            Method::POST,
            "/v1/marketplace/orders/{id}/invoices",
            &[&id],
        ))
    }

    /// Liga a conta de delivery à loja pelo id dela.
    ///
    /// É o caminho do provider sem OAuth por loja (o iFood): o app da Ferrazio
    /// tem um token só, e a loja aprova o app no Portal do Parceiro. O serviço
    /// confere no provider que o app enxerga a loja e põe a conta em `active`.
    ///
    /// - `id`: Id da conta
    ///
    /// Rota: `POST /v1/marketplace/accounts/{id}/store/link`
    #[inline]
    pub fn link_food_store(
        &self,
        id: &str,
        body: &LinkMarketplaceFoodStoreBody,
    ) -> Call<MarketplaceAccountDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/marketplace/accounts/{id}/store/link",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Vincula uma variação do anúncio a uma variante do catálogo.
    ///
    /// ⚠️ Uma variante do catálogo cabe em **um** anúncio só por conta: duas
    /// variações apontando para o mesmo SKU fariam o vendável ser empurrado duas
    /// vezes e o pedido baixar estoque duas vezes.
    ///
    /// - `id`: Id do anuncio
    /// - `variant_id`: Id da variacao do anuncio
    ///
    /// Rota: `POST /v1/marketplace/listings/{id}/variants/{variant_id}/link`
    #[inline]
    pub fn link_variant(
        &self,
        id: &str,
        variant_id: &str,
        body: &LinkMarketplaceVariantBody,
    ) -> Call<MarketplaceListingVariantDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/marketplace/listings/{id}/variants/{variant_id}/link",
            &[&id, &variant_id],
        );
        call.set_json(body);
        call
    }

    /// O histórico de status da conta.
    ///
    /// Responde "por que esta loja parou" meses depois, sem depender de log retido.
    ///
    /// - `id`: Id da conta
    ///
    /// Rota: `GET /v1/marketplace/accounts/{id}/events`
    #[inline]
    pub fn list_account_events(&self, id: &str) -> ops::ListAccountEvents {
        ops::ListAccountEvents(Call::json(
            &self.0,
            Method::GET,
            "/v1/marketplace/accounts/{id}/events",
            &[&id],
        ))
    }

    /// Lista as contas do tenant.
    ///
    /// Mais nova primeiro, filtrável por provider e status. Cada linha traz o
    /// `last_ok_at`: é o sinal mais honesto de que a conta está falando com o
    /// provider, e é por ele que alguém percebe que uma loja parou.
    ///
    /// Rota: `GET /v1/marketplace/accounts`
    #[inline]
    pub fn list_accounts(&self) -> ops::ListAccounts {
        ops::ListAccounts(Call::json(
            &self.0,
            Method::GET,
            "/v1/marketplace/accounts",
            &[],
        ))
    }

    /// Os atributos que a categoria do provider exige (marca, modelo, voltagem).
    ///
    /// Chamada síncrona ao provider. Os `required` faltando no rascunho fazem a
    /// publicação falhar com o erro do provider.
    ///
    /// - `id`: Id da conta
    /// - `category_id`: Id da categoria no provider
    ///
    /// Rota: `GET /v1/marketplace/accounts/{id}/categories/{category_id}/attributes`
    #[inline]
    pub fn list_category_attributes(
        &self,
        id: &str,
        category_id: &str,
    ) -> Call<MarketplaceCategoryAttributesDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/marketplace/accounts/{id}/categories/{category_id}/attributes",
            &[&id, &category_id],
        )
    }

    /// A fila morta da conta: o que o worker desistiu de tentar.
    ///
    /// `source_id` é a operação a devolver à fila por
    /// `/v1/marketplace/sync-operations/{id}/reprocess`.
    ///
    /// - `id`: Id da conta
    ///
    /// Rota: `GET /v1/marketplace/accounts/{id}/dead-letters`
    #[inline]
    pub fn list_dead_letters(&self, id: &str) -> ops::ListDeadLetters {
        ops::ListDeadLetters(Call::json(
            &self.0,
            Method::GET,
            "/v1/marketplace/accounts/{id}/dead-letters",
            &[&id],
        ))
    }

    /// Os rascunhos de anúncio da conta.
    ///
    /// `status` no vocabulário `draft` | `queued` | `published` | `failed`. Um
    /// `failed` traz `error_message` e volta a `draft` ao ser editado.
    ///
    /// - `id`: Id da conta
    ///
    /// Rota: `GET /v1/marketplace/accounts/{id}/drafts`
    #[inline]
    pub fn list_drafts(&self, id: &str) -> ops::ListDrafts {
        ops::ListDrafts(Call::json(
            &self.0,
            Method::GET,
            "/v1/marketplace/accounts/{id}/drafts",
            &[&id],
        ))
    }

    /// O espelho do estoque que o provider guarda (Full/FBA).
    ///
    /// Cada linha diz o que o provider informou e o que o depósito externo do
    /// estoque passou a mostrar. `last_error` preenchido = o ajuste falhou e o
    /// worker tenta de novo na próxima leitura.
    ///
    /// - `id`: Id da conta
    ///
    /// Rota: `GET /v1/marketplace/accounts/{id}/external-stock`
    #[inline]
    pub fn list_external_stock(&self, id: &str) -> ops::ListExternalStock {
        ops::ListExternalStock(Call::json(
            &self.0,
            Method::GET,
            "/v1/marketplace/accounts/{id}/external-stock",
            &[&id],
        ))
    }

    /// Os motivos de cancelamento que o provider aceita para o pedido agora.
    ///
    /// A lista muda com o passo do pedido: consulte logo antes de cancelar.
    ///
    /// - `id`: Id do pedido
    ///
    /// Rota: `GET /v1/marketplace/orders/{id}/food/cancellation-reasons`
    #[inline]
    pub fn list_food_cancellation_reasons(
        &self,
        id: &str,
    ) -> Call<MarketplaceFoodCancellationReasonsDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/marketplace/orders/{id}/food/cancellation-reasons",
            &[&id],
        )
    }

    /// As disputas do pedido de delivery.
    ///
    /// O cliente pediu cancelamento ou reembolso, e a loja responde até
    /// `respond_until`; a mais nova vem primeiro. Não chama o provider.
    ///
    /// - `id`: Id do pedido
    ///
    /// Rota: `GET /v1/marketplace/orders/{id}/food/disputes`
    #[inline]
    pub fn list_food_disputes(&self, id: &str) -> Call<MarketplaceFoodDisputesDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/marketplace/orders/{id}/food/disputes",
            &[&id],
        )
    }

    /// As transferências da semana da loja de delivery (o repasse do iFood).
    ///
    /// Cada uma traz o valor que o provider diz ter pago e a soma dos repasses
    /// por pedido que ela cobre: `difference` diferente de zero numa
    /// transferência `paid` é lançamento que o módulo não leu ou pedido que ele
    /// não tem. Não chama o provider.
    ///
    /// - `id`: Id da conta
    ///
    /// Rota: `GET /v1/marketplace/accounts/{id}/payouts`
    #[inline]
    pub fn list_food_payouts(&self, id: &str) -> ops::ListFoodPayouts {
        ops::ListFoodPayouts(Call::json(
            &self.0,
            Method::GET,
            "/v1/marketplace/accounts/{id}/payouts",
            &[&id],
        ))
    }

    /// Sugere o vínculo de cada variação de anúncio sem par da conta.
    ///
    /// Até 3 variantes ativas do catálogo por variação, pela ordem de confiança:
    /// GTIN igual (100), SKU igual (95), um SKU contendo o outro (75) e nome (até
    /// 85, pela metade quando o número dos dois lados não bate). A variante já
    /// vinculada a outra variação da conta não aparece, e `pick` marca cada
    /// variante numa linha só, a de nota maior. Nada é gravado: a pessoa confirma
    /// cada vínculo pela rota de vínculo.
    ///
    /// - `id`: Id da conta
    ///
    /// Rota: `GET /v1/marketplace/accounts/{id}/link-suggestions`
    #[inline]
    pub fn list_link_suggestions(&self, id: &str) -> ops::ListLinkSuggestions {
        ops::ListLinkSuggestions(Call::json(
            &self.0,
            Method::GET,
            "/v1/marketplace/accounts/{id}/link-suggestions",
            &[&id],
        ))
    }

    /// Lista os anúncios de uma conta.
    ///
    /// `unlinked_only=true` é a fila do de-para: só anúncios com alguma variação
    /// ainda sem variante do catálogo.
    ///
    /// - `id`: Id da conta
    ///
    /// Rota: `GET /v1/marketplace/accounts/{id}/listings`
    #[inline]
    pub fn list_listings(&self, id: &str) -> ops::ListListings {
        ops::ListListings(Call::json(
            &self.0,
            Method::GET,
            "/v1/marketplace/accounts/{id}/listings",
            &[&id],
        ))
    }

    /// O histórico do pedido: recebido, projetado, nota, envio, devolução.
    ///
    /// É a trilha para responder "por que este pedido não virou venda" sem
    /// depender de log retido.
    ///
    /// - `id`: Id do pedido
    ///
    /// Rota: `GET /v1/marketplace/orders/{id}/events`
    #[inline]
    pub fn list_order_events(&self, id: &str) -> ops::ListOrderEvents {
        ops::ListOrderEvents(Call::json(
            &self.0,
            Method::GET,
            "/v1/marketplace/orders/{id}/events",
            &[&id],
        ))
    }

    /// As notas do pedido e se o provider já as recebeu.
    ///
    /// `pending` espera a autorização da SEFAZ; `attached` já está no pedido do
    /// provider; `unsupported` é provider que não recebe nota por API.
    ///
    /// - `id`: Id do pedido
    ///
    /// Rota: `GET /v1/marketplace/orders/{id}/invoices`
    #[inline]
    pub fn list_order_invoices(&self, id: &str) -> Call<MarketplaceOrderInvoicesDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/marketplace/orders/{id}/invoices",
            &[&id],
        )
    }

    /// Os pedidos da conta.
    ///
    /// `projection_status=unmapped` é a fila que precisa de gente: pedido pago
    /// com linha sem vínculo, que não vira venda até alguém apontar a variante.
    ///
    /// - `id`: Id da conta
    ///
    /// Rota: `GET /v1/marketplace/accounts/{id}/orders`
    #[inline]
    pub fn list_orders(&self, id: &str) -> ops::ListOrders {
        ops::ListOrders(Call::json(
            &self.0,
            Method::GET,
            "/v1/marketplace/accounts/{id}/orders",
            &[&id],
        ))
    }

    /// Lista as ferramentas que o módulo serve.
    ///
    /// Responde **sem conta**: é o que a tela de "nova conta" precisa para dizer o
    /// que cada canal faz antes de o cliente escolher, e para avisar que o provider
    /// sem aplicação registrada neste ambiente vai recusar o cadastro. Sem ela a matriz só era legível através de uma conta existente,
    /// e o cliente descobria o "não configurado" com um 412 no botão.
    ///
    /// Rota: `GET /v1/marketplace/providers`
    #[inline]
    pub fn list_providers(&self) -> Call<MarketplaceProvidersDto> {
        Call::json(&self.0, Method::GET, "/v1/marketplace/providers", &[])
    }

    /// O vendável da conta, uma linha por vínculo.
    ///
    /// `divergent_only=true` é a tela "o que o provider mostra não é o que eu
    /// quero": o empurrado difere do desejado, e o worker está tentando.
    ///
    /// - `id`: Id da conta
    ///
    /// Rota: `GET /v1/marketplace/accounts/{id}/sellable`
    #[inline]
    pub fn list_sellable(&self, id: &str) -> ops::ListSellable {
        ops::ListSellable(Call::json(
            &self.0,
            Method::GET,
            "/v1/marketplace/accounts/{id}/sellable",
            &[&id],
        ))
    }

    /// Histórico de envios de quantidade e preço de uma variação.
    ///
    /// Cada linha é uma tentativa: `sent` (aguardando), `confirmed` (o provider
    /// devolveu o mesmo valor) ou `rejected` (com a classe do erro).
    ///
    /// - `variant_id`: Id da variacao do anuncio
    ///
    /// Rota: `GET /v1/marketplace/sellable/{variant_id}/pushes`
    #[inline]
    pub fn list_sellable_pushes(&self, variant_id: &str) -> ops::ListSellablePushes {
        ops::ListSellablePushes(Call::json(
            &self.0,
            Method::GET,
            "/v1/marketplace/sellable/{variant_id}/pushes",
            &[&variant_id],
        ))
    }

    /// Os repasses da conta.
    ///
    /// `status` no vocabulário `pending` | `released` | `paid` | `refunded` |
    /// `disputed` | `other`. Um repasse `paid` com `receivable_id` vazio e
    /// `projection_error` preenchido é dinheiro que chegou e o caixa não viu.
    ///
    /// - `id`: Id da conta
    ///
    /// Rota: `GET /v1/marketplace/accounts/{id}/settlements`
    #[inline]
    pub fn list_settlements(&self, id: &str) -> ops::ListSettlements {
        ops::ListSettlements(Call::json(
            &self.0,
            Method::GET,
            "/v1/marketplace/accounts/{id}/settlements",
            &[&id],
        ))
    }

    /// Os envios do pedido.
    ///
    /// A etiqueta, quando o provider a fornece, está no `archive`
    /// (`label_file_id`) e baixa por `/v1/files/{id}`.
    ///
    /// - `id`: Id do pedido
    ///
    /// Rota: `GET /v1/marketplace/orders/{id}/shipments`
    #[inline]
    pub fn list_shipments(&self, id: &str) -> Call<MarketplaceShipmentsDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/marketplace/orders/{id}/shipments",
            &[&id],
        )
    }

    /// As operações de sincronização da conta.
    ///
    /// É a tela de "o que o worker está fazendo por esta loja": cada linha traz a
    /// classe do último erro, para que "rate limit do provider" e "token morto"
    /// não pareçam a mesma coisa.
    ///
    /// - `id`: Id da conta
    ///
    /// Rota: `GET /v1/marketplace/accounts/{id}/sync-operations`
    #[inline]
    pub fn list_sync_operations(&self, id: &str) -> ops::ListSyncOperations {
        ops::ListSyncOperations(Call::json(
            &self.0,
            Method::GET,
            "/v1/marketplace/accounts/{id}/sync-operations",
            &[&id],
        ))
    }

    /// As variantes com folga própria nesta conta.
    ///
    /// Variante fora da lista usa a folga da política da conta.
    ///
    /// - `id`: Id da conta
    ///
    /// Rota: `GET /v1/marketplace/accounts/{id}/variant-policies`
    #[inline]
    pub fn list_variant_policies(&self, id: &str) -> ops::ListVariantPolicies {
        ops::ListVariantPolicies(Call::json(
            &self.0,
            Method::GET,
            "/v1/marketplace/accounts/{id}/variant-policies",
            &[&id],
        ))
    }

    /// Pausa a loja agora, por alguns minutos.
    ///
    /// A pausa é gravada antes de ir ao provider. ⚠️ Provider fora do ar não
    /// erra: a pausa volta `requested` e a releitura do status confirma; uma
    /// segunda pausa na mesma janela é recusada (409), então repetir o pedido não
    /// pausa duas vezes.
    ///
    /// - `id`: Id da conta
    ///
    /// Rota: `POST /v1/marketplace/accounts/{id}/store/pauses`
    #[inline]
    pub fn pause_food_store(
        &self,
        id: &str,
        body: &PauseMarketplaceFoodStoreBody,
    ) -> Call<MarketplaceFoodStorePauseDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/marketplace/accounts/{id}/store/pauses",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Pergunta ao provider em que categoria um título cai.
    ///
    /// Chamada síncrona ao provider: com a consulta de atributos e o OAuth, é
    /// das poucas do módulo que esperam por ele no request.
    ///
    /// - `id`: Id da conta
    ///
    /// Rota: `POST /v1/marketplace/accounts/{id}/categories/predict`
    #[inline]
    pub fn predict_category(
        &self,
        id: &str,
        body: &PredictMarketplaceCategoryBody,
    ) -> Call<MarketplaceCategoryPredictionsDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/marketplace/accounts/{id}/categories/predict",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Reenvia o vendável de uma variação agora.
    ///
    /// Devolve a linha como está: o cálculo e o envio são do worker, e o desfecho
    /// aparece em `/pushes`.
    ///
    /// - `variant_id`: Id da variacao do anuncio
    ///
    /// Rota: `POST /v1/marketplace/sellable/{variant_id}/push`
    #[inline]
    pub fn push_sellable_now(&self, variant_id: &str) -> Call<MarketplaceSellableDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/marketplace/sellable/{variant_id}/push",
            &[&variant_id],
        )
    }

    /// Põe o rascunho na fila.
    ///
    /// O worker publica; o anúncio nasce no provider já vinculado à variante, e
    /// o vendável dela entra no próximo cálculo.
    ///
    /// - `id`: Id do rascunho
    ///
    /// Rota: `POST /v1/marketplace/drafts/{id}/queue`
    #[inline]
    pub fn queue_draft(&self, id: &str) -> Call<MarketplacePublishDraftDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/marketplace/drafts/{id}/queue",
            &[&id],
        )
    }

    /// Enfileira a releitura do pedido no provider.
    ///
    /// Traz status, envio, pagamento, repasse e devolução como o provider os
    /// tem agora. O desfecho aparece em `/sync-operations` e no pedido.
    ///
    /// - `id`: Id do pedido
    ///
    /// Rota: `POST /v1/marketplace/orders/{id}/refetch`
    #[inline]
    pub fn refetch_order(&self, id: &str) -> Call<MarketplaceSyncOperationDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/marketplace/orders/{id}/refetch",
            &[&id],
        )
    }

    /// Relê agora o status e as pausas da loja no provider.
    ///
    /// A pausa criada no portal do provider passa a aparecer aqui com
    /// `origin = provider`.
    ///
    /// - `id`: Id da conta
    ///
    /// Rota: `POST /v1/marketplace/accounts/{id}/store/refresh`
    #[inline]
    pub fn refresh_food_store(&self, id: &str) -> Call<MarketplaceFoodStoreDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/marketplace/accounts/{id}/store/refresh",
            &[&id],
        )
    }

    /// Devolve uma operação `permanent_failed` para a fila.
    ///
    /// As tentativas zeram. Idempotente: já pendente devolve como está.
    ///
    /// - `id`: Id da operacao de sincronizacao
    ///
    /// Rota: `POST /v1/marketplace/sync-operations/{id}/reprocess`
    #[inline]
    pub fn reprocess_sync_operation(&self, id: &str) -> Call<MarketplaceSyncOperationDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/marketplace/sync-operations/{id}/reprocess",
            &[&id],
        )
    }

    /// Projeta o pedido em venda agora: reserva o estoque, cria e confirma a
    /// venda, gera os títulos contra o provider.
    ///
    /// Serve para `failed`, `skipped` e para conta com `auto_project_orders`
    /// desligado. Pedido com linha sem vínculo continua `unmapped`: resolva a
    /// linha antes.
    ///
    /// - `id`: Id do pedido
    ///
    /// Rota: `POST /v1/marketplace/orders/{id}/project`
    #[inline]
    pub fn reproject_order(&self, id: &str) -> Call<MarketplaceOrderDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/marketplace/orders/{id}/project",
            &[&id],
        )
    }

    /// Aponta a variante do catálogo de uma linha sem vínculo.
    ///
    /// ⚠️ Vale só para este pedido. Para os próximos, vincule a variação do
    /// anúncio em `/v1/marketplace/listings/{id}/variants/{variant_id}/link`.
    ///
    /// - `id`: Id do pedido
    /// - `line_id`: Id da linha
    ///
    /// Rota: `POST /v1/marketplace/orders/{id}/lines/{line_id}/resolve`
    #[inline]
    pub fn resolve_order_line(
        &self,
        id: &str,
        line_id: &str,
        body: &ResolveMarketplaceOrderLineBody,
    ) -> Call<MarketplaceOrderDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/marketplace/orders/{id}/lines/{line_id}/resolve",
            &[&id, &line_id],
        );
        call.set_json(body);
        call
    }

    /// Manda um comando da cozinha sobre o pedido de delivery.
    ///
    /// ⚠️ A resposta diz que o provider **recebeu**, não que fez: o iFood
    /// responde `202` a todo comando de estado e só o evento confirma. O pedido
    /// volta com `food.expected_operation_status` preenchido até o evento chegar
    /// (ou até `food.expected_by`, quando o serviço declara a dúvida no
    /// histórico). Repetir o mesmo comando enquanto ele espera reenvia.
    ///
    /// - `id`: Id do pedido
    ///
    /// Rota: `POST /v1/marketplace/orders/{id}/food/commands`
    #[inline]
    pub fn send_food_command(
        &self,
        id: &str,
        body: &SendMarketplaceFoodCommandBody,
    ) -> Call<MarketplaceOrderDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/marketplace/orders/{id}/food/commands",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Troca como a loja aceita o pedido: no app da loja e pelo sistema, ou só
    /// pelo sistema.
    ///
    /// ⚠️ Na 99Food, `app_and_api` exige o B-App online: com ele desconectado a
    /// loja fecha. `api_only` deixa o aceite só com a Ferrazio.
    ///
    /// - `id`: Id da conta
    ///
    /// Rota: `PUT /v1/marketplace/accounts/{id}/store/confirm-method`
    #[inline]
    pub fn set_food_store_confirm_method(
        &self,
        id: &str,
        body: &SetMarketplaceFoodStoreConfirmMethodBody,
    ) -> Call<MarketplaceFoodStoreDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/marketplace/accounts/{id}/store/confirm-method",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Troca a semana de horário da loja, inteira.
    ///
    /// A semana é gravada antes de ir ao provider. Provider fora do ar não
    /// erra: a resposta volta com `hours_dirty = true`, e salvar de novo
    /// reenvia. Conta parada grava sem enviar.
    ///
    /// - `id`: Id da conta
    ///
    /// Rota: `PUT /v1/marketplace/accounts/{id}/store/hours`
    #[inline]
    pub fn set_food_store_hours(
        &self,
        id: &str,
        body: &SetMarketplaceFoodStoreHoursBody,
    ) -> Call<MarketplaceFoodStoreDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/marketplace/accounts/{id}/store/hours",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Liga ou desliga a presença da loja.
    ///
    /// ⚠️ Desligar **fecha a loja no provider**: o iFood tira do ar a loja que
    /// deixa de ser declarada online em poucos minutos. Ligar não abre loja de
    /// conta parada.
    ///
    /// - `id`: Id da conta
    ///
    /// Rota: `PUT /v1/marketplace/accounts/{id}/store/presence`
    #[inline]
    pub fn set_food_store_presence(
        &self,
        id: &str,
        body: &SetMarketplaceFoodStorePresenceBody,
    ) -> Call<MarketplaceFoodStoreDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/marketplace/accounts/{id}/store/presence",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Grava a folga própria de uma variante nesta conta.
    ///
    /// Sobrepõe a folga da política só para esta variante: a peça que quebra
    /// fácil pode guardar mais do que o resto do catálogo.
    ///
    /// - `id`: Id da conta
    /// - `catalog_variant_id`: Variante do catalogo
    ///
    /// Rota: `PUT /v1/marketplace/accounts/{id}/variant-policies/{catalog_variant_id}`
    #[inline]
    pub fn set_variant_policy(
        &self,
        id: &str,
        catalog_variant_id: &str,
        body: &SetMarketplaceVariantPolicyBody,
    ) -> Call<MarketplaceVariantPolicyDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/marketplace/accounts/{id}/variant-policies/{catalog_variant_id}",
            &[&id, &catalog_variant_id],
        );
        call.set_json(body);
        call
    }

    /// Começa a autorização: devolve a URL do provider e o `state`.
    ///
    /// A tela abre a URL; a pessoa aprova na conta **dela** no provider; o provider
    /// devolve `code` e `state` ao navegador; a tela os entrega em `/complete`.
    /// O `state` é de uso único e vive 10 minutos: é o que amarra o retorno a esta
    /// conta e a este tenant.
    ///
    /// - `id`: Id da conta
    ///
    /// Rota: `POST /v1/marketplace/accounts/{id}/authorize`
    #[inline]
    pub fn start_authorization(&self, id: &str) -> ops::StartAuthorization {
        ops::StartAuthorization(Call::json(
            &self.0,
            Method::POST,
            "/v1/marketplace/accounts/{id}/authorize",
            &[&id],
        ))
    }

    /// Lê agora o financeiro da loja no provider.
    ///
    /// Lançamentos e transferências das últimas semanas: grava um repasse por
    /// pedido e por semana de pagamento (o que baixa o título da venda) e confere
    /// cada transferência. Repetir é seguro: tudo é gravado pela chave do
    /// provider. O worker faz o mesmo de seis em seis horas.
    ///
    /// - `id`: Id da conta
    ///
    /// Rota: `POST /v1/marketplace/accounts/{id}/payouts/sync`
    #[inline]
    pub fn sync_food_finance(&self, id: &str) -> Call<MarketplaceFoodFinanceSyncDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/marketplace/accounts/{id}/payouts/sync",
            &[&id],
        )
    }

    /// Desfaz o vínculo de uma variação.
    ///
    /// A variação volta para a fila "sem SKU" e deixa de baixar estoque quando um
    /// pedido chega. Desvincular não pausa o anúncio, mas também não deixa o
    /// canal com o saldo antigo: anúncio no ar com envio de
    /// quantidade recebe zero primeiro, e a resposta volta com
    /// `unlink_requested_at` ("zerando no canal") até o zero ser confirmado.
    /// Chamar de novo é o tentar de novo. Sem como zerar (provider sem envio de
    /// quantidade, envio desligado, conta desconectada) o vínculo sai na hora e
    /// `unlink_warning` diz por quê: o saldo do canal fica como estava.
    ///
    /// - `id`: Id do anuncio
    /// - `variant_id`: Id da variacao do anuncio
    ///
    /// Rota: `DELETE /v1/marketplace/listings/{id}/variants/{variant_id}/link`
    #[inline]
    pub fn unlink_variant(&self, id: &str, variant_id: &str) -> Call<MarketplaceListingVariantDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/marketplace/listings/{id}/variants/{variant_id}/link",
            &[&id, &variant_id],
        )
    }

    /// Substitui um rascunho ainda não publicado.
    ///
    /// Um rascunho `failed` volta a `draft`; `queued` e `published` recusam.
    ///
    /// - `id`: Id do rascunho
    ///
    /// Rota: `PUT /v1/marketplace/drafts/{id}`
    #[inline]
    pub fn update_draft(
        &self,
        id: &str,
        body: &MarketplacePublishDraftBody,
    ) -> Call<MarketplacePublishDraftDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/marketplace/drafts/{id}", &[&id]);
        call.set_json(body);
        call
    }

    /// Altera um anúncio no provider: título, descrição, preço, status.
    ///
    /// Campo ausente não muda. `status` aceita `active` | `paused` | `closed`.
    /// A quantidade **não** se altera aqui: é o vendável quem manda nela.
    ///
    /// - `id`: Id do anuncio
    ///
    /// Rota: `PATCH /v1/marketplace/listings/{id}`
    #[inline]
    pub fn update_listing(
        &self,
        id: &str,
        body: &UpdateMarketplaceListingBody,
    ) -> Call<MarketplaceListingDto> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/marketplace/listings/{id}",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Substitui a política da conta.
    ///
    /// ⚠️ `auto_project_orders` ligado sem o de-para revisado cria venda de
    /// variante errada, e venda errada baixa estoque errado. A tela avisa; o
    /// serviço obedece.
    ///
    /// - `id`: Id da conta
    ///
    /// Rota: `PUT /v1/marketplace/accounts/{id}/policy`
    #[inline]
    pub fn update_policy(
        &self,
        id: &str,
        body: &UpdateMarketplaceAccountPolicyBody,
    ) -> Call<MarketplaceAccountPolicyDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/marketplace/accounts/{id}/policy",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Baixa como tarifa o resíduo aberto do repasse do pedido.
    ///
    /// O canal reteve mais que o líquido esperado e o título ficou `partial`:
    /// a baixa fecha o título no financeiro e lança como despesa de tarifa a
    /// parte que nenhuma tarifa detalhada explicou. Repetir devolve a mesma baixa.
    ///
    /// - `id`: Id do pedido
    ///
    /// Rota: `POST /v1/marketplace/orders/{id}/residue/write-off`
    #[inline]
    pub fn write_off_order_residue(&self, id: &str) -> Call<MarketplaceSettlementResidueDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/marketplace/orders/{id}/residue/write-off",
            &[&id],
        )
    }
}

/// Rotas de `marketplace.food_menu`. Acesso: `fz.marketplace().food_menu()`.
#[derive(Debug, Clone)]
pub struct FoodMenu(pub(crate) Ferrazio);

impl FoodMenu {
    /// `POST /v1/marketplace/accounts/{id}/menu/sections`: cria uma seção.
    ///
    /// Nasce vazia; os pratos entram por
    /// `PUT.../menu/sections/{section_id}/items`.
    ///
    /// - `id`: Id da conta (a loja)
    ///
    /// Rota: `POST /v1/marketplace/accounts/{id}/menu/sections`
    #[inline]
    pub fn create_food_menu_section(
        &self,
        id: &str,
        body: &FoodMenuSectionBody,
    ) -> Call<FoodMenuSectionDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/marketplace/accounts/{id}/menu/sections",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `DELETE /v1/marketplace/accounts/{id}/menu/sections/{section_id}`: apaga a
    /// seção.
    ///
    /// Os pratos dela ficam indisponíveis no provider no próximo envio.
    ///
    /// - `id`: Id da conta (a loja)
    /// - `section_id`: Id da secao
    ///
    /// Rota: `DELETE /v1/marketplace/accounts/{id}/menu/sections/{section_id}`
    #[inline]
    pub fn delete_food_menu_section(&self, id: &str, section_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/marketplace/accounts/{id}/menu/sections/{section_id}",
            &[&id, &section_id],
        )
    }

    /// `GET /v1/marketplace/accounts/{id}/menu`: o cardápio da loja.
    ///
    /// As seções, na ordem, com as variantes de cada uma, e onde está o envio:
    /// quantos pratos o provider aceitou, quantos faltam, quantos foram recusados
    /// e por que a última rodada falhou. Não chama o provider.
    ///
    /// - `id`: Id da conta (a loja)
    ///
    /// Rota: `GET /v1/marketplace/accounts/{id}/menu`
    #[inline]
    pub fn get_food_menu(&self, id: &str) -> Call<FoodMenuDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/marketplace/accounts/{id}/menu",
            &[&id],
        )
    }

    /// `POST /v1/marketplace/accounts/{id}/menu/push`: pede o envio agora.
    ///
    /// O worker remonta o cardápio na próxima batida e envia só o prato que
    /// mudou desde o último envio. Sem o pedido, ele faz o mesmo de quinze em
    /// quinze minutos.
    ///
    /// - `id`: Id da conta (a loja)
    ///
    /// Rota: `POST /v1/marketplace/accounts/{id}/menu/push`
    #[inline]
    pub fn push_food_menu(&self, id: &str) -> Call<FoodMenuStateDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/marketplace/accounts/{id}/menu/push",
            &[&id],
        )
    }

    /// `PUT /v1/marketplace/accounts/{id}/menu/sections/{section_id}/items`: troca
    /// os pratos da seção.
    ///
    /// Cada variante é conferida no catálogo do tenant. O prato vai ao provider
    /// com os grupos de opção do produto dele e o preço da tabela do canal; sem
    /// preço ele fica de fora, e o estado do envio diz quantos.
    ///
    /// - `id`: Id da conta (a loja)
    /// - `section_id`: Id da secao
    ///
    /// Rota: `PUT /v1/marketplace/accounts/{id}/menu/sections/{section_id}/items`
    #[inline]
    pub fn set_food_menu_section_items(
        &self,
        id: &str,
        section_id: &str,
        body: &FoodMenuSectionItemsBody,
    ) -> Call<FoodMenuSectionDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/marketplace/accounts/{id}/menu/sections/{section_id}/items",
            &[&id, &section_id],
        );
        call.set_json(body);
        call
    }

    /// `PUT /v1/marketplace/accounts/{id}/menu/sections/{section_id}`: troca nome,
    /// ordem e status.
    ///
    /// Pausar a seção deixa os pratos dela indisponíveis no provider, sem tirar
    /// do cardápio.
    ///
    /// - `id`: Id da conta (a loja)
    /// - `section_id`: Id da secao
    ///
    /// Rota: `PUT /v1/marketplace/accounts/{id}/menu/sections/{section_id}`
    #[inline]
    pub fn update_food_menu_section(
        &self,
        id: &str,
        section_id: &str,
        body: &FoodMenuSectionBody,
    ) -> Call<FoodMenuSectionDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/marketplace/accounts/{id}/menu/sections/{section_id}",
            &[&id, &section_id],
        );
        call.set_json(body);
        call
    }
}
