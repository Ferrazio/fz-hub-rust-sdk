//! Tipos do módulo `sales`.
// Gerado por scripts/generate.ts. Não edite.

use crate::generated::shared::PayPayableStatus;
use crate::types::{Nullable, Secret, string_enum};
use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Sangria ou suprimento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AddCashMovementBody {
    /// Valor, maior que zero.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// `withdrawal` (sangria) ou `supply` (suprimento).
    pub kind: SalesCashMovementKind,
    /// Motivo da sangria ou do suprimento.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub reason: Nullable<String>,
    /// O supervisor autorizou a sangria acima do limite. Só com
    /// `sales.cash_register.supervise`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub supervisor_approved: Nullable<bool>,
    /// Aval por PIN: código de operador do supervisor, junto com
    /// `supervisor_pin`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub supervisor_code: Nullable<String>,
    /// PIN do supervisor. Nunca é gravado nem registrado em log.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub supervisor_pin: Nullable<Secret>,
}

impl AddCashMovementBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(amount: Decimal, kind: SalesCashMovementKind) -> Self {
        Self {
            amount,
            kind,
            reason: Nullable::Absent,
            supervisor_approved: Nullable::Absent,
            supervisor_code: Nullable::Absent,
            supervisor_pin: Nullable::Absent,
        }
    }

    /// Preenche `reason`.
    #[must_use]
    #[inline]
    pub fn reason(mut self, reason: impl Into<Nullable<String>>) -> Self {
        self.reason = reason.into();
        self
    }

    /// Preenche `supervisor_approved`.
    #[must_use]
    #[inline]
    pub fn supervisor_approved(mut self, supervisor_approved: impl Into<Nullable<bool>>) -> Self {
        self.supervisor_approved = supervisor_approved.into();
        self
    }

    /// Preenche `supervisor_code`.
    #[must_use]
    #[inline]
    pub fn supervisor_code(mut self, supervisor_code: impl Into<Nullable<String>>) -> Self {
        self.supervisor_code = supervisor_code.into();
        self
    }

    /// Preenche `supervisor_pin`.
    #[must_use]
    #[inline]
    pub fn supervisor_pin(mut self, supervisor_pin: impl Into<Nullable<Secret>>) -> Self {
        self.supervisor_pin = supervisor_pin.into();
        self
    }
}

/// Uma pessoa entrando na equipe.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AddSalespersonBody {
    /// Padrão `true`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub active: Nullable<bool>,
    /// Membro do `iam`.
    pub member_id: String,
    /// Cargo comercial.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub role_id: Nullable<String>,
}

impl AddSalespersonBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(member_id: impl Into<String>) -> Self {
        Self {
            member_id: member_id.into(),
            active: Nullable::Absent,
            role_id: Nullable::Absent,
        }
    }

    /// Preenche `active`.
    #[must_use]
    #[inline]
    pub fn active(mut self, active: impl Into<Nullable<bool>>) -> Self {
        self.active = active.into();
        self
    }

    /// Preenche `role_id`.
    #[must_use]
    #[inline]
    pub fn role_id(mut self, role_id: impl Into<Nullable<String>>) -> Self {
        self.role_id = role_id.into();
        self
    }
}

/// O código apresentado pelo cliente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ApplyCouponBody {
    /// Código da campanha, como o cliente digitou.
    pub code: String,
}

impl ApplyCouponBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(code: impl Into<String>) -> Self {
        Self { code: code.into() }
    }
}

/// Cancelamento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct CancelOrderBody {
    /// Por quê. Fica no documento.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub reason: Nullable<String>,
}

impl CancelOrderBody {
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

/// O que o operador contou numa forma de pagamento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CashCountBody {
    /// Valor contado nesta forma.
    #[serde(with = "crate::wire::exact")]
    pub counted: Decimal,
    /// `cash`, `pix`, `debit_card`, `credit_card` ou `other`.
    pub method: String,
}

impl CashCountBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(counted: Decimal, method: impl Into<String>) -> Self {
        Self {
            counted,
            method: method.into(),
        }
    }
}

/// Leitura X ou redução Z para impressão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CashSessionPrintDto {
    /// `X` (turno aberto) ou `Z` (fechado).
    pub kind: CashSessionPrintKind,
    /// Por forma de pagamento.
    pub methods: Vec<PosMethodRowDto>,
    /// Quando a impressão foi gerada (RFC 3339).
    pub printed_at: String,
    /// O turno com o relatório e o esperado.
    pub session: Option<SalesCashSessionDto>,
    /// Totais do grupo.
    pub totals: PosTotalsDto,
}

string_enum! {
    /// Leitura X ou redução Z: só documenta os valores, o fio é texto.
    pub enum CashSessionPrintKind {
        X = "X",
        Z = "Z",
    }
}

/// Fechamento cego: o operador informa o que contou, sem ver o esperado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CloseCashSessionBody {
    /// Forma não informada conta como zero.
    pub counts: Vec<CashCountBody>,
    /// Observação do fechamento.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub notes: Nullable<String>,
}

impl CloseCashSessionBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(counts: impl IntoIterator<Item = impl Into<CashCountBody>>) -> Self {
        Self {
            counts: counts.into_iter().map(Into::into).collect(),
            notes: Nullable::Absent,
        }
    }

    /// Preenche `notes`.
    #[must_use]
    #[inline]
    pub fn notes(mut self, notes: impl Into<Nullable<String>>) -> Self {
        self.notes = notes.into();
        self
    }
}

/// O pedido de saque da carteira de comissão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CommissionPayoutBody {
    /// Quanto sacar, em string decimal com até 2 casas.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Moeda ISO 4217 da carteira.
    pub currency: String,
    /// Chave do pedido: repetir com a mesma chave devolve o mesmo saque.
    pub idempotency_key: String,
}

impl CommissionPayoutBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        amount: Decimal,
        currency: impl Into<String>,
        idempotency_key: impl Into<String>,
    ) -> Self {
        Self {
            amount,
            currency: currency.into(),
            idempotency_key: idempotency_key.into(),
        }
    }
}

/// Um item cancelado no caixa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CounterCancelledItemBody {
    /// Quantidade cancelada, positiva.
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Motivo, até 200 caracteres.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub reason: Nullable<String>,
    /// Preço unitário que estava na linha.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub unit_price: Nullable<Decimal>,
    /// Variante (Snowflake).
    pub variant_id: String,
}

impl CounterCancelledItemBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(quantity: Decimal, variant_id: impl Into<String>) -> Self {
        Self {
            quantity,
            variant_id: variant_id.into(),
            reason: Nullable::Absent,
            unit_price: Nullable::Absent,
        }
    }

    /// Preenche `reason`.
    #[must_use]
    #[inline]
    pub fn reason(mut self, reason: impl Into<Nullable<String>>) -> Self {
        self.reason = reason.into();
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

/// O comprovante do cartão, com a mesma regra do lote do servidor da loja.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CounterCardBody {
    /// CNPJ da credenciadora (14 posições, com ou sem pontuação).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub acquirer_tax_id: Nullable<String>,
    /// Código de autorização: letras e dígitos, até 20.
    pub authorization: String,
    /// Bandeira.
    pub brand: SalesCounterCardBrand,
    /// `pos` (padrão) ou `tef`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub entry: Nullable<SalesCounterCardEntry>,
    /// NSU do comprovante: letras e dígitos, até 20.
    pub nsu: String,
}

impl CounterCardBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        authorization: impl Into<String>,
        brand: SalesCounterCardBrand,
        nsu: impl Into<String>,
    ) -> Self {
        Self {
            authorization: authorization.into(),
            brand,
            nsu: nsu.into(),
            acquirer_tax_id: Nullable::Absent,
            entry: Nullable::Absent,
        }
    }

    /// Preenche `acquirer_tax_id`.
    #[must_use]
    #[inline]
    pub fn acquirer_tax_id(mut self, acquirer_tax_id: impl Into<Nullable<String>>) -> Self {
        self.acquirer_tax_id = acquirer_tax_id.into();
        self
    }

    /// Preenche `entry`.
    #[must_use]
    #[inline]
    pub fn entry(mut self, entry: impl Into<Nullable<SalesCounterCardEntry>>) -> Self {
        self.entry = entry.into();
        self
    }
}

/// As peças que voltam na troca.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CounterExchangeBody {
    /// O que volta: 1 a 200 linhas.
    pub lines: Vec<ReturnLineBody>,
    /// A venda original (Snowflake).
    pub order_id: String,
    /// Motivo, obrigatório.
    pub reason: String,
}

impl CounterExchangeBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        lines: impl IntoIterator<Item = impl Into<ReturnLineBody>>,
        order_id: impl Into<String>,
        reason: impl Into<String>,
    ) -> Self {
        Self {
            lines: lines.into_iter().map(Into::into).collect(),
            order_id: order_id.into(),
            reason: reason.into(),
        }
    }
}

/// Um pagamento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CounterPaymentBody {
    /// Valor que esta forma paga da venda.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Só `debit_card` e `credit_card`: o comprovante, para a conciliação com
    /// o extrato da credenciadora. Ausente = sem comprovante.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub card: Nullable<CounterCardBody>,
    /// Só `credit_card`: 1 a 24.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub installments: Nullable<i32>,
    /// `cash`, `pix`, `debit_card`, `credit_card` ou `other`.
    pub method: SalesCounterPaymentMethod,
    /// Só `cash`: o que o cliente entregou (o troco é a diferença). Ausente =
    /// `amount`.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub received_amount: Nullable<Decimal>,
}

impl CounterPaymentBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(amount: Decimal, method: SalesCounterPaymentMethod) -> Self {
        Self {
            amount,
            method,
            card: Nullable::Absent,
            installments: Nullable::Absent,
            received_amount: Nullable::Absent,
        }
    }

    /// Preenche `card`.
    #[must_use]
    #[inline]
    pub fn card(mut self, card: impl Into<Nullable<CounterCardBody>>) -> Self {
        self.card = card.into();
        self
    }

    /// Preenche `installments`.
    #[must_use]
    #[inline]
    pub fn installments(mut self, installments: impl Into<Nullable<i32>>) -> Self {
        self.installments = installments.into();
        self
    }

    /// Preenche `received_amount`.
    #[must_use]
    #[inline]
    pub fn received_amount(mut self, received_amount: impl Into<Nullable<Decimal>>) -> Self {
        self.received_amount = received_amount.into();
        self
    }
}

/// Uma linha do carrinho.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CounterSaleItemBody {
    /// Desconto da linha, em dinheiro.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub discount_amount: Nullable<Decimal>,
    /// Lote, quando a variante rastreia.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub lot_code: Nullable<String>,
    /// Quantidade na unidade base, positiva.
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Preço unitário. Ausente = o da lista padrão.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub unit_price: Nullable<Decimal>,
    /// A variante bipada.
    pub variant_id: String,
}

impl CounterSaleItemBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(quantity: Decimal, variant_id: impl Into<String>) -> Self {
        Self {
            quantity,
            variant_id: variant_id.into(),
            discount_amount: Nullable::Absent,
            lot_code: Nullable::Absent,
            unit_price: Nullable::Absent,
        }
    }

    /// Preenche `discount_amount`.
    #[must_use]
    #[inline]
    pub fn discount_amount(mut self, discount_amount: impl Into<Nullable<Decimal>>) -> Self {
        self.discount_amount = discount_amount.into();
        self
    }

    /// Preenche `lot_code`.
    #[must_use]
    #[inline]
    pub fn lot_code(mut self, lot_code: impl Into<Nullable<String>>) -> Self {
        self.lot_code = lot_code.into();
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

/// Um vale usado na venda.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CounterVoucherBody {
    /// Quanto abater do vale.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// O código do vale; espaços, hífens e caixa não importam.
    pub code: String,
}

impl CounterVoucherBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(amount: Decimal, code: impl Into<String>) -> Self {
        Self {
            amount,
            code: code.into(),
        }
    }
}

/// Campanha de cupom de desconto.
///
/// Os três tetos e o `unit_limit` saem como string decimal ou `null`, nunca como
/// zero: zero seria "campanha que nunca concede", e "sem teto" é o contrário disso.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CouponDto {
    /// Valor fixo de desconto, em string decimal; `null` quando o tipo não é valor fixo.
    #[serde(default, with = "crate::wire::exact")]
    pub amount_off: Option<Decimal>,
    /// Normalizado em maiúsculas: `promo10` e `PROMO10` são o mesmo cupom.
    pub code: String,
    /// Quando foi registrado (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Moeda ISO 4217 do valor fixo; `null` quando não se aplica.
    pub currency: Option<String>,
    /// Descrição; `null` quando não há.
    pub description: Option<String>,
    /// Rótulo estável.
    ///
    /// Valores: `percent`, `amount`, `free_days`.
    pub discount_type: SalesCouponDiscountType,
    /// Dias grátis concedidos (1-365); só no tipo `free_days`, `null` nos demais.
    pub free_days: Option<i32>,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Teto de desconto por CPF/CNPJ do cliente, em string decimal; `null` = sem teto. Campanha com este teto recusa documento sem cliente identificado.
    #[serde(default, with = "crate::wire::exact")]
    pub max_amount_per_document: Option<Decimal>,
    /// Teto global de resgates; `null` = sem teto.
    #[serde(default, with = "crate::wire::exact")]
    pub max_redemptions: Option<i64>,
    /// Teto de resgates por CPF/CNPJ do cliente; `null` = sem teto.
    pub max_redemptions_per_document: Option<i32>,
    /// Valor mínimo do documento para o cupom valer, em string decimal; `null` quando não há.
    #[serde(default, with = "crate::wire::exact")]
    pub min_order_amount: Option<Decimal>,
    /// Nome de exibição.
    pub name: String,
    /// Organização dona do registro (Snowflake).
    pub organization_id: Option<String>,
    /// Percentual de desconto, em string decimal (`0 < x <= 100`); `null` quando o tipo não é percentual.
    #[serde(default, with = "crate::wire::exact")]
    pub percent_off: Option<Decimal>,
    /// Ciclos cobertos; só em `n_cycles`.
    pub recurrence_cycles: Option<i32>,
    /// Quanto tempo o desconto vale numa assinatura; `null` = não vale em
    /// assinatura por código digitado.
    ///
    /// Valores: `first_cycle`, `n_cycles`, `until_date`, `forever`.
    pub recurrence_scope: Option<SalesCouponRecurrenceScope>,
    /// Último dia de início de ciclo coberto (`YYYY-MM-DD`); só em `until_date`.
    pub recurrence_until: Option<NaiveDate>,
    /// Desconto já concedido somado, em string decimal.
    #[serde(with = "crate::wire::exact")]
    pub redeemed_amount: Decimal,
    /// Resgates já consumidos do teto global.
    #[serde(with = "crate::wire::exact")]
    pub redeemed_count: i64,
    /// Rótulo estável.
    ///
    /// Valores: `exclusive`, `cumulative`.
    pub stacking: SalesCouponStacking,
    /// Estado do registro.
    ///
    /// Valores: `active`, `paused`, `archived`.
    pub status: SalesCouponStatus,
    /// Alvos da campanha; vazio = vale para o documento inteiro.
    pub targets: Vec<CouponTargetDto>,
    /// Como os dias grátis somam com o teste do plano; `null` fora do tipo `free_days`.
    ///
    /// Valores: `add`, `max`.
    pub trial_stacking: Option<SalesCouponTrialStacking>,
    /// Quantidade máxima coberta pelo desconto, em string decimal; o excedente paga preço cheio. `null` = sem limite.
    #[serde(default, with = "crate::wire::exact")]
    pub unit_limit: Option<Decimal>,
    /// Última alteração (RFC 3339).
    pub updated_at: Option<DateTime<Utc>>,
    /// Início da vigência (RFC 3339); `null` com `valid_to` também nulo = vale sempre.
    pub valid_from: Option<DateTime<Utc>>,
    /// Fim da vigência (RFC 3339); `null` quando não expira.
    pub valid_to: Option<DateTime<Utc>>,
}

/// O que o cupom faria no documento. Nada é consumido para produzir isto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CouponOrderPreviewDto {
    /// Código do cupom.
    pub code: String,
    /// Campanha encontrada pelo código.
    pub coupon_id: String,
    /// Quantidade coberta pelo desconto, em string decimal.
    #[serde(with = "crate::wire::exact")]
    pub covered_quantity: Decimal,
    /// Moeda ISO 4217; `null` quando não se aplica.
    pub currency: Option<String>,
    /// Desconto que seria concedido, em string decimal.
    #[serde(with = "crate::wire::exact")]
    pub discount_amount: Decimal,
    /// Base já recortada por alvo e por `unit_limit`.
    #[serde(with = "crate::wire::exact")]
    pub eligible_amount: Decimal,
    /// Rótulo estável.
    ///
    /// Valores: `exclusive`, `cumulative`.
    pub stacking: SalesCouponStacking,
    /// Desconto de linha que o cupom exclusivo apagaria, em string decimal.
    #[serde(with = "crate::wire::exact")]
    pub suppressed_discount: Decimal,
    /// Total do documento depois do cupom.
    #[serde(with = "crate::wire::exact")]
    pub total_amount: Decimal,
}

/// Página de `CouponDto`, em ordem estável, com o cursor da próxima.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CouponPageDto {
    /// Os itens desta página.
    pub items: Vec<CouponDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for CouponPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for CouponPageDto {
    type Item = CouponDto;
    fn into_items(self) -> Vec<CouponDto> {
        self.items
    }
}

/// Resgate. `document_hash` NÃO viaja: é detalhe de imposição do teto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CouponRedemptionDto {
    /// Código do cupom usado.
    pub code: String,
    /// Campanha resgatada.
    pub coupon_id: String,
    /// Quantidade coberta pelo desconto, em string decimal; `null` quando não se aplica.
    #[serde(default, with = "crate::wire::exact")]
    pub covered_quantity: Option<Decimal>,
    /// Quando foi registrado (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Moeda ISO 4217.
    pub currency: String,
    /// Desconto concedido, em string decimal.
    #[serde(with = "crate::wire::exact")]
    pub discount_amount: Decimal,
    /// Base elegível ao desconto, em string decimal.
    #[serde(with = "crate::wire::exact")]
    pub eligible_amount: Decimal,
    /// Dias grátis concedidos; só no resgate da adesão de assinatura, `null` nos demais.
    pub granted_days: Option<i32>,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Documento em que o cupom foi resgatado, do tipo indicado em `reference_type`.
    pub reference_id: String,
    /// Tipo do documento em que o cupom foi resgatado.
    ///
    /// Valores: `sales_order`, `subscription_cycle`, `checkout`, `subscription`.
    pub reference_type: SalesCouponReferenceType,
    /// Motivo da devolução; `null` enquanto vale.
    pub release_reason: Option<String>,
    /// Quando o resgate foi devolvido ao teto (RFC 3339); `null` enquanto vale.
    pub released_at: Option<DateTime<Utc>>,
    /// Estado do resgate. Valores: `redeemed`, `released`.
    pub status: SalesCouponRedemptionStatus,
    /// Desconto de linha que o cupom exclusivo apagou, em string decimal.
    #[serde(with = "crate::wire::exact")]
    pub suppressed_discount: Decimal,
}

/// Página de `CouponRedemptionDto`, em ordem estável, com o cursor da próxima.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CouponRedemptionPageDto {
    /// Os itens desta página.
    pub items: Vec<CouponRedemptionDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for CouponRedemptionPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for CouponRedemptionPageDto {
    type Item = CouponRedemptionDto;
    fn into_items(self) -> Vec<CouponRedemptionDto> {
        self.items
    }
}

/// Novo estado da campanha.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CouponStatusBody {
    /// `active` | `paused` | `archived`. Arquivar é terminal.
    pub status: SalesCouponStatus,
}

impl CouponStatusBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(status: SalesCouponStatus) -> Self {
        Self { status }
    }
}

/// Um alvo da campanha: sem nenhum, ela vale para o documento inteiro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CouponTargetBody {
    /// O id da coisa apontada (Snowflake).
    pub target_id: String,
    /// `variant` | `product` | `category`.
    pub r#type: SalesCouponTargetType,
}

impl CouponTargetBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(target_id: impl Into<String>, r#type: SalesCouponTargetType) -> Self {
        Self {
            target_id: target_id.into(),
            r#type,
        }
    }
}

/// Alvo de uma campanha: o que o desconto cobre.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CouponTargetDto {
    /// Identificador do alvo, do tipo indicado em `type`.
    pub target_id: String,
    /// Tipo do alvo.
    ///
    /// Valores: `variant`, `product`, `category`.
    pub r#type: SalesCouponTargetType,
}

/// Cadastro do terminal (o caixa físico).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateCashTerminalBody {
    /// Número do caixa na loja, 1 a 999, único na organização.
    pub code: i32,
    /// Série da NFC-e do terminal.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub fiscal_series: Nullable<i32>,
    /// Desconto acima deste percentual do total exige supervisor.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub max_discount_percent: Nullable<Decimal>,
    /// Mais unidades de um mesmo item que a venda leva sem supervisor; o limite do produto vence este. Ausente = não limita.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub max_item_quantity: Nullable<Decimal>,
    /// Nome que aparece na tela ("Caixa 1").
    pub name: String,
    /// Depósito de onde a venda do terminal sai. Ausente = o Principal.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub warehouse_id: Nullable<String>,
    /// Sangria acima disto exige supervisor. Ausente = sem limite.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub withdrawal_limit: Nullable<Decimal>,
}

impl CreateCashTerminalBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(code: i32, name: impl Into<String>) -> Self {
        Self {
            code,
            name: name.into(),
            fiscal_series: Nullable::Absent,
            max_discount_percent: Nullable::Absent,
            max_item_quantity: Nullable::Absent,
            warehouse_id: Nullable::Absent,
            withdrawal_limit: Nullable::Absent,
        }
    }

    /// Preenche `fiscal_series`.
    #[must_use]
    #[inline]
    pub fn fiscal_series(mut self, fiscal_series: impl Into<Nullable<i32>>) -> Self {
        self.fiscal_series = fiscal_series.into();
        self
    }

    /// Preenche `max_discount_percent`.
    #[must_use]
    #[inline]
    pub fn max_discount_percent(
        mut self,
        max_discount_percent: impl Into<Nullable<Decimal>>,
    ) -> Self {
        self.max_discount_percent = max_discount_percent.into();
        self
    }

    /// Preenche `max_item_quantity`.
    #[must_use]
    #[inline]
    pub fn max_item_quantity(mut self, max_item_quantity: impl Into<Nullable<Decimal>>) -> Self {
        self.max_item_quantity = max_item_quantity.into();
        self
    }

    /// Preenche `warehouse_id`.
    #[must_use]
    #[inline]
    pub fn warehouse_id(mut self, warehouse_id: impl Into<Nullable<String>>) -> Self {
        self.warehouse_id = warehouse_id.into();
        self
    }

    /// Preenche `withdrawal_limit`.
    #[must_use]
    #[inline]
    pub fn withdrawal_limit(mut self, withdrawal_limit: impl Into<Nullable<Decimal>>) -> Self {
        self.withdrawal_limit = withdrawal_limit.into();
        self
    }
}

/// Criação de campanha.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateCouponBody {
    /// Valor fixo como string decimal. Exigido em `amount`.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub amount_off: Nullable<Decimal>,
    /// Código que o cliente digita. Normalizado em maiúsculas: `promo10` e
    /// `PROMO10` são a mesma campanha, e não duas com o mesmo nome na tela.
    pub code: String,
    /// ISO-4217 do valor fixo. Ausente = a moeda do documento.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub currency: Nullable<String>,
    /// Texto livre.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
    /// `percent` | `amount` | `free_days`.
    ///
    /// `free_days` não abate valor: estende o teste de UMA
    /// adesão a plano de recorrência. Exige `free_days`, `trial_stacking` e
    /// `max_redemptions_per_document`, e recusa valor, moeda, piso, teto de
    /// valor, `unit_limit`, acumulação `cumulative` e alvos.
    pub discount_type: SalesCouponDiscountType,
    /// Dias de teste concedidos, 1..365. Só em `free_days`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub free_days: Nullable<i32>,
    /// O "máximo por CPF": teto de VALOR concedido por documento do cliente.
    ///
    /// ⚠️ Campanha com este teto **recusa** documento comercial sem cliente
    /// identificado: sem documento não há acumulador, e conceder porque não dá
    /// para verificar é o mesmo que não ter o teto.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub max_amount_per_document: Nullable<Decimal>,
    /// Teto global de resgates. Ausente = sem teto.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub max_redemptions: Nullable<i64>,
    /// Teto de resgates por documento do cliente.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub max_redemptions_per_document: Nullable<i32>,
    /// Piso do documento para a campanha valer.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub min_order_amount: Nullable<Decimal>,
    /// Rótulo exibido.
    pub name: String,
    /// Percentual como string decimal, `0 < x <= 100`. Exigido em `percent`.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub percent_off: Nullable<Decimal>,
    /// Ciclos cobertos (1-120), obrigatório em `n_cycles`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub recurrence_cycles: Nullable<i32>,
    /// Quanto tempo o desconto vale numa assinatura:
    /// `first_cycle`, `n_cycles`, `until_date` ou `forever`.
    ///
    /// Ausente = a campanha não vale em assinatura por código digitado. Com
    /// ele, o comprador digita o código na cesta de plano e a assinatura nasce
    /// com o desconto pelo tempo daqui. Recusado em `free_days` e em campanha
    /// com alvos. Imutável, como o valor.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub recurrence_scope: Nullable<SalesCouponRecurrenceScope>,
    /// Último dia de início de ciclo coberto (`YYYY-MM-DD`), obrigatório em
    /// `until_date`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub recurrence_until: Nullable<NaiveDate>,
    /// `exclusive` (default) substitui os descontos já aplicados; `cumulative`
    /// soma a eles, sempre por último.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub stacking: Nullable<SalesCouponStacking>,
    /// Alvos. Vazio = documento inteiro.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub targets: Nullable<Vec<CouponTargetBody>>,
    /// `add` soma ao teste do plano (7 + 7 = 14); `max` vale o maior dos dois
    /// (7 e 7 dão 7). Só em `free_days`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub trial_stacking: Nullable<SalesCouponTrialStacking>,
    /// Quantidade máxima coberta pelo desconto. O excedente da linha paga preço
    /// cheio, em vez de a campanha recusar o pedido inteiro.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub unit_limit: Nullable<Decimal>,
    /// Início da vigência (RFC 3339). Ausente = vale desde já.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub valid_from: Nullable<DateTime<Utc>>,
    /// Fim da vigência (RFC 3339). Ausente = não vence.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub valid_to: Nullable<DateTime<Utc>>,
}

impl CreateCouponBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        code: impl Into<String>,
        discount_type: SalesCouponDiscountType,
        name: impl Into<String>,
    ) -> Self {
        Self {
            code: code.into(),
            discount_type,
            name: name.into(),
            amount_off: Nullable::Absent,
            currency: Nullable::Absent,
            description: Nullable::Absent,
            free_days: Nullable::Absent,
            max_amount_per_document: Nullable::Absent,
            max_redemptions: Nullable::Absent,
            max_redemptions_per_document: Nullable::Absent,
            min_order_amount: Nullable::Absent,
            percent_off: Nullable::Absent,
            recurrence_cycles: Nullable::Absent,
            recurrence_scope: Nullable::Absent,
            recurrence_until: Nullable::Absent,
            stacking: Nullable::Absent,
            targets: Nullable::Absent,
            trial_stacking: Nullable::Absent,
            unit_limit: Nullable::Absent,
            valid_from: Nullable::Absent,
            valid_to: Nullable::Absent,
        }
    }

    /// Preenche `amount_off`.
    #[must_use]
    #[inline]
    pub fn amount_off(mut self, amount_off: impl Into<Nullable<Decimal>>) -> Self {
        self.amount_off = amount_off.into();
        self
    }

    /// Preenche `currency`.
    #[must_use]
    #[inline]
    pub fn currency(mut self, currency: impl Into<Nullable<String>>) -> Self {
        self.currency = currency.into();
        self
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<Nullable<String>>) -> Self {
        self.description = description.into();
        self
    }

    /// Preenche `free_days`.
    #[must_use]
    #[inline]
    pub fn free_days(mut self, free_days: impl Into<Nullable<i32>>) -> Self {
        self.free_days = free_days.into();
        self
    }

    /// Preenche `max_amount_per_document`.
    #[must_use]
    #[inline]
    pub fn max_amount_per_document(
        mut self,
        max_amount_per_document: impl Into<Nullable<Decimal>>,
    ) -> Self {
        self.max_amount_per_document = max_amount_per_document.into();
        self
    }

    /// Preenche `max_redemptions`.
    #[must_use]
    #[inline]
    pub fn max_redemptions(mut self, max_redemptions: impl Into<Nullable<i64>>) -> Self {
        self.max_redemptions = max_redemptions.into();
        self
    }

    /// Preenche `max_redemptions_per_document`.
    #[must_use]
    #[inline]
    pub fn max_redemptions_per_document(
        mut self,
        max_redemptions_per_document: impl Into<Nullable<i32>>,
    ) -> Self {
        self.max_redemptions_per_document = max_redemptions_per_document.into();
        self
    }

    /// Preenche `min_order_amount`.
    #[must_use]
    #[inline]
    pub fn min_order_amount(mut self, min_order_amount: impl Into<Nullable<Decimal>>) -> Self {
        self.min_order_amount = min_order_amount.into();
        self
    }

    /// Preenche `percent_off`.
    #[must_use]
    #[inline]
    pub fn percent_off(mut self, percent_off: impl Into<Nullable<Decimal>>) -> Self {
        self.percent_off = percent_off.into();
        self
    }

    /// Preenche `recurrence_cycles`.
    #[must_use]
    #[inline]
    pub fn recurrence_cycles(mut self, recurrence_cycles: impl Into<Nullable<i32>>) -> Self {
        self.recurrence_cycles = recurrence_cycles.into();
        self
    }

    /// Preenche `recurrence_scope`.
    #[must_use]
    #[inline]
    pub fn recurrence_scope(
        mut self,
        recurrence_scope: impl Into<Nullable<SalesCouponRecurrenceScope>>,
    ) -> Self {
        self.recurrence_scope = recurrence_scope.into();
        self
    }

    /// Preenche `recurrence_until`.
    #[must_use]
    #[inline]
    pub fn recurrence_until(mut self, recurrence_until: impl Into<Nullable<NaiveDate>>) -> Self {
        self.recurrence_until = recurrence_until.into();
        self
    }

    /// Preenche `stacking`.
    #[must_use]
    #[inline]
    pub fn stacking(mut self, stacking: impl Into<Nullable<SalesCouponStacking>>) -> Self {
        self.stacking = stacking.into();
        self
    }

    /// Preenche `targets`.
    #[must_use]
    #[inline]
    pub fn targets(mut self, targets: impl Into<Nullable<Vec<CouponTargetBody>>>) -> Self {
        self.targets = targets.into();
        self
    }

    /// Preenche `trial_stacking`.
    #[must_use]
    #[inline]
    pub fn trial_stacking(
        mut self,
        trial_stacking: impl Into<Nullable<SalesCouponTrialStacking>>,
    ) -> Self {
        self.trial_stacking = trial_stacking.into();
        self
    }

    /// Preenche `unit_limit`.
    #[must_use]
    #[inline]
    pub fn unit_limit(mut self, unit_limit: impl Into<Nullable<Decimal>>) -> Self {
        self.unit_limit = unit_limit.into();
        self
    }

    /// Preenche `valid_from`.
    #[must_use]
    #[inline]
    pub fn valid_from(mut self, valid_from: impl Into<Nullable<DateTime<Utc>>>) -> Self {
        self.valid_from = valid_from.into();
        self
    }

    /// Preenche `valid_to`.
    #[must_use]
    #[inline]
    pub fn valid_to(mut self, valid_to: impl Into<Nullable<DateTime<Utc>>>) -> Self {
        self.valid_to = valid_to.into();
        self
    }
}

/// Criação do documento. Nasce como **orçamento**.
///
/// **Idempotente pela `external_ref`**: repetir com a mesma origem e
/// referência devolve o documento já criado em vez de criar um segundo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct CreateOrderBody {
    /// Pessoa do `iam`. Ausente é legítimo: orçamento de balcão não tem
    /// cliente cadastrado. A **venda direta** exige um; a venda de
    /// **marketplace** aceita `customer_snapshot` no lugar.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub customer_person_id: Nullable<String>,
    /// O comprador como o provider o entregou. Na venda de marketplace
    /// substitui a pessoa; na direta é só informativo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub customer_snapshot: Nullable<SalesCustomerSnapshotBody>,
    /// Id do pedido no provider. **Obrigatório** com `origin = marketplace`,
    /// **proibido** com `direct`. Único por tenant e origem.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub external_ref: Nullable<String>,
    /// Linhas. Pode nascer vazio: orçamento em branco é caso real de balcão.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub items: Nullable<Vec<OrderItemBody>>,
    /// Observações que saem no documento impresso.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub notes: Nullable<String>,
    /// `direct` (default) ou `marketplace`. De onde o pedido veio: é "quem é
    /// o dono do id deste pedido", não canal de venda.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub origin: Nullable<SalesOrderOrigin>,
    /// Ausente = tabela padrão do escopo (organização, com recuo no tenant).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub price_list_id: Nullable<String>,
    /// Membro do `iam` que vendeu.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub salesperson_member_id: Nullable<String>,
    /// Validade da proposta (`YYYY-MM-DD`). **Informativa**: nada expira
    /// sozinho, e um orçamento vencido continua consultável.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub valid_until: Nullable<NaiveDate>,
}

impl CreateOrderBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            customer_person_id: Nullable::Absent,
            customer_snapshot: Nullable::Absent,
            external_ref: Nullable::Absent,
            items: Nullable::Absent,
            notes: Nullable::Absent,
            origin: Nullable::Absent,
            price_list_id: Nullable::Absent,
            salesperson_member_id: Nullable::Absent,
            valid_until: Nullable::Absent,
        }
    }

    /// Preenche `customer_person_id`.
    #[must_use]
    #[inline]
    pub fn customer_person_id(mut self, customer_person_id: impl Into<Nullable<String>>) -> Self {
        self.customer_person_id = customer_person_id.into();
        self
    }

    /// Preenche `customer_snapshot`.
    #[must_use]
    #[inline]
    pub fn customer_snapshot(
        mut self,
        customer_snapshot: impl Into<Nullable<SalesCustomerSnapshotBody>>,
    ) -> Self {
        self.customer_snapshot = customer_snapshot.into();
        self
    }

    /// Preenche `external_ref`.
    #[must_use]
    #[inline]
    pub fn external_ref(mut self, external_ref: impl Into<Nullable<String>>) -> Self {
        self.external_ref = external_ref.into();
        self
    }

    /// Preenche `items`.
    #[must_use]
    #[inline]
    pub fn items(mut self, items: impl Into<Nullable<Vec<OrderItemBody>>>) -> Self {
        self.items = items.into();
        self
    }

    /// Preenche `notes`.
    #[must_use]
    #[inline]
    pub fn notes(mut self, notes: impl Into<Nullable<String>>) -> Self {
        self.notes = notes.into();
        self
    }

    /// Preenche `origin`.
    #[must_use]
    #[inline]
    pub fn origin(mut self, origin: impl Into<Nullable<SalesOrderOrigin>>) -> Self {
        self.origin = origin.into();
        self
    }

    /// Preenche `price_list_id`.
    #[must_use]
    #[inline]
    pub fn price_list_id(mut self, price_list_id: impl Into<Nullable<String>>) -> Self {
        self.price_list_id = price_list_id.into();
        self
    }

    /// Preenche `salesperson_member_id`.
    #[must_use]
    #[inline]
    pub fn salesperson_member_id(
        mut self,
        salesperson_member_id: impl Into<Nullable<String>>,
    ) -> Self {
        self.salesperson_member_id = salesperson_member_id.into();
        self
    }

    /// Preenche `valid_until`.
    #[must_use]
    #[inline]
    pub fn valid_until(mut self, valid_until: impl Into<Nullable<NaiveDate>>) -> Self {
        self.valid_until = valid_until.into();
        self
    }
}

/// Pedido de código de pareamento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreatePairingCodeBody {
    /// Nome do servidor (ex.: "Loja Centro").
    pub name: String,
    /// Depósito da loja (Snowflake).
    pub warehouse_id: String,
}

impl CreatePairingCodeBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>, warehouse_id: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            warehouse_id: warehouse_id.into(),
        }
    }
}

/// Criação de uma tabela de preço.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreatePriceListBody {
    /// Código estável, único no tenant (ex.: `VAREJO`, `ATACADO`).
    pub code: String,
    /// ISO-4217. Ausente = `BRL`. **Não muda depois**: trocar a moeda
    /// reinterpretaria todo preço já gravado sem mexer num único número.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub currency: Nullable<String>,
    /// Tabela usada quando o pedido não escolhe nenhuma. No máximo uma por
    /// escopo: marcar esta desmarca a anterior.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub is_default: Nullable<bool>,
    /// Rótulo exibido na tela.
    pub name: String,
    /// Início da vigência (`YYYY-MM-DD`). Ausente = sem limite.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub valid_from: Nullable<NaiveDate>,
    /// Fim da vigência (`YYYY-MM-DD`). Ausente = sem limite.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub valid_to: Nullable<NaiveDate>,
}

impl CreatePriceListBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(code: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            name: name.into(),
            currency: Nullable::Absent,
            is_default: Nullable::Absent,
            valid_from: Nullable::Absent,
            valid_to: Nullable::Absent,
        }
    }

    /// Preenche `currency`.
    #[must_use]
    #[inline]
    pub fn currency(mut self, currency: impl Into<Nullable<String>>) -> Self {
        self.currency = currency.into();
        self
    }

    /// Preenche `is_default`.
    #[must_use]
    #[inline]
    pub fn is_default(mut self, is_default: impl Into<Nullable<bool>>) -> Self {
        self.is_default = is_default.into();
        self
    }

    /// Preenche `valid_from`.
    #[must_use]
    #[inline]
    pub fn valid_from(mut self, valid_from: impl Into<Nullable<NaiveDate>>) -> Self {
        self.valid_from = valid_from.into();
        self
    }

    /// Preenche `valid_to`.
    #[must_use]
    #[inline]
    pub fn valid_to(mut self, valid_to: impl Into<Nullable<NaiveDate>>) -> Self {
        self.valid_to = valid_to.into();
        self
    }
}

/// Contagem, soma e notas de um dia.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DiscrepancyTotalsDto {
    /// Vendas com NFC-e.
    #[serde(with = "crate::wire::exact")]
    pub notes_count: i64,
    /// Vendas de balcao.
    #[serde(with = "crate::wire::exact")]
    pub sales_count: i64,
    /// Soma das vendas.
    #[serde(with = "crate::wire::exact")]
    pub sales_total: Decimal,
}

/// Faturamento de uma venda.
///
/// ⚠️ **Não há número de parcelas nem periodicidade**: a venda gera UM título, e
/// parcelar é função futura. Aceitar os campos e ignorá-los seria
/// pior que não tê-los - a tela pediria 3x, a API responderia `200` e o cliente
/// receberia um título do valor inteiro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct GenerateReceivablesBody {
    /// Sacado do título quando **não** é o cliente do pedido: a venda de
    /// marketplace é sacada contra a pessoa do marketplace no `iam`, porque
    /// é ele quem deve o líquido ao tenant. Ausente = o cliente do pedido;
    /// pedido sem cliente e sem sacado é recusado com `412`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub drawee_person_id: Nullable<String>,
    /// Chave de idempotência do título no `pay`. Ausente = `fz:sale-{id}`.
    /// O marketplace manda `mkt:{provider}:{account_id}:{external_order_id}`,
    /// a mesma referência que o repasse vai citar.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub external_ref: Nullable<String>,
    /// Vencimento do título (`YYYY-MM-DD`). Ausente usa o prazo padrão da
    /// configuração, contado de hoje.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub first_due_date: Nullable<NaiveDate>,
    /// `system` (default): o dinheiro entra por aqui, por cobrança ou link.
    /// `external`: entrou fora e nós apenas anotamos. `marketplace`: baixado
    /// pela importação do repasse do marketplace; nem cobrança nem
    /// `mark-paid-externally` alcançam esse título.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub settlement_mode: Nullable<SalesSettlementMode>,
}

impl GenerateReceivablesBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            drawee_person_id: Nullable::Absent,
            external_ref: Nullable::Absent,
            first_due_date: Nullable::Absent,
            settlement_mode: Nullable::Absent,
        }
    }

    /// Preenche `drawee_person_id`.
    #[must_use]
    #[inline]
    pub fn drawee_person_id(mut self, drawee_person_id: impl Into<Nullable<String>>) -> Self {
        self.drawee_person_id = drawee_person_id.into();
        self
    }

    /// Preenche `external_ref`.
    #[must_use]
    #[inline]
    pub fn external_ref(mut self, external_ref: impl Into<Nullable<String>>) -> Self {
        self.external_ref = external_ref.into();
        self
    }

    /// Preenche `first_due_date`.
    #[must_use]
    #[inline]
    pub fn first_due_date(mut self, first_due_date: impl Into<Nullable<NaiveDate>>) -> Self {
        self.first_due_date = first_due_date.into();
        self
    }

    /// Preenche `settlement_mode`.
    #[must_use]
    #[inline]
    pub fn settlement_mode(
        mut self,
        settlement_mode: impl Into<Nullable<SalesSettlementMode>>,
    ) -> Self {
        self.settlement_mode = settlement_mode.into();
        self
    }
}

/// Emissão da nota de uma venda.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct IssueFiscalDocumentBody {
    /// `55` (NF-e) ou `65` (NFC-e). Ausente = NFC-e na venda de balcão e o
    /// modelo da configuração nas outras.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub document_model: Nullable<i32>,
    /// Série da numeração. Ausente = a da configuração. Existe porque quem
    /// separa séries por loja ou por canal decide isso na emissão.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub series: Nullable<i32>,
}

impl IssueFiscalDocumentBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            document_model: Nullable::Absent,
            series: Nullable::Absent,
        }
    }

    /// Preenche `document_model`.
    #[must_use]
    #[inline]
    pub fn document_model(mut self, document_model: impl Into<Nullable<i32>>) -> Self {
        self.document_model = document_model.into();
        self
    }

    /// Preenche `series`.
    #[must_use]
    #[inline]
    pub fn series(mut self, series: impl Into<Nullable<i32>>) -> Self {
        self.series = series.into();
        self
    }
}

/// Emissão da nota de devolução.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct IssueReturnDocumentBody {
    /// Série. Ausente = a da configuração fiscal de vendas.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub series: Nullable<i32>,
}

impl IssueReturnDocumentBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            series: Nullable::Absent,
        }
    }

    /// Preenche `series`.
    #[must_use]
    #[inline]
    pub fn series(mut self, series: impl Into<Nullable<i32>>) -> Self {
        self.series = series.into();
        self
    }
}

/// O módulo pago da loja.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LocalModuleDto {
    /// `full`, `read_only` ou `none`. A loja só vende com `full`.
    pub level: String,
    /// Fim do período pago (`full`) ou da janela de leitura (`read_only`),
    /// RFC 3339; `null` sem fim agendado ou com `none`.
    pub valid_until: Option<String>,
}

/// Lote da fila de saída (até 50 itens).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LocalServerBatchBody {
    /// Saúde da loja, opcional e consultiva; só com `health_signal`
    /// no `seq`. Com a fila vazia a loja manda `items: []` só com ela.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub health: Nullable<LocalServerHealthDto>,
    /// Itens, na ordem da fila.
    pub items: Vec<LocalServerBatchItemDto>,
}

impl LocalServerBatchBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(items: impl IntoIterator<Item = impl Into<LocalServerBatchItemDto>>) -> Self {
        Self {
            items: items.into_iter().map(Into::into).collect(),
            health: Nullable::Absent,
        }
    }

    /// Preenche `health`.
    #[must_use]
    #[inline]
    pub fn health(mut self, health: impl Into<Nullable<LocalServerHealthDto>>) -> Self {
        self.health = health.into();
        self
    }
}

/// Item do lote.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LocalServerBatchItemDto {
    /// Id do item na fila de saída: a chave de idempotência.
    pub id: String,
    /// `counter_sale`, `cash_session_open`, `cash_movement`,
    /// `cash_session_close`, `order_create`, `order_cancel`,
    /// `stock_movement`, `stock_transfer`, `person_create` ou `sales_hourly`.
    pub kind: String,
    /// Quando aconteceu na loja (RFC 3339).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub occurred_at: Nullable<String>,
    /// Conteúdo do item.
    pub payload: Value,
}

impl LocalServerBatchItemDto {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(id: impl Into<String>, kind: impl Into<String>, payload: Value) -> Self {
        Self {
            id: id.into(),
            kind: kind.into(),
            payload,
            occurred_at: Nullable::Absent,
        }
    }

    /// Preenche `occurred_at`.
    #[must_use]
    #[inline]
    pub fn occurred_at(mut self, occurred_at: impl Into<Nullable<String>>) -> Self {
        self.occurred_at = occurred_at.into();
        self
    }
}

/// Resposta do lote.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LocalServerBatchResultDto {
    /// Um resultado por item, na ordem do pedido.
    pub results: Vec<LocalServerItemResultDto>,
    /// Hora do hub (RFC 3339).
    pub server_time: String,
}

/// Servidor da loja.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LocalServerDto {
    /// Validade do código de pareamento.
    pub code_expires_at: String,
    /// Cadastro.
    pub created_at: String,
    /// Último sinal de saúde da loja; ausente se nunca chegou.
    pub health: Option<LocalServerHealthDto>,
    /// Hora do servidor remoto em que o sinal chegou.
    pub health_at: Option<String>,
    /// Id (Snowflake).
    pub id: String,
    /// Impressão digital da chave pública (16 hex).
    pub key_fingerprint: Option<String>,
    /// Último contato assinado.
    pub last_seen_at: Option<String>,
    /// Nome dado pelo admin.
    pub name: String,
    /// Série de NFC-e reservada ao servidor (501-889) e o último
    /// número já visto nela; ausente sem reserva viva.
    pub nfce_series: Option<LocalServerSeriesDto>,
    /// Organização.
    pub organization_id: String,
    /// Pareamento.
    pub paired_at: Option<String>,
    /// Revogação.
    pub revoked_at: Option<String>,
    /// `pending`, `active` ou `revoked`.
    pub status: LocalServerStatus,
    /// Versão informada no pareamento.
    pub version: Option<String>,
    /// Depósito da loja.
    pub warehouse_id: String,
}

/// Página de feed hub -> loja.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LocalServerFeedDto {
    /// `products`, `prices`, `barcodes`, `terminals`, `stock`, `customers`
    /// ou `operators`.
    pub collection: String,
    /// Ids que saíram.
    pub deletes: Vec<String>,
    /// Há mais páginas: chamar de novo com `next_cursor`.
    pub has_more: bool,
    /// Cursor da próxima chamada.
    pub next_cursor: String,
    /// A loja recomeça a coleção antes de aplicar.
    pub reset: bool,
    /// Hora do hub (RFC 3339).
    pub server_time: String,
    /// Linhas novas ou mudadas.
    pub upserts: Vec<Map<String, Value>>,
}

/// Resumo de saúde da loja: só números e códigos (LGPD). No lote é opcional
/// e consultivo: fora do formato é descartado sem recusar o lote, e a loja só
/// manda quando o `seq` anuncia `health_signal`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LocalServerHealthDto {
    /// Códigos dos alarmes ativos (slug, até 32).
    pub alarms: Vec<String>,
    /// Relógio da loja menos o do servidor remoto, em segundos.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub clock_skew_seconds: Nullable<i64>,
    /// Uso do disco mais cheio, em % (0-100).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub disk_used_percent: Nullable<i32>,
    /// Última volta de envio sem falha (RFC 3339).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub last_sync_ok_at: Nullable<String>,
    /// `ok`, `warn` ou `critical`.
    pub level: String,
    /// Fila por estado.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub queue: Nullable<LocalServerHealthQueueDto>,
    /// Versão do binário da loja.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub version: Nullable<String>,
}

impl LocalServerHealthDto {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        alarms: impl IntoIterator<Item = impl Into<String>>,
        level: impl Into<String>,
    ) -> Self {
        Self {
            alarms: alarms.into_iter().map(Into::into).collect(),
            level: level.into(),
            clock_skew_seconds: Nullable::Absent,
            disk_used_percent: Nullable::Absent,
            last_sync_ok_at: Nullable::Absent,
            queue: Nullable::Absent,
            version: Nullable::Absent,
        }
    }

    /// Preenche `clock_skew_seconds`.
    #[must_use]
    #[inline]
    pub fn clock_skew_seconds(mut self, clock_skew_seconds: impl Into<Nullable<i64>>) -> Self {
        self.clock_skew_seconds = clock_skew_seconds.into();
        self
    }

    /// Preenche `disk_used_percent`.
    #[must_use]
    #[inline]
    pub fn disk_used_percent(mut self, disk_used_percent: impl Into<Nullable<i32>>) -> Self {
        self.disk_used_percent = disk_used_percent.into();
        self
    }

    /// Preenche `last_sync_ok_at`.
    #[must_use]
    #[inline]
    pub fn last_sync_ok_at(mut self, last_sync_ok_at: impl Into<Nullable<String>>) -> Self {
        self.last_sync_ok_at = last_sync_ok_at.into();
        self
    }

    /// Preenche `queue`.
    #[must_use]
    #[inline]
    pub fn queue(mut self, queue: impl Into<Nullable<LocalServerHealthQueueDto>>) -> Self {
        self.queue = queue.into();
        self
    }

    /// Preenche `version`.
    #[must_use]
    #[inline]
    pub fn version(mut self, version: impl Into<Nullable<String>>) -> Self {
        self.version = version.into();
        self
    }
}

/// Fila de saída da loja por estado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LocalServerHealthQueueDto {
    /// Confirmados.
    #[serde(with = "crate::wire::exact")]
    pub confirmed: i64,
    /// Idade da pendência mais velha, em minutos.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub oldest_pending_minutes: Nullable<i64>,
    /// Esperando envio.
    #[serde(with = "crate::wire::exact")]
    pub pending: i64,
    /// Recusados.
    #[serde(with = "crate::wire::exact")]
    pub refused: i64,
    /// Enviados sem resposta.
    #[serde(with = "crate::wire::exact")]
    pub sent: i64,
}

impl LocalServerHealthQueueDto {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(confirmed: i64, pending: i64, refused: i64, sent: i64) -> Self {
        Self {
            confirmed,
            pending,
            refused,
            sent,
            oldest_pending_minutes: Nullable::Absent,
        }
    }

    /// Preenche `oldest_pending_minutes`.
    #[must_use]
    #[inline]
    pub fn oldest_pending_minutes(
        mut self,
        oldest_pending_minutes: impl Into<Nullable<i64>>,
    ) -> Self {
        self.oldest_pending_minutes = oldest_pending_minutes.into();
        self
    }
}

/// Resultado de um item.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LocalServerItemResultDto {
    /// Motivo (slug).
    pub code: Option<String>,
    /// Registro que o item criou no hub (pessoa do `person_create`, turno,
    /// pedido, movimento): a loja guarda para nao mandar o id dela de novo.
    pub hub_id: Option<String>,
    /// Id do item.
    pub id: String,
    /// Detalhe.
    pub message: Option<String>,
    /// Pedido criado no hub.
    pub order_id: Option<String>,
    /// `accepted`, `duplicate`, `refused` ou `retry`.
    pub status: LocalServerItemStatus,
}

string_enum! {
    /// Desfecho de um item do lote: só documenta os valores, o fio é texto.
    pub enum LocalServerItemStatus {
        Accepted = "accepted",
        Duplicate = "duplicate",
        Refused = "refused",
        Retry = "retry",
    }
}

/// Lista dos servidores da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LocalServerListDto {
    /// Servidores, do mais novo ao mais antigo.
    pub items: Vec<LocalServerDto>,
}

/// Pedido de pareamento, como o servidor da loja envia.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LocalServerPairBody {
    /// Código de uso único.
    pub code: String,
    /// Chave pública Ed25519 (32 bytes, base64url sem preenchimento).
    pub public_key: String,
    /// Versão do servidor.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub version: Nullable<String>,
}

impl LocalServerPairBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(code: impl Into<String>, public_key: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            public_key: public_key.into(),
            version: Nullable::Absent,
        }
    }

    /// Preenche `version`.
    #[must_use]
    #[inline]
    pub fn version(mut self, version: impl Into<Nullable<String>>) -> Self {
        self.version = version.into();
        self
    }
}

/// Resposta do pareamento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LocalServerPairedDto {
    /// Chaves públicas Ed25519 (base64url sem preenchimento) que assinam o
    /// pacote do App servido pela loja. A loja soma às do build.
    /// Só são confiáveis porque o pareamento anda em canal autenticado (TLS
    /// do hub com certificado conferido e código de uso único). Vazia quando
    /// o hub não tem chave configurada.
    pub app_bundle_keys: Vec<String>,
    /// Nome.
    pub name: String,
    /// Série de NFC-e de contingência reservada ao servidor (faixa 501-889); `null` quando a faixa do tenant está cheia.
    pub nfce_series: Option<LocalServerReservedSeriesDto>,
    /// Organização.
    pub organization_id: String,
    /// Id do servidor (vai no `x-fz-server`).
    pub server_id: String,
    /// Hora do hub (RFC 3339).
    pub server_time: String,
    /// Tenant.
    pub tenant_id: String,
    /// Depósito.
    pub warehouse_id: String,
}

/// Código de pareamento: aparece uma vez só.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LocalServerPairingCodeDto {
    /// Código de uso único, digitado no `pdv-server pair`.
    pub code: String,
    /// Validade do código.
    pub expires_at: String,
    /// O servidor criado (`pending`).
    pub server: LocalServerDto,
}

/// Série de NFC-e reservada no pareamento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LocalServerReservedSeriesDto {
    /// Último número já usado na série: a loja começa no seguinte.
    #[serde(with = "crate::wire::exact")]
    pub last_number: i64,
    /// Série (501-889).
    pub series: i32,
}

/// Marcas das coleções do feed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LocalServerSeqDto {
    /// O que este hub sabe receber além do lote básico.
    /// `store_note`: venda com NFC-e da loja e o item `nfce_contingency`. Sem
    /// ela a loja segura essas vendas na fila.
    pub capabilities: Vec<String>,
    /// Uma por coleção que o hub sabe marcar; as outras a loja consulta sempre.
    pub collections: Vec<LocalServerSeqItemDto>,
    /// Commit que o hub roda (hex de 7 a 40). A loja só aceita
    /// atualização deste mesmo commit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hub_commit: Option<String>,
    /// O módulo pago da loja no tenant do servidor que assinou. A resposta não é assinada: o campo viaja no TLS do hub
    /// em resposta a um pedido assinado pela loja, e não há assinatura de
    /// resposta a estender. Ausente quando o `catalog` é anterior ao
    ///  (escopo zero): o corpo passa como veio e a loja não trava.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub local_module: Option<LocalModuleDto>,
    /// Hora do hub (RFC 3339).
    pub server_time: String,
}

/// Marca de uma coleção do feed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LocalServerSeqItemDto {
    /// `products`, `prices`, `barcodes` ou `terminals`.
    pub collection: String,
    /// Opaca. Igual à da leitura anterior: nada novo na coleção.
    pub seq: String,
}

/// Série reservada de um servidor na listagem.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LocalServerSeriesDto {
    /// Último número já usado na série.
    #[serde(with = "crate::wire::exact")]
    pub last_number: i64,
    /// Série (501-889).
    pub series: i32,
}

string_enum! {
    /// Situação do servidor da loja: só documenta os valores, o fio é texto.
    pub enum LocalServerStatus {
        Pending = "pending",
        Active = "active",
        Revoked = "revoked",
    }
}

/// Registro de recebimento fora do sistema.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct MarkPaidExternallyBody {
    /// Qual parcela. Ausente alcança **todas as que ainda estão em aberto** - o
    /// que já foi pago é pulado, nunca recusado em bloco: recusar obrigaria a
    /// pessoa a descobrir sozinha quais faltaram.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub installment_no: Nullable<i32>,
}

impl MarkPaidExternallyBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            installment_no: Nullable::Absent,
        }
    }

    /// Preenche `installment_no`.
    #[must_use]
    #[inline]
    pub fn installment_no(mut self, installment_no: impl Into<Nullable<i32>>) -> Self {
        self.installment_no = installment_no.into();
        self
    }
}

/// NFC-e de contingência da loja em conflito com o hub.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NfceConflictDto {
    /// Chave de acesso (44 posições).
    pub access_key: String,
    /// Quando o conflito foi visto (RFC 3339).
    pub conflict_at: DateTime<Utc>,
    /// O XML assinado da nota já chegou ao hub.
    pub has_xml: bool,
    /// O que fazer, em texto para a tela.
    pub message: String,
    /// Número da NFC-e.
    #[serde(with = "crate::wire::exact")]
    pub number: i64,
    /// Venda do hub; ausente quando o hub recusou a venda.
    pub order_id: Option<String>,
    /// `hub_note_exists` (a venda já tinha nota do hub) ou `sale_refused`
    /// (o hub recusou a venda e a nota ficou sem venda).
    pub reason: String,
    /// Série da NFC-e.
    pub series: i32,
    /// Servidor da loja que emitiu a nota.
    pub server_id: String,
    /// Nome do servidor.
    pub server_name: String,
}

/// Página de conflitos de NFC-e.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NfceConflictPageDto {
    /// Conflitos, do mais novo ao mais antigo.
    pub items: Vec<NfceConflictDto>,
    /// Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for NfceConflictPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for NfceConflictPageDto {
    type Item = NfceConflictDto;
    fn into_items(self) -> Vec<NfceConflictDto> {
        self.items
    }
}

/// Abertura do turno.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OpenCashSessionBody {
    /// Observação da abertura.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub notes: Nullable<String>,
    /// Fundo de troco. Ausente = zero.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub opening_float: Nullable<Decimal>,
    /// O terminal. Um turno aberto por terminal.
    pub terminal_id: String,
}

impl OpenCashSessionBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(terminal_id: impl Into<String>) -> Self {
        Self {
            terminal_id: terminal_id.into(),
            notes: Nullable::Absent,
            opening_float: Nullable::Absent,
        }
    }

    /// Preenche `notes`.
    #[must_use]
    #[inline]
    pub fn notes(mut self, notes: impl Into<Nullable<String>>) -> Self {
        self.notes = notes.into();
        self
    }

    /// Preenche `opening_float`.
    #[must_use]
    #[inline]
    pub fn opening_float(mut self, opening_float: impl Into<Nullable<Decimal>>) -> Self {
        self.opening_float = opening_float.into();
        self
    }
}

/// Uma linha do documento como o cliente a manda.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OrderItemBody {
    /// Ausente = herda o nome da variante.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
    /// Desconto em valor, nesta linha. Não pode passar do bruto dela.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub discount_amount: Nullable<Decimal>,
    /// Quantidade na unidade base, como string decimal.
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Ausente = o servidor busca na tabela de preço e **congela** o valor na
    /// linha. Preenchido = preço negociado, que vence a tabela.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub unit_price: Nullable<Decimal>,
    /// SKU vendido - é `variant_id`, nunca `product_id`.
    pub variant_id: String,
}

impl OrderItemBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(quantity: Decimal, variant_id: impl Into<String>) -> Self {
        Self {
            quantity,
            variant_id: variant_id.into(),
            description: Nullable::Absent,
            discount_amount: Nullable::Absent,
            unit_price: Nullable::Absent,
        }
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<Nullable<String>>) -> Self {
        self.description = description.into();
        self
    }

    /// Preenche `discount_amount`.
    #[must_use]
    #[inline]
    pub fn discount_amount(mut self, discount_amount: impl Into<Nullable<Decimal>>) -> Self {
        self.discount_amount = discount_amount.into();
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

/// Lista por forma de pagamento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PosMethodListDto {
    /// Linhas da página.
    pub items: Vec<PosMethodRowDto>,
}

/// Totais por forma de pagamento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PosMethodRowDto {
    /// Valor recebido.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Valor cancelado.
    #[serde(with = "crate::wire::exact")]
    pub cancelled_amount: Decimal,
    /// Troco entregue.
    #[serde(with = "crate::wire::exact")]
    pub change_amount: Decimal,
    /// Forma de pagamento.
    pub method: SalesCounterPaymentMethod,
    /// Pagamentos.
    #[serde(with = "crate::wire::exact")]
    pub payments_count: i64,
}

/// Página por produto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PosProductPageDto {
    /// Linhas da página.
    pub items: Vec<PosProductRowDto>,
    /// Cursor da próxima página; vazio = fim.
    pub next_page_token: String,
}

impl crate::Page for PosProductPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for PosProductPageDto {
    type Item = PosProductRowDto;
    fn into_items(self) -> Vec<PosProductRowDto> {
        self.items
    }
}

/// Linha por produto (variante) ou categoria.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PosProductRowDto {
    /// Valor cancelado.
    #[serde(with = "crate::wire::exact")]
    pub cancelled_amount: Decimal,
    /// Quantidade cancelada.
    #[serde(with = "crate::wire::exact")]
    pub cancelled_qty: Decimal,
    /// Desconto.
    #[serde(with = "crate::wire::exact")]
    pub discount: Decimal,
    /// Bruto, soma dos itens.
    #[serde(with = "crate::wire::exact")]
    pub gross: Decimal,
    /// Variante ou categoria (vazio = sem categoria).
    pub id: String,
    /// Líquido: bruto menos desconto, cancelado e devolvido.
    #[serde(with = "crate::wire::exact")]
    pub net: Decimal,
    /// Quantidade vendida.
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Valor devolvido.
    #[serde(with = "crate::wire::exact")]
    pub returned_amount: Decimal,
    /// Quantidade devolvida.
    #[serde(with = "crate::wire::exact")]
    pub returned_qty: Decimal,
    /// Quantidade de vendas.
    #[serde(with = "crate::wire::exact")]
    pub sales_count: i64,
}

/// Página do resumo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PosSummaryPageDto {
    /// Linhas da página.
    pub items: Vec<PosSummaryRowDto>,
    /// Cursor da próxima página; vazio = fim.
    pub next_page_token: String,
}

impl crate::Page for PosSummaryPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for PosSummaryPageDto {
    type Item = PosSummaryRowDto;
    fn into_items(self) -> Vec<PosSummaryRowDto> {
        self.items
    }
}

/// Linha do resumo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PosSummaryRowDto {
    /// Só no grupo por dia: quando o dia fechou. Ausente = aberto.
    pub day_closed_at: Option<String>,
    /// Hora RFC 3339, dia `AAAA-MM-DD` ou o id do grupo (vazio = sem).
    pub key: String,
    /// Totais do grupo.
    pub totals: PosTotalsDto,
}

/// Totais de um grupo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PosTotalsDto {
    /// Valor cancelado.
    #[serde(with = "crate::wire::exact")]
    pub cancelled_amount: Decimal,
    /// Vendas canceladas.
    #[serde(with = "crate::wire::exact")]
    pub cancelled_count: i64,
    /// Troco entregue.
    #[serde(with = "crate::wire::exact")]
    pub change_amount: Decimal,
    /// Desconto.
    #[serde(with = "crate::wire::exact")]
    pub discount: Decimal,
    /// Bruto, soma dos itens.
    #[serde(with = "crate::wire::exact")]
    pub gross: Decimal,
    /// Itens vendidos (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub items_qty: Decimal,
    /// Líquido: bruto menos desconto, cancelado e devolvido.
    #[serde(with = "crate::wire::exact")]
    pub net: Decimal,
    /// Valor devolvido.
    #[serde(with = "crate::wire::exact")]
    pub returned_amount: Decimal,
    /// Devoluções.
    #[serde(with = "crate::wire::exact")]
    pub returns_count: i64,
    /// Quantidade de vendas.
    #[serde(with = "crate::wire::exact")]
    pub sales_count: i64,
}

/// A publicação do endereço de pagamento de uma venda. O que se escolhe aqui é
/// como o endereço se comporta: para onde o dinheiro vai, por quanto tempo o
/// link vale e se a mercadoria fica presa enquanto ele vive.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct PublishCheckoutBody {
    /// Métodos oferecidos ao pagador (`pix`, `boleto`).
    ///
    /// ⚠️ **Ao menos um**: uma página sem método publicado não tem botão de
    /// pagar, e a recusa sai nomeando este campo em vez de vazar a do Checkout,
    /// que fala de um módulo que quem publica não abriu.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub allowed_methods: Nullable<Vec<String>>,
    /// Carteira que recebe. Ausente usa a da configuração financeira de vendas;
    /// sem nenhuma das duas a publicação é recusada com `412` nomeando o que
    /// falta - mandar o dinheiro para uma carteira que ninguém escolheu seria
    /// pior do que não publicar.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub destination_wallet_id: Nullable<String>,
    /// Prazo do título que o **pagamento** cria, em dias. Ausente usa o padrão
    /// do Checkout. ⚠️ Não é o prazo do link: um é quando o boleto vence, o
    /// outro é até quando a página abre.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub due_in_days: Nullable<i32>,
    /// Segurar a mercadoria enquanto o link estiver no ar.
    ///
    /// ⚠️ Linha de **serviço** é pulada, e não recusada: a venda que mistura
    /// peça e mão de obra é o caso comum da oficina, e o `stock` recusa
    /// reserva de item não estocável.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub hold_stock: Nullable<bool>,
    /// Publicar um endereço **novo**, superando o corrente.
    ///
    /// Sem isto, o pedido que já tem link vivo recebe o que tem de volta - que é
    /// o que impede dois endereços para o mesmo orçamento. Renovar supera o
    /// anterior e solta o que ele segurava.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub renew: Nullable<bool>,
    /// Para onde o pagador volta depois de pagar.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub return_url: Nullable<String>,
    /// Prazo do próprio link, em **minutos**. Ausente usa 3 dias.
    ///
    /// ⚠️ Minutos, e não dias: a reserva de balcão dura 5 minutos e a do
    /// orçamento dura uma semana, e uma unidade de dia não sabe dizer a
    /// primeira. É o mesmo prazo que segura a mercadoria.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub ttl_minutes: Nullable<i32>,
    /// Depósito de onde segurar (ex.: `MAIN`). Ausente usa o Principal.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub warehouse_code: Nullable<String>,
}

impl PublishCheckoutBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            allowed_methods: Nullable::Absent,
            destination_wallet_id: Nullable::Absent,
            due_in_days: Nullable::Absent,
            hold_stock: Nullable::Absent,
            renew: Nullable::Absent,
            return_url: Nullable::Absent,
            ttl_minutes: Nullable::Absent,
            warehouse_code: Nullable::Absent,
        }
    }

    /// Preenche `allowed_methods`.
    #[must_use]
    #[inline]
    pub fn allowed_methods(mut self, allowed_methods: impl Into<Nullable<Vec<String>>>) -> Self {
        self.allowed_methods = allowed_methods.into();
        self
    }

    /// Preenche `destination_wallet_id`.
    #[must_use]
    #[inline]
    pub fn destination_wallet_id(
        mut self,
        destination_wallet_id: impl Into<Nullable<String>>,
    ) -> Self {
        self.destination_wallet_id = destination_wallet_id.into();
        self
    }

    /// Preenche `due_in_days`.
    #[must_use]
    #[inline]
    pub fn due_in_days(mut self, due_in_days: impl Into<Nullable<i32>>) -> Self {
        self.due_in_days = due_in_days.into();
        self
    }

    /// Preenche `hold_stock`.
    #[must_use]
    #[inline]
    pub fn hold_stock(mut self, hold_stock: impl Into<Nullable<bool>>) -> Self {
        self.hold_stock = hold_stock.into();
        self
    }

    /// Preenche `renew`.
    #[must_use]
    #[inline]
    pub fn renew(mut self, renew: impl Into<Nullable<bool>>) -> Self {
        self.renew = renew.into();
        self
    }

    /// Preenche `return_url`.
    #[must_use]
    #[inline]
    pub fn return_url(mut self, return_url: impl Into<Nullable<String>>) -> Self {
        self.return_url = return_url.into();
        self
    }

    /// Preenche `ttl_minutes`.
    #[must_use]
    #[inline]
    pub fn ttl_minutes(mut self, ttl_minutes: impl Into<Nullable<i32>>) -> Self {
        self.ttl_minutes = ttl_minutes.into();
        self
    }

    /// Preenche `warehouse_code`.
    #[must_use]
    #[inline]
    pub fn warehouse_code(mut self, warehouse_code: impl Into<Nullable<String>>) -> Self {
        self.warehouse_code = warehouse_code.into();
        self
    }
}

/// Contado x sistema numa forma.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReconciliationMethodDto {
    /// Contado no fechamento.
    #[serde(with = "crate::wire::exact")]
    pub counted: Decimal,
    /// Contado menos esperado.
    #[serde(with = "crate::wire::exact")]
    pub difference: Decimal,
    /// Esperado pelo sistema.
    #[serde(with = "crate::wire::exact")]
    pub expected: Decimal,
    /// Forma de pagamento.
    pub method: SalesCounterPaymentMethod,
}

/// Página da conferência.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReconciliationPageDto {
    /// Linhas da página.
    pub items: Vec<ReconciliationRowDto>,
    /// Cursor da próxima página; vazio = fim.
    pub next_page_token: String,
}

impl crate::Page for ReconciliationPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for ReconciliationPageDto {
    type Item = ReconciliationRowDto;
    fn into_items(self) -> Vec<ReconciliationRowDto> {
        self.items
    }
}

/// Conferência de um turno fechado, com os responsáveis.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReconciliationRowDto {
    /// Fechamento (RFC 3339).
    pub closed_at: Option<String>,
    /// Quem fechou o turno.
    pub closed_by_member_id: Option<String>,
    /// Soma das diferenças.
    #[serde(with = "crate::wire::exact")]
    pub difference_total: Decimal,
    /// Por forma de pagamento.
    pub methods: Vec<ReconciliationMethodDto>,
    /// Abertura (RFC 3339).
    pub opened_at: String,
    /// Só este operador (no filtro) ou o operador do turno.
    pub operator_member_id: String,
    /// Turno.
    pub session_id: String,
    /// Só este terminal (no filtro) ou o terminal do turno.
    pub terminal_id: String,
}

/// O "Finalizar" do caixa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RegisterCounterSaleBody {
    /// Itens tirados do carrinho antes do "Finalizar": ficam
    /// gravados com quem cancelou. Sem `sales.cash_register.cancel_item`,
    /// exigem o aval do supervisor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cancelled_items: Option<Vec<CounterCancelledItemBody>>,
    /// O turno do caixa. Obrigatório na loja que tem terminal
    /// ativo; o depósito ausente passa a ser o do terminal.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cash_session_id: Nullable<String>,
    /// Para onde vai a sobra da troca: `voucher` (padrão) ou `cash`, que sai
    /// da gaveta e exige supervisor.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub change_to: Nullable<SalesCreditDestination>,
    /// CPF (11) ou CNPJ (14) para o cupom fiscal; pontuação é aceita.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub consumer_tax_id: Nullable<String>,
    /// Pessoa do `iam`. Ausente = consumidor final.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub customer_person_id: Nullable<String>,
    /// Troca: as peças de uma venda anterior que voltam e abatem esta. Exige
    /// também `sales.return`; sem ela, 403.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub exchange: Nullable<CounterExchangeBody>,
    /// O carrinho: 1 a 200 linhas.
    pub items: Vec<CounterSaleItemBody>,
    /// Observações.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub notes: Nullable<String>,
    /// Como foi pago: 1 a 10 formas, somando exatamente o total menos o
    /// crédito de troca e de vales. Vazio só quando o crédito cobre tudo.
    pub payments: Vec<CounterPaymentBody>,
    /// Membro que vendeu. Ausente = quem está no caixa, se for vendedor.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub salesperson_member_id: Nullable<String>,
    /// O supervisor autorizou o desconto acima do teto do terminal. Só
    /// passa com `sales.cash_register.supervise`; sem ela, 403.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub supervisor_approved: Nullable<bool>,
    /// Aval do supervisor por PIN: código de operador de quem
    /// autoriza. Vai junto com `supervisor_pin`; vale para desconto acima
    /// do teto e item cancelado sem `sales.cash_register.cancel_item`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub supervisor_code: Nullable<String>,
    /// PIN do supervisor. Nunca é gravado nem registrado em log.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub supervisor_pin: Nullable<Secret>,
    /// Vales-troca usados, até 10, cada código uma vez.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vouchers: Option<Vec<CounterVoucherBody>>,
    /// Depósito de onde sai. Ausente = o Principal da organização.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub warehouse_id: Nullable<String>,
}

impl RegisterCounterSaleBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        items: impl IntoIterator<Item = impl Into<CounterSaleItemBody>>,
        payments: impl IntoIterator<Item = impl Into<CounterPaymentBody>>,
    ) -> Self {
        Self {
            items: items.into_iter().map(Into::into).collect(),
            payments: payments.into_iter().map(Into::into).collect(),
            cancelled_items: None,
            cash_session_id: Nullable::Absent,
            change_to: Nullable::Absent,
            consumer_tax_id: Nullable::Absent,
            customer_person_id: Nullable::Absent,
            exchange: Nullable::Absent,
            notes: Nullable::Absent,
            salesperson_member_id: Nullable::Absent,
            supervisor_approved: Nullable::Absent,
            supervisor_code: Nullable::Absent,
            supervisor_pin: Nullable::Absent,
            vouchers: None,
            warehouse_id: Nullable::Absent,
        }
    }

    /// Preenche `cancelled_items`.
    #[must_use]
    #[inline]
    pub fn cancelled_items(
        mut self,
        cancelled_items: impl IntoIterator<Item = impl Into<CounterCancelledItemBody>>,
    ) -> Self {
        self.cancelled_items = Some(cancelled_items.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `cash_session_id`.
    #[must_use]
    #[inline]
    pub fn cash_session_id(mut self, cash_session_id: impl Into<Nullable<String>>) -> Self {
        self.cash_session_id = cash_session_id.into();
        self
    }

    /// Preenche `change_to`.
    #[must_use]
    #[inline]
    pub fn change_to(mut self, change_to: impl Into<Nullable<SalesCreditDestination>>) -> Self {
        self.change_to = change_to.into();
        self
    }

    /// Preenche `consumer_tax_id`.
    #[must_use]
    #[inline]
    pub fn consumer_tax_id(mut self, consumer_tax_id: impl Into<Nullable<String>>) -> Self {
        self.consumer_tax_id = consumer_tax_id.into();
        self
    }

    /// Preenche `customer_person_id`.
    #[must_use]
    #[inline]
    pub fn customer_person_id(mut self, customer_person_id: impl Into<Nullable<String>>) -> Self {
        self.customer_person_id = customer_person_id.into();
        self
    }

    /// Preenche `exchange`.
    #[must_use]
    #[inline]
    pub fn exchange(mut self, exchange: impl Into<Nullable<CounterExchangeBody>>) -> Self {
        self.exchange = exchange.into();
        self
    }

    /// Preenche `notes`.
    #[must_use]
    #[inline]
    pub fn notes(mut self, notes: impl Into<Nullable<String>>) -> Self {
        self.notes = notes.into();
        self
    }

    /// Preenche `salesperson_member_id`.
    #[must_use]
    #[inline]
    pub fn salesperson_member_id(
        mut self,
        salesperson_member_id: impl Into<Nullable<String>>,
    ) -> Self {
        self.salesperson_member_id = salesperson_member_id.into();
        self
    }

    /// Preenche `supervisor_approved`.
    #[must_use]
    #[inline]
    pub fn supervisor_approved(mut self, supervisor_approved: impl Into<Nullable<bool>>) -> Self {
        self.supervisor_approved = supervisor_approved.into();
        self
    }

    /// Preenche `supervisor_code`.
    #[must_use]
    #[inline]
    pub fn supervisor_code(mut self, supervisor_code: impl Into<Nullable<String>>) -> Self {
        self.supervisor_code = supervisor_code.into();
        self
    }

    /// Preenche `supervisor_pin`.
    #[must_use]
    #[inline]
    pub fn supervisor_pin(mut self, supervisor_pin: impl Into<Nullable<Secret>>) -> Self {
        self.supervisor_pin = supervisor_pin.into();
        self
    }

    /// Preenche `vouchers`.
    #[must_use]
    #[inline]
    pub fn vouchers(
        mut self,
        vouchers: impl IntoIterator<Item = impl Into<CounterVoucherBody>>,
    ) -> Self {
        self.vouchers = Some(vouchers.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `warehouse_id`.
    #[must_use]
    #[inline]
    pub fn warehouse_id(mut self, warehouse_id: impl Into<Nullable<String>>) -> Self {
        self.warehouse_id = warehouse_id.into();
        self
    }
}

/// Registro de uma devolução.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RegisterReturnBody {
    /// O turno aberto de onde sai o dinheiro. Obrigatório com `cash`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cash_session_id: Nullable<String>,
    /// Só com `resolution = none`: `voucher` emite um vale-troca; `cash`
    /// devolve dinheiro da gaveta, com `cash_session_id` e supervisor.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub credit_destination: Nullable<SalesCreditDestination>,
    /// Chave (44 dígitos) da nota de devolução que o próprio cliente
    /// contribuinte emitiu. Com ela a casa não emite a nota de devolução.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub customer_note_key: Nullable<String>,
    /// Chave de idempotência do cliente. A mesma chave com o mesmo corpo
    /// devolve a devolução já registrada (e completa o que ficou pendente);
    /// com outro corpo, `409`.
    pub idempotency_key: String,
    /// Linhas devolvidas, ao menos uma.
    pub lines: Vec<ReturnLineBody>,
    /// Motivo, obrigatório: é o que o contador e o Flow leem.
    pub reason: String,
    /// `refund` (estorno ou cancelamento do título), `exchange` (orçamento
    /// novo com o crédito) ou `none` (só o registro).
    pub resolution: SalesReturnResolution,
    /// Quem registra autoriza o dinheiro de volta. Só passa com
    /// `sales.cash_register.supervise`; sem ela, 403.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub supervisor_approved: Nullable<bool>,
    /// Aval por PIN: código de operador do supervisor.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub supervisor_code: Nullable<String>,
    /// PIN do supervisor. Nunca é gravado nem registrado em log.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub supervisor_pin: Nullable<Secret>,
}

impl RegisterReturnBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        idempotency_key: impl Into<String>,
        lines: impl IntoIterator<Item = impl Into<ReturnLineBody>>,
        reason: impl Into<String>,
        resolution: SalesReturnResolution,
    ) -> Self {
        Self {
            idempotency_key: idempotency_key.into(),
            lines: lines.into_iter().map(Into::into).collect(),
            reason: reason.into(),
            resolution,
            cash_session_id: Nullable::Absent,
            credit_destination: Nullable::Absent,
            customer_note_key: Nullable::Absent,
            supervisor_approved: Nullable::Absent,
            supervisor_code: Nullable::Absent,
            supervisor_pin: Nullable::Absent,
        }
    }

    /// Preenche `cash_session_id`.
    #[must_use]
    #[inline]
    pub fn cash_session_id(mut self, cash_session_id: impl Into<Nullable<String>>) -> Self {
        self.cash_session_id = cash_session_id.into();
        self
    }

    /// Preenche `credit_destination`.
    #[must_use]
    #[inline]
    pub fn credit_destination(
        mut self,
        credit_destination: impl Into<Nullable<SalesCreditDestination>>,
    ) -> Self {
        self.credit_destination = credit_destination.into();
        self
    }

    /// Preenche `customer_note_key`.
    #[must_use]
    #[inline]
    pub fn customer_note_key(mut self, customer_note_key: impl Into<Nullable<String>>) -> Self {
        self.customer_note_key = customer_note_key.into();
        self
    }

    /// Preenche `supervisor_approved`.
    #[must_use]
    #[inline]
    pub fn supervisor_approved(mut self, supervisor_approved: impl Into<Nullable<bool>>) -> Self {
        self.supervisor_approved = supervisor_approved.into();
        self
    }

    /// Preenche `supervisor_code`.
    #[must_use]
    #[inline]
    pub fn supervisor_code(mut self, supervisor_code: impl Into<Nullable<String>>) -> Self {
        self.supervisor_code = supervisor_code.into();
        self
    }

    /// Preenche `supervisor_pin`.
    #[must_use]
    #[inline]
    pub fn supervisor_pin(mut self, supervisor_pin: impl Into<Nullable<Secret>>) -> Self {
        self.supervisor_pin = supervisor_pin.into();
        self
    }
}

/// A separação de uma venda.
///
/// ⚠️ **Não há lista de linhas nem quantidade**: separar é comando sobre o
/// documento inteiro, e o que reservar sai das linhas dele. Uma
/// reserva parcial escolhida pelo cliente da API seria uma segunda regra de
/// vendas, escrita fora do módulo de vendas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct ReserveStockBody {
    /// Prazo da reserva, em dias. Ausente usa o padrão de 7 dias. Sem prazo não
    /// há como distinguir reserva viva de órfã, e mercadoria segurada por uma
    /// venda abandonada some do disponível para sempre.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub ttl_days: Nullable<i32>,
    /// Código do depósito (ex.: `MAIN`). Ausente usa o Principal da
    /// organização.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub warehouse_code: Nullable<String>,
}

impl ReserveStockBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            ttl_days: Nullable::Absent,
            warehouse_code: Nullable::Absent,
        }
    }

    /// Preenche `ttl_days`.
    #[must_use]
    #[inline]
    pub fn ttl_days(mut self, ttl_days: impl Into<Nullable<i32>>) -> Self {
        self.ttl_days = ttl_days.into();
        self
    }

    /// Preenche `warehouse_code`.
    #[must_use]
    #[inline]
    pub fn warehouse_code(mut self, warehouse_code: impl Into<Nullable<String>>) -> Self {
        self.warehouse_code = warehouse_code.into();
        self
    }
}

/// Corpo do reprocessamento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RetryCashFinanceIssueBody {
    /// O motivo da pendencia, como veio na lista.
    pub reason: SalesCashFinanceIssueReason,
}

impl RetryCashFinanceIssueBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(reason: SalesCashFinanceIssueReason) -> Self {
        Self { reason }
    }
}

/// Uma linha devolvida.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReturnLineBody {
    /// Quanto, do que volta, não serve para vender: volta e sai como perda.
    /// Ausente = nada.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub damaged_quantity: Nullable<Decimal>,
    /// Linha do pedido (Snowflake).
    pub order_item_id: String,
    /// Quantidade devolvida, como string decimal. Não passa do que a linha
    /// vendeu menos o que já voltou.
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// `size`, `regret`, `defect` ou `other`. Ausente = não informado.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub reason_code: Nullable<SalesReturnReason>,
}

impl ReturnLineBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(order_item_id: impl Into<String>, quantity: Decimal) -> Self {
        Self {
            order_item_id: order_item_id.into(),
            quantity,
            damaged_quantity: Nullable::Absent,
            reason_code: Nullable::Absent,
        }
    }

    /// Preenche `damaged_quantity`.
    #[must_use]
    #[inline]
    pub fn damaged_quantity(mut self, damaged_quantity: impl Into<Nullable<Decimal>>) -> Self {
        self.damaged_quantity = damaged_quantity.into();
        self
    }

    /// Preenche `reason_code`.
    #[must_use]
    #[inline]
    pub fn reason_code(mut self, reason_code: impl Into<Nullable<SalesReturnReason>>) -> Self {
        self.reason_code = reason_code.into();
        self
    }
}

string_enum! {
    /// Modo da regra de comissão ou da meta: só documenta os valores, o fio é texto.
    pub enum SalesAdjustMode {
        Set = "set",
        Add = "add",
        Percent = "percent",
    }
}

string_enum! {
    /// Canal da emissão automática.
    pub enum SalesAutoIssueChannel {
        Counter = "counter",
        Link = "link",
        Ecommerce = "ecommerce",
    }
}

string_enum! {
    /// Forma de pagamento da emissão automática.
    pub enum SalesAutoIssueMethod {
        Cash = "cash",
        Pix = "pix",
        DebitCard = "debit_card",
        CreditCard = "credit_card",
        Boleto = "boleto",
        Other = "other",
    }
}

/// Uma chave da emissão automática.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesAutoIssueRuleBody {
    /// `counter` (balcão), `link` (venda paga pelo link) ou `ecommerce` (loja).
    pub channel: SalesAutoIssueChannel,
    /// `true` = a venda paga emite a nota sozinha.
    pub enabled: bool,
    /// `cash`, `pix`, `debit_card`, `credit_card`, `boleto` ou `other`.
    pub method: SalesAutoIssueMethod,
}

impl SalesAutoIssueRuleBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        channel: SalesAutoIssueChannel,
        enabled: bool,
        method: SalesAutoIssueMethod,
    ) -> Self {
        Self {
            channel,
            enabled,
            method,
        }
    }
}

/// Uma chave da emissão automática, como a tela a mostra.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesAutoIssueRuleDto {
    /// `counter`, `link` ou `ecommerce`.
    pub channel: SalesAutoIssueChannel,
    /// `true` = a venda paga deste canal e forma emite a nota sozinha.
    pub enabled: bool,
    /// `cash`, `pix`, `debit_card`, `credit_card`, `boleto` ou `other`.
    pub method: SalesAutoIssueMethod,
}

/// Uma pendencia.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesCashFinanceIssueDto {
    /// Valor da linha; `null` no `no_config`.
    #[serde(default, with = "crate::wire::exact")]
    pub amount: Option<Decimal>,
    /// Criacao da linha ou fechamento do turno (RFC 3339).
    pub at: String,
    /// Quantas vezes o lancamento no `pay` foi tentado.
    pub attempts: i32,
    /// Moeda do valor (ISO 4217); `null` no `no_config`.
    pub currency: Option<String>,
    /// Id da linha (`dead`) ou do turno (`no_config`).
    pub id: String,
    /// Tipo da linha; `null` no `no_config`.
    pub kind: Option<SalesCashFinanceIssueKind>,
    /// Ultimo erro do `pay`.
    pub last_error: Option<String>,
    /// Forma de pagamento, quando se aplica.
    pub method: Option<SalesCounterPaymentMethod>,
    /// `dead` ou `no_config`.
    pub reason: SalesCashFinanceIssueReason,
    /// Turno de caixa da pendencia.
    pub session_id: String,
    /// Terminal (caixa) em que o turno foi aberto.
    pub terminal_id: String,
}

string_enum! {
    /// Tipo do lançamento do caixa no financeiro: só documenta os valores, o fio é texto.
    pub enum SalesCashFinanceIssueKind {
        Sale = "sale",
        Supply = "supply",
        Withdrawal = "withdrawal",
        Float = "float",
        Shortage = "shortage",
        Overage = "overage",
        Closing = "closing",
    }
}

/// Uma pagina de pendencias.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesCashFinanceIssuePageDto {
    /// As pendencias desta pagina, mais recente primeiro.
    pub items: Vec<SalesCashFinanceIssueDto>,
    /// `null` = ultima pagina.
    pub next_cursor: Option<String>,
}

string_enum! {
    /// Por que o lancamento parou.
    pub enum SalesCashFinanceIssueReason {
        Dead = "dead",
        NoConfig = "no_config",
    }
}

/// Uma forma de pagamento no relatório do turno.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesCashMethodDto {
    /// O que o operador contou; `null` antes do fechamento.
    #[serde(default, with = "crate::wire::exact")]
    pub counted: Option<Decimal>,
    /// Contado menos esperado; `null` no relatório cego ou antes do fechamento.
    #[serde(default, with = "crate::wire::exact")]
    pub difference: Option<Decimal>,
    /// O que deveria ter (dinheiro inclui fundo, sangria e suprimento);
    /// `null` no relatório cego.
    #[serde(default, with = "crate::wire::exact")]
    pub expected: Option<Decimal>,
    /// `cash`, `pix`, `debit_card`, `credit_card` ou `other`.
    pub method: SalesCounterPaymentMethod,
    /// Vendido nesta forma; `null` no relatório cego.
    #[serde(default, with = "crate::wire::exact")]
    pub sales_amount: Option<Decimal>,
    /// Quantidade de vendas nesta forma.
    #[serde(with = "crate::wire::exact")]
    pub sales_count: i64,
}

/// Sangria ou suprimento do turno.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesCashMovementDto {
    /// Valor do movimento.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Quando foi lançado.
    pub created_at: DateTime<Utc>,
    /// Movimento (Snowflake, em string).
    pub id: String,
    /// `withdrawal` (sangria) ou `supply` (suprimento).
    pub kind: SalesCashMovementKind,
    /// Membro que lançou o movimento.
    pub member_id: String,
    /// Motivo informado.
    pub reason: Option<String>,
    /// Passou do limite com autorização do supervisor.
    pub supervised: bool,
    /// Quem autorizou; `null` = sem aval.
    pub supervisor_member_id: Option<String>,
}

string_enum! {
    /// Tipo do movimento de gaveta.
    pub enum SalesCashMovementKind {
        Withdrawal = "withdrawal",
        Supply = "supply",
    }
}

/// O turno, com o relatório X (aberto) ou Z (fechado).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesCashSessionDto {
    /// Quando o turno fechou; `null` enquanto aberto.
    pub closed_at: Option<DateTime<Utc>>,
    /// Membro que fechou; `null` enquanto aberto.
    pub closed_by_member_id: Option<String>,
    /// `true` = o esperado veio (quem chamou tem
    /// `sales.cash_register.supervise`).
    pub expected_included: bool,
    /// Turno (Snowflake, em string).
    pub id: String,
    /// Vazio na listagem.
    pub methods: Vec<SalesCashMethodDto>,
    /// Vazio na listagem.
    pub movements: Vec<SalesCashMovementDto>,
    /// Observação da abertura ou do fechamento.
    pub notes: Option<String>,
    /// Quando o turno abriu.
    pub opened_at: DateTime<Utc>,
    /// Fundo de troco da abertura.
    #[serde(with = "crate::wire::exact")]
    pub opening_float: Decimal,
    /// Membro que abriu o turno.
    pub operator_member_id: String,
    /// Quantidade de vendas do turno.
    #[serde(with = "crate::wire::exact")]
    pub sales_count: i64,
    /// `null` no relatório cego.
    #[serde(default, with = "crate::wire::exact")]
    pub sales_total: Option<Decimal>,
    /// `open` ou `closed`.
    pub status: SalesCashSessionStatus,
    /// Soma dos suprimentos.
    #[serde(with = "crate::wire::exact")]
    pub supplies_total: Decimal,
    /// Número do caixa na loja.
    pub terminal_code: i32,
    /// Terminal do turno.
    pub terminal_id: String,
    /// Soma das sangrias.
    #[serde(with = "crate::wire::exact")]
    pub withdrawals_total: Decimal,
}

/// Página de turnos, do mais recente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesCashSessionPageDto {
    /// Turnos desta página.
    pub items: Vec<SalesCashSessionDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for SalesCashSessionPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for SalesCashSessionPageDto {
    type Item = SalesCashSessionDto;
    fn into_items(self) -> Vec<SalesCashSessionDto> {
        self.items
    }
}

string_enum! {
    /// Situação do turno.
    pub enum SalesCashSessionStatus {
        Open = "open",
        Closed = "closed",
    }
}

/// O terminal (caixa físico).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesCashTerminalDto {
    /// Número do caixa na loja, único na organização.
    pub code: i32,
    /// Quando foi criado.
    pub created_at: DateTime<Utc>,
    /// Série da NFC-e; `null` = sem série.
    pub fiscal_series: Option<i32>,
    /// Terminal (Snowflake, em string).
    pub id: String,
    /// `false` = terminal desligado.
    pub is_active: bool,
    /// Desconto acima deste percentual exige supervisor; `null` = sem teto.
    #[serde(default, with = "crate::wire::exact")]
    pub max_discount_percent: Option<Decimal>,
    /// Mais unidades de um item sem supervisor; `null` = não
    /// limita. O limite do produto vence este.
    #[serde(default, with = "crate::wire::exact")]
    pub max_item_quantity: Option<Decimal>,
    /// Nome que aparece na tela.
    pub name: String,
    /// O turno aberto agora; `null` = caixa fechado.
    pub open_session_id: Option<String>,
    /// Organização do terminal.
    pub organization_id: String,
    /// Última alteração; `null` se nunca alterado.
    pub updated_at: Option<DateTime<Utc>>,
    /// `null` = o Principal da organização.
    pub warehouse_id: Option<String>,
    /// Sangria acima disto exige supervisor; `null` = sem limite.
    #[serde(default, with = "crate::wire::exact")]
    pub withdrawal_limit: Option<Decimal>,
}

/// Lista de terminais.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesCashTerminalListDto {
    /// Terminais da organização.
    pub items: Vec<SalesCashTerminalDto>,
}

/// Resultado de matar o endereço de pagamento corrente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesCheckoutRevokedDto {
    /// `true` quando havia um endereço vivo e ele foi morto; `false` quando não
    /// havia (a repetição do mesmo cancelamento, que não é erro).
    pub revoked: bool,
}

string_enum! {
    /// Divisão do bolo do papel: só documenta os valores, o fio é texto.
    pub enum SalesCommissionDistribution {
        Split = "split",
        Each = "each",
    }
}

string_enum! {
    /// Linhas que a comissão cobre: só documenta os valores, o fio é texto.
    pub enum SalesCommissionLineScope {
        All = "all",
        Services = "services",
        Products = "products",
    }
}

string_enum! {
    /// Quando a comissão é paga: só documenta os valores, o fio é texto.
    pub enum SalesCommissionPayout {
        Statement = "statement",
        OnPayment = "on_payment",
    }
}

/// A carteira de comissão numa moeda: o que já está livre, o que o cartão
/// ainda vai liberar e o que a pessoa deve devolver.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesCommissionPayoutBalanceDto {
    /// Saldo livre na carteira, em string decimal.
    #[serde(with = "crate::wire::exact")]
    pub available: Decimal,
    /// Moeda ISO 4217.
    pub currency: String,
    /// Soma do que ainda deve devolver, em string decimal.
    #[serde(with = "crate::wire::exact")]
    pub owed: Decimal,
    /// Os títulos a devolver, do vencimento mais antigo em diante (até 24).
    pub owed_items: Vec<SalesCommissionPayoutOwedDto>,
    /// Os saques mais recentes, do mais novo para trás (até 10).
    pub payouts: Vec<SalesCommissionPayoutMadeDto>,
    /// O que o cartão ainda vai liberar, em string decimal.
    #[serde(with = "crate::wire::exact")]
    pub pending: Decimal,
    /// As próximas liberações, da mais próxima em diante (até 24).
    pub releases: Vec<SalesCommissionPayoutReleaseDto>,
}

/// O saque pedido.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesCommissionPayoutDto {
    /// Valor sacado, em string decimal.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// `false` quando a mesma chave já tinha pedido este saque.
    pub created: bool,
    /// Moeda ISO 4217.
    pub currency: String,
    /// A conta a pagar aberta no financeiro.
    pub payable_id: String,
    /// Quando foi pedido (RFC 3339).
    pub requested_at: DateTime<Utc>,
}

/// Um saque já pedido da carteira de comissão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesCommissionPayoutMadeDto {
    /// Valor sacado, em string decimal.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// A conta a pagar no financeiro.
    pub payable_id: String,
    /// Situação gravada da conta a pagar: `open`, `partial`, `paid`,
    /// `overdue`, `canceled`, `pending_approval` ou `rejected`.
    pub payable_status: PayPayableStatus,
    /// Quando foi pedido (RFC 3339).
    pub requested_at: DateTime<Utc>,
}

/// Um título em aberto contra a pessoa: comissão já sacada quando o título
/// que a pagou foi estornado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesCommissionPayoutOwedDto {
    /// Vencimento, `YYYY-MM-DD`.
    pub due_date: NaiveDate,
    /// O que ainda falta devolver, em string decimal.
    #[serde(with = "crate::wire::exact")]
    pub outstanding: Decimal,
    /// O título a receber no financeiro.
    pub receivable_id: String,
}

/// Uma liberação prevista do cartão na carteira de comissão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesCommissionPayoutReleaseDto {
    /// Quanto entra, em string decimal.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Data prevista (AAAA-MM-DD).
    pub expected_at: NaiveDate,
}

/// Regra de comissão de um papel num nível.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesCommissionRuleDto {
    /// `invoiced` ou `received`; `null` fora do `set`.
    pub basis: Option<SalesRevenueBasis>,
    /// Quando foi registrado (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// `split` ou `each`; `null` fora do `set` de tenant ou cargo.
    pub distribution: Option<SalesCommissionDistribution>,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// `all`, `services` ou `products`; `null` fora do `set`.
    pub line_scope: Option<SalesCommissionLineScope>,
    /// Em `member`.
    pub member_id: Option<String>,
    /// `set`, `add` ou `percent`.
    pub mode: SalesAdjustMode,
    /// `seller` ou `executor`.
    pub participant_role: SalesParticipantRole,
    /// `statement` ou `on_payment`; `null` fora do `set`.
    pub payout: Option<SalesCommissionPayout>,
    /// Percentual ou ajuste (string decimal).
    #[serde(with = "crate::wire::exact")]
    pub percentage: Decimal,
    /// Em `role`.
    pub role_id: Option<String>,
    /// `tenant`, `role` ou `member`.
    pub scope: SalesRuleScope,
    /// Última alteração (RFC 3339).
    pub updated_at: DateTime<Utc>,
}

/// Lista completa de `SalesCommissionRuleDto` (sem paginação).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesCommissionRuleListDto {
    /// Os itens.
    pub items: Vec<SalesCommissionRuleDto>,
}

/// Extrato de comissão do período, por pessoa, papel e moeda.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesCommissionStatementDto {
    /// Início do período (AAAA-MM-DD).
    pub from: NaiveDate,
    /// Uma linha por pessoa, papel e moeda.
    pub lines: Vec<SalesCommissionStatementLineDto>,
    /// A carteira de comissão de quem chama, por moeda. Só em
    /// `GET /v1/sales/commission/me`; vazio no extrato da equipe.
    pub payout: Vec<SalesCommissionPayoutBalanceDto>,
    /// Fim do período (AAAA-MM-DD).
    pub to: NaiveDate,
}

/// Comissão de uma pessoa num papel e numa moeda.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesCommissionStatementLineDto {
    /// Comissão lançada depois das devoluções, em string decimal.
    #[serde(with = "crate::wire::exact")]
    pub accrued_amount: Decimal,
    /// Soma das bases lançadas, em string decimal.
    #[serde(with = "crate::wire::exact")]
    pub base_total: Decimal,
    /// O devido: o lançado, ou só a fração recebida na base `received`.
    #[serde(with = "crate::wire::exact")]
    pub commission_amount: Decimal,
    /// Moeda ISO 4217.
    pub currency: String,
    /// A pessoa (membro do `iam`).
    pub member_id: String,
    /// Parte do devido que sai no split do pagamento (`on_payment`).
    #[serde(with = "crate::wire::exact")]
    pub paid_by_split_amount: Decimal,
    /// `seller` ou `executor`.
    pub participant_role: SalesParticipantRole,
    /// Devolvido dentro do alcance das linhas, em string decimal.
    #[serde(with = "crate::wire::exact")]
    pub returned_total: Decimal,
    /// Vendas no período.
    #[serde(with = "crate::wire::exact")]
    pub sale_count: i64,
}

/// Um item cancelado no caixa, com quem cancelou.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesCounterCancelledItemDto {
    /// Membro que cancelou.
    pub cancelled_by_member_id: String,
    /// Id do cancelamento (Snowflake).
    pub id: String,
    /// Quantidade cancelada.
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Motivo informado no caixa.
    pub reason: Option<String>,
    /// Supervisor que autorizou; `null` = quem cancelou tinha a permissão.
    pub supervisor_member_id: Option<String>,
    /// Preço unitário da linha cancelada, quando informado.
    #[serde(default, with = "crate::wire::exact")]
    pub unit_price: Option<Decimal>,
    /// Variante cancelada.
    pub variant_id: String,
}

string_enum! {
    /// Bandeira do cartão: só documenta os valores, o fio é texto.
    pub enum SalesCounterCardBrand {
        Visa = "visa",
        Mastercard = "mastercard",
        Amex = "amex",
        Sorocred = "sorocred",
        Diners = "diners",
        Elo = "elo",
        Hipercard = "hipercard",
        Aura = "aura",
        Cabal = "cabal",
        Alelo = "alelo",
        Other = "other",
    }
}

/// O comprovante do cartão gravado no pagamento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesCounterCardDto {
    /// CNPJ da credenciadora, só dígitos e letras; `null` quando o caixa não
    /// mandou.
    pub acquirer_tax_id: Option<String>,
    /// Autorização, maiúscula.
    pub authorization: String,
    /// Bandeira, minúscula.
    pub brand: SalesCounterCardBrand,
    /// `pos` ou `tef`.
    pub entry: SalesCounterCardEntry,
    /// NSU, maiúsculo.
    pub nsu: String,
}

string_enum! {
    /// Como o cartão foi cobrado: só documenta os valores, o fio é texto.
    pub enum SalesCounterCardEntry {
        Pos = "pos",
        Tef = "tef",
    }
}

/// O cliente, lido agora no `iam` (vazio quando ele não respondeu).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesCounterCustomerDto {
    /// CPF ou CNPJ da pessoa.
    pub document: String,
    /// Nome; vazio quando o `iam` não respondeu.
    pub name: String,
    /// Pessoa do `iam`.
    pub person_id: String,
    /// Telefone principal (`+55 17999990000`); vazio quando não há.
    pub phone: String,
}

string_enum! {
    /// Andamento do título no financeiro: só documenta os valores, o fio é texto.
    pub enum SalesCounterFinanceStatus {
        Pending = "pending",
        Settled = "settled",
        Skipped = "skipped",
    }
}

/// Uma linha como o cupom a imprime.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesCounterLineDto {
    /// Descrição impressa no cupom.
    pub description: String,
    /// Desconto da linha, em dinheiro.
    #[serde(with = "crate::wire::exact")]
    pub discount_amount: Decimal,
    /// EAN/GTIN da variante no momento da venda.
    pub gtin: Option<String>,
    /// Ordem da linha no cupom, a partir de 1.
    pub line_no: i32,
    /// Valor da linha: quantidade vezes preço menos o desconto.
    #[serde(with = "crate::wire::exact")]
    pub line_total: Decimal,
    /// Linha da venda (`order.items[].id`).
    pub order_item_id: String,
    /// Quantidade na unidade base.
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// SKU da variante no momento da venda.
    pub sku: String,
    /// Movimento de saída no estoque; `null` enquanto a baixa não foi feita
    /// ou para serviço.
    pub stock_movement_id: Option<String>,
    /// Sigla da unidade (`UN`, `KG`...).
    pub unit: String,
    /// Preço unitário cobrado.
    #[serde(with = "crate::wire::exact")]
    pub unit_price: Decimal,
    /// A variante vendida.
    pub variant_id: String,
}

/// O total de uma forma no caixa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesCounterMethodTotalDto {
    /// Soma dos valores desta forma, sem o troco.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Quantos pagamentos desta forma.
    #[serde(with = "crate::wire::exact")]
    pub count: i64,
    /// Forma de pagamento.
    pub method: SalesCounterPaymentMethod,
}

/// Um pagamento registrado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesCounterPaymentDto {
    /// Quanto esta forma abate do total.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// O comprovante do cartão; `null` quando o caixa não mandou.
    pub card: Option<SalesCounterCardDto>,
    /// Troco devolvido; só no dinheiro, zero nas outras formas.
    #[serde(with = "crate::wire::exact")]
    pub change_amount: Decimal,
    /// Parcelas; só no crédito, 1 nas outras formas.
    pub installments: i32,
    /// Forma de pagamento.
    pub method: SalesCounterPaymentMethod,
    /// O que entrou no caixa por esta forma (no dinheiro, o que o cliente entregou).
    #[serde(with = "crate::wire::exact")]
    pub received_amount: Decimal,
}

string_enum! {
    /// Forma de pagamento do balcão: só documenta os valores, o fio é texto.
    pub enum SalesCounterPaymentMethod {
        Cash = "cash",
        Pix = "pix",
        DebitCard = "debit_card",
        CreditCard = "credit_card",
        Other = "other",
    }
}

/// A venda de balcão, com tudo o que o cupom não fiscal imprime.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesCounterSaleDto {
    /// Itens cancelados no caixa.
    pub cancelled_items: Vec<SalesCounterCancelledItemDto>,
    /// O turno do caixa; `null` = venda sem turno.
    pub cash_session_id: Option<String>,
    /// Soma do troco.
    #[serde(with = "crate::wire::exact")]
    pub change_total: Decimal,
    /// CPF ou CNPJ do cupom fiscal.
    pub consumer_tax_id: Option<String>,
    /// Quando a venda foi registrada.
    pub created_at: DateTime<Utc>,
    /// `null` = consumidor final.
    pub customer: Option<SalesCounterCustomerDto>,
    /// Soma dos descontos.
    #[serde(with = "crate::wire::exact")]
    pub discount_total: Decimal,
    /// Crédito de troca e de vales abatido do total; `null` = sem crédito.
    #[serde(default, with = "crate::wire::exact")]
    pub exchange_credit: Option<Decimal>,
    /// A devolução da troca feita junto; `null` = não foi troca.
    pub exchange_return: Option<SalesOrderReturnDto>,
    /// O vale que a troca gerou; `null` = não gerou.
    pub exchange_voucher: Option<SalesVoucherDto>,
    /// Por que o título está pendente ou não foi gerado.
    pub finance_error: Option<String>,
    /// `pending` (título ainda não gerado ou não baixado), `settled` (título pago) ou `skipped` (financeiro desligado ou sem sacado).
    pub finance_status: SalesCounterFinanceStatus,
    /// Sempre zero no balcão.
    #[serde(with = "crate::wire::exact")]
    pub freight: Decimal,
    /// Soma das quantidades.
    #[serde(with = "crate::wire::exact")]
    pub items_count: Decimal,
    /// As linhas, na ordem do cupom.
    pub lines: Vec<SalesCounterLineDto>,
    /// A venda (`origin = counter`). `order.number` é o número do cupom de
    /// troca.
    pub order: SalesOrderDto,
    /// Soma do recebido.
    #[serde(with = "crate::wire::exact")]
    pub paid_total: Decimal,
    /// As formas de pagamento, na ordem em que foram informadas.
    pub payments: Vec<SalesCounterPaymentDto>,
    /// `null` = sem vendedor.
    pub salesperson: Option<SalesCounterSalespersonDto>,
    /// Lote do PDV no estoque; `null` antes da baixa ou na venda só de
    /// serviço.
    pub stock_batch_id: Option<String>,
    /// Por que a baixa está pendente ou foi recusada.
    pub stock_error: Option<String>,
    /// `pending` (baixa ainda não feita), `posted` (saiu do estoque) ou `refused` (o estoque recusou e a venda foi cancelada).
    pub stock_status: SalesCounterStockStatus,
    /// Soma das linhas antes do desconto.
    #[serde(with = "crate::wire::exact")]
    pub subtotal: Decimal,
    /// Quem deu o aval por PIN ou por permissão; `null` = sem aval.
    pub supervisor_member_id: Option<String>,
    /// O terminal do turno.
    pub terminal_id: Option<String>,
    /// Total da venda.
    #[serde(with = "crate::wire::exact")]
    pub total: Decimal,
    /// Os vales usados nesta venda.
    pub vouchers: Vec<SalesCounterVoucherDto>,
    /// Depósito de onde saiu; `null` = o Principal da organização.
    pub warehouse_id: Option<String>,
}

/// O vendedor, lido agora no `iam` (nome vazio quando ele não respondeu).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesCounterSalespersonDto {
    /// Membro do `iam` que vendeu.
    pub member_id: String,
    /// Nome do vendedor; vazio quando o `iam` não respondeu.
    pub name: String,
}

string_enum! {
    /// Andamento da baixa no estoque: só documenta os valores, o fio é texto.
    pub enum SalesCounterStockStatus {
        Pending = "pending",
        Posted = "posted",
        Refused = "refused",
    }
}

/// O caixa do período.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesCounterSummaryDto {
    /// Total por forma de pagamento, só das vendas não canceladas.
    pub by_method: Vec<SalesCounterMethodTotalDto>,
    /// Canceladas, inclusive as recusadas pelo estoque.
    #[serde(with = "crate::wire::exact")]
    pub cancelled_count: i64,
    /// Soma do troco das vendas não canceladas.
    #[serde(with = "crate::wire::exact")]
    pub change_total: Decimal,
    /// Primeiro dia do período (Brasília).
    pub from: NaiveDate,
    /// Vendas de balcão não canceladas.
    #[serde(with = "crate::wire::exact")]
    pub sales_count: i64,
    /// Último dia do período (Brasília).
    pub to: NaiveDate,
    /// Soma do total das vendas não canceladas.
    #[serde(with = "crate::wire::exact")]
    pub total_amount: Decimal,
}

/// Um vale usado na venda.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesCounterVoucherDto {
    /// Quanto abateu.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Código do vale.
    pub code: String,
}

string_enum! {
    /// Tipo de desconto do cupom: só documenta os valores, o fio é texto.
    pub enum SalesCouponDiscountType {
        Percent = "percent",
        Amount = "amount",
        FreeDays = "free_days",
    }
}

string_enum! {
    /// Duração do desconto numa assinatura: só documenta os valores, o fio é texto.
    pub enum SalesCouponRecurrenceScope {
        FirstCycle = "first_cycle",
        NCycles = "n_cycles",
        UntilDate = "until_date",
        Forever = "forever",
    }
}

string_enum! {
    /// Estado do resgate: só documenta os valores, o fio é texto.
    pub enum SalesCouponRedemptionStatus {
        Redeemed = "redeemed",
        Released = "released",
    }
}

string_enum! {
    /// Documento do resgate: só documenta os valores, o fio é texto.
    pub enum SalesCouponReferenceType {
        SalesOrder = "sales_order",
        SubscriptionCycle = "subscription_cycle",
        Checkout = "checkout",
        Subscription = "subscription",
    }
}

string_enum! {
    /// Como o cupom soma com outros: só documenta os valores, o fio é texto.
    pub enum SalesCouponStacking {
        Exclusive = "exclusive",
        Cumulative = "cumulative",
    }
}

string_enum! {
    /// Estado da campanha de cupom: só documenta os valores, o fio é texto.
    pub enum SalesCouponStatus {
        Active = "active",
        Paused = "paused",
        Archived = "archived",
    }
}

string_enum! {
    /// Tipo do alvo do cupom: só documenta os valores, o fio é texto.
    pub enum SalesCouponTargetType {
        Variant = "variant",
        Product = "product",
        Category = "category",
    }
}

string_enum! {
    /// Como os dias grátis somam com o teste do plano: só documenta os valores, o fio é texto.
    pub enum SalesCouponTrialStacking {
        Add = "add",
        Max = "max",
    }
}

string_enum! {
    /// Para onde vai o crédito: só documenta os valores, o fio é texto.
    pub enum SalesCreditDestination {
        Voucher = "voucher",
        Cash = "cash",
    }
}

/// É **retrato**, não cadastro: o que o documento impresso e a nota consomem
/// enquanto a pessoa no `iam` não existe. Só `name` é obrigatório.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesCustomerSnapshotBody {
    /// Endereço no formato do provider, como **JSON válido** (string). Sem
    /// esquema imposto: cada marketplace manda o seu.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub address_json: Nullable<String>,
    /// CPF/CNPJ, quando o provider o entregou.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub document: Nullable<String>,
    /// E-mail (frequentemente o mascarado do provider).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub email: Nullable<String>,
    /// Nome ou apelido do comprador.
    pub name: String,
    /// Telefone.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub phone: Nullable<String>,
}

impl SalesCustomerSnapshotBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            address_json: Nullable::Absent,
            document: Nullable::Absent,
            email: Nullable::Absent,
            phone: Nullable::Absent,
        }
    }

    /// Preenche `address_json`.
    #[must_use]
    #[inline]
    pub fn address_json(mut self, address_json: impl Into<Nullable<String>>) -> Self {
        self.address_json = address_json.into();
        self
    }

    /// Preenche `document`.
    #[must_use]
    #[inline]
    pub fn document(mut self, document: impl Into<Nullable<String>>) -> Self {
        self.document = document.into();
        self
    }

    /// Preenche `email`.
    #[must_use]
    #[inline]
    pub fn email(mut self, email: impl Into<Nullable<String>>) -> Self {
        self.email = email.into();
        self
    }

    /// Preenche `phone`.
    #[must_use]
    #[inline]
    pub fn phone(mut self, phone: impl Into<Nullable<String>>) -> Self {
        self.phone = phone.into();
        self
    }
}

/// O comprador como o provider o entregou. É RETRATO, não cadastro: o que o
/// documento impresso e a nota consomem enquanto a pessoa no `iam` não existe.
/// Só `name` é obrigatório. `address_json` é o endereço no formato do provider,
/// como JSON válido, sem esquema imposto aqui - cada marketplace manda o seu.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesCustomerSnapshotDto {
    /// Endereço do comprador como o provider entregou, em JSON serializado; `null` quando não veio.
    pub address_json: Option<String>,
    /// CPF/CNPJ quando o provider o entregou.
    pub document: Option<String>,
    /// E-mail do comprador; `null` quando o provider não informou.
    pub email: Option<String>,
    /// Nome de exibição.
    pub name: String,
    /// Telefone do comprador; `null` quando o provider não informou.
    pub phone: Option<String>,
}

/// Estado inteiro desejado da configuração financeira de vendas.
///
/// É substituição, não patch: a tela tem os campos todos à vista, e um patch
/// parcial faria salvar uma metade apagar o que a outra gravou.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesFinancialConfigBody {
    /// Categoria de lançamento no `pay`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub category_id: Nullable<String>,
    /// Conta contábil do título.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub chart_account_id: Nullable<String>,
    /// Centro de custo do título.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cost_center_id: Nullable<String>,
    /// Prazo padrão de vencimento, em dias corridos (0-365).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub default_due_days: Nullable<i32>,
    /// Liga a geração de títulos a partir da venda. Desligada, faturar é
    /// recusado com `412` nomeando o que falta configurar.
    pub is_enabled: bool,
    /// Carteira de **destino** do título: onde a receita é reconhecida na baixa.
    ///
    /// ⚠️ Não há carteira de **origem** do "pago por fora", e a ausência é
    /// deliberada: a contrapartida de um recebimento que não passou por
    /// adquirente é a carteira de FRONTEIRA do tenant, que o `pay` resolve
    /// (e cria, se faltar) na hora da baixa. Configurá-la aqui era um campo com
    /// uma resposta certa e várias erradas, e a errada falhava com "saldo
    /// insuficiente", frase que descreve outro problema.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub receivable_wallet_id: Nullable<String>,
    /// Pessoa "consumidor final" contra quem a venda de balcão sem cliente é
    /// sacada. Ausente = a venda de balcão sem cliente não gera
    /// título.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub walk_in_person_id: Nullable<String>,
}

impl SalesFinancialConfigBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(is_enabled: bool) -> Self {
        Self {
            is_enabled,
            category_id: Nullable::Absent,
            chart_account_id: Nullable::Absent,
            cost_center_id: Nullable::Absent,
            default_due_days: Nullable::Absent,
            receivable_wallet_id: Nullable::Absent,
            walk_in_person_id: Nullable::Absent,
        }
    }

    /// Preenche `category_id`.
    #[must_use]
    #[inline]
    pub fn category_id(mut self, category_id: impl Into<Nullable<String>>) -> Self {
        self.category_id = category_id.into();
        self
    }

    /// Preenche `chart_account_id`.
    #[must_use]
    #[inline]
    pub fn chart_account_id(mut self, chart_account_id: impl Into<Nullable<String>>) -> Self {
        self.chart_account_id = chart_account_id.into();
        self
    }

    /// Preenche `cost_center_id`.
    #[must_use]
    #[inline]
    pub fn cost_center_id(mut self, cost_center_id: impl Into<Nullable<String>>) -> Self {
        self.cost_center_id = cost_center_id.into();
        self
    }

    /// Preenche `default_due_days`.
    #[must_use]
    #[inline]
    pub fn default_due_days(mut self, default_due_days: impl Into<Nullable<i32>>) -> Self {
        self.default_due_days = default_due_days.into();
        self
    }

    /// Preenche `receivable_wallet_id`.
    #[must_use]
    #[inline]
    pub fn receivable_wallet_id(
        mut self,
        receivable_wallet_id: impl Into<Nullable<String>>,
    ) -> Self {
        self.receivable_wallet_id = receivable_wallet_id.into();
        self
    }

    /// Preenche `walk_in_person_id`.
    #[must_use]
    #[inline]
    pub fn walk_in_person_id(mut self, walk_in_person_id: impl Into<Nullable<String>>) -> Self {
        self.walk_in_person_id = walk_in_person_id.into();
        self
    }
}

/// ─────────────────────────────────────────────────────────────────────────────
/// O dinheiro do pedido
/// ─────────────────────────────────────────────────────────────────────────────
/// Configuração financeira de vendas do tenant: opt-in, e a falta dela RECUSA a
/// geração do título nomeando o que falta. Inventar um padrão poria dinheiro
/// de cliente numa carteira que ninguém escolheu, e o erro apareceria na
/// conciliação semanas depois.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesFinancialConfigDto {
    /// Categoria de lançamento no `pay` (deriva a conta contábil).
    pub category_id: Option<String>,
    /// Conta do plano de contas dos títulos gerados; `null` quando não definida.
    pub chart_account_id: Option<String>,
    /// Centro de custo; `null` quando a empresa não separa custo por frente.
    pub cost_center_id: Option<String>,
    /// Quando foi registrado (RFC 3339).
    pub created_at: Option<DateTime<Utc>>,
    /// Prazo padrão de vencimento, em dias corridos. É DEFAULT, não regra.
    pub default_due_days: i32,
    /// Quando o recurso foi ligado (RFC 3339); `null` se nunca foi.
    pub enabled_at: Option<DateTime<Utc>>,
    /// Identificador (Snowflake, em string).
    pub id: Option<String>,
    /// Recurso ligado para a organização.
    pub is_enabled: bool,
    /// Carteira de DESTINO do título: onde a receita é reconhecida na baixa.
    pub receivable_wallet_id: Option<String>,
    /// Última alteração (RFC 3339).
    pub updated_at: Option<DateTime<Utc>>,
    /// Sacado da venda de balcão sem cliente; `null` quando não definido.
    pub walk_in_person_id: Option<String>,
}

/// Estado inteiro desejado da configuração fiscal de vendas.
///
/// É substituição, não patch, pela mesma razão da financeira: a tela tem os
/// campos todos à vista, e um patch parcial faria salvar uma metade apagar o
/// que a outra gravou.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesFiscalConfigBody {
    /// Emissão automática da venda paga, por canal e forma.
    /// Ausente = mantém o que está gravado: a tela que não mostra as chaves
    /// não as apaga.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub auto_issue: Nullable<Vec<SalesAutoIssueRuleBody>>,
    /// `55` (NF-e) ou `65` (NFC-e). Ausente = 55.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub document_model: Nullable<i32>,
    /// CNPJ do emitente. Ausente = o da organização ativa da sessão.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub emitter_cnpj: Nullable<String>,
    /// `homologation` (padrão) ou `production`.
    ///
    /// ⚠️ O padrão é homologação, e valor desconhecido é **recusado**: um
    /// ambiente que se adivinha é o caminho de emitir nota real sem querer, e o
    /// erro só aparece quando o contador procura a nota que não deveria existir.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub environment: Nullable<SalesFiscalEnvironment>,
    /// Liga a emissão a partir da venda. Desligada, emitir é recusado com `412`
    /// nomeando o que falta configurar.
    pub is_enabled: bool,
    /// Natureza da operação (`natOp`). Ausente = `VENDA DE MERCADORIA`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub operation_nature: Nullable<String>,
    /// Série da numeração (0-999). Ausente = 1.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub series: Nullable<i32>,
}

impl SalesFiscalConfigBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(is_enabled: bool) -> Self {
        Self {
            is_enabled,
            auto_issue: Nullable::Absent,
            document_model: Nullable::Absent,
            emitter_cnpj: Nullable::Absent,
            environment: Nullable::Absent,
            operation_nature: Nullable::Absent,
            series: Nullable::Absent,
        }
    }

    /// Preenche `auto_issue`.
    #[must_use]
    #[inline]
    pub fn auto_issue(
        mut self,
        auto_issue: impl Into<Nullable<Vec<SalesAutoIssueRuleBody>>>,
    ) -> Self {
        self.auto_issue = auto_issue.into();
        self
    }

    /// Preenche `document_model`.
    #[must_use]
    #[inline]
    pub fn document_model(mut self, document_model: impl Into<Nullable<i32>>) -> Self {
        self.document_model = document_model.into();
        self
    }

    /// Preenche `emitter_cnpj`.
    #[must_use]
    #[inline]
    pub fn emitter_cnpj(mut self, emitter_cnpj: impl Into<Nullable<String>>) -> Self {
        self.emitter_cnpj = emitter_cnpj.into();
        self
    }

    /// Preenche `environment`.
    #[must_use]
    #[inline]
    pub fn environment(mut self, environment: impl Into<Nullable<SalesFiscalEnvironment>>) -> Self {
        self.environment = environment.into();
        self
    }

    /// Preenche `operation_nature`.
    #[must_use]
    #[inline]
    pub fn operation_nature(mut self, operation_nature: impl Into<Nullable<String>>) -> Self {
        self.operation_nature = operation_nature.into();
        self
    }

    /// Preenche `series`.
    #[must_use]
    #[inline]
    pub fn series(mut self, series: impl Into<Nullable<i32>>) -> Self {
        self.series = series.into();
        self
    }
}

/// ── A nota da venda ────────────────────────────────────────────────
/// Configuração fiscal de vendas do tenant: opt-in, como a financeira. A falta
/// dela RECUSA a emissão nomeando o que falta, em vez de emitir em produção com
/// um padrão que ninguém escolheu.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesFiscalConfigDto {
    /// Emissão automática da venda paga, por canal e forma. Todas
    /// ligadas por padrão; só valem com `is_enabled`. Regra por valor ou por
    /// cliente é do Flow.
    pub auto_issue: Vec<SalesAutoIssueRuleDto>,
    /// Quando foi registrado (RFC 3339).
    pub created_at: Option<DateTime<Utc>>,
    /// 55 (NF-e) ou 65 (NFC-e).
    pub document_model: i32,
    /// CNPJ do emitente. Vazio = o da organização ativa da sessão.
    pub emitter_cnpj: Option<String>,
    /// Quando o recurso foi ligado (RFC 3339); `null` se nunca foi.
    pub enabled_at: Option<DateTime<Utc>>,
    /// `production` ou `homologation`. ⚠️ O padrão é homologação: o ambiente que
    /// se adivinha é o caminho de emitir nota real sem querer.
    pub environment: SalesFiscalEnvironment,
    /// Identificador (Snowflake, em string).
    pub id: Option<String>,
    /// Recurso ligado para a organização.
    pub is_enabled: bool,
    /// Natureza da operação (`natOp`), ex.: `VENDA DE MERCADORIA`.
    pub operation_nature: String,
    /// Série da numeração (0..=999).
    pub series: i32,
    /// Última alteração (RFC 3339).
    pub updated_at: Option<DateTime<Utc>>,
}

string_enum! {
    /// Estado da nota no `fiscal`: só documenta os valores, o fio é texto.
    pub enum SalesFiscalDocumentStatus {
        Draft = "draft",
        Generated = "generated",
        Signed = "signed",
        Validated = "validated",
        Transmitting = "transmitting",
        Authorized = "authorized",
        Rejected = "rejected",
        Denied = "denied",
        Cancelled = "cancelled",
        Contingency = "contingency",
        Unknown = "unknown",
    }
}

string_enum! {
    /// Ambiente da SEFAZ: só documenta os valores, o fio é texto.
    pub enum SalesFiscalEnvironment {
        Production = "production",
        Homologation = "homologation",
    }
}

/// Uma meta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesGoalBody {
    /// Moeda ISO 4217; padrão `BRL`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub currency: Nullable<String>,
    /// A chave.
    pub key: SalesGoalKeyDto,
    /// Em `member`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub member_id: Nullable<String>,
    /// `set` (padrão), `add` ou `percent`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub mode: Nullable<SalesAdjustMode>,
    /// Em `role`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub role_id: Nullable<String>,
    /// `tenant`, `role` ou `member`.
    pub scope: SalesRuleScope,
    /// Primeiro dia de um período (`YYYY-MM-DD`).
    pub valid_from: NaiveDate,
    /// Último dia de um período (`YYYY-MM-DD`); ausente = sem fim.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub valid_until: Nullable<NaiveDate>,
    /// O alvo (`set`) ou o ajuste, em string decimal.
    #[serde(with = "crate::wire::exact")]
    pub value: Decimal,
}

impl SalesGoalBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        key: SalesGoalKeyDto,
        scope: SalesRuleScope,
        valid_from: NaiveDate,
        value: Decimal,
    ) -> Self {
        Self {
            key,
            scope,
            valid_from,
            value,
            currency: Nullable::Absent,
            member_id: Nullable::Absent,
            mode: Nullable::Absent,
            role_id: Nullable::Absent,
            valid_until: Nullable::Absent,
        }
    }

    /// Preenche `currency`.
    #[must_use]
    #[inline]
    pub fn currency(mut self, currency: impl Into<Nullable<String>>) -> Self {
        self.currency = currency.into();
        self
    }

    /// Preenche `member_id`.
    #[must_use]
    #[inline]
    pub fn member_id(mut self, member_id: impl Into<Nullable<String>>) -> Self {
        self.member_id = member_id.into();
        self
    }

    /// Preenche `mode`.
    #[must_use]
    #[inline]
    pub fn mode(mut self, mode: impl Into<Nullable<SalesAdjustMode>>) -> Self {
        self.mode = mode.into();
        self
    }

    /// Preenche `role_id`.
    #[must_use]
    #[inline]
    pub fn role_id(mut self, role_id: impl Into<Nullable<String>>) -> Self {
        self.role_id = role_id.into();
        self
    }

    /// Preenche `valid_until`.
    #[must_use]
    #[inline]
    pub fn valid_until(mut self, valid_until: impl Into<Nullable<NaiveDate>>) -> Self {
        self.valid_until = valid_until.into();
        self
    }
}

/// Uma meta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesGoalDto {
    /// Criação (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Moeda ISO 4217.
    pub currency: String,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// A chave.
    pub key: SalesGoalKeyDto,
    /// Em `member`.
    pub member_id: Option<String>,
    /// `set`, `add` ou `percent`.
    pub mode: SalesAdjustMode,
    /// Em `role`.
    pub role_id: Option<String>,
    /// `tenant`, `role` ou `member`.
    pub scope: SalesRuleScope,
    /// Última alteração (RFC 3339).
    pub updated_at: DateTime<Utc>,
    /// Primeiro dia (`YYYY-MM-DD`).
    pub valid_from: NaiveDate,
    /// Último dia (`YYYY-MM-DD`); `null` = sem fim.
    pub valid_until: Option<NaiveDate>,
    /// O alvo ou o ajuste.
    #[serde(with = "crate::wire::exact")]
    pub value: Decimal,
}

/// A chave de uma meta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesGoalKeyDto {
    /// `invoiced` ou `received`.
    pub basis: SalesRevenueBasis,
    /// `revenue`, `quantity` ou `orders`.
    pub metric: String,
    /// `month`, `quarter` ou `year`.
    pub periodicity: String,
    /// `all`, `product` ou `category`.
    pub subject: String,
    /// O produto ou a categoria; `null` em `all`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub subject_id: Nullable<String>,
}

impl SalesGoalKeyDto {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        basis: SalesRevenueBasis,
        metric: impl Into<String>,
        periodicity: impl Into<String>,
        subject: impl Into<String>,
    ) -> Self {
        Self {
            basis,
            metric: metric.into(),
            periodicity: periodicity.into(),
            subject: subject.into(),
            subject_id: Nullable::Absent,
        }
    }

    /// Preenche `subject_id`.
    #[must_use]
    #[inline]
    pub fn subject_id(mut self, subject_id: impl Into<Nullable<String>>) -> Self {
        self.subject_id = subject_id.into();
        self
    }
}

/// Página de `SalesGoalDto`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesGoalPageDto {
    /// Os itens.
    pub items: Vec<SalesGoalDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for SalesGoalPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for SalesGoalPageDto {
    type Item = SalesGoalDto;
    fn into_items(self) -> Vec<SalesGoalDto> {
        self.items
    }
}

/// O painel de metas de um período.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesGoalProgressDto {
    /// RFC 3339 do fechamento do período. Preenchido, as linhas são a
    /// fotografia gravada no fechamento e não mudam mais; `null`, a conta de
    /// hoje.
    pub closed_at: Option<DateTime<Utc>>,
    /// Último dia (`YYYY-MM-DD`).
    pub end: NaiveDate,
    /// O período (`2026-10`, `2026-Q4`, `2026`).
    pub period: String,
    /// `month`, `quarter` ou `year`.
    pub periodicity: String,
    /// As linhas.
    pub rows: Vec<SalesGoalProgressRowDto>,
    /// Primeiro dia (`YYYY-MM-DD`).
    pub start: NaiveDate,
}

/// Uma pessoa numa chave do painel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesGoalProgressRowDto {
    /// Moeda ISO 4217.
    pub currency: String,
    /// A chave.
    pub key: SalesGoalKeyDto,
    /// A pessoa.
    pub member_id: String,
    /// O ritmo do período corrente.
    #[serde(default, with = "crate::wire::exact")]
    pub pace: Option<Decimal>,
    /// Realizado sobre o alvo, em percentual.
    #[serde(default, with = "crate::wire::exact")]
    pub percent: Option<Decimal>,
    /// O realizado.
    #[serde(with = "crate::wire::exact")]
    pub realized: Decimal,
    /// O cargo de hoje; no período fechado, o do fechamento.
    pub role_id: Option<String>,
    /// O nome do cargo no fechamento; `null` no período aberto (o nome de
    /// hoje sai da lista de cargos).
    pub role_name: Option<String>,
    /// De onde veio o alvo, do tenant à pessoa.
    pub steps: Vec<SalesGoalStepDto>,
    /// O alvo; `null` = ajuste sem base.
    #[serde(default, with = "crate::wire::exact")]
    pub target: Option<Decimal>,
}

/// Um nível aplicado na meta efetiva.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesGoalStepDto {
    /// A meta aplicada.
    pub goal_id: String,
    /// `set`, `add` ou `percent`.
    pub mode: SalesAdjustMode,
    /// `tenant`, `role` ou `member`.
    pub scope: SalesRuleScope,
    /// O valor.
    #[serde(with = "crate::wire::exact")]
    pub value: Decimal,
}

/// Um grupo dos indicadores numa moeda.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesIndicatorRowDto {
    /// Faturado dividido pela quantidade de vendas.
    #[serde(with = "crate::wire::exact")]
    pub average_ticket: Decimal,
    /// Moeda ISO 4217.
    pub currency: String,
    /// Soma do total das vendas.
    #[serde(with = "crate::wire::exact")]
    pub gross_amount: Decimal,
    /// `YYYY-MM-DD` (day), `YYYY-MM` (month), id do membro (seller; vazio =
    /// venda sem vendedor) ou a origem do pedido (channel). Vazio no total.
    pub key: String,
    /// Faturado menos devolvido.
    #[serde(with = "crate::wire::exact")]
    pub net_amount: Decimal,
    /// Vendas confirmadas no grupo.
    #[serde(with = "crate::wire::exact")]
    pub order_count: i64,
    /// Crédito das devoluções dessas vendas.
    #[serde(with = "crate::wire::exact")]
    pub returned_amount: Decimal,
}

/// Os indicadores de um período.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesIndicatorsDto {
    /// O agrupamento pedido.
    pub group_by: String,
    /// Uma linha por grupo e moeda.
    pub rows: Vec<SalesIndicatorRowDto>,
    /// Uma linha por moeda, com o período inteiro.
    pub totals: Vec<SalesIndicatorRowDto>,
}

string_enum! {
    /// Custo da linha na margem: só documenta os valores, o fio é texto.
    pub enum SalesMarginCostStatus {
        Service = "service",
        Consumed = "consumed",
        Pending = "pending",
    }
}

/// ── A cesta do pedido ─────────────────────────────────────
/// O elo venda→cesta: o endereço de pagamento que a venda publicou.
///
/// ⚠️ NÃO carrega estado da cesta (paga, revogada, consumida) de propósito: o
/// dono daquele fato é o `checkout`, e uma cópia aqui seria uma segunda
/// verdade sobre o mesmo documento, em outro banco. O que mora aqui é a relação,
/// mais o prazo que permite à tela dizer se o link ainda vale.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesOrderCheckoutLinkDto {
    /// A cesta no `checkout`.
    pub checkout_id: String,
    /// Quando foi registrado (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Quando o endereço expira (RFC 3339); `null` = sem prazo próprio.
    pub expires_at: Option<DateTime<Utc>>,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Pedido de venda de origem.
    pub order_id: String,
    /// Instante em que outro endereço tomou o lugar deste (ou em que ele foi
    /// revogado), em RFC 3339; `null` = é o corrente.
    pub superseded_at: Option<DateTime<Utc>>,
    /// Token opaco: o endereço publicável. É o que o lojista manda ao cliente.
    pub token: Secret,
}

/// Endereços de pagamento que a venda publicou, do mais recente ao mais antigo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesOrderCheckoutLinkListDto {
    /// Endereços publicados; vazio quando a venda nunca publicou um.
    pub items: Vec<SalesOrderCheckoutLinkDto>,
}

/// Uma linha de comissão lançada na venda.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesOrderCommissionDto {
    /// O valor, em string decimal.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// A base, em string decimal.
    #[serde(with = "crate::wire::exact")]
    pub base_amount: Decimal,
    /// `invoiced` ou `received`.
    pub basis: SalesRevenueBasis,
    /// Lançamento (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Moeda ISO 4217.
    pub currency: String,
    /// `split` ou `each`; `null` sem bolo.
    pub distribution: Option<SalesCommissionDistribution>,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// As linhas do pedido que a base cobre.
    pub item_ids: Vec<String>,
    /// `all`, `services` ou `products`.
    pub line_scope: SalesCommissionLineScope,
    /// A pessoa.
    pub member_id: String,
    /// `seller` ou `executor`.
    pub participant_role: SalesParticipantRole,
    /// `statement` ou `on_payment`.
    pub payout: SalesCommissionPayout,
    /// A parte da pessoa, em percentual.
    #[serde(with = "crate::wire::exact")]
    pub percentage: Decimal,
    /// O ajuste da pessoa (`set`, `add`, `percent`); `null` sem ajuste.
    pub personal_mode: Option<SalesAdjustMode>,
    /// O valor do ajuste; `null` sem ajuste.
    #[serde(default, with = "crate::wire::exact")]
    pub personal_value: Option<Decimal>,
    /// O bolo do papel; `null` sem bolo.
    #[serde(default, with = "crate::wire::exact")]
    pub pool_percentage: Option<Decimal>,
    /// `tenant` ou `role`; `null` sem bolo.
    pub pool_source: Option<SalesPoolSource>,
    /// Quantas pessoas dividiram o bolo.
    pub split_count: i32,
}

/// A comissão de uma venda.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesOrderCommissionListDto {
    /// As linhas.
    pub items: Vec<SalesOrderCommissionDto>,
    /// A venda.
    pub order_id: String,
}

/// O documento comercial.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesOrderDto {
    /// Motivo do cancelamento; `null` se não foi cancelado.
    pub cancel_reason: Option<String>,
    /// Quando foi cancelado (RFC 3339); `null` se não foi.
    pub cancelled_at: Option<DateTime<Utc>>,
    /// Quando o orçamento virou venda (RFC 3339); `null` enquanto orçamento.
    pub confirmed_at: Option<DateTime<Utc>>,
    /// Código do cupom aplicado; `null` quando não há.
    pub coupon_code: Option<String>,
    /// Desconto que o cupom abateu, em string decimal.
    #[serde(with = "crate::wire::exact")]
    pub coupon_discount: Decimal,
    /// Cupom aplicado; `null` quando não há.
    pub coupon_id: Option<String>,
    /// Quando foi registrado (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Moeda ISO 4217.
    pub currency: String,
    /// Cliente (pessoa do cadastro); `null` quando a venda não tem cliente identificado.
    pub customer_person_id: Option<String>,
    /// O comprador como o provider o entregou. Ausente na venda direta.
    pub customer_snapshot: Option<SalesCustomerSnapshotDto>,
    /// Soma dos descontos de linha, em string decimal.
    #[serde(with = "crate::wire::exact")]
    pub discount_total: Decimal,
    /// Crédito que o orçamento de TROCA carrega (string decimal, "0" fora da
    /// troca). Não entra no total: abate só o título da venda nova.
    #[serde(with = "crate::wire::exact")]
    pub exchange_credit: Decimal,
    /// Id do pedido no provider. Preenchido se e só se `origin = MARKETPLACE`;
    /// único por (tenant, origin), e é a chave de idempotência da projeção.
    pub external_ref: Option<String>,
    /// ⚠️ **Contagem, não referência**, pelo mesmo motivo das
    /// duas de cima: a venda tem 1..N documentos fiscais (a nota e, adiante,
    /// a complementar e a de devolução). Zero significa "sem nota"; os
    /// documentos vêm de `GET /v1/sales/orders/{id}/fiscal-documents`.
    pub fiscal_document_count: i32,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Linhas do documento.
    pub items: Vec<SalesOrderItemDto>,
    /// Soma das linhas antes dos descontos, em string decimal.
    #[serde(with = "crate::wire::exact")]
    pub items_total: Decimal,
    /// Observação livre; `null` quando não há.
    pub notes: Option<String>,
    /// Número visível ao cliente, sequencial por tenant. Não é numeração fiscal.
    #[serde(with = "crate::wire::exact")]
    pub number: i64,
    /// Organização dona do registro (Snowflake).
    pub organization_id: Option<String>,
    /// Origem. `external_ref` só existe nas origens que nascem
    /// fora do balcão (marketplace, checkout e marketing), e
    /// `customer_snapshot` é o comprador como o provider o entregou.
    ///
    /// Valores: `direct`, `marketplace`, `checkout`, `marketing`, `service_order`.
    pub origin: SalesOrderOrigin,
    /// Tabela de preço do documento; `null` quando não há.
    pub price_list_id: Option<String>,
    /// ⚠️ **Contagem, não referência**: a venda passou a ter
    /// 1..N títulos, e um `receivable_id` só conseguiria apontar para o
    /// primeiro - a tela mostraria "faturado" para uma venda em 3x com duas
    /// parcelas ainda por gerar. Zero significa "ainda não faturada"; as
    /// parcelas em si vêm de `GET /v1/sales/orders/{id}/receivables`.
    pub receivable_count: i32,
    /// Pago, faturado e entregue são DERIVADOS destas referências
    /// : o documento nunca guarda uma segunda cópia do dinheiro.
    /// ⚠️ **Contagem, não referência**, pelo mesmo motivo do
    /// `receivable_count`: o `stock` segura por `(variante, depósito)`, e
    /// um `reservation_id` só apontaria para a primeira linha - a tela diria
    /// "separado" para um pedido com quatro linhas ainda na prateleira. As
    /// reservas em si vêm de `GET /v1/sales/orders/{id}/reservations`.
    pub reservation_count: i32,
    /// Por que ela falhou, no texto que o `stock` recusou e o `error_map` já
    /// traduziu. Vazio fora de `FAILED`.
    pub reservation_error: Option<String>,
    /// Quando a última tentativa de separação falhou (RFC 3339 UTC); `null` fora
    /// de `FAILED`.
    pub reservation_failed_at: Option<DateTime<Utc>>,
    /// Separação. Este é o único campo do bloco que NÃO é
    /// derivado: `reservation_count = 0` não distingue "ninguém tentou" de
    /// "tentou e o saldo não deu", e é justamente a segunda que precisa
    /// aparecer. `failed` traz o motivo junto, no texto que o `stock`
    /// recusou.
    ///
    /// Valores: `not_applicable`, `pending`, `reserved`, `failed`, `released`.
    pub reservation_status: SalesReservationStatus,
    /// Devolução e troca. `return_count` é derivado, como as
    /// outras contagens; `exchange_credit` é o crédito que o orçamento de
    /// troca carrega e abate só no título dele ("0" fora da troca).
    pub return_count: i32,
    /// Vendedor (membro da organização); `null` quando não informado.
    pub salesperson_member_id: Option<String>,
    /// Estado do registro.
    ///
    /// Valores: `quote`, `sale`, `cancelled`.
    pub status: SalesOrderStatus,
    /// Depósitos de onde a venda separa, em ordem de prioridade (Snowflakes).
    /// A reserva sem depósito explícito tira cada linha inteira do primeiro
    /// que aceita. Vazio = o depósito Principal.
    pub stock_warehouse_ids: Vec<String>,
    /// Quanto de desconto de LINHA o cupom exclusivo apagou. As linhas NÃO são
    /// reescritas - remover o cupom devolve exatamente isto.
    ///
    ///  total = items_total - discount_total + suppressed_discount - coupon_discount
    #[serde(with = "crate::wire::exact")]
    pub suppressed_discount: Decimal,
    /// Total, em string decimal.
    #[serde(with = "crate::wire::exact")]
    pub total_amount: Decimal,
    /// Última alteração (RFC 3339).
    pub updated_at: Option<DateTime<Utc>>,
    /// Validade do orçamento (AAAA-MM-DD); `null` quando não há.
    pub valid_until: Option<NaiveDate>,
}

/// O documento fiscal de uma venda: o que este serviço gravou da ACEITAÇÃO.
///
/// ⚠️ O `status` daqui não é gravado neste serviço: é lido do `fiscal`, dono
/// do estado do documento, a cada resposta. Uma cópia gravada seria a coluna de
/// status que a recusa, com o agravante de morar em outro banco e
/// de mentir sobre o fisco.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesOrderFiscalDocumentDto {
    /// Chave de acesso (44 dígitos), a partir de `generated`.
    pub access_key: Option<String>,
    /// Instante da autorização (RFC 3339).
    pub authorized_at: Option<DateTime<Utc>>,
    /// Quando foi registrado (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// DANFE em PDF, quando autorizada e o upload deu certo. Na NFC-e é o
    /// cupom de 80 mm, com emitente, chave, protocolo e QR Code.
    pub danfe_url: Option<String>,
    /// Modelo do documento fiscal (55 = NF-e, 65 = NFC-e).
    pub document_model: i32,
    /// Documento no `fiscal`.
    pub fiscal_document_id: String,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// `nNF` alocado na aceitação.
    #[serde(with = "crate::wire::exact")]
    pub number: i64,
    /// Pedido de venda de origem.
    pub order_id: String,
    /// Protocolo de autorização da SEFAZ (`nProt`).
    pub protocol: Option<String>,
    /// Série do documento fiscal.
    pub series: i32,
    /// ── Estado da nota, LIDO no `fiscal` a cada leitura ─────────
    ///
    /// Não é gravado em vendas: quem move o estado é a SEFAZ, e uma cópia daqui
    /// envelheceria no primeiro retorno assíncrono. Vazio = o `fiscal` não
    /// respondeu, e a ligação aparece sem estado em vez de sumir da lista.
    ///
    /// `draft|generated|signed|validated|transmitting|authorized|rejected|denied|
    /// cancelled|contingency|unknown`.
    pub status: Option<SalesFiscalDocumentStatus>,
    /// `cStat` da SEFAZ; 0 enquanto ela não respondeu.
    pub status_code: Option<i32>,
    /// `xMotivo` da SEFAZ, legível para quem opera.
    pub status_reason: Option<String>,
}

/// Documentos fiscais da venda, do mais antigo ao mais recente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesOrderFiscalDocumentListDto {
    /// Documentos fiscais da venda, do mais antigo ao mais recente.
    pub items: Vec<SalesOrderFiscalDocumentDto>,
}

/// Uma linha do documento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesOrderItemDto {
    /// Descrição.
    pub description: String,
    /// Desconto da linha, em string decimal.
    #[serde(with = "crate::wire::exact")]
    pub discount_amount: Decimal,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Posição da linha no documento, a partir de 1.
    pub line_no: i32,
    /// `quantity * unit_price - discount_amount`, calculado no servidor.
    #[serde(with = "crate::wire::exact")]
    pub line_total: Decimal,
    /// Os complementos escolhidos nesta linha, a árvore achatada em ordem
    /// (`parent_option_id` diz quem está dentro de quem).
    pub options: Vec<SalesOrderItemOptionDto>,
    /// A linha mãe, quando esta é a linha própria de um complemento que é SKU
    /// (o refrigerante do combo); `null` numa linha comum.
    pub parent_item_id: Option<String>,
    /// Tabela de preço de onde o preço da linha saiu; `null` quando foi digitado.
    pub price_list_id: Option<String>,
    /// Na unidade BASE do produto. String decimal.
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Código SKU.
    pub sku: String,
    /// Preço unitário, em string decimal.
    #[serde(with = "crate::wire::exact")]
    pub unit_price: Decimal,
    /// Variante (SKU) do catálogo.
    pub variant_id: String,
}

/// Nome, grupo e
/// preço são cópias congeladas com a venda.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesOrderItemOptionDto {
    /// A linha própria do complemento, quando ele é SKU.
    pub child_item_id: Option<String>,
    /// Grupo, como o cliente viu.
    pub group_name: String,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// `quantity * unit_price`, por unidade da mãe, em string decimal.
    #[serde(with = "crate::wire::exact")]
    pub line_total: Decimal,
    /// Nome, como o cliente viu.
    pub name: String,
    /// A opção do catálogo; `null` quando o canal mandou uma que o catálogo não tem.
    pub option_id: Option<String>,
    /// O complemento dentro do qual este foi escolhido; `null` = direto na linha.
    pub parent_option_id: Option<String>,
    /// Quantidade por unidade da mãe, em string decimal.
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Preço de uma unidade, em string decimal.
    #[serde(with = "crate::wire::exact")]
    pub unit_price: Decimal,
}

/// A margem de uma venda.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesOrderMarginDto {
    /// `false` quando alguma linha está `pending`: as somas não são a venda
    /// inteira.
    pub complete: bool,
    /// Custo conhecido.
    #[serde(with = "crate::wire::exact")]
    pub cost: Decimal,
    /// Moeda ISO 4217.
    pub currency: String,
    /// As linhas, na ordem do documento.
    pub lines: Vec<SalesOrderMarginLineDto>,
    /// Receita menos custo.
    #[serde(with = "crate::wire::exact")]
    pub margin: Decimal,
    /// Margem sobre a receita, em percentual; `null` sem receita.
    #[serde(default, with = "crate::wire::exact")]
    pub margin_percent: Option<Decimal>,
    /// A venda.
    pub order_id: String,
    /// Receita das linhas com custo conhecido.
    #[serde(with = "crate::wire::exact")]
    pub revenue: Decimal,
}

/// Uma linha da margem.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesOrderMarginLineDto {
    /// CMV do que ficou com o cliente; `null` em `pending`.
    #[serde(default, with = "crate::wire::exact")]
    pub cost: Option<Decimal>,
    /// `service` (sem estoque, custo zero), `consumed` (custo apurado na
    /// saída) ou `pending` (a mercadoria não saiu, custo desconhecido).
    pub cost_status: SalesMarginCostStatus,
    /// Descrição congelada.
    pub description: String,
    /// Ordem no documento.
    pub line_no: i32,
    /// Receita menos custo; `null` em `pending`.
    #[serde(default, with = "crate::wire::exact")]
    pub margin: Option<Decimal>,
    /// Margem sobre a receita, em percentual.
    #[serde(default, with = "crate::wire::exact")]
    pub margin_percent: Option<Decimal>,
    /// A linha da venda.
    pub order_item_id: String,
    /// Quantidade vendida.
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Quantidade devolvida.
    #[serde(with = "crate::wire::exact")]
    pub returned_quantity: Decimal,
    /// Total da linha menos o crédito devolvido.
    #[serde(with = "crate::wire::exact")]
    pub revenue: Decimal,
    /// SKU congelado.
    pub sku: String,
}

string_enum! {
    /// Origem do pedido: só documenta os valores, o fio é texto.
    pub enum SalesOrderOrigin {
        Direct = "direct",
        Marketplace = "marketplace",
        Checkout = "checkout",
        Marketing = "marketing",
        ServiceOrder = "service_order",
        Counter = "counter",
    }
}

/// Página de `SalesOrderDto`, em ordem estável, com o cursor da próxima.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesOrderPageDto {
    /// Os itens desta página.
    pub items: Vec<SalesOrderDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for SalesOrderPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for SalesOrderPageDto {
    type Item = SalesOrderDto;
    fn into_items(self) -> Vec<SalesOrderDto> {
        self.items
    }
}

/// Um participante de uma venda.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesOrderParticipantDto {
    /// Membro do `iam`.
    pub member_id: String,
    /// `seller` ou `executor`.
    pub role: SalesParticipantRole,
}

/// Os participantes de uma venda.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesOrderParticipantsDto {
    /// Os participantes.
    pub items: Vec<SalesOrderParticipantDto>,
    /// A venda.
    pub order_id: String,
}

/// Uma parcela da venda: o que este serviço gravou (congelado) mais o que o
/// `pay` responde agora (vivo).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesOrderReceivableDto {
    /// Congelados na geração: é o que o documento prometeu, e continuam
    /// legíveis com o `pay` fora do ar.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Quando foi registrado (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Vencimento (AAAA-MM-DD).
    pub due_date: NaiveDate,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Grupo de parcelas. Vazio à vista.
    pub installment_group_id: Option<String>,
    /// 1-based. À vista é a parcela 1 de 1 - não há caso especial.
    pub installment_no: i32,
    /// Total de parcelas do parcelamento.
    pub installment_total: i32,
    /// Pedido de venda de origem.
    pub order_id: String,
    /// Valor em aberto, em string decimal, lido do `pay`; `null` quando ele não respondeu.
    #[serde(default, with = "crate::wire::exact")]
    pub outstanding_amount: Option<Decimal>,
    /// Valor já pago, em string decimal, lido do `pay`; `null` quando ele não respondeu.
    #[serde(default, with = "crate::wire::exact")]
    pub paid_amount: Option<Decimal>,
    /// Título no `pay`.
    pub receivable_id: String,
    /// `system` (cobrança/link por aqui), `external` (entrou fora e nós anotamos)
    /// ou `marketplace` (baixado pela importação do repasse do marketplace).
    /// É afirmação sobre a ORIGEM, nunca sobre o estado.
    pub settlement_mode: SalesSettlementMode,
    /// Vivo, lido do `pay` a cada chamada. Nulo quando ele não respondeu
    /// ou o título não existe mais: a tela precisa distinguir "em aberto" de
    /// "não sabemos", e um `status` inventado aqui diria a primeira coisa.
    /// `unspecified` é o estado que o `pay` mandou e o `catalog` não
    /// reconheceu.
    pub status: Option<SalesReceivableStatus>,
}

/// Parcelas (títulos) da venda, na ordem das parcelas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesOrderReceivableListDto {
    /// Parcelas (títulos) da venda, na ordem das parcelas.
    pub items: Vec<SalesOrderReceivableDto>,
}

/// ── A separação do pedido ────────────────────────────────────────
/// A reserva do `stock` é por `(variante, depósito)`, então uma venda de N
/// linhas produz N reservas. A relação é 1..N pela mesma razão dos títulos, e a
/// coluna singular que existia no `Order` saiu (campo 14 reservado).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesOrderReservationDto {
    /// Quando foi registrado (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Quando a reserva expira (RFC 3339).
    pub expires_at: DateTime<Utc>,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Pedido de venda de origem.
    pub order_id: String,
    /// A LINHA reservada. É por linha que a idempotência do `stock` funciona:
    /// duas linhas da mesma venda com a mesma referência colidiriam, e a segunda
    /// receberia a reserva da primeira.
    pub order_item_id: String,
    /// Congelados na reserva: é o que foi pedido, e é o que a tela mostra mesmo
    /// com o `stock` fora do ar. Se a reserva foi confirmada, cancelada ou
    /// expirou é pergunta para o dono do saldo, nunca coluna aqui.
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Reserva no `stock`.
    pub reservation_id: String,
    /// Depósito.
    pub warehouse_id: String,
}

/// Reservas de estoque da venda, uma por (variante, depósito).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesOrderReservationListDto {
    /// Reservas de estoque da venda, uma por (variante, depósito).
    pub items: Vec<SalesOrderReservationDto>,
}

/// Nota fiscal de devolução. O estado sai `null` quando o `fiscal` não respondeu.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesOrderReturnDocumentDto {
    /// Chave de acesso de 44 dígitos da NF-e; `null` quando não há.
    pub access_key: Option<String>,
    /// Quando foi registrado (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Endereço do DANFE; `null` enquanto não autorizada.
    pub danfe_url: Option<String>,
    /// Modelo do documento fiscal (55 = NF-e, 65 = NFC-e).
    pub document_model: i32,
    /// Documento fiscal vinculado; `null` enquanto não há.
    pub fiscal_document_id: String,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Número sequencial do documento na organização.
    #[serde(with = "crate::wire::exact")]
    pub number: i64,
    /// Pedido de venda de origem.
    pub order_id: String,
    /// Devolução de origem.
    pub return_id: String,
    /// Série do documento fiscal.
    pub series: i32,
    /// Estado da nota no `fiscal`; `null` quando ele não respondeu.
    pub status: Option<SalesFiscalDocumentStatus>,
    /// Código de status da SEFAZ; `null` quando não há.
    pub status_code: Option<i32>,
    /// Motivo do status da SEFAZ; `null` quando não há.
    pub status_reason: Option<String>,
}

/// Lista completa de `SalesOrderReturnDocumentDto` (sem paginação).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesOrderReturnDocumentListDto {
    /// Os itens.
    pub items: Vec<SalesOrderReturnDocumentDto>,
}

/// Devolução (total ou parcial) de uma venda, com as linhas devolvidas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesOrderReturnDto {
    /// Quando foi registrado (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Membro que registrou a devolução; `null` quando foi o sistema.
    pub created_by_member_id: Option<String>,
    /// Valor creditado ao cliente pela devolução, em string decimal.
    #[serde(with = "crate::wire::exact")]
    pub credit_amount: Decimal,
    /// `voucher` ou `cash`; `null` = a regra da `resolution`.
    pub credit_destination: Option<SalesCreditDestination>,
    /// Chave da nota de devolução que o próprio cliente emitiu; `null` quando não há.
    pub customer_note_key: Option<String>,
    /// Orçamento aberto pela troca; `null` fora da troca.
    pub exchange_order_id: Option<String>,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Chave de idempotência enviada no registro.
    pub idempotency_key: String,
    /// Linhas do documento.
    pub lines: Vec<SalesOrderReturnLineDto>,
    /// Pedido de venda devolvido.
    pub order_id: String,
    /// Motivo informado.
    pub reason: String,
    /// Quanto foi estornado, quando é menos que o crédito; `null` = tudo.
    #[serde(default, with = "crate::wire::exact")]
    pub refund_amount: Option<Decimal>,
    /// Motivo da falha no reembolso; `null` quando não houve falha.
    pub refund_error: Option<String>,
    /// `pending|completed|not_applicable`.
    pub refund_status: SalesReturnRefundStatus,
    /// `refund|exchange|none`.
    pub resolution: SalesReturnResolution,
    /// 1, 2, 3 dentro do pedido.
    pub return_number: i32,
    /// Lote de movimentos de estoque gerado; `null` enquanto não lançado.
    pub stock_batch_id: Option<String>,
    /// Motivo da falha no `stock`; `null` quando não houve falha.
    pub stock_error: Option<String>,
    /// `pending` com erro = o vizinho recusou ou não respondeu, e repetir o
    /// registro completa. A tela mostra o erro e o botão de repetir.
    pub stock_status: SalesReturnStockStatus,
    /// Última alteração (RFC 3339).
    pub updated_at: DateTime<Utc>,
    /// Código do vale que esta devolução gerou. Vem no registro e na consulta
    /// de uma devolução; na lista é sempre `null`.
    pub voucher_code: Option<String>,
    /// Depósito que recebe a mercadoria de volta; `null` quando nada volta ao estoque.
    pub warehouse_id: Option<String>,
}

/// Linha devolvida de uma devolução.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesOrderReturnLineDto {
    /// Parte do total efetivo da venda que esta linha devolve.
    #[serde(with = "crate::wire::exact")]
    pub credit_amount: Decimal,
    /// Quanto, do que voltou, não serve para vender.
    #[serde(with = "crate::wire::exact")]
    pub damaged_quantity: Decimal,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// A baixa da peça danificada; `null` = nada a baixar ou pendente.
    pub loss_movement_id: Option<String>,
    /// Linha do pedido de venda que está sendo devolvida.
    pub order_item_id: String,
    /// Quantidade, em string decimal (nunca float).
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// `size|regret|defect|other`; `null` = não informado.
    pub reason_code: Option<SalesReturnReason>,
    /// Saída do `stock` que a linha desfaz; `null` quando a linha não saiu do estoque, e então a devolução dela não mexe em saldo.
    pub sale_movement_id: Option<String>,
}

/// Lista completa de `SalesOrderReturnDto` (sem paginação).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesOrderReturnListDto {
    /// Os itens.
    pub items: Vec<SalesOrderReturnDto>,
}

string_enum! {
    /// Estado do pedido: só documenta os valores, o fio é texto.
    pub enum SalesOrderStatus {
        Quote = "quote",
        Sale = "sale",
        Cancelled = "cancelled",
    }
}

string_enum! {
    /// Papel de quem participa da venda: só documenta os valores, o fio é texto.
    pub enum SalesParticipantRole {
        Seller = "seller",
        Executor = "executor",
    }
}

string_enum! {
    /// De onde vem o bolo do papel: só documenta os valores, o fio é texto.
    pub enum SalesPoolSource {
        Tenant = "tenant",
        Role = "role",
    }
}

/// O preço de UMA variante dentro de UMA lista. `unit_price` é **string decimal**
///  - nunca float, nunca `to_string` cru.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesPriceDto {
    /// Quando foi registrado (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Herdada da lista - repetida aqui porque preço sem moeda não é preço.
    pub currency: String,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Tabela de preço a que o preço pertence.
    pub price_list_id: String,
    /// Cadastro da variante, para a tela não ter de cruzar duas listagens.
    pub sku: String,
    /// Já vem do serviço na forma de fio: texto decimal enxuto,
    /// não a escala da coluna.
    #[serde(with = "crate::wire::exact")]
    pub unit_price: Decimal,
    /// Última alteração (RFC 3339).
    pub updated_at: Option<DateTime<Utc>>,
    /// Variante (SKU) do catálogo.
    pub variant_id: String,
    /// Nome da variante no catálogo.
    pub variant_name: String,
}

/// ─────────────────────────────────────────────────────────────────────────────
/// Preço de venda
/// ─────────────────────────────────────────────────────────────────────────────
/// Uma tabela de preço. A moeda e a vigência são DELA, não das linhas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesPriceListDto {
    /// Código curto, único no escopo.
    pub code: String,
    /// Quando foi registrado (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// ISO-4217.
    pub currency: String,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// `false` = inativado; some das listas, mas o histórico fica.
    pub is_active: bool,
    /// Lista usada quando o pedido não escolhe nenhuma. No máximo uma por escopo.
    pub is_default: bool,
    /// Nome de exibição.
    pub name: String,
    /// Vazio = lista do tenant inteiro; preenchida = lista daquela empresa.
    pub organization_id: Option<String>,
    /// Última alteração (RFC 3339).
    pub updated_at: Option<DateTime<Utc>>,
    /// Início da vigência (`YYYY-MM-DD`); `null` = sem limite daquele lado.
    pub valid_from: Option<NaiveDate>,
    /// Fim da vigência (AAAA-MM-DD); `null` quando não expira.
    pub valid_to: Option<NaiveDate>,
}

/// Página de `SalesPriceListDto`, em ordem estável, com o cursor da próxima.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesPriceListPageDto {
    /// Os itens desta página.
    pub items: Vec<SalesPriceListDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for SalesPriceListPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for SalesPriceListPageDto {
    type Item = SalesPriceListDto;
    fn into_items(self) -> Vec<SalesPriceListDto> {
        self.items
    }
}

/// Página de `SalesPriceDto`, em ordem estável, com o cursor da próxima.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesPricePageDto {
    /// Os itens desta página.
    pub items: Vec<SalesPriceDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for SalesPricePageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for SalesPricePageDto {
    type Item = SalesPriceDto;
    fn into_items(self) -> Vec<SalesPriceDto> {
        self.items
    }
}

/// Resultado de tirar uma variante da tabela de preço.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesPriceRemovedDto {
    /// `true` quando a variante estava na tabela e saiu; `false` quando já não
    /// estava.
    pub removed: bool,
}

string_enum! {
    /// Estado vivo do título da parcela: só documenta os valores, o fio
    /// é texto.
    pub enum SalesReceivableStatus {
        Unspecified = "unspecified",
        Open = "open",
        Partial = "partial",
        Paid = "paid",
        Overdue = "overdue",
        Canceled = "canceled",
        Refunded = "refunded",
    }
}

string_enum! {
    /// Reserva de estoque do pedido: só documenta os valores, o fio é texto.
    pub enum SalesReservationStatus {
        NotApplicable = "not_applicable",
        Pending = "pending",
        Reserved = "reserved",
        Failed = "failed",
        Released = "released",
    }
}

string_enum! {
    /// Por que a peça voltou: só documenta os valores, o fio é texto.
    pub enum SalesReturnReason {
        Size = "size",
        Regret = "regret",
        Defect = "defect",
        Other = "other",
    }
}

string_enum! {
    /// Efeito da devolução no dinheiro: só documenta os valores, o fio é texto.
    pub enum SalesReturnRefundStatus {
        Pending = "pending",
        Completed = "completed",
        NotApplicable = "not_applicable",
    }
}

string_enum! {
    /// Resolução da devolução: só documenta os valores, o fio é texto.
    pub enum SalesReturnResolution {
        Refund = "refund",
        Exchange = "exchange",
        None = "none",
    }
}

string_enum! {
    /// Efeito da devolução no estoque: só documenta os valores, o fio é texto.
    pub enum SalesReturnStockStatus {
        Pending = "pending",
        Posted = "posted",
        NotApplicable = "not_applicable",
    }
}

string_enum! {
    /// Base da comissão ou da meta: só documenta os valores, o fio é texto.
    pub enum SalesRevenueBasis {
        Invoiced = "invoiced",
        Received = "received",
    }
}

/// Cargo comercial.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesRoleBody {
    /// Referência ao cargo do RH, quando houver. Na alteração, em três
    /// estados: ausente mantém a que está, `null` ou vazio tira, preenchido
    /// troca (renomear o cargo não apaga o vínculo com o RH).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub hr_job_id: Nullable<String>,
    /// Nome, único no tenant (espaços repetidos viram um).
    pub name: String,
}

impl SalesRoleBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            hr_job_id: Nullable::Absent,
        }
    }

    /// Preenche `hr_job_id`.
    #[must_use]
    #[inline]
    pub fn hr_job_id(mut self, hr_job_id: impl Into<Nullable<String>>) -> Self {
        self.hr_job_id = hr_job_id.into();
        self
    }
}

/// Cargo comercial.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesRoleDto {
    /// Vendedores ativos neste cargo.
    #[serde(with = "crate::wire::exact")]
    pub active_members: i64,
    /// Criação (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Cargo do RH; `null` quando não há.
    pub hr_job_id: Option<String>,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Nome.
    pub name: String,
    /// Última alteração (RFC 3339).
    pub updated_at: DateTime<Utc>,
}

/// Página de `SalesRoleDto`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesRolePageDto {
    /// Os itens.
    pub items: Vec<SalesRoleDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for SalesRolePageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for SalesRolePageDto {
    type Item = SalesRoleDto;
    fn into_items(self) -> Vec<SalesRoleDto> {
        self.items
    }
}

string_enum! {
    /// Nível da regra de comissão ou da meta: só documenta os valores, o fio é texto.
    pub enum SalesRuleScope {
        Tenant = "tenant",
        Role = "role",
        Member = "member",
    }
}

string_enum! {
    /// Origem da baixa do título: só documenta os valores, o fio é texto.
    pub enum SalesSettlementMode {
        System = "system",
        External = "external",
        Marketplace = "marketplace",
    }
}

/// Um vale-troca.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesVoucherDto {
    /// Quanto ainda resta.
    #[serde(with = "crate::wire::exact")]
    pub balance: Decimal,
    /// O código que o cliente apresenta.
    pub code: String,
    /// Quando foi emitido (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Moeda (ISO 4217).
    pub currency: String,
    /// Já venceu?
    pub expired: bool,
    /// Último dia de uso (`AAAA-MM-DD`, Brasília); `null` = sem validade.
    pub expires_on: Option<NaiveDate>,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Valor na emissão.
    #[serde(with = "crate::wire::exact")]
    pub initial_amount: Decimal,
    /// Cliente; `null` = venda sem cliente.
    pub person_id: Option<String>,
    /// A devolução que gerou o vale.
    pub source_return_id: String,
}

/// Uma linha do extrato do vale.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesVoucherMovementDto {
    /// Quanto.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Saldo depois.
    #[serde(with = "crate::wire::exact")]
    pub balance_after: Decimal,
    /// Quando (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// `issue`, `redeem` ou `restore`.
    pub kind: SalesVoucherMovementKind,
    /// Quem fez.
    pub member_id: Option<String>,
    /// A venda em que foi usado.
    pub order_id: Option<String>,
}

string_enum! {
    /// O que mexeu no saldo: só documenta os valores, o fio é texto.
    pub enum SalesVoucherMovementKind {
        Issue = "issue",
        Redeem = "redeem",
        Restore = "restore",
    }
}

/// Página de vales.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesVoucherPageDto {
    /// Os vales, do mais novo para o mais antigo.
    pub items: Vec<SalesVoucherDto>,
    /// Cursor da próxima página; vazio = fim.
    pub next_page_token: String,
}

impl crate::Page for SalesVoucherPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for SalesVoucherPageDto {
    type Item = SalesVoucherDto;
    fn into_items(self) -> Vec<SalesVoucherDto> {
        self.items
    }
}

/// A validade escolhida pela loja.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct SalesVoucherSettingsDto {
    /// Dias de validade; `null` = sem validade.
    pub valid_days: Option<i32>,
}

/// O vale com o extrato.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalesVoucherStatementDto {
    /// Do mais novo para o mais antigo, até 200.
    pub movements: Vec<SalesVoucherMovementDto>,
    /// O vale.
    pub voucher: SalesVoucherDto,
}

/// Uma pessoa da equipe.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalespersonDto {
    /// Inativo não entra em pedido novo nem tem meta.
    pub active: bool,
    /// Criação (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Membro do `iam`.
    pub member_id: String,
    /// Cargo comercial; `null` sem cargo.
    pub role_id: Option<String>,
    /// Última alteração (RFC 3339).
    pub updated_at: DateTime<Utc>,
}

/// Página de `SalespersonDto`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SalespersonPageDto {
    /// Os itens.
    pub items: Vec<SalespersonDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for SalespersonPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for SalespersonPageDto {
    type Item = SalespersonDto;
    fn into_items(self) -> Vec<SalespersonDto> {
        self.items
    }
}

/// Regra de comissão de um papel num nível.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SetCommissionRuleBody {
    /// Só no `set`: `invoiced` (padrão) ou `received`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub basis: Nullable<SalesRevenueBasis>,
    /// Só no `set` de tenant ou cargo: `split` (padrão, o bolo divide entre
    /// os participantes do papel) ou `each` (cada um ganha o percentual).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub distribution: Nullable<SalesCommissionDistribution>,
    /// Só no `set`: `all` (padrão), `services` ou `products`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub line_scope: Nullable<SalesCommissionLineScope>,
    /// Em `member`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub member_id: Nullable<String>,
    /// `set` (padrão) define o percentual; `add` soma pontos e `percent`
    /// multiplica o nível de cima.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub mode: Nullable<SalesAdjustMode>,
    /// `seller` (quem vendeu) ou `executor` (quem executou o serviço).
    pub participant_role: SalesParticipantRole,
    /// Só no `set`: `statement` (padrão, extrato) ou `on_payment` (split no
    /// pagamento, exige `received`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub payout: Nullable<SalesCommissionPayout>,
    /// Percentual de 0 a 100 no `set`, ou o ajuste; até 4 casas, string decimal.
    #[serde(with = "crate::wire::exact")]
    pub percentage: Decimal,
    /// Em `role`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub role_id: Nullable<String>,
    /// `tenant` (padrão), `role` (cargo) ou `member` (pessoa).
    pub scope: SalesRuleScope,
}

impl SetCommissionRuleBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        participant_role: SalesParticipantRole,
        percentage: Decimal,
        scope: SalesRuleScope,
    ) -> Self {
        Self {
            participant_role,
            percentage,
            scope,
            basis: Nullable::Absent,
            distribution: Nullable::Absent,
            line_scope: Nullable::Absent,
            member_id: Nullable::Absent,
            mode: Nullable::Absent,
            payout: Nullable::Absent,
            role_id: Nullable::Absent,
        }
    }

    /// Preenche `basis`.
    #[must_use]
    #[inline]
    pub fn basis(mut self, basis: impl Into<Nullable<SalesRevenueBasis>>) -> Self {
        self.basis = basis.into();
        self
    }

    /// Preenche `distribution`.
    #[must_use]
    #[inline]
    pub fn distribution(
        mut self,
        distribution: impl Into<Nullable<SalesCommissionDistribution>>,
    ) -> Self {
        self.distribution = distribution.into();
        self
    }

    /// Preenche `line_scope`.
    #[must_use]
    #[inline]
    pub fn line_scope(mut self, line_scope: impl Into<Nullable<SalesCommissionLineScope>>) -> Self {
        self.line_scope = line_scope.into();
        self
    }

    /// Preenche `member_id`.
    #[must_use]
    #[inline]
    pub fn member_id(mut self, member_id: impl Into<Nullable<String>>) -> Self {
        self.member_id = member_id.into();
        self
    }

    /// Preenche `mode`.
    #[must_use]
    #[inline]
    pub fn mode(mut self, mode: impl Into<Nullable<SalesAdjustMode>>) -> Self {
        self.mode = mode.into();
        self
    }

    /// Preenche `payout`.
    #[must_use]
    #[inline]
    pub fn payout(mut self, payout: impl Into<Nullable<SalesCommissionPayout>>) -> Self {
        self.payout = payout.into();
        self
    }

    /// Preenche `role_id`.
    #[must_use]
    #[inline]
    pub fn role_id(mut self, role_id: impl Into<Nullable<String>>) -> Self {
        self.role_id = role_id.into();
        self
    }
}

/// Os participantes de um papel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SetParticipantsBody {
    /// Membros, sem repetição, no máximo 20. Vazio tira todos.
    pub member_ids: Vec<String>,
}

impl SetParticipantsBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(member_ids: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            member_ids: member_ids.into_iter().map(Into::into).collect(),
        }
    }
}

/// Preço de uma variante numa tabela.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SetPriceBody {
    /// Valor unitário como **string decimal**. Zero é preço
    /// legítimo (brinde); negativo é recusado. Pode ter mais casas que a moeda:
    /// preço unitário é taxa, não quantia.
    #[serde(with = "crate::wire::exact")]
    pub unit_price: Decimal,
}

impl SetPriceBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(unit_price: Decimal) -> Self {
        Self { unit_price }
    }
}

/// Pendencia da conciliacao da loja.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StoreDiscrepancyDto {
    /// `daily_divergent` | `operator_not_permitted` | `operator_version_unknown`.
    pub code: String,
    /// Abertura (RFC 3339).
    pub created_at: String,
    /// Versao do feed que a loja tinha (so na permissao).
    pub feed_version: Option<String>,
    /// O que o hub recebeu (so no dia).
    pub hub: Option<DiscrepancyTotalsDto>,
    /// Id (cursor).
    pub id: String,
    /// `daily_totals` | `operator_permission`.
    pub kind: StoreDiscrepancyKind,
    /// Operador (so na permissao).
    pub operator_member_id: Option<String>,
    /// Dia (`AAAA-MM-DD`) ou id do item do lote.
    pub reference: String,
    /// Servidor da loja.
    pub server_id: String,
    /// `open` | `resolved`.
    pub status: StoreDiscrepancyStatus,
    /// O que a loja disse (so no dia).
    pub store: Option<DiscrepancyTotalsDto>,
    /// Ultima mudanca (RFC 3339).
    pub updated_at: String,
}

string_enum! {
    /// O que a conciliação da loja achou: só documenta os valores, o fio é texto.
    pub enum StoreDiscrepancyKind {
        DailyTotals = "daily_totals",
        OperatorPermission = "operator_permission",
    }
}

/// Pagina das pendencias.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StoreDiscrepancyPageDto {
    /// Linhas da pagina.
    pub items: Vec<StoreDiscrepancyDto>,
    /// Cursor da proxima pagina; vazio = fim.
    pub next_page_token: String,
}

impl crate::Page for StoreDiscrepancyPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for StoreDiscrepancyPageDto {
    type Item = StoreDiscrepancyDto;
    fn into_items(self) -> Vec<StoreDiscrepancyDto> {
        self.items
    }
}

string_enum! {
    /// Situação da pendência da loja: só documenta os valores, o fio é texto.
    pub enum StoreDiscrepancyStatus {
        Open = "open",
        Resolved = "resolved",
    }
}

/// Alteração do terminal: campo ausente não mexe; `""` limpa o opcional.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct UpdateCashTerminalBody {
    /// Tira a série do terminal.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub clear_fiscal_series: Nullable<bool>,
    /// Série da NFC-e do terminal.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub fiscal_series: Nullable<i32>,
    /// Desligar com turno aberto dá 412 `cash_session_closed`: feche antes.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub is_active: Nullable<bool>,
    /// `""` tira o teto.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub max_discount_percent: Nullable<Decimal>,
    /// `""` tira o multiplicador de quantidade.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub max_item_quantity: Nullable<Decimal>,
    /// Nome que aparece na tela.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub name: Nullable<String>,
    /// `""` volta ao Principal.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub warehouse_id: Nullable<String>,
    /// `""` tira o limite.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub withdrawal_limit: Nullable<Decimal>,
}

impl UpdateCashTerminalBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            clear_fiscal_series: Nullable::Absent,
            fiscal_series: Nullable::Absent,
            is_active: Nullable::Absent,
            max_discount_percent: Nullable::Absent,
            max_item_quantity: Nullable::Absent,
            name: Nullable::Absent,
            warehouse_id: Nullable::Absent,
            withdrawal_limit: Nullable::Absent,
        }
    }

    /// Preenche `clear_fiscal_series`.
    #[must_use]
    #[inline]
    pub fn clear_fiscal_series(mut self, clear_fiscal_series: impl Into<Nullable<bool>>) -> Self {
        self.clear_fiscal_series = clear_fiscal_series.into();
        self
    }

    /// Preenche `fiscal_series`.
    #[must_use]
    #[inline]
    pub fn fiscal_series(mut self, fiscal_series: impl Into<Nullable<i32>>) -> Self {
        self.fiscal_series = fiscal_series.into();
        self
    }

    /// Preenche `is_active`.
    #[must_use]
    #[inline]
    pub fn is_active(mut self, is_active: impl Into<Nullable<bool>>) -> Self {
        self.is_active = is_active.into();
        self
    }

    /// Preenche `max_discount_percent`.
    #[must_use]
    #[inline]
    pub fn max_discount_percent(
        mut self,
        max_discount_percent: impl Into<Nullable<Decimal>>,
    ) -> Self {
        self.max_discount_percent = max_discount_percent.into();
        self
    }

    /// Preenche `max_item_quantity`.
    #[must_use]
    #[inline]
    pub fn max_item_quantity(mut self, max_item_quantity: impl Into<Nullable<Decimal>>) -> Self {
        self.max_item_quantity = max_item_quantity.into();
        self
    }

    /// Preenche `name`.
    #[must_use]
    #[inline]
    pub fn name(mut self, name: impl Into<Nullable<String>>) -> Self {
        self.name = name.into();
        self
    }

    /// Preenche `warehouse_id`.
    #[must_use]
    #[inline]
    pub fn warehouse_id(mut self, warehouse_id: impl Into<Nullable<String>>) -> Self {
        self.warehouse_id = warehouse_id.into();
        self
    }

    /// Preenche `withdrawal_limit`.
    #[must_use]
    #[inline]
    pub fn withdrawal_limit(mut self, withdrawal_limit: impl Into<Nullable<Decimal>>) -> Self {
        self.withdrawal_limit = withdrawal_limit.into();
        self
    }
}

/// Alteração de campanha.
///
/// ⚠️ **Não há `discount_type`, `percent_off`, `amount_off` nem `stacking`**: o
/// que a campanha vale é imutável. Estender a validade e apertar um teto são
/// ajustes da mesma campanha; mudar o valor é outra campanha com o mesmo código,
/// e reescrevê-lo aqui mudaria o desconto de quem já recebeu o código.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct UpdateCouponBody {
    /// Descrição.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
    /// Teto de valor por documento do cliente.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub max_amount_per_document: Nullable<Decimal>,
    /// Teto global.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub max_redemptions: Nullable<i64>,
    /// Teto de resgates por documento do cliente.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub max_redemptions_per_document: Nullable<i32>,
    /// Piso do documento.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub min_order_amount: Nullable<Decimal>,
    /// Rótulo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub name: Nullable<String>,
    /// Presente = **substitui** a lista inteira de alvos. Ausente = não toca.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub targets: Nullable<Vec<CouponTargetBody>>,
    /// Teto de unidades cobertas.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub unit_limit: Nullable<Decimal>,
    /// Início da vigência (RFC 3339).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub valid_from: Nullable<DateTime<Utc>>,
    /// Fim da vigência (RFC 3339).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub valid_to: Nullable<DateTime<Utc>>,
}

impl UpdateCouponBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            description: Nullable::Absent,
            max_amount_per_document: Nullable::Absent,
            max_redemptions: Nullable::Absent,
            max_redemptions_per_document: Nullable::Absent,
            min_order_amount: Nullable::Absent,
            name: Nullable::Absent,
            targets: Nullable::Absent,
            unit_limit: Nullable::Absent,
            valid_from: Nullable::Absent,
            valid_to: Nullable::Absent,
        }
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<Nullable<String>>) -> Self {
        self.description = description.into();
        self
    }

    /// Preenche `max_amount_per_document`.
    #[must_use]
    #[inline]
    pub fn max_amount_per_document(
        mut self,
        max_amount_per_document: impl Into<Nullable<Decimal>>,
    ) -> Self {
        self.max_amount_per_document = max_amount_per_document.into();
        self
    }

    /// Preenche `max_redemptions`.
    #[must_use]
    #[inline]
    pub fn max_redemptions(mut self, max_redemptions: impl Into<Nullable<i64>>) -> Self {
        self.max_redemptions = max_redemptions.into();
        self
    }

    /// Preenche `max_redemptions_per_document`.
    #[must_use]
    #[inline]
    pub fn max_redemptions_per_document(
        mut self,
        max_redemptions_per_document: impl Into<Nullable<i32>>,
    ) -> Self {
        self.max_redemptions_per_document = max_redemptions_per_document.into();
        self
    }

    /// Preenche `min_order_amount`.
    #[must_use]
    #[inline]
    pub fn min_order_amount(mut self, min_order_amount: impl Into<Nullable<Decimal>>) -> Self {
        self.min_order_amount = min_order_amount.into();
        self
    }

    /// Preenche `name`.
    #[must_use]
    #[inline]
    pub fn name(mut self, name: impl Into<Nullable<String>>) -> Self {
        self.name = name.into();
        self
    }

    /// Preenche `targets`.
    #[must_use]
    #[inline]
    pub fn targets(mut self, targets: impl Into<Nullable<Vec<CouponTargetBody>>>) -> Self {
        self.targets = targets.into();
        self
    }

    /// Preenche `unit_limit`.
    #[must_use]
    #[inline]
    pub fn unit_limit(mut self, unit_limit: impl Into<Nullable<Decimal>>) -> Self {
        self.unit_limit = unit_limit.into();
        self
    }

    /// Preenche `valid_from`.
    #[must_use]
    #[inline]
    pub fn valid_from(mut self, valid_from: impl Into<Nullable<DateTime<Utc>>>) -> Self {
        self.valid_from = valid_from.into();
        self
    }

    /// Preenche `valid_to`.
    #[must_use]
    #[inline]
    pub fn valid_to(mut self, valid_to: impl Into<Nullable<DateTime<Utc>>>) -> Self {
        self.valid_to = valid_to.into();
        self
    }
}

/// Alteração do **cabeçalho**. Não toca linhas: para isso existem as rotas de
/// `items`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct UpdateOrderBody {
    /// Cliente, em três estados como o vendedor: ausente
    /// mantém, `null` ou vazio tira, preenchido troca.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub customer_person_id: Nullable<String>,
    /// Observações, em três estados.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub notes: Nullable<String>,
    /// Vendedor, em três estados: ausente mantém, `null` ou
    /// vazio tira, preenchido troca. É o que deixa atribuir o vendedor de uma
    /// venda já fechada sem reenviar o cabeçalho.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub salesperson_member_id: Nullable<String>,
    /// Validade da proposta (`YYYY-MM-DD`), em três estados.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub valid_until: Nullable<NaiveDate>,
}

impl UpdateOrderBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            customer_person_id: Nullable::Absent,
            notes: Nullable::Absent,
            salesperson_member_id: Nullable::Absent,
            valid_until: Nullable::Absent,
        }
    }

    /// Preenche `customer_person_id`.
    #[must_use]
    #[inline]
    pub fn customer_person_id(mut self, customer_person_id: impl Into<Nullable<String>>) -> Self {
        self.customer_person_id = customer_person_id.into();
        self
    }

    /// Preenche `notes`.
    #[must_use]
    #[inline]
    pub fn notes(mut self, notes: impl Into<Nullable<String>>) -> Self {
        self.notes = notes.into();
        self
    }

    /// Preenche `salesperson_member_id`.
    #[must_use]
    #[inline]
    pub fn salesperson_member_id(
        mut self,
        salesperson_member_id: impl Into<Nullable<String>>,
    ) -> Self {
        self.salesperson_member_id = salesperson_member_id.into();
        self
    }

    /// Preenche `valid_until`.
    #[must_use]
    #[inline]
    pub fn valid_until(mut self, valid_until: impl Into<Nullable<NaiveDate>>) -> Self {
        self.valid_until = valid_until.into();
        self
    }
}

/// Alteração de uma linha.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UpdateOrderItemBody {
    /// Nova descrição.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
    /// Novo desconto da linha.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub discount_amount: Nullable<Decimal>,
    /// Nova quantidade, como string decimal.
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Ausente = **mantém o preço congelado**. Repreçar é ato explícito: mudar
    /// a quantidade não pode arrastar a tabela de hoje para dentro de um
    /// orçamento que o cliente recebeu semana passada.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub unit_price: Nullable<Decimal>,
}

impl UpdateOrderItemBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(quantity: Decimal) -> Self {
        Self {
            quantity,
            description: Nullable::Absent,
            discount_amount: Nullable::Absent,
            unit_price: Nullable::Absent,
        }
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<Nullable<String>>) -> Self {
        self.description = description.into();
        self
    }

    /// Preenche `discount_amount`.
    #[must_use]
    #[inline]
    pub fn discount_amount(mut self, discount_amount: impl Into<Nullable<Decimal>>) -> Self {
        self.discount_amount = discount_amount.into();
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

/// Alteração de uma tabela de preço. **Sem `code` e sem `currency`**: os dois
/// são identidade da tabela, e mudá-los reescreveria o significado dos preços
/// já congelados nos documentos que a citam.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UpdatePriceListBody {
    /// `false` aposenta a tabela: ela para de precificar documento novo e
    /// continua legível em tudo que já a citou. Obrigatório pelo mesmo motivo
    /// do `is_default`.
    pub is_active: bool,
    /// Passa a ser a tabela padrão do escopo. Obrigatório: a troca grava o
    /// registro inteiro, e um padrão omitido desmarcaria a tabela calado.
    pub is_default: bool,
    /// Rótulo.
    pub name: String,
    /// Início da vigência (`YYYY-MM-DD`). Ausente ou `null` limpa: a tabela
    /// vale desde sempre.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub valid_from: Nullable<NaiveDate>,
    /// Fim da vigência (`YYYY-MM-DD`). Ausente ou `null` limpa: a tabela não
    /// expira.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub valid_to: Nullable<NaiveDate>,
}

impl UpdatePriceListBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(is_active: bool, is_default: bool, name: impl Into<String>) -> Self {
        Self {
            is_active,
            is_default,
            name: name.into(),
            valid_from: Nullable::Absent,
            valid_to: Nullable::Absent,
        }
    }

    /// Preenche `valid_from`.
    #[must_use]
    #[inline]
    pub fn valid_from(mut self, valid_from: impl Into<Nullable<NaiveDate>>) -> Self {
        self.valid_from = valid_from.into();
        self
    }

    /// Preenche `valid_to`.
    #[must_use]
    #[inline]
    pub fn valid_to(mut self, valid_to: impl Into<Nullable<NaiveDate>>) -> Self {
        self.valid_to = valid_to.into();
        self
    }
}

/// Mudança numa pessoa da equipe.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct UpdateSalespersonBody {
    /// Ausente = não muda.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub active: Nullable<bool>,
    /// Ausente = não muda; `""` = tira o cargo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub role_id: Nullable<String>,
}

impl UpdateSalespersonBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            active: Nullable::Absent,
            role_id: Nullable::Absent,
        }
    }

    /// Preenche `active`.
    #[must_use]
    #[inline]
    pub fn active(mut self, active: impl Into<Nullable<bool>>) -> Self {
        self.active = active.into();
        self
    }

    /// Preenche `role_id`.
    #[must_use]
    #[inline]
    pub fn role_id(mut self, role_id: impl Into<Nullable<String>>) -> Self {
        self.role_id = role_id.into();
        self
    }
}

/// A validade dos próximos vales.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct UpdateVoucherSettingsBody {
    /// Dias de validade, de 1 a 3650. `null` ou ausente = sem validade.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub valid_days: Nullable<i32>,
}

impl UpdateVoucherSettingsBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            valid_days: Nullable::Absent,
        }
    }

    /// Preenche `valid_days`.
    #[must_use]
    #[inline]
    pub fn valid_days(mut self, valid_days: impl Into<Nullable<i32>>) -> Self {
        self.valid_days = valid_days.into();
        self
    }
}
