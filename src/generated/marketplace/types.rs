//! Tipos do módulo `marketplace`.
// Gerado por scripts/generate.ts. Não edite.

use crate::types::{Nullable, string_enum};
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A resposta da loja.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AnswerMarketplaceFoodDisputeBody {
    /// Só no mais tempo: os minutos a mais (um dos `additional_minutes` da
    /// alternativa).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub additional_minutes: Option<i32>,
    /// Só na alternativa: o id dela em `options.alternatives`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alternative_id: Option<String>,
    /// Só no reembolso e no benefício: o valor oferecido (decimal em texto,
    /// até o `max_amount` da alternativa).
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub amount: Option<Decimal>,
    /// A resposta.
    pub answer: MarketplaceFoodDisputeAnswer,
    /// Na recusa, o motivo em texto (obrigatório nela); no aceite, o texto
    /// opcional que o acompanha (até 250).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// O código do motivo, quando o provider usa código: na recusa (99Food:
    /// `1010` a `1080`, vazio vira "outro motivo"; iFood: um dos
    /// `options.reject_reasons`), no aceite do iFood (um dos
    /// `options.accept_reasons`) e na oferta de mais tempo (um dos
    /// `additional_time_reasons` da alternativa).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason_code: Option<String>,
}

impl AnswerMarketplaceFoodDisputeBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(answer: MarketplaceFoodDisputeAnswer) -> Self {
        Self {
            answer,
            additional_minutes: None,
            alternative_id: None,
            amount: None,
            reason: None,
            reason_code: None,
        }
    }

    /// Preenche `additional_minutes`.
    #[must_use]
    #[inline]
    pub fn additional_minutes(mut self, additional_minutes: i32) -> Self {
        self.additional_minutes = Some(additional_minutes);
        self
    }

    /// Preenche `alternative_id`.
    #[must_use]
    #[inline]
    pub fn alternative_id(mut self, alternative_id: impl Into<String>) -> Self {
        self.alternative_id = Some(alternative_id.into());
        self
    }

    /// Preenche `amount`.
    #[must_use]
    #[inline]
    pub fn amount(mut self, amount: Decimal) -> Self {
        self.amount = Some(amount);
        self
    }

    /// Preenche `reason`.
    #[must_use]
    #[inline]
    pub fn reason(mut self, reason: impl Into<String>) -> Self {
        self.reason = Some(reason.into());
        self
    }

    /// Preenche `reason_code`.
    #[must_use]
    #[inline]
    pub fn reason_code(mut self, reason_code: impl Into<String>) -> Self {
        self.reason_code = Some(reason_code.into());
        self
    }
}

/// Corpo opcional do `/invoices/attach`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct AttachOrderInvoiceBody {
    /// A nota já foi entregue ao canal por fora da API (o Seller Central da
    /// Amazon, que não recebe NF-e por API no Brasil, ou a nota recusada e
    /// acertada no painel do canal): marca como anexada a nota autorizada que
    /// está `unsupported` ou `failed`, sem chamar o provider.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delivered_manually: Option<bool>,
}

impl AttachOrderInvoiceBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            delivered_manually: None,
        }
    }

    /// Preenche `delivered_manually`.
    #[must_use]
    #[inline]
    pub fn delivered_manually(mut self, delivered_manually: bool) -> Self {
        self.delivered_manually = Some(delivered_manually);
        self
    }
}

/// O cancelamento pedido pelo vendedor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CancelMarketplaceOrderBody {
    /// O motivo, numa lista fechada que todo canal entende.
    pub reason: MarketplaceSellerCancelReason,
}

impl CancelMarketplaceOrderBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(reason: MarketplaceSellerCancelReason) -> Self {
        Self { reason }
    }
}

/// Motivo do cancelamento da projeção.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct CancelMarketplaceProjectionBody {
    /// Motivo. Vai para o histórico do pedido e para a venda cancelada.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub reason: Nullable<String>,
}

impl CancelMarketplaceProjectionBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            reason: Nullable::Absent,
        }
    }

    /// Preenche `reason`.
    #[must_use]
    #[inline]
    pub fn reason(mut self, reason: impl Into<Nullable<String>>) -> Self {
        self.reason = reason.into();
        self
    }
}

/// O retorno do OAuth: o `code` e o `state` que o provider devolveu ao
/// navegador.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CompleteMarketplaceAuthorizationBody {
    /// O `code` que o provider devolveu.
    pub code: String,
    /// O `state` emitido em `/authorize`. Só vale uma vez, e só por 10 min.
    pub state: String,
}

impl CompleteMarketplaceAuthorizationBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(code: impl Into<String>, state: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            state: state.into(),
        }
    }
}

/// A confirmação do despacho de um pedido de varejo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ConfirmMarketplaceShipmentBody {
    /// Código da transportadora no canal (Amazon: `Correios`, `Jadlog`,
    /// `Other`...).
    pub carrier_code: String,
    /// Nome livre da transportadora; obrigatório quando o código é `Other`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carrier_name: Option<String>,
    /// Quando saiu, em RFC 3339; vazio é agora.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shipped_at: Option<String>,
    /// Modalidade (`SEDEX`, `PAC`...); vazio quando não informada.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shipping_method: Option<String>,
    /// Código de rastreio.
    pub tracking_number: String,
}

impl ConfirmMarketplaceShipmentBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(carrier_code: impl Into<String>, tracking_number: impl Into<String>) -> Self {
        Self {
            carrier_code: carrier_code.into(),
            tracking_number: tracking_number.into(),
            carrier_name: None,
            shipped_at: None,
            shipping_method: None,
        }
    }

    /// Preenche `carrier_name`.
    #[must_use]
    #[inline]
    pub fn carrier_name(mut self, carrier_name: impl Into<String>) -> Self {
        self.carrier_name = Some(carrier_name.into());
        self
    }

    /// Preenche `shipped_at`.
    #[must_use]
    #[inline]
    pub fn shipped_at(mut self, shipped_at: impl Into<String>) -> Self {
        self.shipped_at = Some(shipped_at.into());
        self
    }

    /// Preenche `shipping_method`.
    #[must_use]
    #[inline]
    pub fn shipping_method(mut self, shipping_method: impl Into<String>) -> Self {
        self.shipping_method = Some(shipping_method.into());
        self
    }
}

/// Corpo de `POST /v1/marketplace/listings/{id}/photos/copy`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CopyListingPhotosBody {
    /// Só copia quando o produto ainda não tem foto que não veio deste
    /// anúncio (o produto que já tem as próprias fotos fica como está).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub only_if_empty: Option<bool>,
    /// O produto do catálogo que recebe as fotos (snowflake em texto).
    pub product_id: String,
}

impl CopyListingPhotosBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(product_id: impl Into<String>) -> Self {
        Self {
            product_id: product_id.into(),
            only_if_empty: None,
        }
    }

    /// Preenche `only_if_empty`.
    #[must_use]
    #[inline]
    pub fn only_if_empty(mut self, only_if_empty: bool) -> Self {
        self.only_if_empty = Some(only_if_empty);
        self
    }
}

/// O que a cópia fez.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CopyListingPhotosResultDto {
    /// Fotos anexadas agora.
    pub added: i32,
    /// Fotos que o produto já tinha (não repetidas).
    pub already: i32,
    /// Fotos do anúncio guardadas no cofre ao fim da chamada.
    pub archived: i32,
    /// O produto chegou ao teto de fotos antes do fim.
    pub full: bool,
    /// Fotos que ainda não puderam ir (download por terminar, antivírus ou
    /// prazo): repetir a chamada completa.
    pub pending: i32,
    /// Com `only_if_empty`: o produto já tinha fotos próprias e nada foi
    /// copiado.
    pub product_has_photos: bool,
    /// Fotos que o provider ou o catálogo recusaram (formato ou tamanho).
    pub skipped: i32,
}

/// Corpo de `POST /v1/marketplace/listings/{id}/variants/{variant_id}/create-and-link`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateAndLinkVariantBody {
    /// Unidade base do produto (snowflake em texto).
    pub base_uom_id: String,
    /// Código de barras: 8, 12, 13 ou 14 dígitos.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub gtin: Nullable<String>,
    /// Nome do produto (e da variante).
    pub name: String,
    /// SKU. Ausente, o catálogo dá o código Ferrazio.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub sku: Nullable<String>,
    /// Preço de venda na tabela padrão, como **string decimal**. Ausente, sem
    /// preço.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub unit_price: Nullable<Decimal>,
}

impl CreateAndLinkVariantBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(base_uom_id: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            base_uom_id: base_uom_id.into(),
            name: name.into(),
            gtin: Nullable::Absent,
            sku: Nullable::Absent,
            unit_price: Nullable::Absent,
        }
    }

    /// Preenche `gtin`.
    #[must_use]
    #[inline]
    pub fn gtin(mut self, gtin: impl Into<Nullable<String>>) -> Self {
        self.gtin = gtin.into();
        self
    }

    /// Preenche `sku`.
    #[must_use]
    #[inline]
    pub fn sku(mut self, sku: impl Into<Nullable<String>>) -> Self {
        self.sku = sku.into();
        self
    }

    /// Preenche `unit_price`.
    #[must_use]
    #[inline]
    pub fn unit_price(mut self, unit_price: impl Into<Nullable<Decimal>>) -> Self {
        self.unit_price = unit_price.into();
        self
    }
}

/// O produto cadastrado e o vínculo feito.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateAndLinkVariantResultDto {
    /// A variante criada, agora vinculada.
    pub catalog_variant_id: String,
    /// O produto criado no catálogo (snowflake em texto).
    pub product_id: String,
    /// A repetição de uma chamada que já tinha terminado: nada foi criado agora.
    pub replayed: bool,
    /// A variação do anúncio, já apontando para a variante.
    pub variant: Option<MarketplaceListingVariantDto>,
}

/// Cadastro de uma conta de marketplace.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateMarketplaceAccountBody {
    /// Nome que a equipe dá à conta ("Loja principal").
    pub label: String,
    /// Organização dona. Ausente = a da sessão.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// `mercadolivre` | `shopee` | `amazon` | `shopify` | `tiktokshop` | `shein` | `whatsappcatalog` | `magalu` | `ifood` | `99food`.
    pub provider: MarketplaceProvider,
}

impl CreateMarketplaceAccountBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(label: impl Into<String>, provider: MarketplaceProvider) -> Self {
        Self {
            label: label.into(),
            provider,
            organization_id: Nullable::Absent,
        }
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }
}

/// O cardápio da loja.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FoodMenuDto {
    /// As seções, na ordem.
    pub sections: Vec<FoodMenuSectionDto>,
    /// O envio.
    pub state: FoodMenuStateDto,
}

/// Corpo de criar ou trocar uma seção.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FoodMenuSectionBody {
    /// O que o cliente lê ("Pizzas").
    pub name: String,
    /// Os pratos seguem o saldo do estoque: o esgotado (disponível zero, ou
    /// no estoque mínimo da conta) vai indisponível ao provider e volta
    /// sozinho com o saldo. Ausente = não seguem; ligue só onde há saldo
    /// lançado ("Bebidas"), porque o prato feito na hora não tem.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pause_by_stock: Option<bool>,
    /// Ordem no cardápio, da menor para a maior.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position: Option<i32>,
    /// Escondida ou não.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<FoodMenuSectionStatusDto>,
    /// Pratos comuns ou pizza. Ausente = comuns; o `PUT` troca o corpo
    /// inteiro, então quem troca uma seção de pizza manda `pizza` de novo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template: Option<FoodMenuSectionTemplateDto>,
}

impl FoodMenuSectionBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            pause_by_stock: None,
            position: None,
            status: None,
            template: None,
        }
    }

    /// Preenche `pause_by_stock`.
    #[must_use]
    #[inline]
    pub fn pause_by_stock(mut self, pause_by_stock: bool) -> Self {
        self.pause_by_stock = Some(pause_by_stock);
        self
    }

    /// Preenche `position`.
    #[must_use]
    #[inline]
    pub fn position(mut self, position: i32) -> Self {
        self.position = Some(position);
        self
    }

    /// Preenche `status`.
    #[must_use]
    #[inline]
    pub fn status(mut self, status: FoodMenuSectionStatusDto) -> Self {
        self.status = Some(status);
        self
    }

    /// Preenche `template`.
    #[must_use]
    #[inline]
    pub fn template(mut self, template: FoodMenuSectionTemplateDto) -> Self {
        self.template = Some(template);
        self
    }
}

/// Uma seção do cardápio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FoodMenuSectionDto {
    /// Conta (a loja).
    pub account_id: String,
    /// Quando nasceu (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Nome, ordem ou status mudaram e ainda não foram ao provider.
    pub dirty: bool,
    /// Id.
    pub id: String,
    /// Nome.
    pub name: String,
    /// Os pratos seguem o saldo do estoque.
    pub pause_by_stock: bool,
    /// Ordem.
    pub position: i32,
    /// Quando foi ao provider pela última vez (RFC 3339); `null` = nunca.
    pub pushed_at: Option<DateTime<Utc>>,
    /// Escondida ou não.
    pub status: FoodMenuSectionStatusDto,
    /// Pratos comuns ou pizza.
    pub template: FoodMenuSectionTemplateDto,
    /// Última alteração (RFC 3339); `null` = nenhuma.
    pub updated_at: Option<DateTime<Utc>>,
    /// As variantes, na ordem.
    pub variant_ids: Vec<String>,
}

/// Corpo de `PUT.../menu/sections/{section_id}/items`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FoodMenuSectionItemsBody {
    /// As variantes do catálogo, na ordem em que o cliente vê (até 100).
    /// Variante noutra seção da mesma loja é recusada (`409`).
    pub variant_ids: Vec<String>,
}

impl FoodMenuSectionItemsBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(variant_ids: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            variant_ids: variant_ids.into_iter().map(Into::into).collect(),
        }
    }
}

string_enum! {
    /// Se a seção aparece para o cliente.
    pub enum FoodMenuSectionStatusDto {
        Active = "active",
        Paused = "paused",
    }
}

string_enum! {
    /// O modelo da seção.
    pub enum FoodMenuSectionTemplateDto {
        Default = "default",
        Pizza = "pizza",
    }
}

/// Onde está o envio do cardápio da loja.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FoodMenuStateDto {
    /// Por que a última rodada falhou; vazio quando deu certo.
    pub error: String,
    /// Pratos recusados na última tentativa.
    pub items_failed: i32,
    /// Pratos novos ou mudados por enviar.
    pub items_pending: i32,
    /// Pratos aceitos pelo provider com o conteúdo atual.
    pub items_synced: i32,
    /// Próxima rodada (RFC 3339); `null` = a loja não tem cardápio.
    pub next_push_at: Option<DateTime<Utc>>,
    /// Última rodada que terminou sem erro.
    pub pushed_at: Option<DateTime<Utc>>,
}

/// Corpo opcional da emissão da nota do pedido.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct IssueOrderInvoiceBody {
    /// CPF ou CNPJ do comprador, com ou sem pontuação, para o pedido que o
    /// provider mandou sem documento (a NFC-e de entrega exige comprador
    /// identificado). Os dígitos são conferidos no serviço; fica gravado no
    /// pedido, e pedido que já tem outro documento responde 409.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub buyer_document: Nullable<String>,
}

impl IssueOrderInvoiceBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            buyer_document: Nullable::Absent,
        }
    }

    /// Preenche `buyer_document`.
    #[must_use]
    #[inline]
    pub fn buyer_document(mut self, buyer_document: impl Into<Nullable<String>>) -> Self {
        self.buyer_document = buyer_document.into();
        self
    }
}

/// A loja de delivery que a conta passa a espelhar, no lugar do OAuth.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LinkMarketplaceFoodStoreBody {
    /// Id da loja no provider (o `merchantId` do iFood, no Portal do
    /// Parceiro). A loja precisa ter aprovado o app da Ferrazio lá.
    pub store_id: String,
}

impl LinkMarketplaceFoodStoreBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(store_id: impl Into<String>) -> Self {
        Self {
            store_id: store_id.into(),
        }
    }
}

/// O vínculo manual: qual variante do catálogo esta variação do anúncio é.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LinkMarketplaceVariantBody {
    /// Variante do `catalog`. A posse é conferida no serviço.
    pub catalog_variant_id: String,
}

impl LinkMarketplaceVariantBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(catalog_variant_id: impl Into<String>) -> Self {
        Self {
            catalog_variant_id: catalog_variant_id.into(),
        }
    }
}

/// Uma conta de marketplace.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceAccountDto {
    /// O que o provider sabe fazer.
    pub capabilities: MarketplaceCapabilitiesDto,
    /// Criação (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Id.
    pub id: String,
    /// Rótulo dado pela equipe.
    pub label: String,
    /// Último acerto com o provider (RFC 3339). O sinal de saúde mais honesto.
    pub last_ok_at: Option<DateTime<Utc>>,
    /// Quando a credencial atual foi emitida (RFC 3339).
    pub linked_at: Option<DateTime<Utc>>,
    /// Organização dona.
    pub organization_id: String,
    /// `mercadolivre` | `shopee` | `amazon` | `shopify` | `tiktokshop` | `shein` | `whatsappcatalog` | `magalu` | `ifood` | `99food`.
    pub provider: MarketplaceProvider,
    /// Desde quando precisa de reautorização (RFC 3339).
    pub reauth_required_at: Option<DateTime<Utc>>,
    /// Identidade do vendedor no provider. Vazio até autorizar.
    pub seller_id: String,
    /// Apelido do vendedor no provider.
    pub seller_nickname: String,
    /// Site do provider (`MLB`).
    pub site_id: String,
    /// A conta parada com anúncio no ar. Só na leitura de
    /// uma conta; `null` quando a conta opera e sempre na lista.
    pub stall: Option<MarketplaceAccountStallDto>,
    /// `pending` | `authorizing` | `active` | `reauth_required` | `suspended`
    /// | `disconnected`.
    pub status: MarketplaceAccountStatus,
    /// A frase de por que está nesse status.
    pub status_reason: String,
    /// Quando o token vence (RFC 3339).
    pub token_expires_at: Option<DateTime<Utc>>,
    /// Última alteração (RFC 3339).
    pub updated_at: Option<DateTime<Utc>>,
}

/// Uma linha do histórico de status.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceAccountEventDto {
    /// Conta.
    pub account_id: String,
    /// De.
    pub from_status: MarketplaceAccountStatus,
    /// Id.
    pub id: String,
    /// Quando (RFC 3339).
    pub occurred_at: DateTime<Utc>,
    /// `operator` | `oauth` | `worker` | `provider`.
    pub origin: MarketplaceStatusOrigin,
    /// Por quê.
    pub reason: String,
    /// Para.
    pub to_status: MarketplaceAccountStatus,
}

/// Página do histórico.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceAccountEventsPageDto {
    /// Linhas.
    pub items: Vec<MarketplaceAccountEventDto>,
    /// Cursor da próxima página. Vazio = acabou.
    pub next_page_token: String,
}

impl crate::Page for MarketplaceAccountEventsPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for MarketplaceAccountEventsPageDto {
    type Item = MarketplaceAccountEventDto;
    fn into_items(self) -> Vec<MarketplaceAccountEventDto> {
        self.items
    }
}

/// A política da conta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceAccountPolicyDto {
    /// Conta.
    pub account_id: String,
    /// Emite nota sozinho.
    pub auto_invoice: bool,
    /// Projeta pedido em venda sozinho.
    pub auto_project_orders: bool,
    /// Recusa sozinho o pedido de comida com prato sem vínculo.
    pub auto_reject_unmapped: bool,
    /// Depósito externo (Full/FBA). Vazio = sem espelho.
    pub external_warehouse_id: String,
    /// Conta de despesa da tarifa. Vazio = a tarifa não é lançada.
    pub fee_expense_account_id: String,
    /// Conta de receita da tarifa. Vazio = a tarifa não é lançada.
    pub fee_revenue_account_id: String,
    /// `stock` | `provider`.
    pub inventory_authority: MarketplaceInventoryAuthority,
    /// `projection` | `ready_to_ship`.
    pub invoice_trigger: MarketplaceInvoiceTrigger,
    /// Posição desta conta na fila das últimas peças: menor primeiro; empate
    /// decide pela conta mais antiga.
    pub last_units_rank: i32,
    /// Quem aceita o pedido de comida: `manual` | `auto`.
    pub order_acceptance: MarketplaceOrderAcceptance,
    /// Estoque mínimo desta conta (decimal em texto). Com o disponível da
    /// variante neste número ou abaixo, a conta anuncia zero. `0` = nunca
    /// pausa.
    #[serde(with = "crate::wire::exact")]
    pub pause_at_stock: Decimal,
    /// Tabela de preços do canal. Vazio = a padrão da organização.
    pub price_list_id: String,
    /// Empurra preço.
    pub push_price_enabled: bool,
    /// Empurra quantidade.
    pub push_quantity_enabled: bool,
    /// Recusa sozinho o pedido de comida parado perto do fim do prazo.
    pub reject_before_deadline: bool,
    /// Folga por variante (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub safety_stock: Decimal,
    /// `true` = a conta abriu mão da proteção das últimas peças e anuncia o
    /// saldo cheio mesmo com menos peças que vitrines.
    pub share_last_units: bool,
    /// Depósitos que compõem o vendável. Vazio = todos.
    pub stock_location_ids: Vec<String>,
    /// Última alteração (RFC 3339).
    pub updated_at: Option<DateTime<Utc>>,
}

/// A conta parada (`reauth_required` ou `suspended`) e o que o canal dela
/// ainda anuncia, lido agora contra o vendável. Nenhuma peça é reservada para
/// ela: `units_over_stock` acima de zero é o canal podendo vender o que não
/// existe.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceAccountStallDto {
    /// Quando o aviso é repetido, escalado (RFC 3339, `stalled_since` + 24 h).
    pub deadline_at: DateTime<Utc>,
    /// Anúncios com saldo no canal (inteiro em texto).
    pub listings_on_channel: String,
    /// `unwarned` | `warned` | `escalated`.
    pub stage: String,
    /// Desde quando a conta está parada (RFC 3339).
    pub stalled_since: DateTime<Utc>,
    /// Peças que o canal anuncia (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub units_on_channel: Decimal,
    /// Peças anunciadas acima do vendável de agora (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub units_over_stock: Decimal,
}

string_enum! {
    /// Estado da conta: só documenta os valores, o fio é texto.
    pub enum MarketplaceAccountStatus {
        Pending = "pending",
        Authorizing = "authorizing",
        Active = "active",
        ReauthRequired = "reauth_required",
        Suspended = "suspended",
        Disconnected = "disconnected",
    }
}

/// Página de contas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceAccountsPageDto {
    /// Contas.
    pub items: Vec<MarketplaceAccountDto>,
    /// Cursor da próxima página. Vazio = acabou.
    pub next_page_token: String,
}

impl crate::Page for MarketplaceAccountsPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for MarketplaceAccountsPageDto {
    type Item = MarketplaceAccountDto;
    fn into_items(self) -> Vec<MarketplaceAccountDto> {
        self.items
    }
}

/// A URL para onde mandar a pessoa autorizar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceAuthorizationDto {
    /// Abra no navegador.
    pub authorize_url: String,
    /// Até quando vale (RFC 3339).
    pub expires_at: DateTime<Utc>,
    /// O `state` a devolver em `/complete`. Uso único.
    pub state: String,
}

/// Quem comprou, como o provider informou.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceBuyerDto {
    /// CPF/CNPJ quando o provider entrega.
    pub document: String,
    /// E-mail (frequentemente o anonimizado do provider).
    pub email: String,
    /// Id do comprador no provider.
    pub external_id: String,
    /// Nome.
    pub name: String,
    /// Apelido.
    pub nickname: String,
    /// Telefone.
    pub phone: String,
}

/// O que o provider da conta sabe fazer neste módulo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceCapabilitiesDto {
    /// Delivery de comida: a loja opera o ciclo do pedido (confirmar com
    /// prazo, recusar, preparo, pronto, despacho, cancelar com motivo).
    pub accept_orders: bool,
    /// Anexa a nota ao pedido.
    pub attach_invoice: bool,
    /// O vendedor cancela o pedido no provider, com motivo.
    pub cancel_orders: bool,
    /// O vendedor confirma o despacho com transportadora e rastreio.
    pub confirm_shipment: bool,
    /// Tem taxonomia para consultar ao vivo (prever categoria e listar os
    /// atributos que ela exige). Publicar não implica ter categoria.
    pub discover_categories: bool,
    /// Guarda estoque próprio (Full/FBA) e aceita depósito externo na
    /// política: só com ela o espelho do estoque no provider roda.
    pub external_inventory: bool,
    /// Importa anúncios.
    pub import_listings: bool,
    /// Importa pedidos.
    pub import_orders: bool,
    /// Importa devolução e estorno.
    pub import_returns: bool,
    /// Importa repasses.
    pub import_settlements: bool,
    /// O cardápio aceita a seção de pizza (tamanho, massa, borda e sabor).
    pub menu_pizza: bool,
    /// Autoriza por OAuth.
    pub oauth: bool,
    /// A loja só aparece no provider enquanto o módulo responde por ela.
    pub presence: bool,
    /// Publica anúncio novo (e altera título, preço e situação do que já
    /// publicou).
    pub publish_listings: bool,
    /// Empurra preço.
    pub push_price: bool,
    /// Empurra quantidade.
    pub push_quantity: bool,
    /// Entrega a etiqueta de envio.
    pub shipping_labels: bool,
    /// Abre, fecha e pausa a loja, com horário e tempo de preparo.
    pub store_status: bool,
    /// Recebe webhook.
    pub webhooks: bool,
}

/// Um atributo que a categoria exige.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceCategoryAttributeDto {
    /// Valores permitidos quando é lista.
    pub allowed_values: Vec<MarketplaceCategoryAttributeValueDto>,
    /// Id do atributo no provider.
    pub id: String,
    /// Nome.
    pub name: String,
    /// Obrigatório.
    pub required: bool,
    /// Tipo (`string`, `number`, `list`, `boolean`).
    pub value_type: String,
}

/// Um valor permitido de atributo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceCategoryAttributeValueDto {
    /// Id do valor no provider.
    pub id: String,
    /// Nome.
    pub name: String,
}

/// Atributos da categoria.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceCategoryAttributesDto {
    /// Atributos.
    pub items: Vec<MarketplaceCategoryAttributeDto>,
}

/// Uma categoria sugerida pelo provider.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceCategoryPredictionDto {
    /// Id da categoria no provider.
    pub external_category_id: String,
    /// Nome.
    pub name: String,
    /// Caminho (raiz → folha).
    pub path: Vec<String>,
}

/// Categorias sugeridas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceCategoryPredictionsDto {
    /// Sugestões, mais provável primeiro.
    pub items: Vec<MarketplaceCategoryPredictionDto>,
}

/// Uma entrada da fila morta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceDeadLetterDto {
    /// Conta.
    pub account_id: String,
    /// Quando entrou (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// A última mensagem de erro.
    pub error: String,
    /// Id.
    pub id: String,
    /// O que estava sendo processado. `null` sem detalhe.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payload: Option<Value>,
    /// `sync_operation` | `webhook`.
    pub source: MarketplaceDeadLetterSource,
    /// Id na origem (a operação a reprocessar).
    pub source_id: String,
}

string_enum! {
    /// Origem da falha arquivada: só documenta os valores, o fio é texto.
    pub enum MarketplaceDeadLetterSource {
        SyncOperation = "sync_operation",
        Webhook = "webhook",
    }
}

/// Página da fila morta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceDeadLettersPageDto {
    /// Entradas.
    pub items: Vec<MarketplaceDeadLetterDto>,
    /// Cursor da próxima página. Vazio = acabou.
    pub next_page_token: String,
}

impl crate::Page for MarketplaceDeadLettersPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for MarketplaceDeadLettersPageDto {
    type Item = MarketplaceDeadLetterDto;
    fn into_items(self) -> Vec<MarketplaceDeadLetterDto> {
        self.items
    }
}

string_enum! {
    /// Estado do rascunho de publicação: só documenta os valores, o fio é texto.
    pub enum MarketplaceDraftStatus {
        Draft = "draft",
        Queued = "queued",
        Publishing = "publishing",
        Published = "published",
        Failed = "failed",
    }
}

/// Uma linha do espelho do estoque externo (Full/FBA).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceExternalStockDto {
    /// Conta.
    pub account_id: String,
    /// Variante do `catalog`.
    pub catalog_variant_id: String,
    /// SKU no provider.
    pub external_sku: String,
    /// Último erro ao ajustar. Vazio = sem erro.
    pub last_error: String,
    /// Último movimento `EXTERNAL_SYNC` lançado. Vazio = nenhum.
    pub last_movement_id: String,
    /// Quando o depósito externo foi ajustado. `null` = nunca.
    pub mirrored_at: Option<DateTime<Utc>>,
    /// O que o depósito externo mostra depois do ajuste. Vazio antes do
    /// primeiro espelho.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub mirrored_quantity: Option<Decimal>,
    /// Quando o provider foi lido (RFC 3339).
    pub observed_at: DateTime<Utc>,
    /// O que o provider disse por último (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub observed_quantity: Decimal,
}

/// Página do espelho do estoque externo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceExternalStockPageDto {
    /// Linhas.
    pub items: Vec<MarketplaceExternalStockDto>,
    /// Cursor da próxima página. Vazio = acabou.
    pub next_page_token: String,
}

impl crate::Page for MarketplaceExternalStockPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for MarketplaceExternalStockPageDto {
    type Item = MarketplaceExternalStockDto;
    fn into_items(self) -> Vec<MarketplaceExternalStockDto> {
        self.items
    }
}

/// Uma tarifa cobrada pelo provider.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceFeeDto {
    /// Conta.
    pub account_id: String,
    /// Valor.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Quando cobrou (RFC 3339).
    pub charged_at: Option<DateTime<Utc>>,
    /// Moeda.
    pub currency: String,
    /// Despesa lançada no `pay`. Vazio até lançar.
    pub expense_operation_id: String,
    /// Referência no provider.
    pub external_ref: String,
    /// `sale` | `shipping` | `financing` | `ads` | `other`.
    pub fee_type: MarketplaceFeeType,
    /// Id.
    pub id: String,
    /// Pedido. Vazio para tarifa de conta.
    pub order_id: String,
}

string_enum! {
    /// Tipo de tarifa: só documenta os valores, o fio é texto.
    pub enum MarketplaceFeeType {
        Sale = "sale",
        Shipping = "shipping",
        Financing = "financing",
        Ads = "ads",
        Other = "other",
    }
}

/// Um desconto, taxa ou gorjeta do pedido de comida. Valor decimal em texto,
/// sempre positivo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceFoodAdjustmentDto {
    /// Valor.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Código do provider ou nome da campanha.
    pub code: String,
    /// Descrição.
    pub description: String,
    /// `discount` | `customer_fee` | `tip`.
    pub kind: MarketplaceFoodAdjustmentKind,
    /// Posição da linha no pedido quando `target = item`; 0 sem linha.
    pub line_position: i32,
    /// Quem banca o desconto ou recebe a taxa: `provider` | `merchant` |
    /// `external` | `chain` | `courier`.
    pub party: MarketplaceFoodAdjustmentParty,
    /// `order` | `delivery_fee` | `item`.
    pub target: MarketplaceFoodAdjustmentTarget,
}

string_enum! {
    /// Tipo de ajuste do pedido de comida: só documenta os valores, o fio é texto.
    pub enum MarketplaceFoodAdjustmentKind {
        Discount = "discount",
        CustomerFee = "customer_fee",
        Tip = "tip",
    }
}

string_enum! {
    /// Quem banca o desconto ou recebe a taxa: só documenta os valores, o fio é texto.
    pub enum MarketplaceFoodAdjustmentParty {
        Provider = "provider",
        Merchant = "merchant",
        External = "external",
        Chain = "chain",
        Courier = "courier",
    }
}

string_enum! {
    /// Sobre o que o ajuste incide: só documenta os valores, o fio é texto.
    pub enum MarketplaceFoodAdjustmentTarget {
        Order = "order",
        DeliveryFee = "delivery_fee",
        Item = "item",
    }
}

string_enum! {
    /// Tipo de alternativa oferecida na disputa: só documenta os valores, o fio é texto.
    pub enum MarketplaceFoodAlternativeKind {
        Refund = "refund",
        Benefit = "benefit",
        AdditionalTime = "additional_time",
    }
}

/// Um motivo de cancelamento que o provider aceita para o pedido.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceFoodCancellationReasonDto {
    /// Código, para `cancellation_code`.
    pub code: String,
    /// Texto para a pessoa escolher.
    pub description: String,
}

/// Os motivos de cancelamento do pedido agora. Vazio para pedido terminado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceFoodCancellationReasonsDto {
    /// Motivos.
    pub items: Vec<MarketplaceFoodCancellationReasonDto>,
}

string_enum! {
    /// Um comando da cozinha sobre o pedido de delivery.
    pub enum MarketplaceFoodCommand {
        Confirm = "confirm",
        StartPreparation = "start_preparation",
        ReadyToPickup = "ready_to_pickup",
        Dispatch = "dispatch",
        Conclude = "conclude",
        RequestCancellation = "request_cancellation",
    }
}

string_enum! {
    /// Como a loja aceita o pedido.
    pub enum MarketplaceFoodConfirmMethod {
        AppAndApi = "app_and_api",
        ApiOnly = "api_only",
    }
}

/// Uma alternativa que a loja pode oferecer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceFoodDisputeAlternativeDto {
    /// Minutos a mais que podem ser oferecidos.
    pub additional_minutes: Vec<i32>,
    /// Motivos aceitos para o atraso.
    pub additional_time_reasons: Vec<String>,
    /// Id da alternativa (vai em `alternative_id`).
    pub id: String,
    /// `refund` | `benefit` | `additional_time`.
    pub kind: MarketplaceFoodAlternativeKind,
    /// Teto do valor (decimal em texto); vazio quando o provider não diz.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub max_amount: Option<Decimal>,
}

string_enum! {
    /// A resposta da loja à disputa do cliente.
    pub enum MarketplaceFoodDisputeAnswer {
        Accept = "accept",
        Reject = "reject",
        Alternative = "alternative",
    }
}

/// Uma disputa do pedido de delivery: o cliente pediu cancelamento ou
/// reembolso, e a loja responde com prazo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceFoodDisputeDto {
    /// `true` quando a loja ainda pode responder.
    pub answerable: bool,
    /// Quando chegou (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Id no provider.
    pub external_id: String,
    /// Id.
    pub id: String,
    /// `cancellation` | `refund` | `item_change` | `other`.
    pub kind: MarketplaceFoodDisputeKind,
    /// O que a loja pode responder, na listagem; ausente na resposta de
    /// `answer`.
    pub options: Option<MarketplaceFoodDisputeOptionsDto>,
    /// Pedido.
    pub order_id: String,
    /// O que o provider mandou a mais (alternativas, itens), em JSON.
    pub provider_metadata_json: String,
    /// O texto do cliente.
    pub reason: String,
    /// Valor pedido no reembolso (decimal em texto); vazio quando não há.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub requested_amount: Option<Decimal>,
    /// Até quando a loja responde (RFC 3339); `null` quando o provider não diz.
    pub respond_until: Option<DateTime<Utc>>,
    /// Quando a loja respondeu.
    pub responded_at: Option<DateTime<Utc>>,
    /// A resposta da loja (`accept`, `reject` ou o código do motivo).
    pub response_code: String,
    /// `open` | `accepted` | `rejected` | `alternative_offered` | `expired` |
    /// `closed`.
    pub status: MarketplaceFoodDisputeStatus,
    /// O que o provider faz sem resposta: `accept` | `reject` | vazio.
    pub timeout_action: String,
}

string_enum! {
    /// Tipo de disputa do pedido de comida: só documenta os valores, o fio é texto.
    pub enum MarketplaceFoodDisputeKind {
        Cancellation = "cancellation",
        Refund = "refund",
        ItemChange = "item_change",
        Other = "other",
    }
}

/// O que a loja pode responder a uma disputa. Lista vazia: sem restrição.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceFoodDisputeOptionsDto {
    /// Códigos aceitos no aceite (iFood: `acceptCancellationReasons`).
    pub accept_reasons: Vec<String>,
    /// Alternativas que a loja pode oferecer.
    pub alternatives: Vec<MarketplaceFoodDisputeAlternativeDto>,
    /// Códigos aceitos na recusa (iFood: `negotiationReasons`).
    pub reject_reasons: Vec<String>,
}

string_enum! {
    /// Estado da disputa: só documenta os valores, o fio é texto.
    pub enum MarketplaceFoodDisputeStatus {
        Open = "open",
        Accepted = "accepted",
        Rejected = "rejected",
        AlternativeOffered = "alternative_offered",
        Expired = "expired",
        Closed = "closed",
    }
}

/// As disputas do pedido, a mais nova primeiro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceFoodDisputesDto {
    /// Disputas.
    pub items: Vec<MarketplaceFoodDisputeDto>,
}

string_enum! {
    /// Por onde chegam os eventos da loja: só documenta os valores, o fio é texto.
    pub enum MarketplaceFoodEventChannel {
        Webhook = "webhook",
        Polling = "polling",
    }
}

string_enum! {
    /// O passo que um comando em voo espera no pedido de comida: só
    /// documenta os valores, o fio é texto. Vazio = nenhum comando em voo.
    pub enum MarketplaceFoodExpectedOperationStatus {
        Confirmed = "confirmed",
        Preparing = "preparing",
        Ready = "ready",
        Dispatched = "dispatched",
        Concluded = "concluded",
        Cancelled = "cancelled",
        Empty = "",
    }
}

/// Onde está a leitura do financeiro da loja.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceFoodFinanceStateDto {
    /// Por que a última falhou. Vazio quando deu certo.
    pub error: String,
    /// Próxima leitura (RFC 3339).
    pub next_sync_at: Option<DateTime<Utc>>,
    /// Última leitura que deu certo (RFC 3339).
    pub synced_at: Option<DateTime<Utc>>,
}

/// O que a leitura do financeiro fez.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceFoodFinanceSyncDto {
    /// Lançamentos lidos.
    #[serde(with = "crate::wire::exact")]
    pub events: i64,
    /// Repasses novos.
    #[serde(with = "crate::wire::exact")]
    pub new_settlements: i64,
    /// Transferências conferidas.
    pub payouts: Vec<MarketplaceFoodPayoutDto>,
    /// Repasses gravados.
    #[serde(with = "crate::wire::exact")]
    pub settlements: i64,
    /// Repasses de pedido que o módulo ainda não tem.
    #[serde(with = "crate::wire::exact")]
    pub unknown_orders: i64,
    /// Primeiro dia lido (YYYY-MM-DD, data da loja).
    pub window_begin: String,
    /// Último dia lido.
    pub window_end: String,
}

string_enum! {
    /// Como o pedido de comida chega ao cliente: só documenta os valores, o fio é texto.
    pub enum MarketplaceFoodFulfillment {
        Delivery = "delivery",
        Takeout = "takeout",
        DineIn = "dine_in",
    }
}

/// Um complemento escolhido numa linha do pedido de comida. Valores decimais
/// em texto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceFoodLineOptionDto {
    /// Grupo, como o cliente viu (Molho, Borda). Vazio quando o provider
    /// não diz.
    pub group_name: String,
    /// Id do complemento (Snowflake string).
    pub id: String,
    /// Nome, como o cliente viu.
    pub name: String,
    /// A mãe: `lines[].id` ou o `id` de outro complemento.
    pub parent_line_id: String,
    /// Quantidade por unidade da mãe.
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Preço de uma unidade.
    #[serde(with = "crate::wire::exact")]
    pub unit_price: Decimal,
}

string_enum! {
    /// Passo da cozinha no pedido de comida: só documenta os valores, o fio é texto.
    pub enum MarketplaceFoodOperationStatus {
        Placed = "placed",
        Confirmed = "confirmed",
        Preparing = "preparing",
        Ready = "ready",
        Dispatched = "dispatched",
        Concluded = "concluded",
        Cancelled = "cancelled",
    }
}

/// O pedido de delivery de comida: o passo da cozinha, o prazo de aceite e o
/// comando em voo. Instantes em RFC 3339; `null` = não se aplica.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceFoodOrderDto {
    /// Até quando a loja pode aceitar. Passou disso, o provider cancela e
    /// pune a loja. RFC 3339.
    pub accept_deadline_at: DateTime<Utc>,
    /// Descontos, taxas e gorjetas, com quem banca ou recebe.
    pub adjustments: Vec<MarketplaceFoodAdjustmentDto>,
    /// `merchant` | `customer` | `provider` | `courier` | `system`.
    pub cancel_origin: String,
    /// Motivo do cancelamento.
    pub cancel_reason: String,
    /// Código do motivo do cancelamento.
    pub cancel_reason_code: String,
    /// Quando foi cancelado.
    pub cancelled_at: Option<DateTime<Utc>>,
    /// Quando a loja aceitou.
    pub confirmed_at: Option<DateTime<Utc>>,
    /// Observação do cliente.
    pub customer_notes: String,
    /// `provider` | `merchant`. Só a loja que entrega despacha.
    pub delivered_by: String,
    /// Código curto que a cozinha e o entregador falam.
    pub display_code: String,
    /// Até quando o evento é esperado. `null` sem comando em voo.
    pub expected_by: Option<DateTime<Utc>>,
    /// O passo que um comando enviado espera, enquanto o evento do provider
    /// não chega: `confirmed` | `preparing` | `ready` | `dispatched` |
    /// `concluded` | `cancelled`. Vazio = nenhum comando em voo.
    pub expected_operation_status: MarketplaceFoodExpectedOperationStatus,
    /// `delivery` | `takeout` | `dine_in`.
    pub fulfillment: MarketplaceFoodFulfillment,
    /// Pedido de teste do provider: nunca vira venda.
    pub is_test: bool,
    /// Complementos escolhidos em cada linha, na ordem do provider. A árvore
    /// sai de `parent_line_id`: a mãe é uma linha do pedido ou outro
    /// complemento.
    pub line_options: Vec<MarketplaceFoodLineOptionDto>,
    /// O cliente pediu talheres.
    pub needs_cutlery: bool,
    /// `placed` | `confirmed` | `preparing` | `ready` | `dispatched` |
    /// `concluded` | `cancelled`.
    pub operation_status: MarketplaceFoodOperationStatus,
    /// Meios de pagamento: o que foi pago no app e o que a loja cobra na
    /// entrega (com o troco).
    pub payments: Vec<MarketplaceFoodPaymentDto>,
    /// Código de coleta que o entregador do provider mostra no balcão.
    /// Vazio fora da entrega do provider.
    pub pickup_code: String,
    /// Quando o preparo deve começar.
    pub preparation_start_at: Option<DateTime<Utc>>,
    /// Início da janela do pedido agendado.
    pub scheduled_start_at: Option<DateTime<Utc>>,
}

string_enum! {
    /// Quem pausou a loja: só documenta os valores, o fio é texto.
    pub enum MarketplaceFoodPauseOrigin {
        Operator = "operator",
        Provider = "provider",
        Policy = "policy",
    }
}

string_enum! {
    /// Estado da pausa da loja: só documenta os valores, o fio é texto.
    pub enum MarketplaceFoodPauseStatus {
        Requested = "requested",
        Active = "active",
        Ended = "ended",
        Cancelled = "cancelled",
        Failed = "failed",
    }
}

/// Um meio de pagamento do pedido de comida. Valores decimais em texto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceFoodPaymentDto {
    /// Valor.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Bandeira do cartão.
    pub card_brand: String,
    /// Dinheiro: para quanto levar troco. Vazio sem troco.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub change_for: Option<Decimal>,
    /// Moeda ISO 4217.
    pub currency: String,
    /// `credit` | `debit` | `pix` | `cash` | `meal_voucher` | `food_voucher`
    /// | `digital_wallet` | `gift_card` | `bnpl` | `other`.
    pub method: MarketplaceFoodPaymentMethod,
    /// `true` = pago no app; `false` = a loja cobra na entrega.
    pub prepaid: bool,
    /// Como o provider escreveu o meio.
    pub provider_method: String,
    /// Nome da carteira digital.
    pub wallet_name: String,
}

string_enum! {
    /// Meio de pagamento do pedido de comida: só documenta os valores, o fio é texto.
    pub enum MarketplaceFoodPaymentMethod {
        Credit = "credit",
        Debit = "debit",
        Pix = "pix",
        Cash = "cash",
        MealVoucher = "meal_voucher",
        FoodVoucher = "food_voucher",
        DigitalWallet = "digital_wallet",
        GiftCard = "gift_card",
        Bnpl = "bnpl",
        Other = "other",
    }
}

/// Uma transferência da semana do delivery (o repasse do iFood), conferida
/// contra os repasses por pedido que ela cobre.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceFoodPayoutDto {
    /// Conta.
    pub account_id: String,
    /// Valor que o provider diz ter pago.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Última conferência (RFC 3339).
    pub checked_at: Option<DateTime<Utc>>,
    /// Criação (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Moeda.
    pub currency: String,
    /// `amount - settlements_total`. Zero é a conciliação fechada; diferente
    /// de zero é para alguém olhar (nada é ajustado sozinho).
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub difference: Option<Decimal>,
    /// Dia prometido do pagamento (RFC 3339).
    pub expected_at: Option<DateTime<Utc>>,
    /// Id no provider.
    pub external_id: String,
    /// Id.
    pub id: String,
    /// Dia em que caiu (RFC 3339). `null` enquanto não pago.
    pub paid_at: Option<DateTime<Utc>>,
    /// Documento de quem recebe.
    pub payee_document: String,
    /// Último dia apurado.
    pub period_end: String,
    /// Primeiro dia apurado (YYYY-MM-DD, data da loja).
    pub period_start: String,
    /// Quantos repasses por pedido a transferência cobre.
    #[serde(with = "crate::wire::exact")]
    pub settlements_count: i64,
    /// Soma do líquido dos repasses ligados, na última conferência.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub settlements_total: Option<Decimal>,
    /// `scheduled` | `paid` | `cancelled` | `other`.
    pub status: MarketplaceFoodPayoutStatus,
}

/// O que uma transferência paga, do ponto de vista do extrato do banco: as
/// operações de baixa que vão em `financial_operation_ids` de
/// `POST /v1/pay/reconciliations` para conciliar o crédito da semana num grupo
/// só.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceFoodPayoutOperationsDto {
    /// Repasses de líquido zero ou negativo (o estorno do pedido pago),
    /// fechados sem baixa: a transferência veio menor por eles.
    #[serde(with = "crate::wire::exact")]
    pub debit_count: i64,
    /// Soma do líquido desses repasses (zero ou negativa).
    #[serde(with = "crate::wire::exact")]
    pub debit_total: Decimal,
    /// Operações de baixa dos repasses ligados (até 500), em ordem do repasse.
    pub financial_operation_ids: Vec<String>,
    /// A transferência.
    pub payout: MarketplaceFoodPayoutDto,
    /// Repasses de líquido positivo que ainda esperam a baixa: enquanto houver,
    /// a soma das baixas fica abaixo do crédito.
    #[serde(with = "crate::wire::exact")]
    pub pending_count: i64,
    /// Mais repasses com baixa que o teto: a lista não cobre a semana.
    pub truncated: bool,
}

string_enum! {
    /// Estado do repasse do delivery: só documenta os valores, o fio é texto.
    pub enum MarketplaceFoodPayoutStatus {
        Scheduled = "scheduled",
        Paid = "paid",
        Cancelled = "cancelled",
        Other = "other",
    }
}

/// Página de transferências, com o estado da leitura.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceFoodPayoutsPageDto {
    /// Transferências, mais recente primeiro.
    pub items: Vec<MarketplaceFoodPayoutDto>,
    /// Cursor da próxima página. Vazio = acabou.
    pub next_page_token: String,
    /// A leitura do financeiro.
    pub state: MarketplaceFoodFinanceStateDto,
}

impl crate::Page for MarketplaceFoodPayoutsPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for MarketplaceFoodPayoutsPageDto {
    type Item = MarketplaceFoodPayoutDto;
    fn into_items(self) -> Vec<MarketplaceFoodPayoutDto> {
        self.items
    }
}

/// A loja de delivery da conta: se está aberta e por quê. Instantes em
/// RFC 3339; `null` = ainda não houve.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceFoodStoreDto {
    /// Conta.
    pub account_id: String,
    /// Como a loja aceita o pedido (`app_and_api` | `api_only`); vazio até
    /// alguém escolher pela Ferrazio. Só no provider que deixa escolher (a
    /// 99Food).
    pub confirm_method: String,
    /// `webhook` | `polling`: por onde chegam os eventos.
    pub event_channel: MarketplaceFoodEventChannel,
    /// A semana, por dia e hora.
    pub hours: Vec<MarketplaceFoodStoreShiftDto>,
    /// A semana mudou e ainda não foi escrita no provider.
    pub hours_dirty: bool,
    /// Última escrita da semana no provider.
    pub hours_pushed_at: Option<DateTime<Utc>>,
    /// As pausas que ainda valem (`requested`, `active`).
    pub pauses: Vec<MarketplaceFoodStorePauseDto>,
    /// A Ferrazio declara a loja online ao provider.
    pub presence_enabled: bool,
    /// O status como o provider escreveu.
    pub provider_store_status: String,
    /// `open` | `paused` | `closed` | `unknown`.
    pub store_status: MarketplaceFoodStoreStatus,
    /// Última leitura do status no provider.
    pub store_status_checked_at: Option<DateTime<Utc>>,
    /// Por que está fechada, nas palavras do provider.
    pub store_status_reason: String,
    /// Fuso da loja (IANA).
    pub timezone: String,
}

/// Uma pausa da loja. Instantes em RFC 3339.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceFoodStorePauseDto {
    /// Conta.
    pub account_id: String,
    /// Fim (RFC 3339).
    pub ends_at: DateTime<Utc>,
    /// Id da pausa no provider. Vazio enquanto ele não respondeu.
    pub external_id: String,
    /// Id da pausa.
    pub id: String,
    /// Por que falhou.
    pub last_error: String,
    /// `operator` | `provider` (criada no portal do provider) | `policy`.
    pub origin: MarketplaceFoodPauseOrigin,
    /// Motivo.
    pub reason: String,
    /// Início (RFC 3339).
    pub starts_at: DateTime<Utc>,
    /// `requested` (gravada, sem resposta do provider) | `active` | `ended` |
    /// `cancelled` (encerrada antes do fim) | `failed`.
    pub status: MarketplaceFoodPauseStatus,
}

/// Um turno da semana da loja.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceFoodStoreShiftDto {
    /// 1 (segunda) a 7 (domingo).
    pub day_of_week: i32,
    /// Quantos minutos fica aberta, de 1 a 1440. Pode passar da meia-noite.
    pub duration_minutes: i32,
    /// Hora de abrir, `HH:MM`, no fuso da loja.
    pub opens_at: String,
}

impl MarketplaceFoodStoreShiftDto {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(day_of_week: i32, duration_minutes: i32, opens_at: impl Into<String>) -> Self {
        Self {
            day_of_week,
            duration_minutes,
            opens_at: opens_at.into(),
        }
    }
}

string_enum! {
    /// Situação da loja no provider: só documenta os valores, o fio é texto.
    pub enum MarketplaceFoodStoreStatus {
        Open = "open",
        Paused = "paused",
        Closed = "closed",
        Unknown = "unknown",
    }
}

string_enum! {
    /// Quem manda no estoque do anúncio: só documenta os valores, o fio é texto.
    pub enum MarketplaceInventoryAuthority {
        Stock = "stock",
        Provider = "provider",
    }
}

string_enum! {
    /// Estado da nota no provider: só documenta os valores, o fio é texto.
    pub enum MarketplaceInvoiceStatus {
        Pending = "pending",
        Attached = "attached",
        Failed = "failed",
        Unsupported = "unsupported",
    }
}

string_enum! {
    /// Quando a nota automática sai: só documenta os valores, o fio é texto.
    pub enum MarketplaceInvoiceTrigger {
        Projection = "projection",
        ReadyToShip = "ready_to_ship",
    }
}

/// A sugestão de uma variação de anúncio sem vínculo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceLinkSuggestionDto {
    /// O anúncio.
    pub listing_id: String,
    /// A variação.
    pub listing_variant_id: String,
    /// Até 3, da maior nota para a menor. Vazio = sem par no catálogo.
    pub options: Vec<MarketplaceLinkSuggestionOptionDto>,
    /// A variante que já vem marcada. Vazio = todas as opções foram marcadas
    /// para outra linha de nota maior (ou não há opção).
    pub pick: String,
}

/// Uma variante do catálogo sugerida.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceLinkSuggestionOptionDto {
    /// A variante do catálogo (snowflake em texto).
    pub catalog_variant_id: String,
    /// GTIN da variante. Vazio = sem.
    pub gtin: String,
    /// Nome da variante.
    pub name: String,
    /// O produto dela. Vazio = o catálogo não mandou.
    pub product_id: String,
    /// Por que a nota.
    pub reason: MarketplaceLinkSuggestionReason,
    /// De 0 a 100.
    pub score: i32,
    /// SKU da variante. Vazio = sem.
    pub sku: String,
}

string_enum! {
    /// Por que a nota: só documenta os valores, o fio é texto.
    pub enum MarketplaceLinkSuggestionReason {
        Gtin = "gtin",
        Sku = "sku",
        SkuPartial = "sku_partial",
        Name = "name",
    }
}

/// Uma página da sugestão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceLinkSuggestionsPageDto {
    /// Quantas variantes do catálogo foram comparadas.
    pub candidates: i32,
    /// Uma por variação sem vínculo, na ordem da listagem de anúncios.
    pub items: Vec<MarketplaceLinkSuggestionDto>,
    /// Cursor da próxima página. Vazio = acabou.
    pub next_page_token: String,
    /// A conta ou o catálogo passou do teto (10 mil) e parte ficou de fora da
    /// comparação.
    pub truncated: bool,
}

impl crate::Page for MarketplaceLinkSuggestionsPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for MarketplaceLinkSuggestionsPageDto {
    type Item = MarketplaceLinkSuggestionDto;
    fn into_items(self) -> Vec<MarketplaceLinkSuggestionDto> {
        self.items
    }
}

/// Um anúncio, com as variações.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceListingDto {
    /// Conta.
    pub account_id: String,
    /// Criação (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Moeda.
    pub currency: String,
    /// Categoria no provider.
    pub external_category_id: String,
    /// Id no provider (`MLB123...`).
    pub external_id: String,
    /// Id.
    pub id: String,
    /// Ids dos arquivos do `archive` que guardam essas imagens.
    ///
    /// ⚠️ **Referência, nunca cópia**: o binário mora no cofre de arquivos e
    /// é lido por `/v1/files/{id}`. Vazio até o worker baixar; mais curto que
    /// `image_urls` quando alguma imagem falhou ou foi recusada.
    pub image_file_ids: Vec<String>,
    /// URLs das imagens no provider, na ordem dele.
    ///
    /// Vazio quando o provider não expõe imagem no detalhe do anúncio.
    pub image_urls: Vec<String>,
    /// Última leitura do provider (RFC 3339).
    pub last_sync_at: Option<DateTime<Utc>>,
    /// Quantidade que o provider diz ter.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub observed_quantity: Option<Decimal>,
    /// Link do anúncio.
    pub permalink: String,
    /// Preço (decimal em texto).
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub price: Option<Decimal>,
    /// O status como o provider o escreveu.
    pub provider_status: String,
    /// `active` | `paused` | `closed` | `under_review` | `other`.
    pub status: MarketplaceListingStatus,
    /// Título.
    pub title: String,
    /// Última alteração (RFC 3339).
    pub updated_at: Option<DateTime<Utc>>,
    /// Variações.
    pub variants: Vec<MarketplaceListingVariantDto>,
}

string_enum! {
    /// Estado do anúncio: só documenta os valores, o fio é texto.
    pub enum MarketplaceListingStatus {
        Active = "active",
        Paused = "paused",
        Closed = "closed",
        UnderReview = "under_review",
        Other = "other",
    }
}

string_enum! {
    /// Estado pedido na edição do anúncio: só documenta os valores, o fio é texto.
    pub enum MarketplaceListingStatusChange {
        Active = "active",
        Paused = "paused",
        Closed = "closed",
    }
}

/// Uma variação de anúncio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceListingVariantDto {
    /// Atributos legíveis (`Cor: Azul`).
    pub attributes: Vec<String>,
    /// Variante do catálogo. Vazio até vincular.
    pub catalog_variant_id: String,
    /// SKU do vendedor no provider.
    pub external_sku: String,
    /// Id da variação no provider. Vazio quando o anúncio não tem variação.
    pub external_variant_id: String,
    /// GTIN.
    pub gtin: String,
    /// Id.
    pub id: String,
    /// 0-100. 100 quando manual.
    pub link_confidence: i32,
    /// `imported` | `manual` | `published`. Vazio sem vínculo.
    pub link_origin: String,
    /// Quando vinculou (RFC 3339).
    pub linked_at: Option<DateTime<Utc>>,
    /// Anúncio.
    pub listing_id: String,
    /// Quantidade que o provider diz ter.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub observed_quantity: Option<Decimal>,
    /// Preço (decimal em texto).
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub price: Option<Decimal>,
    /// Desvínculo esperando o canal confirmar saldo zero ("zerando no
    /// canal"). Preenchido, o vínculo ainda vale.
    pub unlink_requested_at: Option<DateTime<Utc>>,
    /// Por que o último desvínculo não zerou o canal:
    /// `provider_cannot_push_quantity` | `quantity_push_disabled` |
    /// `account_disconnected`. `null` no resto.
    pub unlink_warning: Option<String>,
    /// Quando o último desvínculo saiu sem zerar o canal.
    pub unlinked_without_zero_at: Option<DateTime<Utc>>,
}

/// Página de anúncios.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceListingsPageDto {
    /// Anúncios.
    pub items: Vec<MarketplaceListingDto>,
    /// Cursor da próxima página. Vazio = acabou.
    pub next_page_token: String,
}

impl crate::Page for MarketplaceListingsPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for MarketplaceListingsPageDto {
    type Item = MarketplaceListingDto;
    fn into_items(self) -> Vec<MarketplaceListingDto> {
        self.items
    }
}

string_enum! {
    /// Tipo de logística do envio: só documenta os valores, o fio é texto.
    pub enum MarketplaceLogisticType {
        Fulfillment = "fulfillment",
        Dropoff = "dropoff",
        Pickup = "pickup",
        SelfService = "self_service",
        Other = "other",
    }
}

string_enum! {
    /// Quem aceita o pedido de comida: só documenta os valores, o fio é texto.
    pub enum MarketplaceOrderAcceptance {
        Manual = "manual",
        Auto = "auto",
    }
}

/// O espelho de um pedido do provider.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceOrderDto {
    /// Conta.
    pub account_id: String,
    /// Comprador.
    pub buyer: MarketplaceBuyerDto,
    /// Criação (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Moeda.
    pub currency: String,
    /// Id do pedido no provider.
    pub external_id: String,
    /// O lado delivery de comida do pedido. `null` fora do delivery.
    pub food: Option<MarketplaceFoodOrderDto>,
    /// Id.
    pub id: String,
    /// Última leitura do provider (RFC 3339).
    pub last_sync_at: Option<DateTime<Utc>>,
    /// Linhas.
    pub lines: Vec<MarketplaceOrderLineDto>,
    /// Quando foi feito (RFC 3339).
    pub ordered_at: Option<DateTime<Utc>>,
    /// Agrupador do provider (carrinho).
    pub pack_id: String,
    /// Quando foi pago (RFC 3339).
    pub paid_at: Option<DateTime<Utc>>,
    /// Ids de pagamento no provider.
    pub payment_refs: Vec<String>,
    /// Por que a projeção falhou.
    pub projection_error: String,
    /// `pending` | `unmapped` | `projected` | `failed` | `skipped`.
    pub projection_status: MarketplaceProjectionStatus,
    /// O status como o provider o escreveu.
    pub provider_status: String,
    /// A venda no `catalog`. Vazio até projetar.
    pub sale_id: String,
    /// Endereço de entrega como o provider informou. `null` sem endereço.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shipping_address: Option<Value>,
    /// Frete.
    #[serde(with = "crate::wire::exact")]
    pub shipping_amount: Decimal,
    /// `created` | `paid` | `shipped` | `delivered` | `cancelled` | `returned` | `other`.
    pub status: MarketplaceOrderStatus,
    /// Total.
    #[serde(with = "crate::wire::exact")]
    pub total_amount: Decimal,
    /// Atualização (RFC 3339).
    pub updated_at: Option<DateTime<Utc>>,
}

/// Um evento do histórico do pedido.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceOrderEventDto {
    /// `received` | `projected` | `projection_failed` | `unmapped` | `cancelled`
    /// | `shipment.updated` | `invoice` | `invoice.attached` |...
    pub event_type: String,
    /// Status anterior, quando o evento é transição.
    pub from_status: String,
    /// Id.
    pub id: String,
    /// Quando (RFC 3339).
    pub occurred_at: DateTime<Utc>,
    /// Pedido.
    pub order_id: String,
    /// Detalhe. `null` sem detalhe.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payload: Option<Value>,
    /// Status novo.
    pub to_status: String,
}

/// Página de eventos do pedido.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceOrderEventsPageDto {
    /// Eventos.
    pub items: Vec<MarketplaceOrderEventDto>,
    /// Cursor da próxima página. Vazio = acabou.
    pub next_page_token: String,
}

impl crate::Page for MarketplaceOrderEventsPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for MarketplaceOrderEventsPageDto {
    type Item = MarketplaceOrderEventDto;
    fn into_items(self) -> Vec<MarketplaceOrderEventDto> {
        self.items
    }
}

/// O dinheiro de um pedido: bruto, tarifas, líquido, devoluções.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceOrderFinancialsDto {
    /// Tarifas conhecidas (esperadas e confirmadas).
    pub fees: Vec<MarketplaceFeeDto>,
    /// Tarifas.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub fees_amount: Option<Decimal>,
    /// Bruto. Vazio sem repasse ainda.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub gross_amount: Option<Decimal>,
    /// Líquido.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub net_amount: Option<Decimal>,
    /// Pedido.
    pub order_id: String,
    /// Resíduos de repasse, o mais novo primeiro.
    pub residues: Vec<MarketplaceSettlementResidueDto>,
    /// Devoluções.
    pub returns: Vec<MarketplaceOrderReturnDto>,
    /// Repasse que fechou o pedido.
    pub settlement_id: String,
    /// Atualização (RFC 3339).
    pub updated_at: Option<DateTime<Utc>>,
}

/// Uma nota do pedido e o estado do anexo no provider.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceOrderInvoiceDto {
    /// Chave de acesso, quando autorizada.
    pub access_key: String,
    /// Quando anexou (RFC 3339).
    pub attached_at: Option<DateTime<Utc>>,
    /// Criação (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Por que o anexo falhou.
    pub error_message: String,
    /// Documento no `fiscal`.
    pub fiscal_document_id: String,
    /// Pedido.
    pub order_id: String,
    /// `pending` | `attached` | `failed` | `unsupported`.
    pub status: MarketplaceInvoiceStatus,
}

/// Notas do pedido.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceOrderInvoicesDto {
    /// Notas.
    pub items: Vec<MarketplaceOrderInvoiceDto>,
}

/// Uma linha do pedido.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceOrderLineDto {
    /// Variante do catálogo resolvida. Vazio = linha sem vínculo.
    pub catalog_variant_id: String,
    /// Id do item no provider.
    pub external_item_id: String,
    /// SKU do vendedor no provider.
    pub external_sku: String,
    /// Id da variação no provider.
    pub external_variant_id: String,
    /// Id.
    pub id: String,
    /// Anúncio espelhado. Vazio quando o anúncio não foi importado.
    pub listing_id: String,
    /// Variação do anúncio.
    pub listing_variant_id: String,
    /// Pedido.
    pub order_id: String,
    /// Quantidade.
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Reserva no `stock`. Vazio até projetar.
    pub reservation_id: String,
    /// Título como vendido.
    pub title: String,
    /// Preço unitário.
    #[serde(with = "crate::wire::exact")]
    pub unit_price: Decimal,
}

/// Uma devolução.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceOrderReturnDto {
    /// Criação (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Id no provider.
    pub external_id: String,
    /// Id.
    pub id: String,
    /// Abertura (RFC 3339).
    pub opened_at: Option<DateTime<Utc>>,
    /// Pedido.
    pub order_id: String,
    /// Motivo.
    pub reason: String,
    /// Valor reembolsado.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub refund_amount: Option<Decimal>,
    /// Estorno no `pay`. Vazio até reembolsar.
    pub refund_operation_id: String,
    /// `opened` | `in_transit` | `received` | `refunded` | `closed` | `other`.
    pub status: MarketplaceReturnStatus,
    /// Entrada de devolução no `stock`. Vazio até receber.
    pub stock_receipt_id: String,
    /// Atualização (RFC 3339).
    pub updated_at: Option<DateTime<Utc>>,
}

string_enum! {
    /// Estado do pedido: só documenta os valores, o fio é texto.
    pub enum MarketplaceOrderStatus {
        Created = "created",
        Paid = "paid",
        Shipped = "shipped",
        Delivered = "delivered",
        Cancelled = "cancelled",
        Returned = "returned",
        Other = "other",
    }
}

/// Página de pedidos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceOrdersPageDto {
    /// Pedidos.
    pub items: Vec<MarketplaceOrderDto>,
    /// Cursor da próxima página. Vazio = acabou.
    pub next_page_token: String,
}

impl crate::Page for MarketplaceOrdersPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for MarketplaceOrdersPageDto {
    type Item = MarketplaceOrderDto;
    fn into_items(self) -> Vec<MarketplaceOrderDto> {
        self.items
    }
}

string_enum! {
    /// Projeção do pedido em venda: só documenta os valores, o fio é texto.
    pub enum MarketplaceProjectionStatus {
        Pending = "pending",
        Unmapped = "unmapped",
        Projected = "projected",
        Failed = "failed",
        Skipped = "skipped",
    }
}

string_enum! {
    /// Provider da conta: só documenta os valores, o fio é texto.
    pub enum MarketplaceProvider {
        Mercadolivre = "mercadolivre",
        Shopee = "shopee",
        Amazon = "amazon",
        Shopify = "shopify",
        Tiktokshop = "tiktokshop",
        Shein = "shein",
        Whatsappcatalog = "whatsappcatalog",
        Magalu = "magalu",
        Ifood = "ifood",
        V99food = "99food",
    }
}

/// Uma ferramenta do módulo, antes de existir conta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceProviderDto {
    /// O que a ferramenta faz. É o mesmo em qualquer ambiente.
    pub capabilities: MarketplaceCapabilitiesDto,
    /// Tem aplicação registrada neste ambiente. ⚠️ `false` significa que o
    /// `POST /v1/marketplace/accounts` deste provider responde **412**: a tela
    /// desliga o botão em vez de deixar o cliente descobrir no clique.
    pub configured: bool,
    /// A marca como ela se escreve.
    pub label: String,
    /// Valor aceito no cadastro (`mercadolivre`, `whatsappcatalog`).
    pub provider: String,
}

/// A lista das ferramentas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceProvidersDto {
    /// Uma linha por ferramenta, na ordem do roadmap do módulo.
    pub items: Vec<MarketplaceProviderDto>,
}

/// O que uma pessoa escreve num rascunho de anúncio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplacePublishDraftBody {
    /// Atributos da categoria, como objeto JSON livre.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attributes: Option<Value>,
    /// Variante do `catalog` que vira anúncio.
    pub catalog_variant_id: String,
    /// Moeda (`BRL`).
    pub currency: String,
    /// Descrição.
    pub description: String,
    /// Categoria no provider. Ausente = o serviço recusa a fila até preencher.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub external_category_id: Nullable<String>,
    /// GTIN/EAN.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub gtin: Nullable<String>,
    /// URLs públicas das imagens.
    pub images: Vec<String>,
    /// Preço (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub price: Decimal,
    /// Quantidade inicial (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// SKU do vendedor no provider.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub sku: Nullable<String>,
    /// Título no provider.
    pub title: String,
}

impl MarketplacePublishDraftBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(required: MarketplacePublishDraftBodyRequired) -> Self {
        Self {
            catalog_variant_id: required.catalog_variant_id,
            currency: required.currency,
            description: required.description,
            images: required.images,
            price: required.price,
            quantity: required.quantity,
            title: required.title,
            attributes: None,
            external_category_id: Nullable::Absent,
            gtin: Nullable::Absent,
            sku: Nullable::Absent,
        }
    }

    /// Preenche `attributes`.
    #[must_use]
    #[inline]
    pub fn attributes(mut self, attributes: Value) -> Self {
        self.attributes = Some(attributes);
        self
    }

    /// Preenche `external_category_id`.
    #[must_use]
    #[inline]
    pub fn external_category_id(
        mut self,
        external_category_id: impl Into<Nullable<String>>,
    ) -> Self {
        self.external_category_id = external_category_id.into();
        self
    }

    /// Preenche `gtin`.
    #[must_use]
    #[inline]
    pub fn gtin(mut self, gtin: impl Into<Nullable<String>>) -> Self {
        self.gtin = gtin.into();
        self
    }

    /// Preenche `sku`.
    #[must_use]
    #[inline]
    pub fn sku(mut self, sku: impl Into<Nullable<String>>) -> Self {
        self.sku = sku.into();
        self
    }
}

/// Campos obrigatórios de [`MarketplacePublishDraftBody`].
#[derive(Debug, Clone, PartialEq)]
pub struct MarketplacePublishDraftBodyRequired {
    /// Variante do `catalog` que vira anúncio.
    pub catalog_variant_id: String,
    /// Moeda (`BRL`).
    pub currency: String,
    /// Descrição.
    pub description: String,
    /// URLs públicas das imagens.
    pub images: Vec<String>,
    /// Preço (decimal em texto).
    pub price: Decimal,
    /// Quantidade inicial (decimal em texto).
    pub quantity: Decimal,
    /// Título no provider.
    pub title: String,
}

/// Um rascunho de anúncio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplacePublishDraftDto {
    /// Conta.
    pub account_id: String,
    /// Atributos. `null` sem atributos.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attributes: Option<Value>,
    /// Variante do catálogo.
    pub catalog_variant_id: String,
    /// Criação (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Moeda.
    pub currency: String,
    /// Descrição.
    pub description: String,
    /// Por que falhou.
    pub error_message: String,
    /// Categoria no provider.
    pub external_category_id: String,
    /// Id do anúncio no provider.
    pub external_id: String,
    /// GTIN.
    pub gtin: String,
    /// Id.
    pub id: String,
    /// Imagens.
    pub images: Vec<String>,
    /// O anúncio que nasceu. Vazio até publicar.
    pub listing_id: String,
    /// Preço.
    #[serde(with = "crate::wire::exact")]
    pub price: Decimal,
    /// Quantidade inicial.
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// SKU.
    pub sku: String,
    /// `draft` | `queued` | `publishing` | `published` | `failed`.
    pub status: MarketplaceDraftStatus,
    /// Título.
    pub title: String,
    /// Atualização (RFC 3339).
    pub updated_at: Option<DateTime<Utc>>,
}

/// Página de rascunhos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplacePublishDraftsPageDto {
    /// Rascunhos.
    pub items: Vec<MarketplacePublishDraftDto>,
    /// Cursor da próxima página. Vazio = acabou.
    pub next_page_token: String,
}

impl crate::Page for MarketplacePublishDraftsPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for MarketplacePublishDraftsPageDto {
    type Item = MarketplacePublishDraftDto;
    fn into_items(self) -> Vec<MarketplacePublishDraftDto> {
        self.items
    }
}

string_enum! {
    /// Desfecho do envio de disponível: só documenta os valores, o fio é texto.
    pub enum MarketplacePushOutcome {
        Sent = "sent",
        Confirmed = "confirmed",
        Rejected = "rejected",
    }
}

string_enum! {
    /// Estado da devolução: só documenta os valores, o fio é texto.
    pub enum MarketplaceReturnStatus {
        Opened = "opened",
        InTransit = "in_transit",
        Received = "received",
        Refunded = "refunded",
        Closed = "closed",
        Other = "other",
    }
}

/// O vendável de uma variação de anúncio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceSellableDto {
    /// Conta.
    pub account_id: String,
    /// Disponível no `stock` nos depósitos da política.
    #[serde(with = "crate::wire::exact")]
    pub available_quantity: Decimal,
    /// Variante do catálogo.
    pub catalog_variant_id: String,
    /// Último cálculo (RFC 3339).
    pub computed_at: DateTime<Utc>,
    /// Preço que a tabela do canal manda mostrar. Vazio = a conta não empurra
    /// preço, ou a variante não tem preço na tabela vigente (e vazio **não**
    /// é zero: zero é preço).
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub desired_price: Option<Decimal>,
    /// O que o módulo quer que o provider mostre.
    #[serde(with = "crate::wire::exact")]
    pub desired_quantity: Decimal,
    /// Precisa recalcular.
    pub dirty: bool,
    /// Por quê (`stock.movement.posted`, `policy`, `linked`, `operator`).
    pub dirty_reason: String,
    /// Alguém pediu o reenvio desta linha e ele ainda não aconteceu. Não é o
    /// mesmo que `dirty`: sujo manda recalcular, isto manda enviar.
    pub force_push: bool,
    /// Variação do anúncio.
    pub listing_variant_id: String,
    /// Último envio (RFC 3339).
    pub pushed_at: Option<DateTime<Utc>>,
    /// Preço que o provider aceitou por último. Vazio = nunca subiu preço.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub pushed_price: Option<Decimal>,
    /// Último valor confirmado pelo provider. Vazio antes do primeiro envio.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub pushed_quantity: Option<Decimal>,
    /// Revisão do cálculo.
    #[serde(with = "crate::wire::exact")]
    pub revision: i64,
}

/// Página de vendável.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceSellablePageDto {
    /// Linhas.
    pub items: Vec<MarketplaceSellableDto>,
    /// Cursor da próxima página. Vazio = acabou.
    pub next_page_token: String,
}

impl crate::Page for MarketplaceSellablePageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for MarketplaceSellablePageDto {
    type Item = MarketplaceSellableDto;
    fn into_items(self) -> Vec<MarketplaceSellableDto> {
        self.items
    }
}

/// Um envio de quantidade/preço ao provider.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceSellablePushDto {
    /// Conta.
    pub account_id: String,
    /// Classe do erro quando rejeitado.
    pub error_class: String,
    /// A frase do erro.
    pub error_message: String,
    /// Id.
    pub id: String,
    /// Variação.
    pub listing_variant_id: String,
    /// `sent` | `confirmed` | `rejected`.
    pub outcome: MarketplacePushOutcome,
    /// Preço enviado. Vazio quando só quantidade.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub price: Option<Decimal>,
    /// Quando (RFC 3339).
    pub pushed_at: DateTime<Utc>,
    /// Quantidade enviada.
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Revisão enviada.
    #[serde(with = "crate::wire::exact")]
    pub revision: i64,
}

/// Página de envios.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceSellablePushesPageDto {
    /// Envios.
    pub items: Vec<MarketplaceSellablePushDto>,
    /// Cursor da próxima página. Vazio = acabou.
    pub next_page_token: String,
}

impl crate::Page for MarketplaceSellablePushesPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for MarketplaceSellablePushesPageDto {
    type Item = MarketplaceSellablePushDto;
    fn into_items(self) -> Vec<MarketplaceSellablePushDto> {
        self.items
    }
}

string_enum! {
    /// Por que o vendedor cancela o pedido no canal.
    pub enum MarketplaceSellerCancelReason {
        NoInventory = "no_inventory",
        ShippingAddressUndeliverable = "shipping_address_undeliverable",
        BuyerCanceled = "buyer_canceled",
        PricingError = "pricing_error",
        GeneralAdjustment = "general_adjustment",
    }
}

/// Um repasse do provider.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceSettlementDto {
    /// Conta.
    pub account_id: String,
    /// Quando o comprador pagou (RFC 3339). Não é o dia do dinheiro:
    /// aprovado e retido ainda não entrou.
    pub approved_at: Option<DateTime<Utc>>,
    /// Criação (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Moeda.
    pub currency: String,
    /// Liberação prometida pelo provider (RFC 3339).
    pub expected_at: Option<DateTime<Utc>>,
    /// Id no provider.
    pub external_id: String,
    /// Tarifas.
    #[serde(with = "crate::wire::exact")]
    pub fees_amount: Decimal,
    /// Bruto.
    #[serde(with = "crate::wire::exact")]
    pub gross_amount: Decimal,
    /// Id.
    pub id: String,
    /// Linhas.
    pub lines: Vec<MarketplaceSettlementLineDto>,
    /// Líquido.
    #[serde(with = "crate::wire::exact")]
    pub net_amount: Decimal,
    /// Pedido. Vazio para repasse de conta.
    pub order_id: String,
    /// Liberação ao vendedor (RFC 3339): o dia em que o dinheiro ficou dele.
    /// `null` enquanto retido.
    pub paid_at: Option<DateTime<Utc>>,
    /// A transferência da semana que pagou este repasse (delivery). Vazio no
    /// varejo e antes de o provider fechar a semana.
    pub payout_id: String,
    /// Por que a baixa falhou.
    pub projection_error: String,
    /// Título baixado no `pay`. Vazio até baixar.
    pub receivable_id: String,
    /// Operação da baixa no `pay`.
    pub settlement_operation_id: String,
    /// `pending` | `released` | `paid` | `refunded` | `disputed` | `other`.
    pub status: MarketplaceSettlementStatus,
    /// Atualização (RFC 3339).
    pub updated_at: Option<DateTime<Utc>>,
}

/// Uma linha do repasse.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceSettlementLineDto {
    /// Entra no líquido transferido. `false` é lançamento informativo (o
    /// pedido do iFood pago direto à loja): aparece, mas não soma.
    pub affects_payout: bool,
    /// Valor (negativo para tarifa).
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Descrição.
    pub description: String,
    /// Referência no provider.
    pub external_ref: String,
    /// Id.
    pub id: String,
    /// `sale` | `fee` | `shipping` | `refund` | `chargeback` | `adjustment` | `other`.
    pub line_type: MarketplaceSettlementLineType,
    /// Quando o lançamento aconteceu no provider (RFC 3339). `null` no varejo.
    pub occurred_at: Option<DateTime<Utc>>,
    /// Pedido.
    pub order_id: String,
}

string_enum! {
    /// Tipo de linha do repasse: só documenta os valores, o fio é texto.
    pub enum MarketplaceSettlementLineType {
        Sale = "sale",
        Fee = "fee",
        Shipping = "shipping",
        Refund = "refund",
        Chargeback = "chargeback",
        Adjustment = "adjustment",
        Other = "other",
    }
}

/// O que o repasse deixou em aberto no título da venda.
///
/// Até a tolerância a rodada do repasse baixa sozinha; acima dela fica
/// `open` até a baixa manual ("baixar diferença como tarifa").
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceSettlementResidueDto {
    /// Saldo devedor que o repasse deixou.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Criação (RFC 3339).
    pub created_at: Option<DateTime<Utc>>,
    /// Moeda.
    pub currency: String,
    /// Parte lançada como despesa de tarifa; o resto só fecha o título.
    #[serde(with = "crate::wire::exact")]
    pub fee_amount: Decimal,
    /// Id.
    pub id: String,
    /// Por que a última tentativa falhou.
    pub last_error: Option<String>,
    /// Título da venda no financeiro.
    pub receivable_id: String,
    /// Quando a baixa foi pedida pela primeira vez (RFC 3339).
    pub requested_at: Option<DateTime<Utc>>,
    /// Quem pediu; vazio na baixa automática.
    pub requested_by_member_id: Option<String>,
    /// Repasse que deixou o resíduo.
    pub settlement_id: String,
    /// `open` ou `written_off`.
    pub status: MarketplaceSettlementResidueStatus,
    /// Baixa no financeiro; vazio enquanto `open`.
    pub write_off_id: Option<String>,
}

string_enum! {
    /// Situação do resíduo do repasse: só documenta os valores, o fio é texto.
    pub enum MarketplaceSettlementResidueStatus {
        Open = "open",
        WrittenOff = "written_off",
    }
}

string_enum! {
    /// Estado do repasse: só documenta os valores, o fio é texto.
    pub enum MarketplaceSettlementStatus {
        Pending = "pending",
        Released = "released",
        Paid = "paid",
        Refunded = "refunded",
        Disputed = "disputed",
        Other = "other",
    }
}

/// Página de repasses.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceSettlementsPageDto {
    /// Repasses.
    pub items: Vec<MarketplaceSettlementDto>,
    /// Cursor da próxima página. Vazio = acabou.
    pub next_page_token: String,
}

impl crate::Page for MarketplaceSettlementsPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for MarketplaceSettlementsPageDto {
    type Item = MarketplaceSettlementDto;
    fn into_items(self) -> Vec<MarketplaceSettlementDto> {
        self.items
    }
}

/// Um envio do pedido.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceShipmentDto {
    /// Transportadora.
    pub carrier: String,
    /// Criação (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Id do envio no provider.
    pub external_id: String,
    /// Id.
    pub id: String,
    /// Etiqueta no `archive`. Vazio quando o provider não fornece.
    pub label_file_id: String,
    /// `fulfillment` | `dropoff` | `pickup` | `self_service` | `other`.
    pub logistic_type: MarketplaceLogisticType,
    /// Pedido.
    pub order_id: String,
    /// O status como o provider o escreveu.
    pub provider_status: String,
    /// `pending` | `ready_to_ship` | `shipped` | `delivered` | `not_delivered`
    /// | `cancelled` | `other`.
    pub status: MarketplaceShipmentStatus,
    /// Rastreio.
    pub tracking_number: String,
    /// Atualização (RFC 3339).
    pub updated_at: Option<DateTime<Utc>>,
}

string_enum! {
    /// Estado do envio: só documenta os valores, o fio é texto.
    pub enum MarketplaceShipmentStatus {
        Pending = "pending",
        ReadyToShip = "ready_to_ship",
        Shipped = "shipped",
        Delivered = "delivered",
        NotDelivered = "not_delivered",
        Cancelled = "cancelled",
        Other = "other",
    }
}

/// Envios do pedido.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceShipmentsDto {
    /// Envios.
    pub items: Vec<MarketplaceShipmentDto>,
}

string_enum! {
    /// Quem mudou o estado da conta: só documenta os valores, o fio é texto.
    pub enum MarketplaceStatusOrigin {
        Operator = "operator",
        Oauth = "oauth",
        Worker = "worker",
        Provider = "provider",
    }
}

/// Uma operação de sincronização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceSyncOperationDto {
    /// Conta.
    pub account_id: String,
    /// Agregado alvo (`listing:MLB123`). Vazio para operação de conta.
    pub aggregate: String,
    /// Tentativas feitas.
    pub attempts: i32,
    /// Criação (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Fim (RFC 3339).
    pub finished_at: Option<DateTime<Utc>>,
    /// Id.
    pub id: String,
    /// Classe do último erro: `rate_limited`, `unauthorized`,
    /// `provider_rejected`, `invalid`, `not_found`, `unavailable` ou
    /// `unsupported`; vazio sem erro.
    pub last_error_class: String,
    /// A frase do último erro.
    pub last_error_message: String,
    /// Próxima tentativa (RFC 3339).
    pub next_attempt_at: DateTime<Utc>,
    /// `listings.import` | `listing.refresh` | `sellable.push` | `order.fetch`.
    pub operation: MarketplaceSyncOperationKind,
    /// `pending` | `running` | `succeeded` | `retryable_failed`
    /// | `permanent_failed` | `superseded`.
    pub status: MarketplaceSyncStatus,
}

string_enum! {
    /// Tipo da operação de sincronização: só documenta os valores, o fio é texto.
    pub enum MarketplaceSyncOperationKind {
        ListingsImport = "listings.import",
        ListingRefresh = "listing.refresh",
        SellablePush = "sellable.push",
        OrderFetch = "order.fetch",
    }
}

/// Página de operações.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceSyncOperationsPageDto {
    /// Operações.
    pub items: Vec<MarketplaceSyncOperationDto>,
    /// Cursor da próxima página. Vazio = acabou.
    pub next_page_token: String,
}

impl crate::Page for MarketplaceSyncOperationsPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for MarketplaceSyncOperationsPageDto {
    type Item = MarketplaceSyncOperationDto;
    fn into_items(self) -> Vec<MarketplaceSyncOperationDto> {
        self.items
    }
}

string_enum! {
    /// Estado da operação de sincronização: só documenta os valores, o fio é texto.
    pub enum MarketplaceSyncStatus {
        Pending = "pending",
        Running = "running",
        Succeeded = "succeeded",
        RetryableFailed = "retryable_failed",
        PermanentFailed = "permanent_failed",
        Superseded = "superseded",
    }
}

/// Contas por provider e status.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceUsageAccountDto {
    /// Quantas.
    #[serde(with = "crate::wire::exact")]
    pub accounts: i64,
    /// Provider.
    pub provider: String,
    /// Status da conta.
    pub status: MarketplaceAccountStatus,
}

/// O uso do módulo no mês. Mede, não cobra.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceUsageDto {
    /// Contas de agora, por provider e status.
    pub accounts: Vec<MarketplaceUsageAccountDto>,
    /// Pedidos do período, por conta.
    pub orders: Vec<MarketplaceUsageOrderDto>,
    /// `YYYY-MM`.
    pub period: String,
    /// Fim do período (RFC 3339, exclusivo).
    pub period_end: DateTime<Utc>,
    /// Início do período (RFC 3339, inclusivo).
    pub period_start: DateTime<Utc>,
}

/// Pedidos de uma conta no período.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceUsageOrderDto {
    /// Conta.
    pub account_id: String,
    /// Nome da conta.
    pub label: String,
    /// Pedidos que chegaram no período.
    #[serde(with = "crate::wire::exact")]
    pub orders: i64,
    /// Destes, quantos viraram venda.
    #[serde(with = "crate::wire::exact")]
    pub projected_orders: i64,
    /// Provider.
    pub provider: String,
}

/// Página de folgas por variante.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceVariantPoliciesPageDto {
    /// Folgas.
    pub items: Vec<MarketplaceVariantPolicyDto>,
    /// Cursor da próxima página. Vazio = acabou.
    pub next_page_token: String,
}

impl crate::Page for MarketplaceVariantPoliciesPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for MarketplaceVariantPoliciesPageDto {
    type Item = MarketplaceVariantPolicyDto;
    fn into_items(self) -> Vec<MarketplaceVariantPolicyDto> {
        self.items
    }
}

/// Resultado de apagar a folga de uma variante.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceVariantPolicyDeletedDto {
    /// `false` = não havia folga própria (já valia a da política).
    pub deleted: bool,
}

/// A folga própria de uma variante numa conta (sobrepõe a da política).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketplaceVariantPolicyDto {
    /// Conta.
    pub account_id: String,
    /// Variante do `catalog`.
    pub catalog_variant_id: String,
    /// Estoque mínimo desta variante nesta conta (decimal em texto). Vazio =
    /// vale o da política da conta; `0` = esta variante nunca pausa aqui.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub pause_at_stock: Option<Decimal>,
    /// Unidades desta variante nunca oferecidas nesta conta (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub safety_stock: Decimal,
    /// Última alteração (RFC 3339).
    pub updated_at: DateTime<Utc>,
}

/// Pausar a loja agora.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PauseMarketplaceFoodStoreBody {
    /// Por quantos minutos, de 1 a 10080 (7 dias).
    pub minutes: i32,
    /// Motivo, que o provider mostra no portal da loja.
    pub reason: String,
}

impl PauseMarketplaceFoodStoreBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(minutes: i32, reason: impl Into<String>) -> Self {
        Self {
            minutes,
            reason: reason.into(),
        }
    }
}

/// Título para prever a categoria.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PredictMarketplaceCategoryBody {
    /// Título do anúncio como seria publicado.
    pub title: String,
}

impl PredictMarketplaceCategoryBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
        }
    }
}

/// Apontar a variante do catálogo de uma linha sem vínculo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ResolveMarketplaceOrderLineBody {
    /// Variante do `catalog`. A posse é conferida no serviço.
    pub catalog_variant_id: String,
}

impl ResolveMarketplaceOrderLineBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(catalog_variant_id: impl Into<String>) -> Self {
        Self {
            catalog_variant_id: catalog_variant_id.into(),
        }
    }
}

/// O comando da cozinha.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SendMarketplaceFoodCommandBody {
    /// Só no cancelamento: o código de um dos motivos oferecidos.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cancellation_code: Option<String>,
    /// O comando.
    pub command: MarketplaceFoodCommand,
    /// Só no cancelamento: o texto do motivo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

impl SendMarketplaceFoodCommandBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(command: MarketplaceFoodCommand) -> Self {
        Self {
            command,
            cancellation_code: None,
            reason: None,
        }
    }

    /// Preenche `cancellation_code`.
    #[must_use]
    #[inline]
    pub fn cancellation_code(mut self, cancellation_code: impl Into<String>) -> Self {
        self.cancellation_code = Some(cancellation_code.into());
        self
    }

    /// Preenche `reason`.
    #[must_use]
    #[inline]
    pub fn reason(mut self, reason: impl Into<String>) -> Self {
        self.reason = Some(reason.into());
        self
    }
}

/// Trocar como a loja aceita o pedido.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SetMarketplaceFoodStoreConfirmMethodBody {
    /// O modo.
    pub confirm_method: MarketplaceFoodConfirmMethod,
}

impl SetMarketplaceFoodStoreConfirmMethodBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(confirm_method: MarketplaceFoodConfirmMethod) -> Self {
        Self { confirm_method }
    }
}

/// A semana inteira da loja. Substitui a anterior.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SetMarketplaceFoodStoreHoursBody {
    /// Os turnos, até 21. Vazio fecha a loja a semana toda.
    pub shifts: Vec<MarketplaceFoodStoreShiftDto>,
}

impl SetMarketplaceFoodStoreHoursBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(shifts: impl IntoIterator<Item = impl Into<MarketplaceFoodStoreShiftDto>>) -> Self {
        Self {
            shifts: shifts.into_iter().map(Into::into).collect(),
        }
    }
}

/// Ligar ou desligar a presença da loja.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SetMarketplaceFoodStorePresenceBody {
    /// `true`: a Ferrazio declara a loja online ao provider (a loja abre no
    /// horário dela). `false`: a loja fecha no provider em poucos minutos.
    pub enabled: bool,
    /// Por onde os eventos da loja chegam: `webhook` (o provider chama a
    /// Ferrazio, e a presença é a resposta ao `KEEPALIVE`) ou `polling` (a
    /// Ferrazio consulta a cada 30 s, e a consulta é a presença). Ausente
    /// mantém o que está. No iFood os dois são exclusivos por loja.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub event_channel: Nullable<MarketplaceFoodEventChannel>,
}

impl SetMarketplaceFoodStorePresenceBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(enabled: bool) -> Self {
        Self {
            enabled,
            event_channel: Nullable::Absent,
        }
    }

    /// Preenche `event_channel`.
    #[must_use]
    #[inline]
    pub fn event_channel(
        mut self,
        event_channel: impl Into<Nullable<MarketplaceFoodEventChannel>>,
    ) -> Self {
        self.event_channel = event_channel.into();
        self
    }
}

/// A folga de uma variante.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SetMarketplaceVariantPolicyBody {
    /// Estoque mínimo desta variante nesta conta (decimal em texto, zero ou
    /// mais). Ausente ou vazio = vale o da política da conta; `0` = esta
    /// variante nunca pausa nesta conta.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub pause_at_stock: Option<Decimal>,
    /// Decimal em texto, zero ou mais.
    #[serde(with = "crate::wire::exact")]
    pub safety_stock: Decimal,
}

impl SetMarketplaceVariantPolicyBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(safety_stock: Decimal) -> Self {
        Self {
            safety_stock,
            pause_at_stock: None,
        }
    }

    /// Preenche `pause_at_stock`.
    #[must_use]
    #[inline]
    pub fn pause_at_stock(mut self, pause_at_stock: Decimal) -> Self {
        self.pause_at_stock = Some(pause_at_stock);
        self
    }
}

/// Corpo opcional de `/authorize`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct StartMarketplaceAuthorizationBody {
    /// Destino do app ao fim do OAuth (ex. `ferrazio://marketplace/return`).
    /// Precisa estar, idêntico, na allowlist do ambiente; fora dela, 422
    /// `return_url_not_allowed`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub return_url: Nullable<String>,
}

impl StartMarketplaceAuthorizationBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            return_url: Nullable::Absent,
        }
    }

    /// Preenche `return_url`.
    #[must_use]
    #[inline]
    pub fn return_url(mut self, return_url: impl Into<Nullable<String>>) -> Self {
        self.return_url = return_url.into();
        self
    }
}

/// A política da conta: o que compõe o vendável e o que é automático.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UpdateMarketplaceAccountPolicyBody {
    /// Emitir a nota da venda projetada sem gente no meio.
    pub auto_invoice: bool,
    /// Projetar pedido pago em venda sem gente no meio.
    pub auto_project_orders: bool,
    /// Recusar sozinho, com motivo, o pedido de comida com prato sem vínculo
    /// com o catálogo. Só em conta de delivery.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_reject_unmapped: Option<bool>,
    /// Depósito externo do `stock` (Full/FBA) que espelha o estoque do
    /// provider. Só com `inventory_authority = provider`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_warehouse_id: Option<String>,
    /// Conta de despesa do plano de contas para a tarifa retida no repasse.
    /// Vai junto com a de receita, ou nenhuma (a tarifa não é lançada).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fee_expense_account_id: Option<String>,
    /// Conta de receita do plano de contas que a tarifa abate.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fee_revenue_account_id: Option<String>,
    /// `stock` (o `stock` manda) | `provider` (Full/FBA: o provider manda).
    pub inventory_authority: MarketplaceInventoryAuthority,
    /// Quando a nota automática sai: `projection` (com a venda) ou
    /// `ready_to_ship` (só quando algum envio do pedido fica pronto). Ausente
    /// = `projection`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invoice_trigger: Option<MarketplaceInvoiceTrigger>,
    /// Posição desta conta na fila das últimas peças: menor primeiro, e a
    /// idade da conta só desempata. Ausente = 0. Zero em todas as contas
    /// reproduz a ordem antiga (a conta mais antiga primeiro).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_units_rank: Option<i32>,
    /// Quem aceita o pedido de comida: `manual` (uma pessoa, o default) ou
    /// `auto` (o módulo aceita assim que o pedido chega). Diferente de
    /// `manual` só em conta de delivery.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order_acceptance: Option<MarketplaceOrderAcceptance>,
    /// Estoque mínimo desta conta (decimal em texto, zero ou mais). Com o
    /// disponível da variante neste número ou abaixo, a conta anuncia zero e
    /// deixa as últimas peças para as contas que ficam. Ausente, vazio ou
    /// `0` = a conta nunca pausa por estoque mínimo.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub pause_at_stock: Option<Decimal>,
    /// Tabela de preços do catálogo que dá o preço deste canal. Vazio = a
    /// tabela padrão vigente da organização. Exige `push_price_enabled`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price_list_id: Option<String>,
    /// Empurrar preço para o provider.
    pub push_price_enabled: bool,
    /// Empurrar quantidade para o provider.
    pub push_quantity_enabled: bool,
    /// Recusar sozinho o pedido de comida que ninguém aceitou até um minuto
    /// antes do fim do prazo, em vez de deixar o provider cancelar e punir a
    /// loja. Só em conta de delivery.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reject_before_deadline: Option<bool>,
    /// Folga por variante (decimal em texto). Nunca oferecida.
    #[serde(with = "crate::wire::exact")]
    pub safety_stock: Decimal,
    /// Abre mão da proteção das últimas peças. Ausente ou `false` = quando
    /// sobram menos peças que contas anunciando a mesma variante, cada peça
    /// vai para uma conta só e as demais anunciam zero. `true` = esta conta
    /// anuncia o saldo cheio sempre, aceitando sobrevenda.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub share_last_units: Option<bool>,
    /// Depósitos do `stock` cujo disponível compõe o vendável. Vazio =
    /// todos do escopo.
    pub stock_location_ids: Vec<String>,
}

impl UpdateMarketplaceAccountPolicyBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(required: UpdateMarketplaceAccountPolicyBodyRequired) -> Self {
        Self {
            auto_invoice: required.auto_invoice,
            auto_project_orders: required.auto_project_orders,
            inventory_authority: required.inventory_authority,
            push_price_enabled: required.push_price_enabled,
            push_quantity_enabled: required.push_quantity_enabled,
            safety_stock: required.safety_stock,
            stock_location_ids: required.stock_location_ids,
            auto_reject_unmapped: None,
            external_warehouse_id: None,
            fee_expense_account_id: None,
            fee_revenue_account_id: None,
            invoice_trigger: None,
            last_units_rank: None,
            order_acceptance: None,
            pause_at_stock: None,
            price_list_id: None,
            reject_before_deadline: None,
            share_last_units: None,
        }
    }

    /// Preenche `auto_reject_unmapped`.
    #[must_use]
    #[inline]
    pub fn auto_reject_unmapped(mut self, auto_reject_unmapped: bool) -> Self {
        self.auto_reject_unmapped = Some(auto_reject_unmapped);
        self
    }

    /// Preenche `external_warehouse_id`.
    #[must_use]
    #[inline]
    pub fn external_warehouse_id(mut self, external_warehouse_id: impl Into<String>) -> Self {
        self.external_warehouse_id = Some(external_warehouse_id.into());
        self
    }

    /// Preenche `fee_expense_account_id`.
    #[must_use]
    #[inline]
    pub fn fee_expense_account_id(mut self, fee_expense_account_id: impl Into<String>) -> Self {
        self.fee_expense_account_id = Some(fee_expense_account_id.into());
        self
    }

    /// Preenche `fee_revenue_account_id`.
    #[must_use]
    #[inline]
    pub fn fee_revenue_account_id(mut self, fee_revenue_account_id: impl Into<String>) -> Self {
        self.fee_revenue_account_id = Some(fee_revenue_account_id.into());
        self
    }

    /// Preenche `invoice_trigger`.
    #[must_use]
    #[inline]
    pub fn invoice_trigger(mut self, invoice_trigger: MarketplaceInvoiceTrigger) -> Self {
        self.invoice_trigger = Some(invoice_trigger);
        self
    }

    /// Preenche `last_units_rank`.
    #[must_use]
    #[inline]
    pub fn last_units_rank(mut self, last_units_rank: i32) -> Self {
        self.last_units_rank = Some(last_units_rank);
        self
    }

    /// Preenche `order_acceptance`.
    #[must_use]
    #[inline]
    pub fn order_acceptance(mut self, order_acceptance: MarketplaceOrderAcceptance) -> Self {
        self.order_acceptance = Some(order_acceptance);
        self
    }

    /// Preenche `pause_at_stock`.
    #[must_use]
    #[inline]
    pub fn pause_at_stock(mut self, pause_at_stock: Decimal) -> Self {
        self.pause_at_stock = Some(pause_at_stock);
        self
    }

    /// Preenche `price_list_id`.
    #[must_use]
    #[inline]
    pub fn price_list_id(mut self, price_list_id: impl Into<String>) -> Self {
        self.price_list_id = Some(price_list_id.into());
        self
    }

    /// Preenche `reject_before_deadline`.
    #[must_use]
    #[inline]
    pub fn reject_before_deadline(mut self, reject_before_deadline: bool) -> Self {
        self.reject_before_deadline = Some(reject_before_deadline);
        self
    }

    /// Preenche `share_last_units`.
    #[must_use]
    #[inline]
    pub fn share_last_units(mut self, share_last_units: bool) -> Self {
        self.share_last_units = Some(share_last_units);
        self
    }
}

/// Campos obrigatórios de [`UpdateMarketplaceAccountPolicyBody`].
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateMarketplaceAccountPolicyBodyRequired {
    /// Emitir a nota da venda projetada sem gente no meio.
    pub auto_invoice: bool,
    /// Projetar pedido pago em venda sem gente no meio.
    pub auto_project_orders: bool,
    /// `stock` (o `stock` manda) | `provider` (Full/FBA: o provider manda).
    pub inventory_authority: MarketplaceInventoryAuthority,
    /// Empurrar preço para o provider.
    pub push_price_enabled: bool,
    /// Empurrar quantidade para o provider.
    pub push_quantity_enabled: bool,
    /// Folga por variante (decimal em texto). Nunca oferecida.
    pub safety_stock: Decimal,
    /// Depósitos do `stock` cujo disponível compõe o vendável. Vazio =
    /// todos do escopo.
    pub stock_location_ids: Vec<String>,
}

/// Alterar um anúncio publicado. Campo ausente = não altera.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct UpdateMarketplaceListingBody {
    /// Nova descrição.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
    /// Novo preço (decimal em texto).
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub price: Nullable<Decimal>,
    /// `active` | `paused` | `closed`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub status: Nullable<MarketplaceListingStatusChange>,
    /// Novo título.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub title: Nullable<String>,
}

impl UpdateMarketplaceListingBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            description: Nullable::Absent,
            price: Nullable::Absent,
            status: Nullable::Absent,
            title: Nullable::Absent,
        }
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<Nullable<String>>) -> Self {
        self.description = description.into();
        self
    }

    /// Preenche `price`.
    #[must_use]
    #[inline]
    pub fn price(mut self, price: impl Into<Nullable<Decimal>>) -> Self {
        self.price = price.into();
        self
    }

    /// Preenche `status`.
    #[must_use]
    #[inline]
    pub fn status(mut self, status: impl Into<Nullable<MarketplaceListingStatusChange>>) -> Self {
        self.status = status.into();
        self
    }

    /// Preenche `title`.
    #[must_use]
    #[inline]
    pub fn title(mut self, title: impl Into<Nullable<String>>) -> Self {
        self.title = title.into();
        self
    }
}
