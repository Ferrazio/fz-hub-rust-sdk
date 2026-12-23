//! Tipos do módulo `stock`.
// Gerado por scripts/generate.ts. Não edite.

use crate::types::{Nullable, string_enum};
use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Corpo de `POST /v1/stock/receipts/{id}/accept-divergence`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AcceptReceiptDivergenceBody {
    /// Obrigatório: fica gravado no recebimento (até 500 caracteres).
    pub reason: String,
}

impl AcceptReceiptDivergenceBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(reason: impl Into<String>) -> Self {
        Self {
            reason: reason.into(),
        }
    }
}

/// Corpo de `POST /v1/stock/remittances/{id}/document`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AttachRemittanceDocumentBody {
    /// Id do documento no `fiscal`. Conferido lá antes de fechar a
    /// pendência: um número qualquer esvaziaria a fila citando uma nota que não
    /// existe.
    pub fiscal_document_id: String,
}

impl AttachRemittanceDocumentBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(fiscal_document_id: impl Into<String>) -> Self {
        Self {
            fiscal_document_id: fiscal_document_id.into(),
        }
    }
}

/// Corpo de `POST /v1/stock/quotations/{id}/award`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct AwardQuotationBody {
    /// Linha ausente fica com a sugerida (menor preço válido).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub choices: Option<Vec<QuotationAwardChoiceBody>>,
}

impl AwardQuotationBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self { choices: None }
    }

    /// Preenche `choices`.
    #[must_use]
    #[inline]
    pub fn choices(
        mut self,
        choices: impl IntoIterator<Item = impl Into<QuotationAwardChoiceBody>>,
    ) -> Self {
        self.choices = Some(choices.into_iter().map(Into::into).collect());
        self
    }
}

/// O rótulo de um nível: `1 → "Rua"`, `2 → "Prateleira"`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BinLevelBody {
    /// Profundidade na árvore, a partir de `1`.
    pub depth: i32,
    /// Como a empresa chama esse nível.
    pub label: String,
}

impl BinLevelBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(depth: i32, label: impl Into<String>) -> Self {
        Self {
            depth,
            label: label.into(),
        }
    }
}

/// Corpo do cancelamento de um recebimento ainda não postado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct CancelBody {
    /// Motivo do cancelamento, que é o que explica depois a nota sem entrada.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub reason: Nullable<String>,
}

impl CancelBody {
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

/// Corpo de `POST /v1/stock/purchase-orders/{id}/cancel`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CancelPurchaseOrderBody {
    /// Obrigatório (até 500 caracteres).
    pub reason: String,
}

impl CancelPurchaseOrderBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(reason: impl Into<String>) -> Self {
        Self {
            reason: reason.into(),
        }
    }
}

/// Corpo dos cancelamentos de requisição e de cotação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CancelSourcingBody {
    /// Obrigatório (até 500 caracteres).
    pub reason: String,
}

impl CancelSourcingBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(reason: impl Into<String>) -> Self {
        Self {
            reason: reason.into(),
        }
    }
}

/// Corpo de `POST /v1/stock/supplier-returns/{id}/cancel`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CancelSupplierReturnBody {
    /// Obrigatório: cancelamento sem motivo é cancelamento que ninguém sabe
    /// explicar (até 500 caracteres).
    pub reason: String,
}

impl CancelSupplierReturnBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(reason: impl Into<String>) -> Self {
        Self {
            reason: reason.into(),
        }
    }
}

/// Corpo de `POST /v1/stock/transfer-orders/{id}/cancel`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CancelTransferOrderBody {
    /// Obrigatório (até 500 caracteres).
    pub reason: String,
}

impl CancelTransferOrderBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(reason: impl Into<String>) -> Self {
        Self {
            reason: reason.into(),
        }
    }
}

/// Corpo do cálculo de uma nova fotografia da curva ABC.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct ComputeAbcBody {
    /// `consumed_value` (padrão), `quantity` ou `margin` (recusado hoje).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub criterion: Nullable<StockAbcCriterion>,
    /// Corte da classe A. Ausente: 0,80.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub cut_a: Nullable<Decimal>,
    /// Corte da classe B. Ausente: 0,95.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub cut_b: Nullable<Decimal>,
    /// Depósito, ou ausente para a organização inteira.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub warehouse_id: Nullable<String>,
    /// `YYYY-MM-DD`. Ausente: hoje.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub window_end: Nullable<NaiveDate>,
    /// `YYYY-MM-DD`. Ausente: 90 dias antes do fim.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub window_start: Nullable<NaiveDate>,
}

impl ComputeAbcBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            criterion: Nullable::Absent,
            cut_a: Nullable::Absent,
            cut_b: Nullable::Absent,
            warehouse_id: Nullable::Absent,
            window_end: Nullable::Absent,
            window_start: Nullable::Absent,
        }
    }

    /// Preenche `criterion`.
    #[must_use]
    #[inline]
    pub fn criterion(mut self, criterion: impl Into<Nullable<StockAbcCriterion>>) -> Self {
        self.criterion = criterion.into();
        self
    }

    /// Preenche `cut_a`.
    #[must_use]
    #[inline]
    pub fn cut_a(mut self, cut_a: impl Into<Nullable<Decimal>>) -> Self {
        self.cut_a = cut_a.into();
        self
    }

    /// Preenche `cut_b`.
    #[must_use]
    #[inline]
    pub fn cut_b(mut self, cut_b: impl Into<Nullable<Decimal>>) -> Self {
        self.cut_b = cut_b.into();
        self
    }

    /// Preenche `warehouse_id`.
    #[must_use]
    #[inline]
    pub fn warehouse_id(mut self, warehouse_id: impl Into<Nullable<String>>) -> Self {
        self.warehouse_id = warehouse_id.into();
        self
    }

    /// Preenche `window_end`.
    #[must_use]
    #[inline]
    pub fn window_end(mut self, window_end: impl Into<Nullable<NaiveDate>>) -> Self {
        self.window_end = window_end.into();
        self
    }

    /// Preenche `window_start`.
    #[must_use]
    #[inline]
    pub fn window_start(mut self, window_start: impl Into<Nullable<NaiveDate>>) -> Self {
        self.window_start = window_start.into();
        self
    }
}

/// Corpo da confirmação de reserva: é aqui que a quantidade separada vira saída de
/// fato e o saldo se move.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct ConfirmReservationBody {
    /// Chave de idempotência da confirmação: repetir não dá baixa duas vezes.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub idempotency_key: Nullable<String>,
    /// Ausente = confirma a reserva inteira.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub partial_quantity: Nullable<Decimal>,
    /// Números de série das peças entregues, exigidos em produto que rastreia série.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub serials: Option<Vec<String>>,
    /// Unidade da quantidade parcial. Ausente, a unidade base.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub uom_id: Nullable<String>,
}

impl ConfirmReservationBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            idempotency_key: Nullable::Absent,
            partial_quantity: Nullable::Absent,
            serials: None,
            uom_id: Nullable::Absent,
        }
    }

    /// Preenche `idempotency_key`.
    #[must_use]
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<Nullable<String>>) -> Self {
        self.idempotency_key = idempotency_key.into();
        self
    }

    /// Preenche `partial_quantity`.
    #[must_use]
    #[inline]
    pub fn partial_quantity(mut self, partial_quantity: impl Into<Nullable<Decimal>>) -> Self {
        self.partial_quantity = partial_quantity.into();
        self
    }

    /// Preenche `serials`.
    #[must_use]
    #[inline]
    pub fn serials(mut self, serials: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.serials = Some(serials.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `uom_id`.
    #[must_use]
    #[inline]
    pub fn uom_id(mut self, uom_id: impl Into<Nullable<String>>) -> Self {
        self.uom_id = uom_id.into();
        self
    }
}

/// Valor de uma linha do recebimento no rateio manual do documento posterior.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CostAdjustmentLineBody {
    /// Valor positivo da linha.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Linha do recebimento.
    pub receipt_item_id: String,
}

impl CostAdjustmentLineBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(amount: Decimal, receipt_item_id: impl Into<String>) -> Self {
        Self {
            amount,
            receipt_item_id: receipt_item_id.into(),
        }
    }
}

/// Uma linha de contagem: o que foi encontrado na prateleira para um item do
/// inventário.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CountLineBody {
    /// Quantidade encontrada na contagem física, string decimal.
    #[serde(with = "crate::wire::exact")]
    pub counted_quantity: Decimal,
    /// Item do inventário a que esta contagem se refere.
    pub item_id: String,
    /// Por que a prateleira não bateu ("caixa molhada", "sem etiqueta").
    ///
    /// Ausente numa recontagem **preserva** a observação anterior: a segunda
    /// passada costuma corrigir só o número, e apagar a causa junto deixaria o
    /// ajuste sem explicação nenhuma.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub note: Nullable<String>,
    /// Unidade em que se contou. Ausente, a unidade base.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub uom_id: Nullable<String>,
}

impl CountLineBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(counted_quantity: Decimal, item_id: impl Into<String>) -> Self {
        Self {
            counted_quantity,
            item_id: item_id.into(),
            note: Nullable::Absent,
            uom_id: Nullable::Absent,
        }
    }

    /// Preenche `note`.
    #[must_use]
    #[inline]
    pub fn note(mut self, note: impl Into<Nullable<String>>) -> Self {
        self.note = note.into();
        self
    }

    /// Preenche `uom_id`.
    #[must_use]
    #[inline]
    pub fn uom_id(mut self, uom_id: impl Into<Nullable<String>>) -> Self {
        self.uom_id = uom_id.into();
        self
    }
}

/// Corpo de criação de posição.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateBinBody {
    /// O que a posição FAZ (`storage`, `picking`, `bulk`, `receiving`,
    /// `shipping`, `quarantine`, `damaged`, `production`, `transit`). Ausente é
    /// `storage`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub bin_type: Nullable<StockBinType>,
    /// O segmento **deste** nível (`A`, `01`, `B`), nunca o caminho inteiro.
    /// ⚠️ Não pode conter `/`: o caminho é derivado, e um código com separador
    /// criaria um nível que a árvore não conhece.
    pub code: String,
    /// Teto de unidades. ⚠️ Peso e volume dependem de dado que o `catalog`
    /// ainda não guarda, e um teto que nunca pode ser preenchido é
    /// pior que teto nenhum.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub max_units: Nullable<Decimal>,
    /// Rótulo legível, opcional.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub name: Nullable<String>,
    /// O nível acima. Ausente cria no topo da árvore.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub parent_id: Nullable<String>,
    /// Ordem de percurso da separação. Ausente é sem preferência, e a posição
    /// entra depois de todas as que têm ordem.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub pick_sequence: Nullable<i32>,
    /// A posição comporta um lote só.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub single_lot: Option<bool>,
    /// A posição comporta uma variante só.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub single_variant: Option<bool>,
    /// Depósito da posição. A posição pertence ao depósito, e o depósito à
    /// organização.
    pub warehouse_id: String,
}

impl CreateBinBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(code: impl Into<String>, warehouse_id: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            warehouse_id: warehouse_id.into(),
            bin_type: Nullable::Absent,
            max_units: Nullable::Absent,
            name: Nullable::Absent,
            parent_id: Nullable::Absent,
            pick_sequence: Nullable::Absent,
            single_lot: None,
            single_variant: None,
        }
    }

    /// Preenche `bin_type`.
    #[must_use]
    #[inline]
    pub fn bin_type(mut self, bin_type: impl Into<Nullable<StockBinType>>) -> Self {
        self.bin_type = bin_type.into();
        self
    }

    /// Preenche `max_units`.
    #[must_use]
    #[inline]
    pub fn max_units(mut self, max_units: impl Into<Nullable<Decimal>>) -> Self {
        self.max_units = max_units.into();
        self
    }

    /// Preenche `name`.
    #[must_use]
    #[inline]
    pub fn name(mut self, name: impl Into<Nullable<String>>) -> Self {
        self.name = name.into();
        self
    }

    /// Preenche `parent_id`.
    #[must_use]
    #[inline]
    pub fn parent_id(mut self, parent_id: impl Into<Nullable<String>>) -> Self {
        self.parent_id = parent_id.into();
        self
    }

    /// Preenche `pick_sequence`.
    #[must_use]
    #[inline]
    pub fn pick_sequence(mut self, pick_sequence: impl Into<Nullable<i32>>) -> Self {
        self.pick_sequence = pick_sequence.into();
        self
    }

    /// Preenche `single_lot`.
    #[must_use]
    #[inline]
    pub fn single_lot(mut self, single_lot: bool) -> Self {
        self.single_lot = Some(single_lot);
        self
    }

    /// Preenche `single_variant`.
    #[must_use]
    #[inline]
    pub fn single_variant(mut self, single_variant: bool) -> Self {
        self.single_variant = Some(single_variant);
        self
    }
}

/// Corpo de `POST /v1/stock/purchase-orders`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreatePurchaseOrderBody {
    /// Centro de custo do financeiro: é por ele que a alçada é resolvida.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cost_center_id: Nullable<String>,
    /// Ausente = BRL.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub currency: Nullable<String>,
    /// Previsão de entrega, `YYYY-MM-DD`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub expected_date: Nullable<NaiveDate>,
    /// Chave de idempotência. Repetir devolve o pedido já criado.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub idempotency_key: Nullable<String>,
    /// As linhas (até 200), uma por variante.
    pub lines: Vec<PurchaseOrderLineBody>,
    /// Observação livre.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub note: Nullable<String>,
    /// Dias depois da efetivação do recebimento, um por parcela (até 12).
    /// Ausente ou vazio = à vista.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payment_term_days: Option<Vec<i32>>,
    /// Fornecedor (pessoa do IAM).
    pub supplier_person_id: String,
    /// Depósito de entrega. A organização do pedido é a dele.
    pub warehouse_id: String,
}

impl CreatePurchaseOrderBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        lines: impl IntoIterator<Item = impl Into<PurchaseOrderLineBody>>,
        supplier_person_id: impl Into<String>,
        warehouse_id: impl Into<String>,
    ) -> Self {
        Self {
            lines: lines.into_iter().map(Into::into).collect(),
            supplier_person_id: supplier_person_id.into(),
            warehouse_id: warehouse_id.into(),
            cost_center_id: Nullable::Absent,
            currency: Nullable::Absent,
            expected_date: Nullable::Absent,
            idempotency_key: Nullable::Absent,
            note: Nullable::Absent,
            payment_term_days: None,
        }
    }

    /// Preenche `cost_center_id`.
    #[must_use]
    #[inline]
    pub fn cost_center_id(mut self, cost_center_id: impl Into<Nullable<String>>) -> Self {
        self.cost_center_id = cost_center_id.into();
        self
    }

    /// Preenche `currency`.
    #[must_use]
    #[inline]
    pub fn currency(mut self, currency: impl Into<Nullable<String>>) -> Self {
        self.currency = currency.into();
        self
    }

    /// Preenche `expected_date`.
    #[must_use]
    #[inline]
    pub fn expected_date(mut self, expected_date: impl Into<Nullable<NaiveDate>>) -> Self {
        self.expected_date = expected_date.into();
        self
    }

    /// Preenche `idempotency_key`.
    #[must_use]
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<Nullable<String>>) -> Self {
        self.idempotency_key = idempotency_key.into();
        self
    }

    /// Preenche `note`.
    #[must_use]
    #[inline]
    pub fn note(mut self, note: impl Into<Nullable<String>>) -> Self {
        self.note = note.into();
        self
    }

    /// Preenche `payment_term_days`.
    #[must_use]
    #[inline]
    pub fn payment_term_days(
        mut self,
        payment_term_days: impl IntoIterator<Item = impl Into<i32>>,
    ) -> Self {
        self.payment_term_days = Some(payment_term_days.into_iter().map(Into::into).collect());
        self
    }
}

/// Corpo de `POST /v1/stock/purchase-requests`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreatePurchaseRequestBody {
    /// Chave de idempotência. Repetir devolve a requisição já criada.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub idempotency_key: Nullable<String>,
    /// As linhas (até 200), uma por variante.
    pub lines: Vec<SourcingLineBody>,
    /// Para quando, `YYYY-MM-DD`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub needed_by: Nullable<String>,
    /// `manual` (padrão) | `replenishment` | `mrp`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub origin: Nullable<StockPurchaseRequestOrigin>,
    /// Por que comprar (até 500 caracteres).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub reason: Nullable<String>,
    /// Depósito de destino. A organização da requisição é a dele.
    pub warehouse_id: String,
}

impl CreatePurchaseRequestBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        lines: impl IntoIterator<Item = impl Into<SourcingLineBody>>,
        warehouse_id: impl Into<String>,
    ) -> Self {
        Self {
            lines: lines.into_iter().map(Into::into).collect(),
            warehouse_id: warehouse_id.into(),
            idempotency_key: Nullable::Absent,
            needed_by: Nullable::Absent,
            origin: Nullable::Absent,
            reason: Nullable::Absent,
        }
    }

    /// Preenche `idempotency_key`.
    #[must_use]
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<Nullable<String>>) -> Self {
        self.idempotency_key = idempotency_key.into();
        self
    }

    /// Preenche `needed_by`.
    #[must_use]
    #[inline]
    pub fn needed_by(mut self, needed_by: impl Into<Nullable<String>>) -> Self {
        self.needed_by = needed_by.into();
        self
    }

    /// Preenche `origin`.
    #[must_use]
    #[inline]
    pub fn origin(mut self, origin: impl Into<Nullable<StockPurchaseRequestOrigin>>) -> Self {
        self.origin = origin.into();
        self
    }

    /// Preenche `reason`.
    #[must_use]
    #[inline]
    pub fn reason(mut self, reason: impl Into<Nullable<String>>) -> Self {
        self.reason = reason.into();
        self
    }
}

/// Corpo de `POST /v1/stock/quotations`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateQuotationBody {
    /// Chave de idempotência.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub idempotency_key: Nullable<String>,
    /// Linhas avulsas, somadas às das requisições.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lines: Option<Vec<SourcingLineBody>>,
    /// Observação livre (até 500 caracteres).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub note: Nullable<String>,
    /// Requisições abertas do mesmo depósito. As linhas delas somam por
    /// variante.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_ids: Option<Vec<String>>,
    /// Depósito de entrega.
    pub warehouse_id: String,
}

impl CreateQuotationBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(warehouse_id: impl Into<String>) -> Self {
        Self {
            warehouse_id: warehouse_id.into(),
            idempotency_key: Nullable::Absent,
            lines: None,
            note: Nullable::Absent,
            request_ids: None,
        }
    }

    /// Preenche `idempotency_key`.
    #[must_use]
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<Nullable<String>>) -> Self {
        self.idempotency_key = idempotency_key.into();
        self
    }

    /// Preenche `lines`.
    #[must_use]
    #[inline]
    pub fn lines(mut self, lines: impl IntoIterator<Item = impl Into<SourcingLineBody>>) -> Self {
        self.lines = Some(lines.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `note`.
    #[must_use]
    #[inline]
    pub fn note(mut self, note: impl Into<Nullable<String>>) -> Self {
        self.note = note.into();
        self
    }

    /// Preenche `request_ids`.
    #[must_use]
    #[inline]
    pub fn request_ids(mut self, request_ids: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.request_ids = Some(request_ids.into_iter().map(Into::into).collect());
        self
    }
}

/// Corpo da abertura de um recebimento.
///
/// O recebimento é conferência antes de virar saldo: ele nasce em rascunho, é
/// conferido linha a linha contra o que chegou na doca e só então é postado. É essa
/// separação que permite divergir do que o fornecedor declarou sem inventar saldo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateReceiptBody {
    /// Para `dfe`: o documento que o `fiscal` já conhece.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub fiscal_document_id: Nullable<String>,
    /// Linhas digitadas, só na origem `manual`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub manual_lines: Option<Vec<ManualLineBody>>,
    /// `dfe` | `manual_xml` | `manual`.
    pub source: StockReceiptSource,
    /// Para `manual`: fornecedor e linhas digitadas.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub supplier_person_id: Nullable<String>,
    /// Depósito que vai receber. Ausente, o Principal da organização.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub warehouse_id: Nullable<String>,
    /// Para `manual_xml`: o XML da nota em **base64**.
    ///
    /// ⚠️ Base64 e não texto cru: o JSON teria de escapar o XML inteiro, e um
    /// acento mal transcodificado no meio do caminho quebraria a chave de acesso
    /// sem que nada acusasse.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub xml_base64: Nullable<String>,
}

impl CreateReceiptBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(source: StockReceiptSource) -> Self {
        Self {
            source,
            fiscal_document_id: Nullable::Absent,
            manual_lines: None,
            supplier_person_id: Nullable::Absent,
            warehouse_id: Nullable::Absent,
            xml_base64: Nullable::Absent,
        }
    }

    /// Preenche `fiscal_document_id`.
    #[must_use]
    #[inline]
    pub fn fiscal_document_id(mut self, fiscal_document_id: impl Into<Nullable<String>>) -> Self {
        self.fiscal_document_id = fiscal_document_id.into();
        self
    }

    /// Preenche `manual_lines`.
    #[must_use]
    #[inline]
    pub fn manual_lines(
        mut self,
        manual_lines: impl IntoIterator<Item = impl Into<ManualLineBody>>,
    ) -> Self {
        self.manual_lines = Some(manual_lines.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `supplier_person_id`.
    #[must_use]
    #[inline]
    pub fn supplier_person_id(mut self, supplier_person_id: impl Into<Nullable<String>>) -> Self {
        self.supplier_person_id = supplier_person_id.into();
        self
    }

    /// Preenche `warehouse_id`.
    #[must_use]
    #[inline]
    pub fn warehouse_id(mut self, warehouse_id: impl Into<Nullable<String>>) -> Self {
        self.warehouse_id = warehouse_id.into();
        self
    }

    /// Preenche `xml_base64`.
    #[must_use]
    #[inline]
    pub fn xml_base64(mut self, xml_base64: impl Into<Nullable<String>>) -> Self {
        self.xml_base64 = xml_base64.into();
        self
    }
}

/// Corpo de `POST /v1/stock/supplier-returns`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateSupplierReturnBody {
    /// As linhas.
    pub items: Vec<SupplierReturnLineBody>,
    /// Por que a mercadoria volta. Obrigatório: é o que separa "chegou
    /// avariada" de "compramos errado", e é o que se defende numa fiscalização (até 500 caracteres).
    pub reason: String,
    /// O recebimento devolvido.
    pub receipt_id: String,
}

impl CreateSupplierReturnBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        items: impl IntoIterator<Item = impl Into<SupplierReturnLineBody>>,
        reason: impl Into<String>,
        receipt_id: impl Into<String>,
    ) -> Self {
        Self {
            items: items.into_iter().map(Into::into).collect(),
            reason: reason.into(),
            receipt_id: receipt_id.into(),
        }
    }
}

/// Corpo de `POST /v1/stock/transfer-orders` e da variante entre organizações.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateTransferOrderBody {
    /// Depósito de origem, da organização da sessão.
    pub from_warehouse_id: String,
    /// Chave de idempotência. Repetir devolve a ordem já montada.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub idempotency_key: Nullable<String>,
    /// As linhas (até 200).
    pub lines: Vec<TransferOrderLineBody>,
    /// Observação livre, que vai também nas pernas.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub note: Nullable<String>,
    /// Depósito de destino.
    pub to_warehouse_id: String,
}

impl CreateTransferOrderBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        from_warehouse_id: impl Into<String>,
        lines: impl IntoIterator<Item = impl Into<TransferOrderLineBody>>,
        to_warehouse_id: impl Into<String>,
    ) -> Self {
        Self {
            from_warehouse_id: from_warehouse_id.into(),
            lines: lines.into_iter().map(Into::into).collect(),
            to_warehouse_id: to_warehouse_id.into(),
            idempotency_key: Nullable::Absent,
            note: Nullable::Absent,
        }
    }

    /// Preenche `idempotency_key`.
    #[must_use]
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<Nullable<String>>) -> Self {
        self.idempotency_key = idempotency_key.into();
        self
    }

    /// Preenche `note`.
    #[must_use]
    #[inline]
    pub fn note(mut self, note: impl Into<Nullable<String>>) -> Self {
        self.note = note.into();
        self
    }
}

/// Corpo de `POST /v1/stock/transformations`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateTransformationBody {
    /// `market_value` (padrão) ou `declared_share`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub allocation_criterion: Nullable<StockAllocationCriterion>,
    /// As linhas dos dois lados.
    pub lines: Vec<TransformationLineBody>,
    /// Observação livre (até 500 caracteres).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub notes: Nullable<String>,
    /// Depósito. Ausente = o Principal.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub warehouse_id: Nullable<String>,
}

impl CreateTransformationBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(lines: impl IntoIterator<Item = impl Into<TransformationLineBody>>) -> Self {
        Self {
            lines: lines.into_iter().map(Into::into).collect(),
            allocation_criterion: Nullable::Absent,
            notes: Nullable::Absent,
            warehouse_id: Nullable::Absent,
        }
    }

    /// Preenche `allocation_criterion`.
    #[must_use]
    #[inline]
    pub fn allocation_criterion(
        mut self,
        allocation_criterion: impl Into<Nullable<StockAllocationCriterion>>,
    ) -> Self {
        self.allocation_criterion = allocation_criterion.into();
        self
    }

    /// Preenche `notes`.
    #[must_use]
    #[inline]
    pub fn notes(mut self, notes: impl Into<Nullable<String>>) -> Self {
        self.notes = notes.into();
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

/// Corpo de `POST /v1/stock/transformations/from-bom`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateTransformationFromBomBody {
    /// A ficha técnica, no `catalog`.
    pub bom_id: String,
    /// Quantos lotes da ficha. Decimal positivo.
    #[serde(with = "crate::wire::exact")]
    pub factor: Decimal,
    /// Observação livre (até 500 caracteres).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub notes: Nullable<String>,
    /// Depósito. Ausente = o Principal.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub warehouse_id: Nullable<String>,
}

impl CreateTransformationFromBomBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(bom_id: impl Into<String>, factor: Decimal) -> Self {
        Self {
            bom_id: bom_id.into(),
            factor,
            notes: Nullable::Absent,
            warehouse_id: Nullable::Absent,
        }
    }

    /// Preenche `notes`.
    #[must_use]
    #[inline]
    pub fn notes(mut self, notes: impl Into<Nullable<String>>) -> Self {
        self.notes = notes.into();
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

/// Corpo do cadastro de depósito.
///
/// O depósito pertence à **organização**, não ao tenant: uma empresa irmã do mesmo
/// grupo não enxerga o depósito da outra, e mover mercadoria entre elas é remessa
/// entre CNPJs, com rota e permissão próprias.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateWarehouseBody {
    /// Código do depósito dentro da organização, como `MAIN` ou `CD01`.
    pub code: String,
    /// Centro de custo do `pay` a que o depósito pertence. Opcional: quem
    /// tem uma frente só não precisa da dimensão.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cost_center_id: Nullable<String>,
    /// Depósito **externo**: a quantidade é de um centro de distribuição de
    /// marketplace (Mercado Livre Full, Amazon FBA) e o estoque guarda um
    /// espelho. Nunca é o Principal. Default `false`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external: Option<bool>,
    /// Rótulo do dono externo, como `mercadolivre:full`. Só faz sentido com
    /// `external = true`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub external_ref: Nullable<String>,
    /// Nome exibível do depósito.
    pub name: String,
    /// CEP de onde a mercadoria sai, oito dígitos.
    ///
    /// ⚠️ É a **origem do frete**: sem ele o `shipping` não cota a partir
    /// deste depósito, e o lojista precisa mandar um CEP avulso a cada pergunta.
    /// Ausente ou vazio = não cadastrado.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub postal_code: Nullable<String>,
}

impl CreateWarehouseBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(code: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            name: name.into(),
            cost_center_id: Nullable::Absent,
            external: None,
            external_ref: Nullable::Absent,
            postal_code: Nullable::Absent,
        }
    }

    /// Preenche `cost_center_id`.
    #[must_use]
    #[inline]
    pub fn cost_center_id(mut self, cost_center_id: impl Into<Nullable<String>>) -> Self {
        self.cost_center_id = cost_center_id.into();
        self
    }

    /// Preenche `external`.
    #[must_use]
    #[inline]
    pub fn external(mut self, external: bool) -> Self {
        self.external = Some(external);
        self
    }

    /// Preenche `external_ref`.
    #[must_use]
    #[inline]
    pub fn external_ref(mut self, external_ref: impl Into<Nullable<String>>) -> Self {
        self.external_ref = external_ref.into();
        self
    }

    /// Preenche `postal_code`.
    #[must_use]
    #[inline]
    pub fn postal_code(mut self, postal_code: impl Into<Nullable<String>>) -> Self {
        self.postal_code = postal_code.into();
        self
    }
}

/// Corpo de `POST /v1/stock/purchase-orders/{id}/email`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EmailPurchaseOrderBody {
    /// Cópia.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cc: Option<Vec<String>>,
    /// Recado no corpo do e-mail, até 500 caracteres.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub message: Nullable<String>,
    /// Responder para (o comprador).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub reply_to: Nullable<String>,
    /// Destinatários; ao menos um. Até 10 somando `cc`.
    pub to: Vec<String>,
}

impl EmailPurchaseOrderBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(to: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            to: to.into_iter().map(Into::into).collect(),
            cc: None,
            message: Nullable::Absent,
            reply_to: Nullable::Absent,
        }
    }

    /// Preenche `cc`.
    #[must_use]
    #[inline]
    pub fn cc(mut self, cc: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.cc = Some(cc.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `message`.
    #[must_use]
    #[inline]
    pub fn message(mut self, message: impl Into<Nullable<String>>) -> Self {
        self.message = message.into();
        self
    }

    /// Preenche `reply_to`.
    #[must_use]
    #[inline]
    pub fn reply_to(mut self, reply_to: impl Into<Nullable<String>>) -> Self {
        self.reply_to = reply_to.into();
        self
    }
}

/// Corpo de `POST /v1/stock/supplier-returns/{id}/issue-document`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IssueSupplierReturnDocumentBody {
    /// Para que a compra foi feita: `resale`, `industrialization`,
    /// `consumption` ou `fixed_asset`. Decide o CFOP da devolução (5202 para
    /// revenda, 5201 para industrialização, 5556 para uso e consumo, 5553 para
    /// ativo; 6xxx fora do estado), e só quem comprou sabe.
    pub purchase_use: String,
}

impl IssueSupplierReturnDocumentBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(purchase_use: impl Into<String>) -> Self {
        Self {
            purchase_use: purchase_use.into(),
        }
    }
}

/// Corpo de `PUT /v1/stock/receipts/{id}/purchase-order`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct LinkReceiptPurchaseOrderBody {
    /// O pedido. `null` desfaz o vínculo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub purchase_order_id: Nullable<String>,
}

impl LinkReceiptPurchaseOrderBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            purchase_order_id: Nullable::Absent,
        }
    }

    /// Preenche `purchase_order_id`.
    #[must_use]
    #[inline]
    pub fn purchase_order_id(mut self, purchase_order_id: impl Into<Nullable<String>>) -> Self {
        self.purchase_order_id = purchase_order_id.into();
        self
    }
}

/// Um valor informado para um campo personalizado de lote.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LotCustomValueBody {
    /// `text` | `number` | `date` | `bool` | `select`. Diz em qual forma o
    /// `value` chega; mentir aqui é recusado pela validação contra a definição.
    pub data_type: StockLotFieldType,
    /// `id` da definição, no catálogo.
    pub field_id: String,
    /// O valor. Decimal e data viajam em **texto**; booleano é booleano; para
    /// `select`, é o `id` da opção.
    pub value: Value,
}

impl LotCustomValueBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(data_type: StockLotFieldType, field_id: impl Into<String>, value: Value) -> Self {
        Self {
            data_type,
            field_id: field_id.into(),
            value,
        }
    }
}

/// O lote informado numa operação.
///
/// `lot_id` OU `code`: o id quando a tela já listou os lotes, o código quando
/// quem digita está lendo a embalagem. Informar o código de um lote que não
/// existe **cria** o cadastro na entrada, e é por isso que as datas viajam
/// junto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct LotRefBody {
    /// Código impresso na embalagem. Se não existir, o lote é criado na entrada.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub code: Nullable<String>,
    /// `YYYY-MM-DD`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub expires_on: Nullable<NaiveDate>,
    /// Lote já cadastrado, quando a tela listou os lotes existentes.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub lot_id: Nullable<String>,
    /// `YYYY-MM-DD`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub manufactured_on: Nullable<NaiveDate>,
}

impl LotRefBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            code: Nullable::Absent,
            expires_on: Nullable::Absent,
            lot_id: Nullable::Absent,
            manufactured_on: Nullable::Absent,
        }
    }

    /// Preenche `code`.
    #[must_use]
    #[inline]
    pub fn code(mut self, code: impl Into<Nullable<String>>) -> Self {
        self.code = code.into();
        self
    }

    /// Preenche `expires_on`.
    #[must_use]
    #[inline]
    pub fn expires_on(mut self, expires_on: impl Into<Nullable<NaiveDate>>) -> Self {
        self.expires_on = expires_on.into();
        self
    }

    /// Preenche `lot_id`.
    #[must_use]
    #[inline]
    pub fn lot_id(mut self, lot_id: impl Into<Nullable<String>>) -> Self {
        self.lot_id = lot_id.into();
        self
    }

    /// Preenche `manufactured_on`.
    #[must_use]
    #[inline]
    pub fn manufactured_on(mut self, manufactured_on: impl Into<Nullable<NaiveDate>>) -> Self {
        self.manufactured_on = manufactured_on.into();
        self
    }
}

/// Uma linha digitada de recebimento manual, para quando não há nota eletrônica a
/// ler.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ManualLineBody {
    /// Moeda do custo unitário.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub currency: Nullable<String>,
    /// Lote da linha, obrigatório em produto que rastreia lote.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub lot: Nullable<LotRefBody>,
    /// Quantidade recebida, string decimal.
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Custo unitário da entrada, string decimal. É o que abre a camada de custo.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub unit_cost: Nullable<Decimal>,
    /// Unidade da quantidade. Ausente, a unidade base.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub uom_id: Nullable<String>,
    /// SKU recebido.
    pub variant_id: String,
}

impl ManualLineBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(quantity: Decimal, variant_id: impl Into<String>) -> Self {
        Self {
            quantity,
            variant_id: variant_id.into(),
            currency: Nullable::Absent,
            lot: Nullable::Absent,
            unit_cost: Nullable::Absent,
            uom_id: Nullable::Absent,
        }
    }

    /// Preenche `currency`.
    #[must_use]
    #[inline]
    pub fn currency(mut self, currency: impl Into<Nullable<String>>) -> Self {
        self.currency = currency.into();
        self
    }

    /// Preenche `lot`.
    #[must_use]
    #[inline]
    pub fn lot(mut self, lot: impl Into<Nullable<LotRefBody>>) -> Self {
        self.lot = lot.into();
        self
    }

    /// Preenche `unit_cost`.
    #[must_use]
    #[inline]
    pub fn unit_cost(mut self, unit_cost: impl Into<Nullable<Decimal>>) -> Self {
        self.unit_cost = unit_cost.into();
        self
    }

    /// Preenche `uom_id`.
    #[must_use]
    #[inline]
    pub fn uom_id(mut self, uom_id: impl Into<Nullable<String>>) -> Self {
        self.uom_id = uom_id.into();
        self
    }
}

/// Corpo da abertura de um inventário: a contagem física que vai ser comparada com
/// o saldo do sistema.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OpenInventoryBody {
    /// Rua ou corredor a contar, só em depósito endereçado (`/A/01` conta
    /// `/A/01` e tudo abaixo dela, nunca `/A/010`). Ausente, o depósito
    /// inteiro. É a contagem cíclica: o galpão contado por partes.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub bin_path_prefix: Nullable<String>,
    /// `full` (o depósito inteiro) ou `partial` (um recorte).
    ///
    /// ⚠️ A diferença não é de tamanho, é de **significado do não contado**: em
    /// `full` a linha sem contagem vale zero; em `partial` ela está fora do
    /// escopo e não gera ajuste.
    pub scope: StockInventoryScope,
    /// Só em `partial`: as variantes a contar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant_ids: Option<Vec<String>>,
    /// Depósito a inventariar. Ausente, o Principal da organização.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub warehouse_id: Nullable<String>,
}

impl OpenInventoryBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(scope: StockInventoryScope) -> Self {
        Self {
            scope,
            bin_path_prefix: Nullable::Absent,
            variant_ids: None,
            warehouse_id: Nullable::Absent,
        }
    }

    /// Preenche `bin_path_prefix`.
    #[must_use]
    #[inline]
    pub fn bin_path_prefix(mut self, bin_path_prefix: impl Into<Nullable<String>>) -> Self {
        self.bin_path_prefix = bin_path_prefix.into();
        self
    }

    /// Preenche `variant_ids`.
    #[must_use]
    #[inline]
    pub fn variant_ids(mut self, variant_ids: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.variant_ids = Some(variant_ids.into_iter().map(Into::into).collect());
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

/// Corpo de `POST /v1/stock/purchase-requests/{id}/order`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OrderPurchaseRequestBody {
    /// Centro de custo da alçada.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cost_center_id: Nullable<String>,
    /// Previsão de entrega, `YYYY-MM-DD`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub expected_date: Nullable<NaiveDate>,
    /// Dias depois da efetivação do recebimento, um por parcela.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payment_term_days: Option<Vec<i32>>,
    /// Um preço por linha da requisição.
    pub prices: Vec<VariantPriceBody>,
    /// Fornecedor (pessoa do IAM).
    pub supplier_person_id: String,
}

impl OrderPurchaseRequestBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        prices: impl IntoIterator<Item = impl Into<VariantPriceBody>>,
        supplier_person_id: impl Into<String>,
    ) -> Self {
        Self {
            prices: prices.into_iter().map(Into::into).collect(),
            supplier_person_id: supplier_person_id.into(),
            cost_center_id: Nullable::Absent,
            expected_date: Nullable::Absent,
            payment_term_days: None,
        }
    }

    /// Preenche `cost_center_id`.
    #[must_use]
    #[inline]
    pub fn cost_center_id(mut self, cost_center_id: impl Into<Nullable<String>>) -> Self {
        self.cost_center_id = cost_center_id.into();
        self
    }

    /// Preenche `expected_date`.
    #[must_use]
    #[inline]
    pub fn expected_date(mut self, expected_date: impl Into<Nullable<NaiveDate>>) -> Self {
        self.expected_date = expected_date.into();
        self
    }

    /// Preenche `payment_term_days`.
    #[must_use]
    #[inline]
    pub fn payment_term_days(
        mut self,
        payment_term_days: impl IntoIterator<Item = impl Into<i32>>,
    ) -> Self {
        self.payment_term_days = Some(payment_term_days.into_iter().map(Into::into).collect());
        self
    }
}

/// Uma linha da devolução: cita a SAÍDA original, que é de onde sai o custo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PosReturnLineBody {
    /// Quanto volta. Pode ser menos do que saiu.
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// O movimento de saída sendo desfeito.
    pub sale_movement_id: String,
}

impl PosReturnLineBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(quantity: Decimal, sale_movement_id: impl Into<String>) -> Self {
        Self {
            quantity,
            sale_movement_id: sale_movement_id.into(),
        }
    }
}

/// Uma linha do cupom.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PosSaleLineBody {
    /// Lote, quando a variante rastreia.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub lot_code: Nullable<String>,
    /// Quantidade na unidade base (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// A reserva que esta linha cumpre. A maioria não tem: o balcão vende do
    /// que está na prateleira.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub reservation_id: Nullable<String>,
    /// SKU vendido.
    pub variant_id: String,
}

impl PosSaleLineBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(quantity: Decimal, variant_id: impl Into<String>) -> Self {
        Self {
            quantity,
            variant_id: variant_id.into(),
            lot_code: Nullable::Absent,
            reservation_id: Nullable::Absent,
        }
    }

    /// Preenche `lot_code`.
    #[must_use]
    #[inline]
    pub fn lot_code(mut self, lot_code: impl Into<Nullable<String>>) -> Self {
        self.lot_code = lot_code.into();
        self
    }

    /// Preenche `reservation_id`.
    #[must_use]
    #[inline]
    pub fn reservation_id(mut self, reservation_id: impl Into<Nullable<String>>) -> Self {
        self.reservation_id = reservation_id.into();
        self
    }
}

/// Corpo da postagem do inventário: gera os movimentos de ajuste que levam o saldo
/// do sistema ao que foi contado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct PostInventoryBody {
    /// Chave de idempotência da postagem: repetir não ajusta duas vezes.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub idempotency_key: Nullable<String>,
}

impl PostInventoryBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            idempotency_key: Nullable::Absent,
        }
    }

    /// Preenche `idempotency_key`.
    #[must_use]
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<Nullable<String>>) -> Self {
        self.idempotency_key = idempotency_key.into();
        self
    }
}

/// Corpo do lançamento de movimento de estoque.
///
/// É o caminho por onde entra e sai mercadoria. O saldo não é uma coluna: ele é a
/// soma das camadas de custo abertas, e cada movimento abre ou consome camada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PostMovementBody {
    /// **Posição** dentro do depósito. Ausente na entrada faz a
    /// mercadoria cair em `NAO-ENDERECADO`; ausente na saída faz o galpão ser
    /// percorrido na ordem de rota.
    ///
    /// ⚠️ Informado num depósito **sem** endereçamento é **recusado**, e não
    /// ignorado: ignorar aceitaria uma requisição cuja intenção o serviço não
    /// cumpre.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub bin_id: Nullable<String>,
    /// Moeda do `unit_cost`, obrigatória quando ele é informado.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub currency: Nullable<String>,
    /// Chave de idempotência. Repetir a mesma chave devolve o movimento já gravado em
    /// vez de lançar de novo.
    ///
    /// A entrega de evento e o retry de rede são at-least-once: sem a chave, uma
    /// repetição silenciosa duplica saldo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub idempotency_key: Nullable<String>,
    /// Obrigatório na ENTRADA de produto que rastreia lote.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub lot: Nullable<LotRefBody>,
    /// Natureza do movimento: entrada, saída, perda, ajuste.
    ///
    /// É o que decide a contrapartida contábil, então não é rótulo livre.
    pub movement_type: StockMovementType,
    /// Observação livre sobre o movimento.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub note: Nullable<String>,
    /// Quando o fato ACONTECEU (RFC 3339). Ausente = agora.
    ///
    /// É a data de NEGÓCIO, e não a da digitação: é ela que decide de que mês é
    /// o custo, em que dia a demanda foi consumida e, numa entrada, a posição do
    /// lote na fila do PEPS. Lançar hoje a venda de sábado, ou a nota que chegou
    /// atrasada, sem que o custo mude de mês, depende deste campo.
    ///
    /// Data no futuro é recusada: o movimento afirma um fato consumado.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub occurred_at: Nullable<DateTime<Utc>>,
    /// Identificador do fato de origem no serviço que o gerou.
    ///
    /// É o que liga o movimento à venda ou à nota que o causou, e o que permite
    /// explicar um saldo sem sair do estoque.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub origin_ref: Nullable<String>,
    /// Que tipo de fato originou o movimento, como recebimento, venda ou inventário.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub origin_type: Nullable<StockOriginType>,
    /// String decimal, **até 12 casas** - a escala do banco. Mais fino que isso
    /// é recusado, nunca arredondado em silêncio.
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Obrigatório em produto que rastreia série. Uma peça por movimento.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub serials: Option<Vec<String>>,
    /// Só faz sentido na ENTRADA. Na saída o custo é **derivado** das camadas
    /// consumidas (o CMV), e informá-lo é recusado - seria o cliente escrevendo
    /// o próprio resultado.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub unit_cost: Nullable<Decimal>,
    /// Ausente = unidade base do produto.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub uom_id: Nullable<String>,
    /// SKU movimentado. É a variante, nunca o produto: é ela que tem saldo.
    pub variant_id: String,
    /// Ausente = o depósito Principal do tenant.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub warehouse_id: Nullable<String>,
}

impl PostMovementBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        movement_type: StockMovementType,
        quantity: Decimal,
        variant_id: impl Into<String>,
    ) -> Self {
        Self {
            movement_type,
            quantity,
            variant_id: variant_id.into(),
            bin_id: Nullable::Absent,
            currency: Nullable::Absent,
            idempotency_key: Nullable::Absent,
            lot: Nullable::Absent,
            note: Nullable::Absent,
            occurred_at: Nullable::Absent,
            origin_ref: Nullable::Absent,
            origin_type: Nullable::Absent,
            serials: None,
            unit_cost: Nullable::Absent,
            uom_id: Nullable::Absent,
            warehouse_id: Nullable::Absent,
        }
    }

    /// Preenche `bin_id`.
    #[must_use]
    #[inline]
    pub fn bin_id(mut self, bin_id: impl Into<Nullable<String>>) -> Self {
        self.bin_id = bin_id.into();
        self
    }

    /// Preenche `currency`.
    #[must_use]
    #[inline]
    pub fn currency(mut self, currency: impl Into<Nullable<String>>) -> Self {
        self.currency = currency.into();
        self
    }

    /// Preenche `idempotency_key`.
    #[must_use]
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<Nullable<String>>) -> Self {
        self.idempotency_key = idempotency_key.into();
        self
    }

    /// Preenche `lot`.
    #[must_use]
    #[inline]
    pub fn lot(mut self, lot: impl Into<Nullable<LotRefBody>>) -> Self {
        self.lot = lot.into();
        self
    }

    /// Preenche `note`.
    #[must_use]
    #[inline]
    pub fn note(mut self, note: impl Into<Nullable<String>>) -> Self {
        self.note = note.into();
        self
    }

    /// Preenche `occurred_at`.
    #[must_use]
    #[inline]
    pub fn occurred_at(mut self, occurred_at: impl Into<Nullable<DateTime<Utc>>>) -> Self {
        self.occurred_at = occurred_at.into();
        self
    }

    /// Preenche `origin_ref`.
    #[must_use]
    #[inline]
    pub fn origin_ref(mut self, origin_ref: impl Into<Nullable<String>>) -> Self {
        self.origin_ref = origin_ref.into();
        self
    }

    /// Preenche `origin_type`.
    #[must_use]
    #[inline]
    pub fn origin_type(mut self, origin_type: impl Into<Nullable<StockOriginType>>) -> Self {
        self.origin_type = origin_type.into();
        self
    }

    /// Preenche `serials`.
    #[must_use]
    #[inline]
    pub fn serials(mut self, serials: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.serials = Some(serials.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `unit_cost`.
    #[must_use]
    #[inline]
    pub fn unit_cost(mut self, unit_cost: impl Into<Nullable<Decimal>>) -> Self {
        self.unit_cost = unit_cost.into();
        self
    }

    /// Preenche `uom_id`.
    #[must_use]
    #[inline]
    pub fn uom_id(mut self, uom_id: impl Into<Nullable<String>>) -> Self {
        self.uom_id = uom_id.into();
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

/// Corpo de `POST /v1/stock/pos/returns`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PostPosReturnBody {
    /// O id da devolução no PDV (até 120 caracteres).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub external_ref: Nullable<String>,
    /// A chave que o terminal escolhe (até 120 caracteres).
    pub idempotency_key: String,
    /// As linhas devolvidas.
    pub lines: Vec<PosReturnLineBody>,
    /// A data do TERMINAL (RFC-3339). Ausente = agora.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub occurred_at: Nullable<DateTime<Utc>>,
    /// O lote de venda que está sendo desfeito.
    pub original_batch_id: String,
}

impl PostPosReturnBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        idempotency_key: impl Into<String>,
        lines: impl IntoIterator<Item = impl Into<PosReturnLineBody>>,
        original_batch_id: impl Into<String>,
    ) -> Self {
        Self {
            idempotency_key: idempotency_key.into(),
            lines: lines.into_iter().map(Into::into).collect(),
            original_batch_id: original_batch_id.into(),
            external_ref: Nullable::Absent,
            occurred_at: Nullable::Absent,
        }
    }

    /// Preenche `external_ref`.
    #[must_use]
    #[inline]
    pub fn external_ref(mut self, external_ref: impl Into<Nullable<String>>) -> Self {
        self.external_ref = external_ref.into();
        self
    }

    /// Preenche `occurred_at`.
    #[must_use]
    #[inline]
    pub fn occurred_at(mut self, occurred_at: impl Into<Nullable<DateTime<Utc>>>) -> Self {
        self.occurred_at = occurred_at.into();
        self
    }
}

/// Corpo de `POST /v1/stock/pos/sales`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PostPosSaleBody {
    /// O id da venda no PDV. Guardado para o suporte, nunca usado como chave (até 120 caracteres).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub external_ref: Nullable<String>,
    /// A chave que o TERMINAL escolhe. É o contrato inteiro da idempotência:
    /// mesma chave com o mesmo corpo devolve o mesmo lote; com corpo diferente
    /// é recusada (até 120 caracteres).
    pub idempotency_key: String,
    /// As linhas do cupom.
    pub lines: Vec<PosSaleLineBody>,
    /// A data do TERMINAL (RFC-3339). Ausente = agora. Futuro é **recusado**.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub occurred_at: Nullable<DateTime<Utc>>,
    /// Depósito. Ausente = o Principal da organização.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub warehouse_id: Nullable<String>,
}

impl PostPosSaleBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        idempotency_key: impl Into<String>,
        lines: impl IntoIterator<Item = impl Into<PosSaleLineBody>>,
    ) -> Self {
        Self {
            idempotency_key: idempotency_key.into(),
            lines: lines.into_iter().map(Into::into).collect(),
            external_ref: Nullable::Absent,
            occurred_at: Nullable::Absent,
            warehouse_id: Nullable::Absent,
        }
    }

    /// Preenche `external_ref`.
    #[must_use]
    #[inline]
    pub fn external_ref(mut self, external_ref: impl Into<Nullable<String>>) -> Self {
        self.external_ref = external_ref.into();
        self
    }

    /// Preenche `occurred_at`.
    #[must_use]
    #[inline]
    pub fn occurred_at(mut self, occurred_at: impl Into<Nullable<DateTime<Utc>>>) -> Self {
        self.occurred_at = occurred_at.into();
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

/// Corpo da postagem do recebimento: o ponto em que a conferência vira saldo e as
/// camadas de custo são abertas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct PostReceiptBody {
    /// Chave de idempotência da postagem: repetir não dá entrada duas vezes.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub idempotency_key: Nullable<String>,
    /// `true` **sugere** o título a pagar no `pay` - não cria.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggest_payable: Option<bool>,
}

impl PostReceiptBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            idempotency_key: Nullable::Absent,
            suggest_payable: None,
        }
    }

    /// Preenche `idempotency_key`.
    #[must_use]
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<Nullable<String>>) -> Self {
        self.idempotency_key = idempotency_key.into();
        self
    }

    /// Preenche `suggest_payable`.
    #[must_use]
    #[inline]
    pub fn suggest_payable(mut self, suggest_payable: bool) -> Self {
        self.suggest_payable = Some(suggest_payable);
        self
    }
}

/// Corpo de `POST /v1/stock/supplier-returns/{id}/post`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct PostSupplierReturnBody {
    /// Data do FATO. Ausente = agora. É ela que decide a competência do
    /// lançamento, e não o carimbo do sistema.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub occurred_at: Nullable<DateTime<Utc>>,
}

impl PostSupplierReturnBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            occurred_at: Nullable::Absent,
        }
    }

    /// Preenche `occurred_at`.
    #[must_use]
    #[inline]
    pub fn occurred_at(mut self, occurred_at: impl Into<Nullable<DateTime<Utc>>>) -> Self {
        self.occurred_at = occurred_at.into();
        self
    }
}

/// Corpo de `POST /v1/stock/transformations/{id}/post`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct PostTransformationBody {
    /// Data do FATO. Ausente = agora. É ela que decide a competência, o eixo da
    /// demanda e a fila do PEPS, e não o carimbo do sistema.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub occurred_at: Nullable<DateTime<Utc>>,
}

impl PostTransformationBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            occurred_at: Nullable::Absent,
        }
    }

    /// Preenche `occurred_at`.
    #[must_use]
    #[inline]
    pub fn occurred_at(mut self, occurred_at: impl Into<Nullable<DateTime<Utc>>>) -> Self {
        self.occurred_at = occurred_at.into();
        self
    }
}

/// Cancela a ordem.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProductionCancelOrder {
    /// O motivo.
    pub reason: String,
}

impl ProductionCancelOrder {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(reason: impl Into<String>) -> Self {
        Self {
            reason: reason.into(),
        }
    }
}

/// Encerra a ordem.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct ProductionCompleteOrder {
    /// Bom (decimal em texto). Ausente = o da última operação apontada.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub good_quantity: Nullable<Decimal>,
    /// Data do fato (RFC3339). Ausente = agora.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub occurred_at: Nullable<DateTime<Utc>>,
    /// Refugo (decimal em texto). Ausente = o somado das operações.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub scrap_quantity: Nullable<Decimal>,
}

impl ProductionCompleteOrder {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            good_quantity: Nullable::Absent,
            occurred_at: Nullable::Absent,
            scrap_quantity: Nullable::Absent,
        }
    }

    /// Preenche `good_quantity`.
    #[must_use]
    #[inline]
    pub fn good_quantity(mut self, good_quantity: impl Into<Nullable<Decimal>>) -> Self {
        self.good_quantity = good_quantity.into();
        self
    }

    /// Preenche `occurred_at`.
    #[must_use]
    #[inline]
    pub fn occurred_at(mut self, occurred_at: impl Into<Nullable<DateTime<Utc>>>) -> Self {
        self.occurred_at = occurred_at.into();
        self
    }

    /// Preenche `scrap_quantity`.
    #[must_use]
    #[inline]
    pub fn scrap_quantity(mut self, scrap_quantity: impl Into<Nullable<Decimal>>) -> Self {
        self.scrap_quantity = scrap_quantity.into();
        self
    }
}

/// Cria uma ordem de produção a partir da ficha técnica.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProductionCreateOrder {
    /// A ficha técnica.
    pub bom_id: String,
    /// Entrega planejada (`YYYY-MM-DD`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub due_date: Nullable<NaiveDate>,
    /// Chave de idempotência: repetir devolve a mesma ordem.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub idempotency_key: Nullable<String>,
    /// Observação.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// O produto principal: uma saída da ficha que vira estoque. Ausente = a
    /// primeira.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub output_variant_id: Nullable<String>,
    /// Quanto produzir do principal (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub planned_quantity: Decimal,
    /// Início planejado (`YYYY-MM-DD`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub planned_start: Nullable<NaiveDate>,
    /// O roteiro a copiar.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub routing_id: Nullable<String>,
    /// O depósito. Ausente = o Principal.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub warehouse_id: Nullable<String>,
}

impl ProductionCreateOrder {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(bom_id: impl Into<String>, planned_quantity: Decimal) -> Self {
        Self {
            bom_id: bom_id.into(),
            planned_quantity,
            due_date: Nullable::Absent,
            idempotency_key: Nullable::Absent,
            notes: None,
            output_variant_id: Nullable::Absent,
            planned_start: Nullable::Absent,
            routing_id: Nullable::Absent,
            warehouse_id: Nullable::Absent,
        }
    }

    /// Preenche `due_date`.
    #[must_use]
    #[inline]
    pub fn due_date(mut self, due_date: impl Into<Nullable<NaiveDate>>) -> Self {
        self.due_date = due_date.into();
        self
    }

    /// Preenche `idempotency_key`.
    #[must_use]
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<Nullable<String>>) -> Self {
        self.idempotency_key = idempotency_key.into();
        self
    }

    /// Preenche `notes`.
    #[must_use]
    #[inline]
    pub fn notes(mut self, notes: impl Into<String>) -> Self {
        self.notes = Some(notes.into());
        self
    }

    /// Preenche `output_variant_id`.
    #[must_use]
    #[inline]
    pub fn output_variant_id(mut self, output_variant_id: impl Into<Nullable<String>>) -> Self {
        self.output_variant_id = output_variant_id.into();
        self
    }

    /// Preenche `planned_start`.
    #[must_use]
    #[inline]
    pub fn planned_start(mut self, planned_start: impl Into<Nullable<NaiveDate>>) -> Self {
        self.planned_start = planned_start.into();
        self
    }

    /// Preenche `routing_id`.
    #[must_use]
    #[inline]
    pub fn routing_id(mut self, routing_id: impl Into<Nullable<String>>) -> Self {
        self.routing_id = routing_id.into();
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

/// Uma necessidade de material.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProductionMaterialNeed {
    /// Necessidade bruta das ordens abertas.
    #[serde(with = "crate::wire::exact")]
    pub gross_requirement: Decimal,
    /// A receber.
    #[serde(with = "crate::wire::exact")]
    pub inbound: Decimal,
    /// Prazo da política, em dias.
    pub lead_time_days: i32,
    /// Data da necessidade (`AAAA-MM-DD`). `null` quando não há.
    pub need_date: Option<NaiveDate>,
    /// Necessidade líquida.
    #[serde(with = "crate::wire::exact")]
    pub net_requirement: Decimal,
    /// Saldo.
    #[serde(with = "crate::wire::exact")]
    pub on_hand: Decimal,
    /// Comprar até.
    pub order_by: String,
    /// Ordens que pedem o item.
    #[serde(with = "crate::wire::exact")]
    pub order_numbers: Vec<i64>,
    /// O que as ordens abertas vão produzir do item.
    #[serde(with = "crate::wire::exact")]
    pub planned_output: Decimal,
    /// Lote da política.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub reorder_quantity: Option<Decimal>,
    /// Já pedido.
    #[serde(with = "crate::wire::exact")]
    pub requested: Decimal,
    /// Reservado.
    #[serde(with = "crate::wire::exact")]
    pub reserved: Decimal,
    /// Estoque de segurança.
    #[serde(with = "crate::wire::exact")]
    pub safety_stock: Decimal,
    /// A líquida no lote da política. Zero = nada a comprar.
    #[serde(with = "crate::wire::exact")]
    pub suggested_quantity: Decimal,
    /// SKU.
    pub variant_id: String,
}

/// O resultado do MRP.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProductionMaterialPlan {
    /// Calculado em.
    pub computed_at: DateTime<Utc>,
    /// Carga dos centros.
    pub loads: Vec<ProductionWorkCenterLoad>,
    /// Necessidades, a compra mais urgente primeiro.
    pub needs: Vec<ProductionMaterialNeed>,
    /// Ordens abertas na conta.
    pub open_orders: i32,
    /// Depósito.
    pub warehouse_id: String,
}

/// Uma linha escolhida da sugestão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProductionMrpLine {
    /// Quantidade na unidade base (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// O SKU.
    pub variant_id: String,
}

impl ProductionMrpLine {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(quantity: Decimal, variant_id: impl Into<String>) -> Self {
        Self {
            quantity,
            variant_id: variant_id.into(),
        }
    }
}

/// Vira as linhas escolhidas numa requisição de compra com origem `mrp`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProductionMrpRequest {
    /// Chave de idempotência.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub idempotency_key: Nullable<String>,
    /// As linhas (1 a 200).
    pub lines: Vec<ProductionMrpLine>,
    /// Para quando (`YYYY-MM-DD`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub needed_by: Nullable<String>,
    /// Motivo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// O depósito. Ausente = o Principal.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub warehouse_id: Nullable<String>,
}

impl ProductionMrpRequest {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(lines: impl IntoIterator<Item = impl Into<ProductionMrpLine>>) -> Self {
        Self {
            lines: lines.into_iter().map(Into::into).collect(),
            idempotency_key: Nullable::Absent,
            needed_by: Nullable::Absent,
            reason: None,
            warehouse_id: Nullable::Absent,
        }
    }

    /// Preenche `idempotency_key`.
    #[must_use]
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<Nullable<String>>) -> Self {
        self.idempotency_key = idempotency_key.into();
        self
    }

    /// Preenche `needed_by`.
    #[must_use]
    #[inline]
    pub fn needed_by(mut self, needed_by: impl Into<Nullable<String>>) -> Self {
        self.needed_by = needed_by.into();
        self
    }

    /// Preenche `reason`.
    #[must_use]
    #[inline]
    pub fn reason(mut self, reason: impl Into<String>) -> Self {
        self.reason = Some(reason.into());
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

/// A requisição criada pelo MRP.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProductionMrpRequestCreated {
    /// Número da requisição.
    #[serde(with = "crate::wire::exact")]
    pub number: i64,
    /// Id da requisição.
    pub purchase_request_id: String,
}

/// Uma ordem de produção. Linhas, operações e apontamentos só no detalhe.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProductionOrder {
    /// `market_value` | `declared_share`.
    pub allocation_criterion: StockAllocationCriterion,
    /// Ficha técnica.
    pub bom_id: String,
    /// Motivo do cancelamento.
    pub cancel_reason: String,
    /// Cancelada em. `null` enquanto não cancelada.
    pub cancelled_at: Option<DateTime<Utc>>,
    /// Encerrada em. `null` enquanto não encerrada.
    pub completed_at: Option<DateTime<Utc>>,
    /// Minutos gastos vezes o custo por hora dos centros. Informativo.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub conversion_cost: Option<Decimal>,
    /// Criada em.
    pub created_at: DateTime<Utc>,
    /// Quem criou.
    pub created_by: String,
    /// Entrega planejada (`AAAA-MM-DD`). `null` quando não informada.
    pub due_date: Option<NaiveDate>,
    /// Bom do encerramento.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub good_quantity: Option<Decimal>,
    /// Id.
    pub id: String,
    /// Fotografia da ficha.
    pub lines: Vec<ProductionOrderLine>,
    /// Observação.
    pub notes: String,
    /// Número por organização.
    #[serde(with = "crate::wire::exact")]
    pub number: i64,
    /// Operações.
    pub operations: Vec<ProductionOrderOperation>,
    /// Quanto um lote da ficha produz do principal.
    #[serde(with = "crate::wire::exact")]
    pub output_reference_quantity: Decimal,
    /// Produto principal.
    pub output_variant_id: String,
    /// Quanto produzir.
    #[serde(with = "crate::wire::exact")]
    pub planned_quantity: Decimal,
    /// Início planejado.
    pub planned_start: String,
    /// Liberada em. `null` enquanto não liberada.
    pub released_at: Option<DateTime<Utc>>,
    /// Apontamentos, do mais novo para o mais antigo.
    pub reports: Vec<ProductionReport>,
    /// Roteiro copiado.
    pub routing_id: String,
    /// Refugo do encerramento.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub scrap_quantity: Option<Decimal>,
    /// Primeiro apontamento. `null` enquanto não houver.
    pub started_at: Option<DateTime<Utc>>,
    /// Situação: `planned`, `released`, `in_progress`, `done` ou `cancelled`.
    pub status: ProductionOrderStatus,
    /// Custo do que foi produzido.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub total_cost: Option<Decimal>,
    /// Transformação do encerramento.
    pub transformation_id: String,
    /// Custo unitário do principal.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub unit_cost: Option<Decimal>,
    /// Versão, para a edição.
    pub version: i32,
    /// Depósito.
    pub warehouse_id: String,
}

/// Uma linha da fotografia da ficha.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProductionOrderLine {
    /// `stock` | `normal_loss`. Vazio na entrada.
    pub disposition: String,
    /// Id.
    pub id: String,
    /// Número da linha.
    pub line_number: i32,
    /// Para a quantidade planejada.
    #[serde(with = "crate::wire::exact")]
    pub planned_quantity: Decimal,
    /// Por lote da ficha.
    #[serde(with = "crate::wire::exact")]
    pub quantity_per_batch: Decimal,
    /// Cota declarada (saída).
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub share_percent: Option<Decimal>,
    /// `input` | `output`.
    pub side: StockTransformationSide,
    /// SKU.
    pub variant_id: String,
}

/// Uma operação da ordem.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProductionOrderOperation {
    /// Terminou em. `null` enquanto não terminou.
    pub finished_at: Option<DateTime<Utc>>,
    /// Bom apontado.
    #[serde(with = "crate::wire::exact")]
    pub good_quantity: Decimal,
    /// Id.
    pub id: String,
    /// Nome.
    pub name: String,
    /// Minutos que faltam pelo padrão.
    #[serde(with = "crate::wire::exact")]
    pub remaining_minutes: Decimal,
    /// Minutos por unidade.
    #[serde(with = "crate::wire::exact")]
    pub run_minutes_per_unit: Decimal,
    /// Refugo apontado.
    #[serde(with = "crate::wire::exact")]
    pub scrap_quantity: Decimal,
    /// Sequência.
    pub seq: i32,
    /// Preparação.
    #[serde(with = "crate::wire::exact")]
    pub setup_minutes: Decimal,
    /// Minutos gastos.
    pub spent_minutes: i32,
    /// Começou em. `null` enquanto não começou.
    pub started_at: Option<DateTime<Utc>>,
    /// `pending` | `started` | `done`.
    pub status: StockProductionOperationStatus,
    /// Código do centro.
    pub work_center_code: String,
    /// Centro.
    pub work_center_id: String,
    /// Nome do centro.
    pub work_center_name: String,
}

string_enum! {
    /// A situação da ordem de produção.
    pub enum ProductionOrderStatus {
        Planned = "planned",
        Released = "released",
        InProgress = "in_progress",
        Done = "done",
        Cancelled = "cancelled",
    }
}

/// Página de ordens.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProductionOrdersPage {
    /// Itens.
    pub items: Vec<ProductionOrder>,
    /// Cursor da próxima página. Vazio = fim.
    pub next_page_token: String,
}

impl crate::Page for ProductionOrdersPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for ProductionOrdersPage {
    type Item = ProductionOrder;
    fn into_items(self) -> Vec<ProductionOrder> {
        self.items
    }
}

/// Um apontamento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProductionReport {
    /// Quando.
    pub created_at: DateTime<Utc>,
    /// Terminou a operação.
    pub finishes: bool,
    /// Bom.
    #[serde(with = "crate::wire::exact")]
    pub good_quantity: Decimal,
    /// Id.
    pub id: String,
    /// Nota.
    pub note: String,
    /// Operação.
    pub operation_id: String,
    /// Sequência da operação.
    pub operation_seq: i32,
    /// Quem apontou.
    pub reported_by: String,
    /// Refugo.
    #[serde(with = "crate::wire::exact")]
    pub scrap_quantity: Decimal,
    /// Minutos.
    pub spent_minutes: i32,
}

/// Aponta uma operação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProductionReportOperation {
    /// Termina a operação.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finishes: Option<bool>,
    /// Quantidade boa (decimal em texto).
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub good_quantity: Option<Decimal>,
    /// Chave de idempotência.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub idempotency_key: Nullable<String>,
    /// Nota.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// A operação da ordem.
    pub operation_id: String,
    /// Refugo (decimal em texto).
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub scrap_quantity: Option<Decimal>,
    /// Minutos gastos (0 a 100000).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spent_minutes: Option<i32>,
}

impl ProductionReportOperation {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(operation_id: impl Into<String>) -> Self {
        Self {
            operation_id: operation_id.into(),
            finishes: None,
            good_quantity: None,
            idempotency_key: Nullable::Absent,
            note: None,
            scrap_quantity: None,
            spent_minutes: None,
        }
    }

    /// Preenche `finishes`.
    #[must_use]
    #[inline]
    pub fn finishes(mut self, finishes: bool) -> Self {
        self.finishes = Some(finishes);
        self
    }

    /// Preenche `good_quantity`.
    #[must_use]
    #[inline]
    pub fn good_quantity(mut self, good_quantity: Decimal) -> Self {
        self.good_quantity = Some(good_quantity);
        self
    }

    /// Preenche `idempotency_key`.
    #[must_use]
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<Nullable<String>>) -> Self {
        self.idempotency_key = idempotency_key.into();
        self
    }

    /// Preenche `note`.
    #[must_use]
    #[inline]
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// Preenche `scrap_quantity`.
    #[must_use]
    #[inline]
    pub fn scrap_quantity(mut self, scrap_quantity: Decimal) -> Self {
        self.scrap_quantity = Some(scrap_quantity);
        self
    }

    /// Preenche `spent_minutes`.
    #[must_use]
    #[inline]
    pub fn spent_minutes(mut self, spent_minutes: i32) -> Self {
        self.spent_minutes = Some(spent_minutes);
        self
    }
}

/// Um roteiro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProductionRouting {
    /// Código.
    pub code: String,
    /// Criado em.
    pub created_at: DateTime<Utc>,
    /// Id.
    pub id: String,
    /// Ativo.
    pub is_active: bool,
    /// Nome.
    pub name: String,
    /// Operações, na ordem.
    pub operations: Vec<ProductionRoutingOperation>,
    /// Alterado em. `null` = nunca.
    pub updated_at: Option<DateTime<Utc>>,
}

/// Os campos de um roteiro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProductionRoutingDraft {
    /// Código curto, único na organização.
    pub code: String,
    /// Ativo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_active: Option<bool>,
    /// O nome.
    pub name: String,
    /// As operações, na ordem; a sequência é a posição (até 50).
    pub operations: Vec<ProductionRoutingOperationDraft>,
}

impl ProductionRoutingDraft {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        code: impl Into<String>,
        name: impl Into<String>,
        operations: impl IntoIterator<Item = impl Into<ProductionRoutingOperationDraft>>,
    ) -> Self {
        Self {
            code: code.into(),
            name: name.into(),
            operations: operations.into_iter().map(Into::into).collect(),
            is_active: None,
        }
    }

    /// Preenche `is_active`.
    #[must_use]
    #[inline]
    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = Some(is_active);
        self
    }
}

/// Uma operação do roteiro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProductionRoutingOperation {
    /// Id.
    pub id: String,
    /// Nome.
    pub name: String,
    /// Minutos por unidade.
    #[serde(with = "crate::wire::exact")]
    pub run_minutes_per_unit: Decimal,
    /// Sequência (1, 2...).
    pub seq: i32,
    /// Preparação, em minutos.
    #[serde(with = "crate::wire::exact")]
    pub setup_minutes: Decimal,
    /// Código do centro.
    pub work_center_code: String,
    /// Centro.
    pub work_center_id: String,
    /// Nome do centro.
    pub work_center_name: String,
}

/// Uma operação do roteiro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProductionRoutingOperationDraft {
    /// O nome (`Corte`).
    pub name: String,
    /// Minutos por unidade do produto principal (decimal em texto).
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub run_minutes_per_unit: Option<Decimal>,
    /// Minutos de preparação, uma vez por ordem (decimal em texto).
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub setup_minutes: Option<Decimal>,
    /// O centro de trabalho.
    pub work_center_id: String,
}

impl ProductionRoutingOperationDraft {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>, work_center_id: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            work_center_id: work_center_id.into(),
            run_minutes_per_unit: None,
            setup_minutes: None,
        }
    }

    /// Preenche `run_minutes_per_unit`.
    #[must_use]
    #[inline]
    pub fn run_minutes_per_unit(mut self, run_minutes_per_unit: Decimal) -> Self {
        self.run_minutes_per_unit = Some(run_minutes_per_unit);
        self
    }

    /// Preenche `setup_minutes`.
    #[must_use]
    #[inline]
    pub fn setup_minutes(mut self, setup_minutes: Decimal) -> Self {
        self.setup_minutes = Some(setup_minutes);
        self
    }
}

/// Página de roteiros.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProductionRoutingsPage {
    /// Itens.
    pub items: Vec<ProductionRouting>,
    /// Cursor da próxima página. Vazio = fim.
    pub next_page_token: String,
}

impl crate::Page for ProductionRoutingsPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for ProductionRoutingsPage {
    type Item = ProductionRouting;
    fn into_items(self) -> Vec<ProductionRouting> {
        self.items
    }
}

/// Edita uma ordem planejada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProductionUpdateOrder {
    /// Entrega planejada (`YYYY-MM-DD`). Substitui.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub due_date: Nullable<NaiveDate>,
    /// Observação. Substitui.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// Nova quantidade (decimal em texto). Ausente = mantém.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub planned_quantity: Nullable<Decimal>,
    /// Início planejado (`YYYY-MM-DD`). Substitui.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub planned_start: Nullable<NaiveDate>,
    /// A versão lida: outra versão recusa com `production_order_version`.
    pub version: i32,
}

impl ProductionUpdateOrder {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(version: i32) -> Self {
        Self {
            version,
            due_date: Nullable::Absent,
            notes: None,
            planned_quantity: Nullable::Absent,
            planned_start: Nullable::Absent,
        }
    }

    /// Preenche `due_date`.
    #[must_use]
    #[inline]
    pub fn due_date(mut self, due_date: impl Into<Nullable<NaiveDate>>) -> Self {
        self.due_date = due_date.into();
        self
    }

    /// Preenche `notes`.
    #[must_use]
    #[inline]
    pub fn notes(mut self, notes: impl Into<String>) -> Self {
        self.notes = Some(notes.into());
        self
    }

    /// Preenche `planned_quantity`.
    #[must_use]
    #[inline]
    pub fn planned_quantity(mut self, planned_quantity: impl Into<Nullable<Decimal>>) -> Self {
        self.planned_quantity = planned_quantity.into();
        self
    }

    /// Preenche `planned_start`.
    #[must_use]
    #[inline]
    pub fn planned_start(mut self, planned_start: impl Into<Nullable<NaiveDate>>) -> Self {
        self.planned_start = planned_start.into();
        self
    }
}

/// Um centro de trabalho.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProductionWorkCenter {
    /// Minutos por dia.
    pub capacity_minutes_per_day: i32,
    /// Código.
    pub code: String,
    /// Criado em.
    pub created_at: DateTime<Utc>,
    /// Custo por hora (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub hourly_cost: Decimal,
    /// Id.
    pub id: String,
    /// Ativo.
    pub is_active: bool,
    /// Nome.
    pub name: String,
    /// Alterado em. `null` = nunca.
    pub updated_at: Option<DateTime<Utc>>,
}

/// Os campos de um centro de trabalho.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProductionWorkCenterDraft {
    /// Minutos disponíveis por dia (0 a 1440).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capacity_minutes_per_day: Option<i32>,
    /// Código curto, único na organização (`CORTE`).
    pub code: String,
    /// Custo por hora (decimal em texto). Informativo.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub hourly_cost: Option<Decimal>,
    /// Ativo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_active: Option<bool>,
    /// O nome.
    pub name: String,
}

impl ProductionWorkCenterDraft {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(code: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            name: name.into(),
            capacity_minutes_per_day: None,
            hourly_cost: None,
            is_active: None,
        }
    }

    /// Preenche `capacity_minutes_per_day`.
    #[must_use]
    #[inline]
    pub fn capacity_minutes_per_day(mut self, capacity_minutes_per_day: i32) -> Self {
        self.capacity_minutes_per_day = Some(capacity_minutes_per_day);
        self
    }

    /// Preenche `hourly_cost`.
    #[must_use]
    #[inline]
    pub fn hourly_cost(mut self, hourly_cost: Decimal) -> Self {
        self.hourly_cost = Some(hourly_cost);
        self
    }

    /// Preenche `is_active`.
    #[must_use]
    #[inline]
    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = Some(is_active);
        self
    }
}

/// Carga de um centro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProductionWorkCenterLoad {
    /// Minutos por dia.
    pub capacity_minutes_per_day: i32,
    /// Código.
    pub code: String,
    /// Dias de carga. Vazio quando a capacidade é zero.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub load_days: Option<Decimal>,
    /// Nome.
    pub name: String,
    /// Operações abertas.
    pub open_operations: i32,
    /// Minutos restantes.
    #[serde(with = "crate::wire::exact")]
    pub remaining_minutes: Decimal,
    /// Centro.
    pub work_center_id: String,
}

/// Página de centros.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProductionWorkCentersPage {
    /// Itens.
    pub items: Vec<ProductionWorkCenter>,
    /// Cursor da próxima página. Vazio = fim.
    pub next_page_token: String,
}

impl crate::Page for ProductionWorkCentersPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for ProductionWorkCentersPage {
    type Item = ProductionWorkCenter;
    fn into_items(self) -> Vec<ProductionWorkCenter> {
        self.items
    }
}

/// Corpo de `PUT /v1/stock/purchase-automation`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PurchaseAutomationBody {
    /// Enviar sozinho ao fornecedor depois de aprovado (só em `order`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_send: Option<bool>,
    /// Submeter sozinho (só em `order`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_submit: Option<bool>,
    /// Centro de custo (Snowflake).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cost_center_id: Nullable<String>,
    /// Teto, string decimal maior que zero; ausente ou `null` sem teto.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub max_order_amount: Nullable<Decimal>,
    /// `off`, `request` ou `order`.
    pub mode: StockPurchaseAutomationMode,
    /// Dias por parcela, em ordem crescente, até 12.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payment_term_days: Option<Vec<i32>>,
    /// E-mail de resposta.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub reply_to: Nullable<String>,
}

impl PurchaseAutomationBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(mode: StockPurchaseAutomationMode) -> Self {
        Self {
            mode,
            auto_send: None,
            auto_submit: None,
            cost_center_id: Nullable::Absent,
            max_order_amount: Nullable::Absent,
            payment_term_days: None,
            reply_to: Nullable::Absent,
        }
    }

    /// Preenche `auto_send`.
    #[must_use]
    #[inline]
    pub fn auto_send(mut self, auto_send: bool) -> Self {
        self.auto_send = Some(auto_send);
        self
    }

    /// Preenche `auto_submit`.
    #[must_use]
    #[inline]
    pub fn auto_submit(mut self, auto_submit: bool) -> Self {
        self.auto_submit = Some(auto_submit);
        self
    }

    /// Preenche `cost_center_id`.
    #[must_use]
    #[inline]
    pub fn cost_center_id(mut self, cost_center_id: impl Into<Nullable<String>>) -> Self {
        self.cost_center_id = cost_center_id.into();
        self
    }

    /// Preenche `max_order_amount`.
    #[must_use]
    #[inline]
    pub fn max_order_amount(mut self, max_order_amount: impl Into<Nullable<Decimal>>) -> Self {
        self.max_order_amount = max_order_amount.into();
        self
    }

    /// Preenche `payment_term_days`.
    #[must_use]
    #[inline]
    pub fn payment_term_days(
        mut self,
        payment_term_days: impl IntoIterator<Item = impl Into<i32>>,
    ) -> Self {
        self.payment_term_days = Some(payment_term_days.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `reply_to`.
    #[must_use]
    #[inline]
    pub fn reply_to(mut self, reply_to: impl Into<Nullable<String>>) -> Self {
        self.reply_to = reply_to.into();
        self
    }
}

/// Corpo de `PUT /v1/stock/purchase-match-config`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PurchaseMatchConfigBody {
    /// Diferença de preço aceita sem divergência, de 0 a 100 (%).
    #[serde(with = "crate::wire::exact")]
    pub price_tolerance_pct: Decimal,
    /// Diferença de quantidade aceita sem divergência, de 0 a 100 (%).
    #[serde(with = "crate::wire::exact")]
    pub quantity_tolerance_pct: Decimal,
}

impl PurchaseMatchConfigBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(price_tolerance_pct: Decimal, quantity_tolerance_pct: Decimal) -> Self {
        Self {
            price_tolerance_pct,
            quantity_tolerance_pct,
        }
    }
}

/// Uma linha no corpo de `POST /v1/stock/purchase-orders`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PurchaseOrderLineBody {
    /// Quantidade (decimal em string).
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Preço por unidade de `uom_id` (decimal em string).
    #[serde(with = "crate::wire::exact")]
    pub unit_price: Decimal,
    /// Unidade da quantidade. Ausente, a unidade base.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub uom_id: Nullable<String>,
    /// SKU.
    pub variant_id: String,
}

impl PurchaseOrderLineBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(quantity: Decimal, unit_price: Decimal, variant_id: impl Into<String>) -> Self {
        Self {
            quantity,
            unit_price,
            variant_id: variant_id.into(),
            uom_id: Nullable::Absent,
        }
    }

    /// Preenche `uom_id`.
    #[must_use]
    #[inline]
    pub fn uom_id(mut self, uom_id: impl Into<Nullable<String>>) -> Self {
        self.uom_id = uom_id.into();
        self
    }
}

/// Corpo de `PUT /v1/stock/quotations/{id}/proposals`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PutQuotationProposalBody {
    /// Frete da proposta inteira (decimal em string).
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub freight_amount: Nullable<Decimal>,
    /// Prazo de entrega em dias.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub lead_time_days: Nullable<i32>,
    /// Observação livre (até 500 caracteres).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub note: Nullable<String>,
    /// Condição de pagamento, um prazo por parcela.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payment_term_days: Option<Vec<i32>>,
    /// Linha sem preço é linha que o fornecedor não cota.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prices: Option<Vec<QuotationPriceBody>>,
    /// Fornecedor. Uma proposta por fornecedor: repetir substitui.
    pub supplier_person_id: String,
    /// Validade, `YYYY-MM-DD`. Vencida, não entra na sugestão nem vence.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub valid_until: Nullable<NaiveDate>,
}

impl PutQuotationProposalBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(supplier_person_id: impl Into<String>) -> Self {
        Self {
            supplier_person_id: supplier_person_id.into(),
            freight_amount: Nullable::Absent,
            lead_time_days: Nullable::Absent,
            note: Nullable::Absent,
            payment_term_days: None,
            prices: None,
            valid_until: Nullable::Absent,
        }
    }

    /// Preenche `freight_amount`.
    #[must_use]
    #[inline]
    pub fn freight_amount(mut self, freight_amount: impl Into<Nullable<Decimal>>) -> Self {
        self.freight_amount = freight_amount.into();
        self
    }

    /// Preenche `lead_time_days`.
    #[must_use]
    #[inline]
    pub fn lead_time_days(mut self, lead_time_days: impl Into<Nullable<i32>>) -> Self {
        self.lead_time_days = lead_time_days.into();
        self
    }

    /// Preenche `note`.
    #[must_use]
    #[inline]
    pub fn note(mut self, note: impl Into<Nullable<String>>) -> Self {
        self.note = note.into();
        self
    }

    /// Preenche `payment_term_days`.
    #[must_use]
    #[inline]
    pub fn payment_term_days(
        mut self,
        payment_term_days: impl IntoIterator<Item = impl Into<i32>>,
    ) -> Self {
        self.payment_term_days = Some(payment_term_days.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `prices`.
    #[must_use]
    #[inline]
    pub fn prices(
        mut self,
        prices: impl IntoIterator<Item = impl Into<QuotationPriceBody>>,
    ) -> Self {
        self.prices = Some(prices.into_iter().map(Into::into).collect());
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

/// Corpo de `PUT /v1/stock/supplier-items`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PutSupplierItemBody {
    /// Reserva da variante: a compra automática usa quando o preferido não
    /// tem condição vigente. Marcar desmarca o anterior; nunca junto com
    /// `is_preferred`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_backup: Option<bool>,
    /// Preferido da variante: marcar desmarca o anterior.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_preferred: Option<bool>,
    /// Prazo de entrega em dias (0 a 3650).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub lead_time_days: Nullable<i32>,
    /// Quantidade mínima por pedido, na unidade base (decimal em string).
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub min_quantity: Nullable<Decimal>,
    /// Observação livre (até 500 caracteres).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub note: Nullable<String>,
    /// Fornecedor. Uma condição por par fornecedor e variante: repetir
    /// substitui.
    pub supplier_person_id: String,
    /// Preço por unidade base (decimal em string).
    #[serde(with = "crate::wire::exact")]
    pub unit_price: Decimal,
    /// Validade do preço, `YYYY-MM-DD`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub valid_until: Nullable<NaiveDate>,
    /// SKU.
    pub variant_id: String,
}

impl PutSupplierItemBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        supplier_person_id: impl Into<String>,
        unit_price: Decimal,
        variant_id: impl Into<String>,
    ) -> Self {
        Self {
            supplier_person_id: supplier_person_id.into(),
            unit_price,
            variant_id: variant_id.into(),
            is_backup: None,
            is_preferred: None,
            lead_time_days: Nullable::Absent,
            min_quantity: Nullable::Absent,
            note: Nullable::Absent,
            valid_until: Nullable::Absent,
        }
    }

    /// Preenche `is_backup`.
    #[must_use]
    #[inline]
    pub fn is_backup(mut self, is_backup: bool) -> Self {
        self.is_backup = Some(is_backup);
        self
    }

    /// Preenche `is_preferred`.
    #[must_use]
    #[inline]
    pub fn is_preferred(mut self, is_preferred: bool) -> Self {
        self.is_preferred = Some(is_preferred);
        self
    }

    /// Preenche `lead_time_days`.
    #[must_use]
    #[inline]
    pub fn lead_time_days(mut self, lead_time_days: impl Into<Nullable<i32>>) -> Self {
        self.lead_time_days = lead_time_days.into();
        self
    }

    /// Preenche `min_quantity`.
    #[must_use]
    #[inline]
    pub fn min_quantity(mut self, min_quantity: impl Into<Nullable<Decimal>>) -> Self {
        self.min_quantity = min_quantity.into();
        self
    }

    /// Preenche `note`.
    #[must_use]
    #[inline]
    pub fn note(mut self, note: impl Into<Nullable<String>>) -> Self {
        self.note = note.into();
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

/// A escolha de uma linha na adjudicação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct QuotationAwardChoiceBody {
    /// A proposta vencedora dela.
    pub proposal_id: String,
    /// A linha da cotação.
    pub quotation_item_id: String,
}

impl QuotationAwardChoiceBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(proposal_id: impl Into<String>, quotation_item_id: impl Into<String>) -> Self {
        Self {
            proposal_id: proposal_id.into(),
            quotation_item_id: quotation_item_id.into(),
        }
    }
}

/// Preço de uma linha da cotação numa proposta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct QuotationPriceBody {
    /// A linha da cotação.
    pub quotation_item_id: String,
    /// Preço por unidade base (decimal em string).
    #[serde(with = "crate::wire::exact")]
    pub unit_price: Decimal,
}

impl QuotationPriceBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(quotation_item_id: impl Into<String>, unit_price: Decimal) -> Self {
        Self {
            quotation_item_id: quotation_item_id.into(),
            unit_price,
        }
    }
}

/// Uma linha no corpo de `POST /v1/stock/transfer-orders/{id}/receive`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReceiveLineBody {
    /// A linha da ordem.
    pub line_id: String,
    /// Quanto chegou, na unidade base.
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
}

impl ReceiveLineBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(line_id: impl Into<String>, quantity: Decimal) -> Self {
        Self {
            line_id: line_id.into(),
            quantity,
        }
    }
}

/// Corpo de `POST /v1/stock/transfer-orders/{id}/receive`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReceiveTransferOrderBody {
    /// Obrigatória: repetir o pedido devolve a ordem sem receber de novo.
    pub idempotency_key: String,
    /// Ausente ou vazio = recebe tudo o que falta.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lines: Option<Vec<ReceiveLineBody>>,
}

impl ReceiveTransferOrderBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(idempotency_key: impl Into<String>) -> Self {
        Self {
            idempotency_key: idempotency_key.into(),
            lines: None,
        }
    }

    /// Preenche `lines`.
    #[must_use]
    #[inline]
    pub fn lines(mut self, lines: impl IntoIterator<Item = impl Into<ReceiveLineBody>>) -> Self {
        self.lines = Some(lines.into_iter().map(Into::into).collect());
        self
    }
}

/// Documento de custo posterior: CT-e, seguro ou abatimento que
/// chega depois de o recebimento ser efetivado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RecordCostAdjustmentBody {
    /// Critério de rateio: `by_value`, `by_quantity` ou `manual`. Ausente usa
    /// o do recebimento.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub allocation: Nullable<StockExpenseAllocation>,
    /// Valor impresso no documento, string decimal positiva, até duas casas.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Transportador ou seguradora (pessoa do IAM).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub carrier_person_id: Nullable<String>,
    /// Chave do CT-e, número do documento ou referência do acordo (1 a 80
    /// caracteres). Com o recebimento e o tipo, é a idempotência: o mesmo
    /// documento de novo devolve o primeiro lançamento.
    pub document_ref: String,
    /// `freight`, `insurance`, `other` ou `discount`. O sinal sai do tipo.
    pub kind: StockCostAdjustmentKind,
    /// Só no critério manual: o valor de cada linha, somando o do documento.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lines: Option<Vec<CostAdjustmentLineBody>>,
    /// Observação, até 500 caracteres.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub note: Nullable<String>,
    /// Data do documento, `YYYY-MM-DD`: competência da parte que vai ao
    /// resultado.
    pub occurred_on: NaiveDate,
    /// Vencimento (`YYYY-MM-DD`) do título a pagar ao transportador. Ausente
    /// não sugere título (pode ser pedido depois). Exige transportador e
    /// recusa abatimento.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub payable_due_date: Nullable<NaiveDate>,
}

impl RecordCostAdjustmentBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        amount: Decimal,
        document_ref: impl Into<String>,
        kind: StockCostAdjustmentKind,
        occurred_on: NaiveDate,
    ) -> Self {
        Self {
            amount,
            document_ref: document_ref.into(),
            kind,
            occurred_on,
            allocation: Nullable::Absent,
            carrier_person_id: Nullable::Absent,
            lines: None,
            note: Nullable::Absent,
            payable_due_date: Nullable::Absent,
        }
    }

    /// Preenche `allocation`.
    #[must_use]
    #[inline]
    pub fn allocation(mut self, allocation: impl Into<Nullable<StockExpenseAllocation>>) -> Self {
        self.allocation = allocation.into();
        self
    }

    /// Preenche `carrier_person_id`.
    #[must_use]
    #[inline]
    pub fn carrier_person_id(mut self, carrier_person_id: impl Into<Nullable<String>>) -> Self {
        self.carrier_person_id = carrier_person_id.into();
        self
    }

    /// Preenche `lines`.
    #[must_use]
    #[inline]
    pub fn lines(
        mut self,
        lines: impl IntoIterator<Item = impl Into<CostAdjustmentLineBody>>,
    ) -> Self {
        self.lines = Some(lines.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `note`.
    #[must_use]
    #[inline]
    pub fn note(mut self, note: impl Into<Nullable<String>>) -> Self {
        self.note = note.into();
        self
    }

    /// Preenche `payable_due_date`.
    #[must_use]
    #[inline]
    pub fn payable_due_date(mut self, payable_due_date: impl Into<Nullable<NaiveDate>>) -> Self {
        self.payable_due_date = payable_due_date.into();
        self
    }
}

/// Corpo da mudança de posição.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RelocateBody {
    /// Posição de onde a mercadoria sai.
    pub from_bin_id: String,
    /// Lote, quando a variante o rastreia.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub lot_id: Nullable<String>,
    /// Quantidade, na unidade base. A origem tem de cobrir.
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Posição para onde vai. ⚠️ Precisa estar **desbloqueada**; a origem não,
    /// porque prateleira bloqueada para ser esvaziada tem de poder ser
    /// esvaziada.
    pub to_bin_id: String,
    /// SKU (variante do `catalog`) que está mudando de lugar.
    pub variant_id: String,
    /// Depósito onde a arrumação acontece. Origem e destino são posições **do
    /// mesmo depósito**: mudar de depósito é transferência, que move valor.
    pub warehouse_id: String,
}

impl RelocateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        from_bin_id: impl Into<String>,
        quantity: Decimal,
        to_bin_id: impl Into<String>,
        variant_id: impl Into<String>,
        warehouse_id: impl Into<String>,
    ) -> Self {
        Self {
            from_bin_id: from_bin_id.into(),
            quantity,
            to_bin_id: to_bin_id.into(),
            variant_id: variant_id.into(),
            warehouse_id: warehouse_id.into(),
            lot_id: Nullable::Absent,
        }
    }

    /// Preenche `lot_id`.
    #[must_use]
    #[inline]
    pub fn lot_id(mut self, lot_id: impl Into<Nullable<String>>) -> Self {
        self.lot_id = lot_id.into();
        self
    }
}

/// Corpo de `PUT /v1/stock/remittance-config`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RemittanceConfigBody {
    /// CFOP forçado para todas as linhas. Ausente, a regra automática.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cfop: Nullable<String>,
    /// `production` ou `homologation`. Obrigatório: não há padrão.
    pub environment: StockRemittanceEnvironment,
    /// Série da NF-e de remessa, 0-999.
    pub series: i32,
}

impl RemittanceConfigBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(environment: StockRemittanceEnvironment, series: i32) -> Self {
        Self {
            environment,
            series,
            cfop: Nullable::Absent,
        }
    }

    /// Preenche `cfop`.
    #[must_use]
    #[inline]
    pub fn cfop(mut self, cfop: impl Into<Nullable<String>>) -> Self {
        self.cfop = cfop.into();
        self
    }
}

/// Corpo da reserva de saldo.
///
/// Reserva não move estoque: ela separa quantidade para que duas vendas simultâneas
/// não prometam a mesma peça. O saldo só se move na confirmação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReserveBody {
    /// **Obrigatório**, RFC3339. Sem prazo não há como distinguir reserva viva
    /// de reserva órfã, e o PDV que morreu no meio prenderia saldo para sempre.
    pub expires_at: DateTime<Utc>,
    /// Reserva um lote específico. Ausente, o motor escolhe pelo método vigente.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub lot_id: Nullable<String>,
    /// **Obrigatório**: repetir com o mesmo
    /// `(origin_type, origin_ref)` devolve a MESMA reserva.
    pub origin_ref: String,
    /// Que tipo de fato pediu a reserva, como venda ou pedido.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub origin_type: Nullable<StockOriginType>,
    /// Quantidade reservada, string decimal.
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Unidade da quantidade. Ausente, a unidade base.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub uom_id: Nullable<String>,
    /// SKU reservado.
    pub variant_id: String,
    /// Depósito de onde sai a reserva. Ausente, o Principal da organização.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub warehouse_id: Nullable<String>,
}

impl ReserveBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        expires_at: DateTime<Utc>,
        origin_ref: impl Into<String>,
        quantity: Decimal,
        variant_id: impl Into<String>,
    ) -> Self {
        Self {
            expires_at,
            origin_ref: origin_ref.into(),
            quantity,
            variant_id: variant_id.into(),
            lot_id: Nullable::Absent,
            origin_type: Nullable::Absent,
            uom_id: Nullable::Absent,
            warehouse_id: Nullable::Absent,
        }
    }

    /// Preenche `lot_id`.
    #[must_use]
    #[inline]
    pub fn lot_id(mut self, lot_id: impl Into<Nullable<String>>) -> Self {
        self.lot_id = lot_id.into();
        self
    }

    /// Preenche `origin_type`.
    #[must_use]
    #[inline]
    pub fn origin_type(mut self, origin_type: impl Into<Nullable<StockOriginType>>) -> Self {
        self.origin_type = origin_type.into();
        self
    }

    /// Preenche `uom_id`.
    #[must_use]
    #[inline]
    pub fn uom_id(mut self, uom_id: impl Into<Nullable<String>>) -> Self {
        self.uom_id = uom_id.into();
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

/// Corpo do estorno de movimento.
///
/// Estorno é um movimento **novo**, de sinal contrário, e não a remoção do
/// anterior: o histórico de estoque é append-only, porque apagar a linha errada
/// faria o saldo bater sem que ninguém pudesse explicar por quê.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct ReverseBody {
    /// Chave de idempotência do estorno. Com ela, repetir devolve o estorno que já
    /// existe (o estorno é único por movimento); sem ela, a repetição é `409`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub idempotency_key: Nullable<String>,
    /// Motivo do estorno, que é o que a auditoria lê depois.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub reason: Nullable<String>,
}

impl ReverseBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            idempotency_key: Nullable::Absent,
            reason: Nullable::Absent,
        }
    }

    /// Preenche `idempotency_key`.
    #[must_use]
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<Nullable<String>>) -> Self {
        self.idempotency_key = idempotency_key.into();
        self
    }

    /// Preenche `reason`.
    #[must_use]
    #[inline]
    pub fn reason(mut self, reason: impl Into<Nullable<String>>) -> Self {
        self.reason = reason.into();
        self
    }
}

/// Corpo de `PUT /v1/stock/serials/{id}/vehicle`: as tags do `veicProd`
/// com os nomes da plataforma, os mesmos do veículo do fiscal. Sem
/// `operation_type`: a operação é da nota, não do carro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SerialVehicleBody {
    /// cMod: marca/modelo, tabela RENAVAM (1-6 dígitos).
    pub brand_model_code: String,
    /// lota: lotação de passageiros sentados (1-3 dígitos).
    pub capacity: String,
    /// chassi: 17 caracteres A-Z ou 0-9.
    pub chassis: String,
    /// cCor: cor da montadora (1-4).
    pub color_code: String,
    /// xCor: descrição da cor (1-40).
    pub color_name: String,
    /// cCorDENATRAN: cor na tabela DENATRAN (1-2 dígitos).
    pub denatran_color: String,
    /// cilin: cilindradas (1-4).
    pub displacement: String,
    /// nMotor: número do motor (1-21).
    pub engine_number: String,
    /// tpComb: combustível, tabela RENAVAM (1-2).
    pub fuel_type: String,
    /// pesoB: peso bruto (1-9).
    pub gross_weight: String,
    /// anoFab: ano de fabricação (4 dígitos).
    pub manufacture_year: String,
    /// CMT: tração máxima em toneladas (1-9).
    pub max_traction: String,
    /// anoMod: ano do modelo (4 dígitos).
    pub model_year: String,
    /// pesoL: peso líquido (1-9).
    pub net_weight: String,
    /// tpPint: tipo de pintura (1 caractere).
    pub paint_type: String,
    /// pot: potência em CV (1-4).
    pub power: String,
    /// tpRest: `none`, `fiduciary_alienation`, `leasing`, `retention_of_title`, `pledge` ou `other`.
    pub restriction: StockVehicleRestriction,
    /// nSerie: número de série (1-9).
    pub serial_number: String,
    /// condVeic: `finished`, `unfinished` ou `semi_finished`.
    pub vehicle_condition: StockVehicleCondition,
    /// espVeic: espécie, tabela RENAVAM (1 dígito).
    pub vehicle_species: String,
    /// tpVeic: tipo, tabela RENAVAM (1-2 dígitos).
    pub vehicle_type: String,
    /// VIN: `normal` ou `remarked`.
    pub vin_condition: StockVehicleVinCondition,
    /// dist: distância entre eixos (1-4).
    pub wheelbase: String,
}

impl SerialVehicleBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(required: SerialVehicleBodyRequired) -> Self {
        Self {
            brand_model_code: required.brand_model_code,
            capacity: required.capacity,
            chassis: required.chassis,
            color_code: required.color_code,
            color_name: required.color_name,
            denatran_color: required.denatran_color,
            displacement: required.displacement,
            engine_number: required.engine_number,
            fuel_type: required.fuel_type,
            gross_weight: required.gross_weight,
            manufacture_year: required.manufacture_year,
            max_traction: required.max_traction,
            model_year: required.model_year,
            net_weight: required.net_weight,
            paint_type: required.paint_type,
            power: required.power,
            restriction: required.restriction,
            serial_number: required.serial_number,
            vehicle_condition: required.vehicle_condition,
            vehicle_species: required.vehicle_species,
            vehicle_type: required.vehicle_type,
            vin_condition: required.vin_condition,
            wheelbase: required.wheelbase,
        }
    }
}

/// Campos obrigatórios de [`SerialVehicleBody`].
#[derive(Debug, Clone, PartialEq)]
pub struct SerialVehicleBodyRequired {
    /// cMod: marca/modelo, tabela RENAVAM (1-6 dígitos).
    pub brand_model_code: String,
    /// lota: lotação de passageiros sentados (1-3 dígitos).
    pub capacity: String,
    /// chassi: 17 caracteres A-Z ou 0-9.
    pub chassis: String,
    /// cCor: cor da montadora (1-4).
    pub color_code: String,
    /// xCor: descrição da cor (1-40).
    pub color_name: String,
    /// cCorDENATRAN: cor na tabela DENATRAN (1-2 dígitos).
    pub denatran_color: String,
    /// cilin: cilindradas (1-4).
    pub displacement: String,
    /// nMotor: número do motor (1-21).
    pub engine_number: String,
    /// tpComb: combustível, tabela RENAVAM (1-2).
    pub fuel_type: String,
    /// pesoB: peso bruto (1-9).
    pub gross_weight: String,
    /// anoFab: ano de fabricação (4 dígitos).
    pub manufacture_year: String,
    /// CMT: tração máxima em toneladas (1-9).
    pub max_traction: String,
    /// anoMod: ano do modelo (4 dígitos).
    pub model_year: String,
    /// pesoL: peso líquido (1-9).
    pub net_weight: String,
    /// tpPint: tipo de pintura (1 caractere).
    pub paint_type: String,
    /// pot: potência em CV (1-4).
    pub power: String,
    /// tpRest: `none`, `fiduciary_alienation`, `leasing`, `retention_of_title`, `pledge` ou `other`.
    pub restriction: StockVehicleRestriction,
    /// nSerie: número de série (1-9).
    pub serial_number: String,
    /// condVeic: `finished`, `unfinished` ou `semi_finished`.
    pub vehicle_condition: StockVehicleCondition,
    /// espVeic: espécie, tabela RENAVAM (1 dígito).
    pub vehicle_species: String,
    /// tpVeic: tipo, tabela RENAVAM (1-2 dígitos).
    pub vehicle_type: String,
    /// VIN: `normal` ou `remarked`.
    pub vin_condition: StockVehicleVinCondition,
    /// dist: distância entre eixos (1-4).
    pub wheelbase: String,
}

/// Corpo da configuração da integração contábil do estoque.
///
/// O canal é **interno**: movimento de estoque vira lançamento no razão por chamada
/// direta, nunca por evento de cliente. Tratá-lo como evento exporia mecânica
/// contábil no webhook e faria o razão depender de o cliente ter assinatura.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SetAccountingBody {
    /// **Variação de custo de aquisição**: a contrapartida da parte
    /// do documento de custo posterior cuja mercadoria já tinha saído.
    /// **Opcional**: sem ela, o documento fica pendente na fila da E8.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub acquisition_variance_account_id: Nullable<String>,
    /// Conta de ajuste: a contrapartida da diferença apurada em inventário.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub adjustment_account_id: Nullable<String>,
    /// Conta de custo da mercadoria vendida: a contrapartida da saída por venda.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cogs_account_id: Nullable<String>,
    /// Conta-corrente entre empresas do grupo: a contrapartida da **remessa
    /// interempresa** (P12). **Opcional**, ao contrário das cinco acima - quem
    /// tem uma organização só nunca remete para irmã, e exigi-la faria toda
    /// empresa mapear uma conta que não usa.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub interco_account_id: Nullable<String>,
    /// As quatro contas do plano e a wallet são **obrigatórias** quando
    /// `is_enabled`: ligar a contabilidade pela metade é o que produz movimento
    /// pendente que ninguém consegue postar.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub inventory_account_id: Nullable<String>,
    /// Liga ou desliga a geração de lançamentos contábeis a partir do estoque.
    pub is_enabled: bool,
    /// Conta de perda: a contrapartida da baixa por quebra, vencimento ou furto.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub loss_account_id: Nullable<String>,
    /// Contrapartida da **devolução ao fornecedor**.
    /// **Opcional** pela mesma razão da `interco`: nenhuma das cinco servia
    /// (CMV diria vendida, perda diria perdida, ajuste diria erro de contagem),
    /// e exigi-la faria a ponte contábil parar de funcionar para quem já a
    /// configurou. Sem ela, a devolução nasce pendente e aparece na fila da E8.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub supplier_return_account_id: Nullable<String>,
    /// Carteira do razão em que os lançamentos de estoque são registrados.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub wallet_id: Nullable<String>,
}

impl SetAccountingBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(is_enabled: bool) -> Self {
        Self {
            is_enabled,
            acquisition_variance_account_id: Nullable::Absent,
            adjustment_account_id: Nullable::Absent,
            cogs_account_id: Nullable::Absent,
            interco_account_id: Nullable::Absent,
            inventory_account_id: Nullable::Absent,
            loss_account_id: Nullable::Absent,
            supplier_return_account_id: Nullable::Absent,
            wallet_id: Nullable::Absent,
        }
    }

    /// Preenche `acquisition_variance_account_id`.
    #[must_use]
    #[inline]
    pub fn acquisition_variance_account_id(
        mut self,
        acquisition_variance_account_id: impl Into<Nullable<String>>,
    ) -> Self {
        self.acquisition_variance_account_id = acquisition_variance_account_id.into();
        self
    }

    /// Preenche `adjustment_account_id`.
    #[must_use]
    #[inline]
    pub fn adjustment_account_id(
        mut self,
        adjustment_account_id: impl Into<Nullable<String>>,
    ) -> Self {
        self.adjustment_account_id = adjustment_account_id.into();
        self
    }

    /// Preenche `cogs_account_id`.
    #[must_use]
    #[inline]
    pub fn cogs_account_id(mut self, cogs_account_id: impl Into<Nullable<String>>) -> Self {
        self.cogs_account_id = cogs_account_id.into();
        self
    }

    /// Preenche `interco_account_id`.
    #[must_use]
    #[inline]
    pub fn interco_account_id(mut self, interco_account_id: impl Into<Nullable<String>>) -> Self {
        self.interco_account_id = interco_account_id.into();
        self
    }

    /// Preenche `inventory_account_id`.
    #[must_use]
    #[inline]
    pub fn inventory_account_id(
        mut self,
        inventory_account_id: impl Into<Nullable<String>>,
    ) -> Self {
        self.inventory_account_id = inventory_account_id.into();
        self
    }

    /// Preenche `loss_account_id`.
    #[must_use]
    #[inline]
    pub fn loss_account_id(mut self, loss_account_id: impl Into<Nullable<String>>) -> Self {
        self.loss_account_id = loss_account_id.into();
        self
    }

    /// Preenche `supplier_return_account_id`.
    #[must_use]
    #[inline]
    pub fn supplier_return_account_id(
        mut self,
        supplier_return_account_id: impl Into<Nullable<String>>,
    ) -> Self {
        self.supplier_return_account_id = supplier_return_account_id.into();
        self
    }

    /// Preenche `wallet_id`.
    #[must_use]
    #[inline]
    pub fn wallet_id(mut self, wallet_id: impl Into<Nullable<String>>) -> Self {
        self.wallet_id = wallet_id.into();
        self
    }
}

/// Corpo da política de custo de aquisição do tenant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct SetAcquisitionBody {
    /// Critério de rateio padrão: `by_value`, `by_quantity` ou `manual`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub default_expense_allocation: Nullable<StockExpenseAllocation>,
    /// `no_credit` (Simples Nacional, o tributo compõe o custo) ou `credit`
    /// (Lucro Real/Presumido, o recuperável informado sai do custo).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub tax_credit_mode: Nullable<StockTaxCreditMode>,
}

impl SetAcquisitionBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            default_expense_allocation: Nullable::Absent,
            tax_credit_mode: Nullable::Absent,
        }
    }

    /// Preenche `default_expense_allocation`.
    #[must_use]
    #[inline]
    pub fn default_expense_allocation(
        mut self,
        default_expense_allocation: impl Into<Nullable<StockExpenseAllocation>>,
    ) -> Self {
        self.default_expense_allocation = default_expense_allocation.into();
        self
    }

    /// Preenche `tax_credit_mode`.
    #[must_use]
    #[inline]
    pub fn tax_credit_mode(
        mut self,
        tax_credit_mode: impl Into<Nullable<StockTaxCreditMode>>,
    ) -> Self {
        self.tax_credit_mode = tax_credit_mode.into();
        self
    }
}

/// Corpo do vocabulário de níveis de um depósito.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SetBinLevelsBody {
    /// **Substitui** a lista inteira. Acrescentar deixaria o rótulo velho de um
    /// nível que a empresa renomeou.
    pub levels: Vec<BinLevelBody>,
}

impl SetBinLevelsBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(levels: impl IntoIterator<Item = impl Into<BinLevelBody>>) -> Self {
        Self {
            levels: levels.into_iter().map(Into::into).collect(),
        }
    }
}

/// Corpo da configuração do método de custeio.
///
/// Sem `product_id` vale para o tenant inteiro; com ele, só para aquele produto.
/// É a exceção deliberada em que a chave é o produto, e não a variante: método de
/// custeio é decisão contábil do item, não do SKU.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SetCostingBody {
    /// `average` (padrão) ou `fifo` (PEPS).
    pub method: StockCostingMethod,
    /// Produto a que o método se aplica. Ausente, define o padrão do tenant.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub product_id: Nullable<String>,
}

impl SetCostingBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(method: StockCostingMethod) -> Self {
        Self {
            method,
            product_id: Nullable::Absent,
        }
    }

    /// Preenche `product_id`.
    #[must_use]
    #[inline]
    pub fn product_id(mut self, product_id: impl Into<Nullable<String>>) -> Self {
        self.product_id = product_id.into();
        self
    }
}

/// Corpo da adesão à entrada automática por DF-e.
///
/// Adesão da **organização**, não do tenant: depósito pertence à organização, e é o CNPJ do destinatário que diz de qual empresa do grupo é a
/// nota que chegou.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SetDfeIngestionBody {
    /// Liga ou desliga a abertura automática de recebimento a partir das notas
    /// recebidas pela distribuição DF-e.
    ///
    /// ⚠️ Automático é "a nota já está montada esperando conferência", nunca "a
    /// mercadoria entrou": só a efetivação do recebimento vira saldo.
    pub is_enabled: bool,
    /// CNPJ interessado na distribuição DF-e (14 dígitos, só números).
    /// **Obrigatório** quando `is_enabled`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub recipient_cnpj: Nullable<String>,
    /// Depósito de destino. Ausente = o Depósito Principal da organização,
    /// resolvido no momento em que a nota chega.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub warehouse_id: Nullable<String>,
}

impl SetDfeIngestionBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(is_enabled: bool) -> Self {
        Self {
            is_enabled,
            recipient_cnpj: Nullable::Absent,
            warehouse_id: Nullable::Absent,
        }
    }

    /// Preenche `recipient_cnpj`.
    #[must_use]
    #[inline]
    pub fn recipient_cnpj(mut self, recipient_cnpj: impl Into<Nullable<String>>) -> Self {
        self.recipient_cnpj = recipient_cnpj.into();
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

/// Corpo do formulário personalizado de um lote.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SetLotCustomValuesBody {
    /// Substitui o conjunto: campo ausente é campo **apagado**. Com merge não
    /// existe forma de remover um valor digitado errado.
    pub values: Vec<LotCustomValueBody>,
}

impl SetLotCustomValuesBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(values: impl IntoIterator<Item = impl Into<LotCustomValueBody>>) -> Self {
        Self {
            values: values.into_iter().map(Into::into).collect(),
        }
    }
}

/// Corpo da despesa acessória informada **no total da nota**.
///
/// É o caminho de quem tem o frete no cabeçalho da NF-e e não por item: o total
/// fica aqui e o rateio o distribui na efetivação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct SetReceiptExpensesBody {
    /// Moeda dos valores acima.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub currency: Nullable<String>,
    /// Desconto incondicional, no total.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub discount_amount: Nullable<Decimal>,
    /// Critério de rateio: `by_value`, `by_quantity` ou `manual`. Ausente
    /// mantém o que a nota já tem.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub expense_allocation: Nullable<StockExpenseAllocation>,
    /// Frete total da nota, string decimal.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub freight_amount: Nullable<Decimal>,
    /// Seguro total.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub insurance_amount: Nullable<Decimal>,
    /// Outras despesas acessórias, no total.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub other_amount: Nullable<Decimal>,
}

impl SetReceiptExpensesBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            currency: Nullable::Absent,
            discount_amount: Nullable::Absent,
            expense_allocation: Nullable::Absent,
            freight_amount: Nullable::Absent,
            insurance_amount: Nullable::Absent,
            other_amount: Nullable::Absent,
        }
    }

    /// Preenche `currency`.
    #[must_use]
    #[inline]
    pub fn currency(mut self, currency: impl Into<Nullable<String>>) -> Self {
        self.currency = currency.into();
        self
    }

    /// Preenche `discount_amount`.
    #[must_use]
    #[inline]
    pub fn discount_amount(mut self, discount_amount: impl Into<Nullable<Decimal>>) -> Self {
        self.discount_amount = discount_amount.into();
        self
    }

    /// Preenche `expense_allocation`.
    #[must_use]
    #[inline]
    pub fn expense_allocation(
        mut self,
        expense_allocation: impl Into<Nullable<StockExpenseAllocation>>,
    ) -> Self {
        self.expense_allocation = expense_allocation.into();
        self
    }

    /// Preenche `freight_amount`.
    #[must_use]
    #[inline]
    pub fn freight_amount(mut self, freight_amount: impl Into<Nullable<Decimal>>) -> Self {
        self.freight_amount = freight_amount.into();
        self
    }

    /// Preenche `insurance_amount`.
    #[must_use]
    #[inline]
    pub fn insurance_amount(mut self, insurance_amount: impl Into<Nullable<Decimal>>) -> Self {
        self.insurance_amount = insurance_amount.into();
        self
    }

    /// Preenche `other_amount`.
    #[must_use]
    #[inline]
    pub fn other_amount(mut self, other_amount: impl Into<Nullable<Decimal>>) -> Self {
        self.other_amount = other_amount.into();
        self
    }
}

/// Corpo da política de reposição.
///
/// ⚠️ **Ausente e vazio são coisas diferentes** em todo campo nulável: ausente
/// é "não mexe", string vazia é "apaga". Sem a distinção, salvar pela tela do
/// ponto de pedido apagaria o mínimo e o máximo que outra tela gravou.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SetReplenishmentPolicyBody {
    /// Janela de apuração da demanda, em dias. Default 90.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub demand_window_days: Nullable<i32>,
    /// Política suspensa continua existindo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub is_active: Nullable<bool>,
    /// Prazo de entrega em dias. ⚠️ É do par fornecedor × item na vida real;
    /// aqui é do item enquanto não houver fornecedor por item.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub lead_time_days: Nullable<i32>,
    /// Teto: acima disso é capital parado e risco de validade.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub max_quantity: Nullable<Decimal>,
    /// Piso operacional: o que não pode faltar na gôndola.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub min_quantity: Nullable<Decimal>,
    /// Ponto de pedido informado. Com `source = computed` ele é reescrito pela
    /// apuração diária.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub reorder_point: Nullable<Decimal>,
    /// Lote de compra: a sugestão é arredondada para cima a um múltiplo dele.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub reorder_quantity: Nullable<Decimal>,
    /// Estoque de segurança em dias de cobertura. Exclusivo com `service_level`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub safety_days: Nullable<String>,
    /// Estoque de segurança por nível de serviço, entre 0 e 1 exclusive.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub service_level: Nullable<Decimal>,
    /// `manual` (informado) ou `computed` (apurado pela varredura).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub source: Nullable<StockPolicySource>,
    /// SKU (variante do `catalog`).
    pub variant_id: String,
    /// Depósito. Ausente grava o **default do tenant**, que vale para todo
    /// depósito sem política própria.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub warehouse_id: Nullable<String>,
}

impl SetReplenishmentPolicyBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(variant_id: impl Into<String>) -> Self {
        Self {
            variant_id: variant_id.into(),
            demand_window_days: Nullable::Absent,
            is_active: Nullable::Absent,
            lead_time_days: Nullable::Absent,
            max_quantity: Nullable::Absent,
            min_quantity: Nullable::Absent,
            reorder_point: Nullable::Absent,
            reorder_quantity: Nullable::Absent,
            safety_days: Nullable::Absent,
            service_level: Nullable::Absent,
            source: Nullable::Absent,
            warehouse_id: Nullable::Absent,
        }
    }

    /// Preenche `demand_window_days`.
    #[must_use]
    #[inline]
    pub fn demand_window_days(mut self, demand_window_days: impl Into<Nullable<i32>>) -> Self {
        self.demand_window_days = demand_window_days.into();
        self
    }

    /// Preenche `is_active`.
    #[must_use]
    #[inline]
    pub fn is_active(mut self, is_active: impl Into<Nullable<bool>>) -> Self {
        self.is_active = is_active.into();
        self
    }

    /// Preenche `lead_time_days`.
    #[must_use]
    #[inline]
    pub fn lead_time_days(mut self, lead_time_days: impl Into<Nullable<i32>>) -> Self {
        self.lead_time_days = lead_time_days.into();
        self
    }

    /// Preenche `max_quantity`.
    #[must_use]
    #[inline]
    pub fn max_quantity(mut self, max_quantity: impl Into<Nullable<Decimal>>) -> Self {
        self.max_quantity = max_quantity.into();
        self
    }

    /// Preenche `min_quantity`.
    #[must_use]
    #[inline]
    pub fn min_quantity(mut self, min_quantity: impl Into<Nullable<Decimal>>) -> Self {
        self.min_quantity = min_quantity.into();
        self
    }

    /// Preenche `reorder_point`.
    #[must_use]
    #[inline]
    pub fn reorder_point(mut self, reorder_point: impl Into<Nullable<Decimal>>) -> Self {
        self.reorder_point = reorder_point.into();
        self
    }

    /// Preenche `reorder_quantity`.
    #[must_use]
    #[inline]
    pub fn reorder_quantity(mut self, reorder_quantity: impl Into<Nullable<Decimal>>) -> Self {
        self.reorder_quantity = reorder_quantity.into();
        self
    }

    /// Preenche `safety_days`.
    #[must_use]
    #[inline]
    pub fn safety_days(mut self, safety_days: impl Into<Nullable<String>>) -> Self {
        self.safety_days = safety_days.into();
        self
    }

    /// Preenche `service_level`.
    #[must_use]
    #[inline]
    pub fn service_level(mut self, service_level: impl Into<Nullable<Decimal>>) -> Self {
        self.service_level = service_level.into();
        self
    }

    /// Preenche `source`.
    #[must_use]
    #[inline]
    pub fn source(mut self, source: impl Into<Nullable<StockPolicySource>>) -> Self {
        self.source = source.into();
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

/// Uma linha no corpo da requisição ou da cotação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SourcingLineBody {
    /// Quantidade (decimal em string).
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Unidade da quantidade. Ausente, a unidade base.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub uom_id: Nullable<String>,
    /// SKU.
    pub variant_id: String,
}

impl SourcingLineBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(quantity: Decimal, variant_id: impl Into<String>) -> Self {
        Self {
            quantity,
            variant_id: variant_id.into(),
            uom_id: Nullable::Absent,
        }
    }

    /// Preenche `uom_id`.
    #[must_use]
    #[inline]
    pub fn uom_id(mut self, uom_id: impl Into<Nullable<String>>) -> Self {
        self.uom_id = uom_id.into();
        self
    }
}

string_enum! {
    /// Classe da curva ABC: só documenta os valores, o fio é texto.
    pub enum StockAbcClass {
        A = "A",
        B = "B",
        C = "C",
    }
}

string_enum! {
    /// Critério da curva ABC: só documenta os valores, o fio é texto.
    pub enum StockAbcCriterion {
        ConsumedValue = "consumed_value",
        Quantity = "quantity",
        Margin = "margin",
    }
}

/// Curva ABC apurada para um depósito numa janela de tempo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockAbcCurveDto {
    /// Quando o cálculo foi feito (RFC 3339).
    pub computed_at: DateTime<Utc>,
    /// Critério que ordenou os itens.
    ///
    /// Valores: `quantity`, `margin`, `consumed_value`.
    pub criterion: StockAbcCriterion,
    /// Corte da classe A, em fração acumulada (string decimal).
    #[serde(with = "crate::wire::exact")]
    pub cut_a: Decimal,
    /// Corte da classe B, em fração acumulada (string decimal).
    #[serde(with = "crate::wire::exact")]
    pub cut_b: Decimal,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Quantas variantes entraram na curva.
    pub item_count: i32,
    /// Linhas do documento.
    pub items: Vec<StockAbcEntryDto>,
    /// Soma da métrica de todas as variantes (string decimal).
    #[serde(with = "crate::wire::exact")]
    pub total_metric: Decimal,
    /// Depósito.
    pub warehouse_id: Option<String>,
    /// Fim da janela apurada (AAAA-MM-DD).
    pub window_end: NaiveDate,
    /// Início da janela apurada (AAAA-MM-DD).
    pub window_start: NaiveDate,
}

/// Uma variante na curva ABC, com a classe e o número que a classificou.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockAbcEntryDto {
    /// "A", "B" ou "C".
    pub class: StockAbcClass,
    /// Participação acumulada até esta variante (fração, string decimal).
    #[serde(with = "crate::wire::exact")]
    pub cumulative_share: Decimal,
    /// O número que classificou - guardado porque é ele que explica a classe.
    #[serde(with = "crate::wire::exact")]
    pub metric: Decimal,
    /// Posição na ordenação, a partir de 1.
    pub rank: i32,
    /// Participação da variante no total (fração, string decimal).
    #[serde(with = "crate::wire::exact")]
    pub share: Decimal,
    /// Variante (SKU) do catálogo.
    pub variant_id: String,
}

/// Integração do estoque com a contabilidade da organização: as contas do plano para onde vão as pernas de cada movimento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockAccountingConfigDto {
    /// Variação de custo de aquisição: contrapartida da parte do
    /// documento de custo posterior cuja mercadoria já tinha saído. OPCIONAL.
    pub acquisition_variance_account_id: Option<String>,
    /// Conta de ajuste de inventário; `null` enquanto não configurada.
    pub adjustment_account_id: Option<String>,
    /// Conta de custo da mercadoria vendida (CMV); `null` enquanto não configurada.
    pub cogs_account_id: Option<String>,
    /// Quando o recurso foi ligado (RFC 3339); `null` se nunca foi.
    pub enabled_at: Option<DateTime<Utc>>,
    /// Conta-corrente entre empresas do grupo: a contrapartida da remessa
    /// interempresa (P12). OPCIONAL - quem tem uma organização só nunca remete
    /// para irmã, e exigi-la aqui obrigaria toda empresa a mapear uma conta que
    /// ela não usa. Faltando, a remessa fica visível na fila da E8.
    pub interco_account_id: Option<String>,
    /// As quatro contas do plano do `pay`. Ligar sem todas → FailedPrecondition: não dá para ligar a contabilidade pela metade.
    pub inventory_account_id: Option<String>,
    /// Recurso ligado para a organização.
    pub is_enabled: bool,
    /// Conta de perdas; `null` enquanto não configurada.
    pub loss_account_id: Option<String>,
    /// Contrapartida da devolução ao fornecedor. OPCIONAL pelo mesmo
    /// motivo da `interco_account_id`: sem ela a devolução nasce not_applicable e
    /// nada chega ao razão. Nenhuma das outras cinco serve - cogs diria que a
    /// mercadoria foi vendida, loss que a empresa a perdeu, adjustment que houve
    /// erro de contagem, e as três jogariam o valor no RESULTADO do mês.
    pub supplier_return_account_id: Option<String>,
    /// A wallet do `pay` onde as duas pernas do lançamento se anulam.
    ///
    /// Existe porque `pay_ledger_entries.wallet_id` é obrigatório e o movimento de
    /// estoque NÃO mexe em caixa: ele reclassifica valor entre contas do plano. As
    /// duas pernas vão para a MESMA wallet com sinais opostos, o que satisfaz a
    /// soma-zero do `pay` (I2) e deixa o saldo dela intacto.
    pub wallet_id: Option<String>,
}

string_enum! {
    /// Situação do lançamento contábil: só documenta os valores, o fio é texto.
    pub enum StockAccountingStatus {
        NotApplicable = "not_applicable",
        Pending = "pending",
        Posted = "posted",
        Failed = "failed",
    }
}

/// Política de aquisição da organização: regime de crédito de imposto e critério padrão de rateio das despesas da nota.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockAcquisitionConfigDto {
    /// Critério padrão de rateio de frete, seguro e outras despesas entre as linhas da nota.
    ///
    /// Valores: `by_quantity`, `manual`, `by_value`.
    pub default_expense_allocation: StockExpenseAllocation,
    /// Regime de crédito do imposto recuperável na entrada.
    ///
    /// Valores: `credit`, `no_credit`.
    pub tax_credit_mode: StockTaxCreditMode,
}

string_enum! {
    /// Endereçamento do depósito: só documenta os valores, o fio é texto.
    pub enum StockAddressingMode {
        None = "none",
        Bins = "bins",
    }
}

string_enum! {
    /// Critério de rateio do custo entre as saídas da transformação ou da produção: só documenta os valores, o fio é texto.
    pub enum StockAllocationCriterion {
        MarketValue = "market_value",
        DeclaredShare = "declared_share",
    }
}

/// Divergência entre as camadas de custo e a trilha de movimentos de um item.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockBalanceDiscrepancyDto {
    /// `on_hand - net_movements`. Positivo = camada a mais; negativo =
    /// movimento sem camada (string decimal).
    #[serde(with = "crate::wire::exact")]
    pub difference: Decimal,
    /// `Σ (quantidade × direção)` dos movimentos: o que a trilha justifica
    /// (string decimal).
    #[serde(with = "crate::wire::exact")]
    pub net_movements: Decimal,
    /// `Σ remaining_quantity` das camadas abertas: o que o estoque diz que
    /// existe (string decimal).
    #[serde(with = "crate::wire::exact")]
    pub on_hand: Decimal,
    /// Variante (SKU) do catálogo.
    pub variant_id: String,
    /// Depósito.
    pub warehouse_id: String,
}

/// Saldo de uma variante num depósito. DERIVADO das camadas abertas - nunca lido
/// de uma coluna de saldo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockBalanceDto {
    /// quantity menos as reservas ativas. É o que o PDV pode vender.
    #[serde(with = "crate::wire::exact")]
    pub available: Decimal,
    /// ⚠️ `null` quando o saldo é zero, **nunca** `0`: "custo médio de nada"
    /// é pergunta sem resposta, e um zero contaminaria a próxima entrada sem
    /// custo, que herda o médio.
    #[serde(default, with = "crate::wire::exact")]
    pub average_unit_cost: Option<Decimal>,
    /// Lote; `null` quando o item não é controlado por lote.
    pub lot_id: Option<String>,
    /// Soma das quantidades restantes das camadas abertas, na unidade base.
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Soma de (restante x custo unitário) das camadas abertas.
    #[serde(default, with = "crate::wire::exact")]
    pub total_value: Option<Decimal>,
    /// Variante (SKU) do catálogo.
    pub variant_id: String,
    /// `null` = linha **consolidada** da organização (o cliente pediu o saldo
    /// sem escolher depósito). String vazia diria "depósito de id vazio", que
    /// é o tipo de valor que o front acaba imprimindo na tela.
    pub warehouse_id: Option<String>,
    /// Fração do saldo cujo custo veio de `COST_SOURCE_NONE` (string decimal 0..1).
    /// Visibilidade honesta da qualidade do custo - não é erro, é aviso.
    #[serde(default, with = "crate::wire::exact")]
    pub zero_cost_ratio: Option<Decimal>,
}

/// Página de `StockBalanceDto`, em ordem estável, com o cursor da próxima.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockBalancePageDto {
    /// Os itens desta página.
    pub items: Vec<StockBalanceDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for StockBalancePageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for StockBalancePageDto {
    type Item = StockBalanceDto;
    fn into_items(self) -> Vec<StockBalanceDto> {
        self.items
    }
}

/// Saldo de uma variante (e lote) numa posição endereçada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockBinBalanceDto {
    /// Posição.
    pub bin_id: String,
    /// Lote; `null` quando o item não é controlado por lote.
    pub lot_id: Option<String>,
    /// Caminho materializado da posição (`/A/01/03/B`).
    pub path: String,
    /// Quantidade, em string decimal (nunca float).
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Variante (SKU) do catálogo.
    pub variant_id: String,
}

/// Página de `StockBinBalanceDto`; o cursor vem sempre vazio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockBinBalancePageDto {
    /// Os itens desta página.
    pub items: Vec<StockBinBalanceDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

/// Resultado da conferência entre posições e saldo do depósito.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockBinConsistencyDto {
    /// `true` quando `items` está vazio.
    pub is_consistent: bool,
    /// As divergências encontradas.
    pub items: Vec<StockBinDivergenceDto>,
}

/// Divergência entre o saldo do depósito e a soma das posições.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockBinDivergenceDto {
    /// O que a soma das posições diz (string decimal).
    #[serde(with = "crate::wire::exact")]
    pub binned_quantity: Decimal,
    /// Variante (SKU) do catálogo.
    pub variant_id: String,
    /// Depósito.
    pub warehouse_id: String,
    /// O que o saldo do depósito diz (string decimal).
    #[serde(with = "crate::wire::exact")]
    pub warehouse_quantity: Decimal,
}

/// Posição endereçada de um depósito (rua, prateleira, nível, vão), em árvore.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockBinDto {
    /// Tipo da posição.
    ///
    /// Valores: `storage` (o padrão), `picking`, `bulk`, `receiving`, `shipping`, `quarantine`, `damaged`, `production`, `transit`.
    pub bin_type: StockBinType,
    /// Motivo do bloqueio operacional; `null` quando a posição não está bloqueada.
    pub block_reason: Option<String>,
    /// Bloqueio operacional COM motivo. Os dois andam juntos: bloqueio sem motivo
    /// é bloqueio que ninguém sabe desfazer.
    pub blocked_at: Option<DateTime<Utc>>,
    /// O segmento DESTE nível (`A`, `01`, `03`, `B`), nunca o caminho inteiro.
    pub code: String,
    /// Profundidade na árvore; o topo é 1.
    pub depth: i32,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// `false` = inativado; some das listas, mas o histórico fica.
    pub is_active: bool,
    /// Teto de unidades. ⚠️ Peso e volume dependem de dado que o `catalog`
    /// ainda não guarda.
    #[serde(default, with = "crate::wire::exact")]
    pub max_units: Option<Decimal>,
    /// Nome de exibição.
    pub name: Option<String>,
    /// O nível acima. Vazio no topo da árvore.
    pub parent_id: Option<String>,
    /// Caminho materializado (`/A/01/03/B`), DERIVADO. ⚠️ Nunca digitado: caminho
    /// digitado é caminho que um dia discorda do pai, e a busca por prefixo passa
    /// a mentir sem dar erro.
    pub path: String,
    /// Ordem de percurso da separação: a lista sai na ordem do galpão, não na
    /// ordem em que o pedido foi digitado. Vazio = sem preferência.
    pub pick_sequence: Option<i32>,
    /// A posição só aceita um lote por vez.
    pub single_lot: bool,
    /// A posição só aceita uma variante por vez.
    pub single_variant: bool,
    /// Depósito.
    pub warehouse_id: String,
}

/// O nome de um nível da árvore de posições ("Rua", "Prateleira").
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockBinLevelDto {
    /// Profundidade a que o nome se aplica; o topo é 1.
    pub depth: i32,
    /// Nome do nível.
    pub label: String,
}

/// Página de `StockBinLevelDto`; o vocabulário cabe numa resposta e o cursor vem sempre vazio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockBinLevelPageDto {
    /// Os itens desta página.
    pub items: Vec<StockBinLevelDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

/// Entrada ou saída de quantidade numa posição endereçada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockBinMovementDto {
    /// Posição movimentada.
    pub bin_id: String,
    /// Quando foi registrado (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// `1` entrou na posição, `-1` saiu.
    pub direction: i32,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Lote; `null` quando o item não é controlado por lote.
    pub lot_id: Option<String>,
    /// O movimento de estoque que originou. Vazio na MUDANÇA DE POSIÇÃO, que não
    /// move valor e por isso não é movimento de estoque.
    pub movement_id: Option<String>,
    /// Quando o fato aconteceu (RFC 3339), que pode ser antes do registro.
    pub occurred_at: DateTime<Utc>,
    /// Quantidade, em string decimal (nunca float).
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// As duas pernas de uma mudança de posição.
    pub relocation_pair_id: Option<String>,
    /// Número de série; `null` quando o item não é serializado.
    pub serial_id: Option<String>,
    /// Variante (SKU) do catálogo.
    pub variant_id: String,
    /// Depósito.
    pub warehouse_id: String,
}

/// Página de `StockBinMovementDto`; o cursor vem sempre vazio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockBinMovementPageDto {
    /// Os itens desta página.
    pub items: Vec<StockBinMovementDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

/// Página de `StockBinDto`; a árvore cabe numa resposta e o cursor vem sempre vazio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockBinPageDto {
    /// Os itens desta página.
    pub items: Vec<StockBinDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

string_enum! {
    /// Tipo da posição endereçada: só documenta os valores, o fio é texto.
    pub enum StockBinType {
        Storage = "storage",
        Picking = "picking",
        Bulk = "bulk",
        Receiving = "receiving",
        Shipping = "shipping",
        Quarantine = "quarantine",
        Damaged = "damaged",
        Production = "production",
        Transit = "transit",
    }
}

/// Resultado da conferência entre camadas de custo e movimentos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockConsistencyDto {
    /// `true` quando `items` está vazio. Redundante de propósito: uma lista
    /// vazia não distingue "conferi e fecha" de "não consegui conferir".
    pub is_consistent: bool,
    /// As divergências encontradas.
    pub items: Vec<StockBalanceDiscrepancyDto>,
    /// `true` quando o teto de linhas foi atingido e há mais divergência do
    /// que a resposta cabe.
    pub truncated: bool,
}

/// Documento de custo posterior e como ele se dividiu entre o que
/// ainda estava em estoque e o que já tinha saído.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockCostAdjustmentDto {
    /// Lançamento da parte do resultado: `not_applicable`, `pending`,
    /// `posted` ou `failed`.
    pub accounting_status: StockAccountingStatus,
    /// Critério de rateio entre as linhas.
    pub allocation: StockExpenseAllocation,
    /// Valor impresso no documento, sempre positivo.
    #[serde(default, with = "crate::wire::exact")]
    pub amount: Option<Decimal>,
    /// Transportador ou seguradora.
    pub carrier_person_id: Option<String>,
    /// Quando foi lançado (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Quem lançou.
    pub created_by: Option<String>,
    /// Moeda do recebimento.
    pub currency: String,
    /// Chave do CT-e, número do documento ou referência do acordo.
    pub document_ref: String,
    /// Id do documento.
    pub id: String,
    /// `freight`, `insurance`, `other` ou `discount`.
    pub kind: StockCostAdjustmentKind,
    /// Referência do lançamento no razão, quando lançado.
    pub ledger_entry_ref: Option<String>,
    /// A parte de cada linha do recebimento.
    pub lines: Vec<StockCostAdjustmentLineDto>,
    /// Observação.
    pub note: Option<String>,
    /// Data do documento (`AAAA-MM-DD`).
    pub occurred_on: NaiveDate,
    /// Título a pagar sugerido ao `pay` para este documento:
    /// nulo enquanto ninguém pediu, e sempre nulo no abatimento, que não é
    /// dívida.
    pub payable_id: Option<String>,
    /// Recebimento a que o documento pertence.
    pub receipt_id: String,
    /// Valor com sinal que mudou o custo do que ainda estava em estoque.
    #[serde(default, with = "crate::wire::exact")]
    pub to_inventory: Option<Decimal>,
    /// Valor com sinal que foi ao resultado (variação de custo de aquisição),
    /// porque a mercadoria já tinha saído.
    #[serde(default, with = "crate::wire::exact")]
    pub to_result: Option<Decimal>,
}

string_enum! {
    /// Tipo do documento de ajuste de custo: só documenta os valores, o fio é texto.
    pub enum StockCostAdjustmentKind {
        Freight = "freight",
        Insurance = "insurance",
        Other = "other",
        Discount = "discount",
    }
}

/// Uma camada de custo que o documento posterior mudou.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockCostAdjustmentLayerDto {
    /// Camada.
    pub cost_layer_id: String,
    /// Quantidade que ainda estava na camada.
    #[serde(with = "crate::wire::exact")]
    pub remaining_quantity: Decimal,
    /// Valor que a camada recebeu.
    #[serde(default, with = "crate::wire::exact")]
    pub to_inventory: Option<Decimal>,
    /// Custo unitário depois do documento.
    #[serde(default, with = "crate::wire::exact")]
    pub unit_cost_after: Option<Decimal>,
    /// Custo unitário antes do documento.
    #[serde(default, with = "crate::wire::exact")]
    pub unit_cost_before: Option<Decimal>,
}

/// A parte de uma linha do recebimento num documento de custo posterior.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockCostAdjustmentLineDto {
    /// Valor com sinal da linha.
    #[serde(default, with = "crate::wire::exact")]
    pub amount: Option<Decimal>,
    /// As camadas que mudaram de custo.
    pub layers: Vec<StockCostAdjustmentLayerDto>,
    /// Linha do recebimento.
    pub receipt_item_id: String,
    /// Parte que encareceu (ou barateou) o estoque.
    #[serde(default, with = "crate::wire::exact")]
    pub to_inventory: Option<Decimal>,
    /// Parte que foi ao resultado.
    #[serde(default, with = "crate::wire::exact")]
    pub to_result: Option<Decimal>,
}

/// Os documentos de custo posterior de um recebimento, do mais antigo ao mais novo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockCostAdjustmentListDto {
    /// No máximo 50 por recebimento.
    pub items: Vec<StockCostAdjustmentDto>,
}

/// Método de custeio de um produto (a família, não a variante).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockCostingConfigDto {
    /// `false` = já existe movimento, e a **E6** trava a troca. O front usa
    /// isto para desabilitar o campo com explicação, em vez de deixar o
    /// usuário salvar e levar erro.
    pub is_changeable: bool,
    /// Método de custeio.
    ///
    /// Valores: `fifo`, `average`.
    pub method: StockCostingMethod,
    /// Vazio = o default do tenant.
    pub product_id: Option<String>,
}

string_enum! {
    /// Método de custeio: só documenta os valores, o fio é texto.
    pub enum StockCostingMethod {
        Average = "average",
        Fifo = "fifo",
    }
}

/// O valor de um campo personalizado, na forma que o `data_type` anuncia.
///
/// Texto para `text`, `number` (string decimal), `date` (AAAA-MM-DD) e
/// `select` (id da opção); booleano só para `bool`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(clippy::large_enum_variant)]
#[serde(untagged)]
pub enum StockCustomValue {
    /// Texto, número decimal, data ou id da opção.
    Text(String),
    /// Campo `bool`.
    Flag(bool),
}

/// ─────────────────────────────────────────────────────────────────────────────
/// Entrada automática por DF-e
/// ─────────────────────────────────────────────────────────────────────────────
/// A adesão de UMA organização ao recebimento automático.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockDfeIngestionConfigDto {
    /// Desde quando está ligada (RFC 3339); `null` quando desligada.
    pub enabled_at: Option<DateTime<Utc>>,
    /// Recurso ligado para a organização.
    pub is_enabled: bool,
    /// Telemetria de atraso: e o que distingue "nao chegou nota" de "a
    /// varredura parou de rodar", duas telas identicas e dois problemas
    /// opostos.
    pub last_document_id: Option<String>,
    /// Última varredura (RFC 3339); `null` quando nunca rodou.
    pub last_run_at: Option<DateTime<Utc>>,
    /// CNPJ interessado na distribuição DF-e do `fiscal` (14 dígitos).
    ///
    /// É ele que amarra os dois lados: `fsc_dfe_documents` não tem
    /// `organization_id`, e é o CNPJ do destinatário que diz de qual empresa do
    /// grupo é a nota. Sem ele, a matriz abriria o recebimento da nota da filial.
    pub recipient_cnpj: Option<String>,
    /// Depósito de destino. Vazio = o Principal da organização, resolvido na hora.
    pub warehouse_id: Option<String>,
}

string_enum! {
    /// Critério de rateio de despesa entre as linhas: só documenta os valores, o fio é texto.
    pub enum StockExpenseAllocation {
        ByValue = "by_value",
        ByQuantity = "by_quantity",
        Manual = "manual",
    }
}

string_enum! {
    /// Obrigação de documento fiscal: só documenta os valores, o fio é texto.
    pub enum StockFiscalStatus {
        NotApplicable = "not_applicable",
        Pending = "pending",
        Issued = "issued",
        Waived = "waived",
    }
}

/// Inventário (contagem física) de um depósito, com as linhas contadas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockInventoryDto {
    /// Rua contada; `null` = o depósito inteiro.
    pub bin_path_prefix: Option<String>,
    /// Contado por posição (depósito endereçado): cada linha traz a posição,
    /// e o ajuste mexe no depósito e na prateleira juntos.
    pub by_bin: bool,
    /// Por que a contagem foi abandonada. Vazio quando nao houve cancelamento.
    pub cancel_reason: Option<String>,
    /// Contar e efetivar são autoridades separadas: o intervalo entre estas
    /// duas datas é a janela de conferência.
    pub counted_at: Option<DateTime<Utc>>,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Linhas do documento.
    pub items: Vec<StockInventoryItemDto>,
    /// Observacao de quem abriu a contagem.
    pub note: Option<String>,
    /// Quando foi efetivado (RFC 3339); `null` enquanto não efetivado.
    pub posted_at: Option<DateTime<Utc>>,
    /// Abrangência da contagem.
    ///
    /// Valores: `full`, `partial`.
    pub scope: StockInventoryScope,
    /// Abertura do inventário (RFC 3339): é quando as quantidades do sistema foram congeladas.
    pub started_at: DateTime<Utc>,
    /// Estado do registro.
    ///
    /// Valores: `open`, `counted`, `posted`, `cancelled`.
    pub status: StockInventoryStatus,
    /// Depósito.
    pub warehouse_id: String,
}

/// Uma linha do inventário: o saldo congelado na abertura e o que foi contado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockInventoryItemDto {
    /// Movimento de ajuste gerado ao efetivar.
    pub adjustment_movement_id: Option<String>,
    /// Posição contada, em inventário por posição (depósito endereçado);
    /// `null` fora do endereçamento.
    pub bin_id: Option<String>,
    /// Caminho da posição (`/A/01/03`), para a equipe achar a prateleira.
    pub bin_path: Option<String>,
    /// `null` = ainda não contado, diferente de contado e zero.
    #[serde(default, with = "crate::wire::exact")]
    pub counted_quantity: Option<Decimal>,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Lote; `null` quando o item não é controlado por lote.
    pub lot_id: Option<String>,
    /// A explicação da divergência mora aqui e em nenhum outro lugar: sem
    /// ela a tela mostra uma diferença de quantidade sem causa.
    pub note: Option<String>,
    /// Congelado na abertura: é contra ESTE número que a contagem diverge, e
    /// não contra o saldo de agora, que se mexeu enquanto se contava.
    #[serde(with = "crate::wire::exact")]
    pub system_quantity: Decimal,
    /// Variante (SKU) do catálogo.
    pub variant_id: String,
}

/// Página de `StockInventoryDto`, em ordem estável, com o cursor da próxima.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockInventoryPageDto {
    /// Os itens desta página.
    pub items: Vec<StockInventoryDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for StockInventoryPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for StockInventoryPageDto {
    type Item = StockInventoryDto;
    fn into_items(self) -> Vec<StockInventoryDto> {
        self.items
    }
}

string_enum! {
    /// Abrangência do inventário: só documenta os valores, o fio é texto.
    pub enum StockInventoryScope {
        Full = "full",
        Partial = "partial",
    }
}

string_enum! {
    /// Situação do inventário: só documenta os valores, o fio é texto.
    pub enum StockInventoryStatus {
        Open = "open",
        Counted = "counted",
        Posted = "posted",
        Cancelled = "cancelled",
    }
}

/// Um valor de campo personalizado de lote preenchido.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockLotCustomValueDto {
    /// `text`, `number`, `date`, `bool` ou `select`: diz a forma de `value`.
    pub data_type: StockLotFieldType,
    /// Código do campo; `null` quando o catálogo não define mais o campo, e a
    /// linha fica para não esconder um valor gravado.
    pub field_code: Option<String>,
    /// Campo (definição do catálogo).
    pub field_id: String,
    /// O valor, na forma que `data_type` anuncia.
    pub value: StockCustomValue,
}

/// Os valores de campos personalizados de um lote, como ficaram gravados.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockLotCustomValuesDto {
    /// Os valores preenchidos.
    pub values: Vec<StockLotCustomValueDto>,
}

/// Lote de uma variante, com datas, saldo e campos personalizados.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockLotDto {
    /// Código curto, único no escopo.
    pub code: String,
    /// O formulário personalizado do lote. A definição é do
    /// catálogo; aqui vem só o que foi preenchido.
    pub custom_values: Vec<StockLotCustomValueDto>,
    /// Data de validade (AAAA-MM-DD); `null` quando não há.
    pub expires_on: Option<NaiveDate>,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Vencido não sai por venda, só por perda. O front usa isto para
    /// separar as duas coisas na tela em vez de deixar o usuário tentar.
    pub is_expired: bool,
    /// Data de fabricação (AAAA-MM-DD); `null` quando não há.
    pub manufactured_on: Option<NaiveDate>,
    /// Recebimento que criou o lote; `null` quando nasceu por outro caminho.
    pub origin_receipt_id: Option<String>,
    /// Data de compra (AAAA-MM-DD); `null` quando não há.
    pub purchased_on: Option<NaiveDate>,
    /// Saldo remanescente deste lote, na unidade base.
    #[serde(with = "crate::wire::exact")]
    pub quantity_on_hand: Decimal,
    /// Fornecedor (pessoa do cadastro).
    pub supplier_person_id: Option<String>,
    /// Variante (SKU) do catálogo.
    pub variant_id: String,
}

string_enum! {
    /// Forma do valor de um campo personalizado do lote: só documenta os valores, o fio é texto.
    pub enum StockLotFieldType {
        Text = "text",
        Number = "number",
        Date = "date",
        Bool = "bool",
        Select = "select",
    }
}

/// Página de `StockLotDto`, em ordem estável, com o cursor da próxima.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockLotPageDto {
    /// Os itens desta página.
    pub items: Vec<StockLotDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for StockLotPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for StockLotPageDto {
    type Item = StockLotDto;
    fn into_items(self) -> Vec<StockLotDto> {
        self.items
    }
}

/// Rastreio de um lote: o lote e todo movimento que o tocou.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockLotTraceDto {
    /// O lote.
    pub lot: Option<StockLotDto>,
    /// Todo movimento que tocou o lote, do recebimento à saída. É o que
    /// responde "quem comprou o lote X" numa vigilância sanitária.
    pub movements: Vec<StockMovementDto>,
}

/// Consumo de uma camada de custo por um movimento de saída.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockMovementAllocationDto {
    /// Camada de custo consumida.
    pub cost_layer_id: String,
    /// RFC 3339. Quando a camada consumida entrou no estoque (a chave do PEPS).
    pub layer_entered_at: Option<String>,
    /// Do lote de onde saiu, quando houver. Serve o rastreio de recall.
    pub lot_id: Option<String>,
    /// Quantidade consumida da camada, em string decimal.
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Congelado no consumo - o custo daquela camada naquele momento.
    #[serde(default, with = "crate::wire::exact")]
    pub unit_cost: Option<Decimal>,
}

/// Movimento de estoque: o fato append-only que muda saldo e custo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockMovementDto {
    /// Situação do lançamento contábil do movimento.
    ///
    /// Valores: `not_applicable`, `pending`, `posted`, `failed`.
    pub accounting_status: StockAccountingStatus,
    /// De quais camadas saiu e a que custo - é o que torna o CMV auditável. Vazio numa entrada.
    pub allocations: Vec<StockMovementAllocationDto>,
    /// ⚠️: `true` quer dizer "não sei", não "nenhuma". A lista vem
    /// de uma releitura feita DEPOIS de o movimento estar gravado; quando
    /// ela falha, a lista vazia seria idêntica à de uma entrada, que não
    /// consome camada. Quem exibe o CMV precisa reconsultar em vez de
    /// mostrar "sem custo".
    pub allocations_unavailable: bool,
    /// Cópia CONGELADA do centro de custo do depósito no instante do
    /// movimento: é com ele que as duas pernas do lançamento foram ao razão.
    /// Reapontar o depósito hoje não muda este campo em movimento nenhum.
    pub cost_center_id: Option<String>,
    /// Quando foi registrado (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Usuário que registrou; `null` quando foi o sistema.
    pub created_by: Option<String>,
    /// `1` entra, `-1` sai. O sinal mora AQUI e nunca na quantidade - uma
    /// quantidade negativa espalhada pelo dado transforma todo `SUM` numa
    /// armadilha.
    pub direction: i32,
    /// Id do documento no `fiscal`, quando `fiscal_status = issued`.
    pub fiscal_document_id: Option<String>,
    /// Obrigação de documento fiscal (P12); `not_applicable` em tudo que não é a perna de saída de uma remessa entre CNPJs do grupo, e `null` quando o serviço não informou.
    pub fiscal_status: Option<StockFiscalStatus>,
    /// Motivo, quando `fiscal_status = waived`.
    pub fiscal_waiver_reason: Option<String>,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Id do lançamento no `pay`, quando contabilizado.
    pub ledger_entry_ref: Option<String>,
    /// Lote; `null` quando o item não é controlado por lote.
    pub lot_id: Option<String>,
    /// Tipo do movimento.
    ///
    /// Valores: `entry`, `exit`, `transfer_out`, `transfer_in`, `adjustment`, `loss`, `write_off`, `supplier_return`, `transform_out`, `transform_in`, `sale_return`.
    pub movement_type: StockMovementType,
    /// Observação livre; `null` quando não há.
    pub note: Option<String>,
    /// ⚠️ Duas datas, duas perguntas. `occurred_at` é quando o fato
    /// aconteceu (competência, demanda, fila do PEPS); `created_at` é quando
    /// foi registrado. É a diferença entre as duas que prova um lançamento
    /// feito depois do fechamento do mês.
    pub occurred_at: DateTime<Utc>,
    /// Referência do documento de origem; `null` quando não há.
    pub origin_ref: Option<String>,
    /// Tipo do documento que originou o movimento.
    ///
    /// Valores: `manual`, `receipt`, `sale`, `pdv`, `inventory`, `transfer`, `reversal`, `supplier_return`, `transformation`, `external_sync`, `transfer_order`.
    pub origin_type: StockOriginType,
    /// Sempre positiva, SEMPRE na unidade base (o servidor já converteu).
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Preenchido quando este movimento estorna outro.
    pub reverses_movement_id: Option<String>,
    /// Número de série; `null` quando o item não é serializado.
    pub serial_id: Option<String>,
    /// As duas pernas de uma transferência compartilham este id.
    pub transfer_pair_id: Option<String>,
    /// Na saída é o **CMV apurado**, derivado das camadas consumidas.
    #[serde(default, with = "crate::wire::exact")]
    pub unit_cost: Option<Decimal>,
    /// Variante (SKU) do catálogo.
    pub variant_id: String,
    /// Depósito.
    pub warehouse_id: String,
}

/// Página de `StockMovementDto`, em ordem estável, com o cursor da próxima.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockMovementPageDto {
    /// Os itens desta página.
    pub items: Vec<StockMovementDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for StockMovementPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for StockMovementPageDto {
    type Item = StockMovementDto;
    fn into_items(self) -> Vec<StockMovementDto> {
        self.items
    }
}

string_enum! {
    /// Tipo do movimento de estoque: só documenta os valores, o fio é texto.
    pub enum StockMovementType {
        Entry = "entry",
        Exit = "exit",
        TransferOut = "transfer_out",
        TransferIn = "transfer_in",
        Adjustment = "adjustment",
        Loss = "loss",
        WriteOff = "write_off",
        SupplierReturn = "supplier_return",
        TransformOut = "transform_out",
        TransformIn = "transform_in",
        SaleReturn = "sale_return",
    }
}

string_enum! {
    /// Documento que originou o movimento ou a reserva: só documenta os valores, o fio é texto.
    pub enum StockOriginType {
        Manual = "manual",
        Receipt = "receipt",
        Sale = "sale",
        Pdv = "pdv",
        Inventory = "inventory",
        Transfer = "transfer",
        Reversal = "reversal",
        SupplierReturn = "supplier_return",
        Transformation = "transformation",
        ExternalSync = "external_sync",
        TransferOrder = "transfer_order",
    }
}

/// Uma nota recebida que ainda não virou recebimento, com o motivo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockPendingInboundDocumentDto {
    /// Chave de acesso (`chNFe`).
    pub access_key: Option<String>,
    /// Documento no `fiscal`.
    pub fiscal_document_id: Option<String>,
    /// Emissão (RFC 3339); `null` quando o documento não traz.
    pub issued_at: Option<DateTime<Utc>>,
    /// Por que ainda não virou recebimento. Ver `PendingInboundReason`.
    ///
    /// Valores: `summary_only`, `not_ingested`.
    pub reason: StockPendingInboundReason,
    /// CNPJ/CPF do emitente terceiro, cru.
    pub supplier_doc: Option<String>,
    /// Razão social do emitente, como veio na nota.
    pub supplier_name: Option<String>,
    /// `vNF` (decimal em texto; `null` quando o documento não traz).
    #[serde(default, with = "crate::wire::exact")]
    pub total_amount: Option<Decimal>,
}

/// Página de `StockPendingInboundDocumentDto`, em ordem estável, com o cursor da próxima.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockPendingInboundDocumentPageDto {
    /// Os itens desta página.
    pub items: Vec<StockPendingInboundDocumentDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for StockPendingInboundDocumentPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for StockPendingInboundDocumentPageDto {
    type Item = StockPendingInboundDocumentDto;
    fn into_items(self) -> Vec<StockPendingInboundDocumentDto> {
        self.items
    }
}

string_enum! {
    /// Por que a nota de entrada ainda não virou recebimento: só documenta os valores, o fio é texto.
    pub enum StockPendingInboundReason {
        SummaryOnly = "summary_only",
        NotIngested = "not_ingested",
    }
}

string_enum! {
    /// Origem dos parâmetros da política de reposição: só documenta os valores, o fio é texto.
    pub enum StockPolicySource {
        Manual = "manual",
        Computed = "computed",
    }
}

/// Lote de vendas ou devoluções de um PDV, gravado de uma vez.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockPosBatchDto {
    /// Quando foi registrado (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Referência do terminal (cupom, sessão); `null` quando não informada.
    pub external_ref: Option<String>,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Chave de idempotência enviada na criação; `null` quando não houve.
    pub idempotency_key: String,
    /// sale | return.
    pub kind: StockPosBatchKind,
    /// Os movimentos que este lote gerou, na ordem em que foram gravados.
    pub movement_ids: Vec<String>,
    /// A data do TERMINAL (RFC 3339).
    pub occurred_at: DateTime<Utc>,
    /// Organização dona do registro (Snowflake).
    pub organization_id: String,
    /// Lote de venda que esta devolução desfaz; `null` em venda.
    pub original_batch_id: Option<String>,
    /// Só em `return` de pedido: a origem da venda.
    pub original_sale_ref: Option<String>,
    /// Só em `return`.
    pub return_lines: Vec<StockPosReturnLineDto>,
    /// Depósito.
    pub warehouse_id: String,
}

string_enum! {
    /// Tipo do lote do PDV: só documenta os valores, o fio é texto.
    pub enum StockPosBatchKind {
        Sale = "sale",
        Return = "return",
    }
}

/// Uma linha de devolução gravada, com o custo congelado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockPosReturnLineDto {
    /// Movimento de entrada que a devolução gerou.
    pub entry_movement_id: String,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Quantidade, em string decimal (nunca float).
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Movimento de venda devolvido.
    pub sale_movement_id: String,
    /// Σ (quantidade × custo) das alocações restauradas.
    #[serde(with = "crate::wire::exact")]
    pub total_cost: Decimal,
}

string_enum! {
    /// Situação da operação da ordem de produção: só documenta os valores, o fio é texto.
    pub enum StockProductionOperationStatus {
        Pending = "pending",
        Started = "started",
        Done = "done",
    }
}

string_enum! {
    /// Por que o pedido automático parou: só documenta os valores, o fio é texto.
    pub enum StockPurchaseAutoError {
        AboveCeiling = "above_ceiling",
        Rejected = "rejected",
        SupplierWithoutEmail = "supplier_without_email",
        GaveUp = "gave_up",
        Refused = "refused",
    }
}

/// A compra automática do estoque baixo da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockPurchaseAutomationDto {
    /// O pedido automático aprovado vai sozinho ao fornecedor por e-mail.
    pub auto_send: bool,
    /// O pedido automático vai sozinho à alçada.
    pub auto_submit: bool,
    /// Centro de custo do pedido automático; `null` sem centro.
    pub cost_center_id: Option<String>,
    /// Acima deste total o pedido automático não é submetido; `null` sem teto.
    #[serde(default, with = "crate::wire::exact")]
    pub max_order_amount: Option<Decimal>,
    /// `off`, `request` (o aviso vira requisição) ou `order` (vira pedido com
    /// o fornecedor preferido).
    pub mode: StockPurchaseAutomationMode,
    /// Condição de pagamento do pedido automático, em dias por parcela.
    pub payment_term_days: Vec<i32>,
    /// Para onde o fornecedor responde; `null` sem endereço.
    pub reply_to: Option<String>,
    /// Quando (RFC 3339); `null` nunca gravada.
    pub updated_at: Option<DateTime<Utc>>,
    /// Quem gravou por último; `null` nunca gravada.
    pub updated_by: Option<String>,
}

string_enum! {
    /// O que a compra automática faz com o aviso de reposição: só documenta os valores, o fio é texto.
    pub enum StockPurchaseAutomationMode {
        Off = "off",
        Request = "request",
        Order = "order",
    }
}

/// Divergência entre o recebimento e o pedido de compra vinculado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockPurchaseDivergenceDto {
    /// O que chegou; `null` quando não se aplica.
    #[serde(default, with = "crate::wire::exact")]
    pub actual: Option<Decimal>,
    /// O que o pedido previa; `null` quando não se aplica.
    #[serde(default, with = "crate::wire::exact")]
    pub expected: Option<Decimal>,
    /// not_ordered | quantity | price.
    pub kind: StockPurchaseDivergenceKind,
    /// Posição da linha no documento, a partir de 1.
    pub line_number: i32,
    /// Linha do recebimento divergente.
    pub receipt_item_id: String,
}

string_enum! {
    /// Tipo de divergência entre recebimento e pedido: só documenta os valores, o fio é texto.
    pub enum StockPurchaseDivergenceKind {
        NotOrdered = "not_ordered",
        Quantity = "quantity",
        Price = "price",
    }
}

/// Tolerâncias do confronto entre recebimento e pedido de compra.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockPurchaseMatchConfigDto {
    /// Tolerância de preço, em percentual de 0 a 100 (string decimal).
    #[serde(with = "crate::wire::exact")]
    pub price_tolerance_pct: Decimal,
    /// Tolerância de quantidade, em percentual de 0 a 100 (string decimal).
    #[serde(with = "crate::wire::exact")]
    pub quantity_tolerance_pct: Decimal,
}

/// ─────────────────────────────────────────────────────────────────────────────
/// Pedido de compra
/// ─────────────────────────────────────────────────────────────────────────────
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockPurchaseOrderDto {
    /// Instância da alçada no `pay`. Vazio sem fluxo.
    pub approval_instance_id: Option<String>,
    /// Quando a alçada aprovou (RFC 3339); `null` enquanto não aprovado.
    pub approved_at: Option<DateTime<Utc>>,
    /// Por que o pedido automático parou: `above_ceiling`, `rejected`,
    /// `supplier_without_email`, `gave_up` ou `refused`; `null` sem parada.
    pub auto_error: Option<StockPurchaseAutoError>,
    /// Próximo passo da fila automática (RFC 3339); `null` fora da fila.
    pub auto_next_at: Option<DateTime<Utc>>,
    /// Pedido automático: aprovado, vai sozinho ao fornecedor.
    pub auto_send: bool,
    /// Pedido automático: vai sozinho à alçada.
    pub auto_submit: bool,
    /// Pedido automático feito ao fornecedor reserva porque o preferido não
    /// tinha condição vigente.
    pub backup_supplier: bool,
    /// Motivo do cancelamento; `null` se não foi cancelado.
    pub cancel_reason: Option<String>,
    /// Quando foi cancelado (RFC 3339); `null` se não foi.
    pub cancelled_at: Option<DateTime<Utc>>,
    /// Quando foi encerrado (RFC 3339); `null` enquanto aberto.
    pub closed_at: Option<DateTime<Utc>>,
    /// Centro de custo; `null` quando a empresa não separa custo por frente.
    pub cost_center_id: Option<String>,
    /// Quando foi registrado (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Usuário que registrou; `null` quando foi o sistema.
    pub created_by: Option<String>,
    /// Data prevista de entrega (AAAA-MM-DD); `null` quando não informada.
    pub expected_date: Option<NaiveDate>,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Chave de idempotência enviada na criação; `null` quando não houve.
    pub idempotency_key: Option<String>,
    /// Linhas do documento.
    pub items: Vec<StockPurchaseOrderItemDto>,
    /// Observação livre; `null` quando não há.
    pub note: Option<String>,
    /// O número curto, que o fornecedor digita no `xPed` da nota.
    #[serde(with = "crate::wire::exact")]
    pub number: i64,
    /// Organização dona do registro (Snowflake).
    pub organization_id: String,
    /// `manual` ou `replenishment` (compra automática do estoque baixo).
    pub origin: StockPurchaseOrderOrigin,
    /// Dias depois da efetivação, um por parcela. Vazio = à vista.
    pub payment_term_days: Vec<i32>,
    /// Última rejeição na alçada; o pedido volta a rascunho.
    pub rejected_at: Option<DateTime<Utc>>,
    /// Quando foi enviado ao fornecedor (RFC 3339); `null` enquanto não enviado.
    pub sent_at: Option<DateTime<Utc>>,
    /// Quem enviou ao fornecedor; `null` enquanto não enviado.
    pub sent_by: Option<String>,
    /// draft | pending_approval | approved | sent | partially_received |
    /// received | closed | cancelled.
    pub status: StockPurchaseOrderStatus,
    /// Quando foi submetido à alçada (RFC 3339); `null` enquanto rascunho.
    pub submitted_at: Option<DateTime<Utc>>,
    /// Quem submeteu à alçada; `null` enquanto rascunho.
    pub submitted_by: Option<String>,
    /// Fornecedor (pessoa do cadastro).
    pub supplier_person_id: String,
    /// Total, em string decimal; `null` quando não se aplica.
    #[serde(default, with = "crate::wire::exact")]
    pub total_amount: Option<Decimal>,
    /// Depósito.
    pub warehouse_id: String,
}

/// Uma linha do pedido de compra.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockPurchaseOrderItemDto {
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Posição da linha no documento, a partir de 1.
    pub line_number: i32,
    /// Quantidade que ainda falta receber, em string decimal.
    #[serde(with = "crate::wire::exact")]
    pub pending_quantity: Decimal,
    /// Unidade base, string decimal.
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Quantidade já recebida, em string decimal.
    #[serde(with = "crate::wire::exact")]
    pub received_quantity: Decimal,
    /// Por unidade base.
    #[serde(with = "crate::wire::exact")]
    pub unit_price: Decimal,
    /// Variante (SKU) do catálogo.
    pub variant_id: String,
}

/// Pedidos de compra candidatos a um recebimento, sem paginação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockPurchaseOrderListDto {
    /// Os pedidos.
    pub items: Vec<StockPurchaseOrderDto>,
}

string_enum! {
    /// Origem do pedido de compra: só documenta os valores, o fio é texto.
    pub enum StockPurchaseOrderOrigin {
        Manual = "manual",
        Replenishment = "replenishment",
    }
}

/// Página de `StockPurchaseOrderDto`, em ordem estável, com o cursor da próxima.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockPurchaseOrderPageDto {
    /// Os itens desta página.
    pub items: Vec<StockPurchaseOrderDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for StockPurchaseOrderPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for StockPurchaseOrderPageDto {
    type Item = StockPurchaseOrderDto;
    fn into_items(self) -> Vec<StockPurchaseOrderDto> {
        self.items
    }
}

string_enum! {
    /// Situação do pedido de compra: só documenta os valores, o fio é texto.
    pub enum StockPurchaseOrderStatus {
        Draft = "draft",
        PendingApproval = "pending_approval",
        Approved = "approved",
        Sent = "sent",
        PartiallyReceived = "partially_received",
        Received = "received",
        Closed = "closed",
        Cancelled = "cancelled",
    }
}

/// Requisição de compra: a necessidade, antes de cotação e pedido.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockPurchaseRequestDto {
    /// Motivo do cancelamento; `null` se não foi cancelado.
    pub cancel_reason: Option<String>,
    /// Quando foi cancelado (RFC 3339); `null` se não foi.
    pub cancelled_at: Option<DateTime<Utc>>,
    /// Quando foi registrado (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Usuário que registrou; `null` quando foi o sistema.
    pub created_by: Option<String>,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Chave de idempotência enviada na criação; `null` quando não houve.
    pub idempotency_key: Option<String>,
    /// Linhas do documento.
    pub items: Vec<StockPurchaseRequestItemDto>,
    /// Data em que o material é necessário (AAAA-MM-DD); `null` quando não informada.
    pub needed_by: Option<String>,
    /// Número sequencial do documento na organização.
    #[serde(with = "crate::wire::exact")]
    pub number: i64,
    /// Quando virou pedido (RFC 3339); `null` enquanto não virou.
    pub ordered_at: Option<DateTime<Utc>>,
    /// Organização dona do registro (Snowflake).
    pub organization_id: String,
    /// manual | replenishment | mrp (aberta pelo MRP da produção).
    pub origin: StockPurchaseRequestOrigin,
    /// Pedido de compra vinculado; `null` quando não há.
    pub purchase_order_id: Option<String>,
    /// Cotação aberta a partir da requisição; `null` quando não há.
    pub quotation_id: Option<String>,
    /// Motivo informado.
    pub reason: Option<String>,
    /// open | quoting | ordered | cancelled.
    pub status: StockPurchaseRequestStatus,
    /// Depósito.
    pub warehouse_id: String,
}

/// Uma linha da requisição de compra.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockPurchaseRequestItemDto {
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Posição da linha no documento, a partir de 1.
    pub line_number: i32,
    /// Unidade base, string decimal.
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Variante (SKU) do catálogo.
    pub variant_id: String,
}

/// Requisição que virou pedido de compra, e o pedido gerado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct StockPurchaseRequestOrderedDto {
    /// O pedido de compra gerado, em rascunho.
    pub order: Option<StockPurchaseOrderDto>,
    /// A requisição, já `ordered`.
    pub request: Option<StockPurchaseRequestDto>,
}

string_enum! {
    /// Origem da requisição de compra: só documenta os valores, o fio é texto.
    pub enum StockPurchaseRequestOrigin {
        Manual = "manual",
        Replenishment = "replenishment",
        Mrp = "mrp",
    }
}

/// Página de `StockPurchaseRequestDto`, em ordem estável, com o cursor da próxima.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockPurchaseRequestPageDto {
    /// Os itens desta página.
    pub items: Vec<StockPurchaseRequestDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for StockPurchaseRequestPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for StockPurchaseRequestPageDto {
    type Item = StockPurchaseRequestDto;
    fn into_items(self) -> Vec<StockPurchaseRequestDto> {
        self.items
    }
}

string_enum! {
    /// Situação da requisição de compra: só documenta os valores, o fio é texto.
    pub enum StockPurchaseRequestStatus {
        Open = "open",
        Quoting = "quoting",
        Ordered = "ordered",
        Cancelled = "cancelled",
    }
}

/// Cotação adjudicada e os pedidos gerados.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockQuotationAwardDto {
    /// Um pedido em rascunho por fornecedor vencedor.
    pub orders: Vec<StockPurchaseOrderDto>,
    /// A cotação, já `awarded`.
    pub quotation: Option<StockQuotationDto>,
}

/// Cotação de compra: os itens, as propostas dos fornecedores e a adjudicação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockQuotationDto {
    /// Quando foi adjudicada (RFC 3339); `null` enquanto aberta.
    pub awarded_at: Option<DateTime<Utc>>,
    /// Quem adjudicou; `null` enquanto aberta.
    pub awarded_by: Option<String>,
    /// Motivo do cancelamento; `null` se não foi cancelado.
    pub cancel_reason: Option<String>,
    /// Quando foi cancelado (RFC 3339); `null` se não foi.
    pub cancelled_at: Option<DateTime<Utc>>,
    /// Quando foi registrado (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Usuário que registrou; `null` quando foi o sistema.
    pub created_by: Option<String>,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Chave de idempotência enviada na criação; `null` quando não houve.
    pub idempotency_key: Option<String>,
    /// Linhas do documento.
    pub items: Vec<StockQuotationItemDto>,
    /// Observação livre; `null` quando não há.
    pub note: Option<String>,
    /// Número sequencial do documento na organização.
    #[serde(with = "crate::wire::exact")]
    pub number: i64,
    /// Organização dona do registro (Snowflake).
    pub organization_id: String,
    /// Propostas recebidas dos fornecedores.
    pub proposals: Vec<StockQuotationProposalDto>,
    /// Requisições de compra que a cotação atende.
    pub request_ids: Vec<String>,
    /// open | awarded | cancelled.
    pub status: StockQuotationStatus,
    /// Depósito.
    pub warehouse_id: String,
}

/// Um item cotado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockQuotationItemDto {
    /// Proposta vencedora do item; `null` antes da adjudicação.
    pub awarded_proposal_id: Option<String>,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Posição da linha no documento, a partir de 1.
    pub line_number: i32,
    /// Unidade base.
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Menor preço entre as propostas dentro da validade; derivada.
    pub suggested_proposal_id: Option<String>,
    /// Variante (SKU) do catálogo.
    pub variant_id: String,
}

/// Página de `StockQuotationDto`, em ordem estável, com o cursor da próxima.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockQuotationPageDto {
    /// Os itens desta página.
    pub items: Vec<StockQuotationDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for StockQuotationPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for StockQuotationPageDto {
    type Item = StockQuotationDto;
    fn into_items(self) -> Vec<StockQuotationDto> {
        self.items
    }
}

/// Preço de uma proposta para um item da cotação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockQuotationPriceDto {
    /// Item da cotação.
    pub quotation_item_id: String,
    /// Por unidade base.
    #[serde(with = "crate::wire::exact")]
    pub unit_price: Decimal,
}

/// Proposta de um fornecedor para a cotação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockQuotationProposalDto {
    /// Quando foi registrado (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Derivado: validade já passou; não pode vencer.
    pub expired: bool,
    /// Frete da proposta, em string decimal.
    #[serde(with = "crate::wire::exact")]
    pub freight_amount: Decimal,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Ausente = não informado (perde o desempate).
    pub lead_time_days: Option<i32>,
    /// Observação livre; `null` quando não há.
    pub note: Option<String>,
    /// Prazos de pagamento, em dias depois da efetivação, um por parcela; vazio = à vista.
    pub payment_term_days: Vec<i32>,
    /// Preço por item cotado.
    pub prices: Vec<StockQuotationPriceDto>,
    /// O pedido gerado na adjudicação.
    pub purchase_order_id: Option<String>,
    /// Fornecedor (pessoa do cadastro).
    pub supplier_person_id: String,
    /// Derivado: Σ preço x quantidade das linhas cotadas, mais o frete.
    #[serde(default, with = "crate::wire::exact")]
    pub total_amount: Option<Decimal>,
    /// Última alteração (RFC 3339).
    pub updated_at: DateTime<Utc>,
    /// Validade da proposta (AAAA-MM-DD); `null` quando não informada.
    pub valid_until: Option<NaiveDate>,
}

string_enum! {
    /// Situação da cotação: só documenta os valores, o fio é texto.
    pub enum StockQuotationStatus {
        Open = "open",
        Awarded = "awarded",
        Cancelled = "cancelled",
    }
}

/// Recebimento de mercadoria (entrada por nota ou manual), com as linhas e as despesas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockReceiptDto {
    /// Chave de acesso de 44 dígitos da NF-e; `null` quando não há.
    pub access_key: Option<String>,
    /// Cancelar recebimento é desistir de uma nota que já chegou: sem o
    /// motivo, `status = cancelled` é uma parede sem explicação.
    pub cancel_reason: Option<String>,
    /// Quando foi conferido (RFC 3339); `null` enquanto não conferido.
    pub checked_at: Option<DateTime<Utc>>,
    /// Quem conferiu (usuário); `null` enquanto não conferido ou se a
    /// conferência foi reaberta.
    pub checked_by: Option<String>,
    /// Quando foi registrado (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Desconto da nota, em string decimal; `null` quando não declarado.
    #[serde(default, with = "crate::wire::exact")]
    pub discount_amount: Option<Decimal>,
    /// Quem aceitou a divergência contra o pedido; `null` quando não houve aceite.
    pub divergence_accepted_by: Option<String>,
    /// Divergencia aceita contra o pedido: motivo e quem aceitou.
    pub divergence_reason: Option<String>,
    /// Criterio de rateio do que a nota NAO declarou por linha.
    ///
    /// Valores: `by_quantity`, `manual`, `by_value`.
    pub expense_allocation: StockExpenseAllocation,
    /// Documento no `fiscal` (sem FK cross-serviço).
    pub fiscal_document_id: Option<String>,
    /// Despesa da nota no total. O cabeçalho é sempre `Σ das linhas`.
    #[serde(default, with = "crate::wire::exact")]
    pub freight_amount: Option<Decimal>,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Seguro da nota, em string decimal; `null` quando não declarado.
    #[serde(default, with = "crate::wire::exact")]
    pub insurance_amount: Option<Decimal>,
    /// Linhas do documento.
    pub items: Vec<StockReceiptItemDto>,
    /// Outras despesas da nota, em string decimal; `null` quando não declaradas.
    #[serde(default, with = "crate::wire::exact")]
    pub other_amount: Option<Decimal>,
    /// Quando foi efetivado (RFC 3339); `null` enquanto não efetivado.
    pub posted_at: Option<DateTime<Utc>>,
    /// Quem efetivou (usuário); `null` enquanto não efetivado.
    pub posted_by: Option<String>,
    /// Pedido de compra vinculado e a divergência aceita contra ele.
    pub purchase_order_id: Option<String>,
    /// Como o recebimento nasceu.
    ///
    /// Valores: `dfe`, `manual_xml`, `manual`.
    pub source: StockReceiptSource,
    /// Estado do registro.
    ///
    /// Valores: `open`, `checked`, `posted`, `cancelled`.
    pub status: StockReceiptStatus,
    /// CNPJ/CPF cru, como veio na nota. O casamento com pessoa é da conferência.
    pub supplier_doc: Option<String>,
    /// Fornecedor (pessoa do cadastro).
    pub supplier_person_id: Option<String>,
    /// Total, em string decimal; `null` quando não se aplica.
    #[serde(default, with = "crate::wire::exact")]
    pub total_amount: Option<Decimal>,
    /// Depósito.
    pub warehouse_id: String,
}

/// Guarda o que veio do fornecedor AO LADO do que foi interpretado - é o que
/// permite auditar um de-para errado depois (risco do ).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockReceiptItemDto {
    /// CX -> UN
    #[serde(default, with = "crate::wire::exact")]
    pub conversion_factor: Option<Decimal>,
    /// Desconto desta linha, em string decimal; `null` = a nota não declarou e o rateio decide.
    #[serde(default, with = "crate::wire::exact")]
    pub discount_amount: Option<Decimal>,
    /// supplier_quantity x fator, na base
    #[serde(default, with = "crate::wire::exact")]
    pub expected_quantity: Option<Decimal>,
    /// ⚠️ `null` ≠ `0` nas quatro: `null` é "a nota não declarou, e o rateio
    /// decide"; zero afirma que esta linha não tem a despesa.
    #[serde(default, with = "crate::wire::exact")]
    pub freight_amount: Option<Decimal>,
    /// ⚠️ Divergência é DADO, não erro: a nota dizia 100 e chegaram 98, e o
    /// recebimento é efetivado assim de propósito.
    pub has_divergence: bool,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Seguro desta linha, em string decimal; `null` = a nota não declarou e o rateio decide.
    #[serde(default, with = "crate::wire::exact")]
    pub insurance_amount: Option<Decimal>,
    /// O custo que virou camada, congelado na efetivação. `null` até postar.
    #[serde(default, with = "crate::wire::exact")]
    pub landed_unit_cost: Option<Decimal>,
    /// Posição da linha no documento, a partir de 1.
    pub line_number: i32,
    /// Código do lote informado na entrada; `null` quando o item não tem lote.
    pub lot_code: Option<String>,
    /// Validade do lote (AAAA-MM-DD); `null` quando não informada.
    pub lot_expires_on: Option<NaiveDate>,
    /// Fabricação declarada no <rastro> da nota (dFab). É a data que NÃO dá para
    /// reconstruir depois: a validade está impressa na caixa, a fabricação nem
    /// sempre.
    pub lot_manufactured_on: Option<NaiveDate>,
    /// Outras despesas desta linha, em string decimal; `null` = a nota não declarou e o rateio decide.
    #[serde(default, with = "crate::wire::exact")]
    pub other_amount: Option<Decimal>,
    /// Linha do pedido de compra casada com esta. Vazio sem par.
    pub purchase_order_item_id: Option<String>,
    /// o que chegou de fato, na base
    #[serde(default, with = "crate::wire::exact")]
    pub received_quantity: Option<Decimal>,
    /// Tributo recuperavel informado na CONFERENCIA.
    ///
    /// Nunca sai da nota do fornecedor: o <imposto> do <det> e a apuracao DELE, e
    /// o que gera credito depende do regime de quem RECEBE.
    #[serde(default, with = "crate::wire::exact")]
    pub recoverable_tax_amount: Option<Decimal>,
    /// Produto que o sistema indicou ao abrir a nota, congelado; `null` sem
    /// indicação. Diferente de `variant_id` quando o conferente trocou.
    pub suggested_variant_id: Option<String>,
    /// O lado esquerdo: como veio na nota. Preservado mesmo depois do de-para
    /// resolvido, porque é o que permite auditar um casamento errado.
    pub supplier_code: Option<String>,
    /// Descrição do item como veio na nota; `null` quando não há.
    pub supplier_description: Option<String>,
    /// cEAN
    pub supplier_gtin: Option<String>,
    /// Quantidade na unidade do fornecedor, como veio na nota (string decimal).
    #[serde(with = "crate::wire::exact")]
    pub supplier_quantity: Decimal,
    /// uCom, ex.: "CX"
    pub supplier_unit: Option<String>,
    /// Preço unitário na unidade do fornecedor, como veio na nota; `null` quando não há.
    #[serde(default, with = "crate::wire::exact")]
    pub supplier_unit_price: Option<Decimal>,
    /// Custo unitário, em string decimal; `null` quando desconhecido.
    #[serde(default, with = "crate::wire::exact")]
    pub unit_cost: Option<Decimal>,
    /// O lado direito: como foi interpretado.
    pub variant_id: Option<String>,
}

/// Confronto do recebimento com o pedido de compra vinculado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockReceiptMatchDto {
    /// Derivadas a cada leitura. Vazia sem pedido ou depois de efetivar.
    pub divergences: Vec<StockPurchaseDivergenceDto>,
    /// O pedido de compra vinculado; `null` quando não há.
    pub order: Option<StockPurchaseOrderDto>,
    /// O recebimento.
    pub receipt: Option<StockReceiptDto>,
    /// Tolerâncias usadas no confronto; `null` quando a organização não configurou.
    pub tolerance: Option<StockPurchaseMatchConfigDto>,
}

/// Página de `StockReceiptDto`, em ordem estável, com o cursor da próxima.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockReceiptPageDto {
    /// Os itens desta página.
    pub items: Vec<StockReceiptDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for StockReceiptPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for StockReceiptPageDto {
    type Item = StockReceiptDto;
    fn into_items(self) -> Vec<StockReceiptDto> {
        self.items
    }
}

/// Recebimento efetivado e as entradas que ele gerou.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockReceiptPostDto {
    /// As entradas de estoque geradas, uma por linha recebida.
    pub movements: Vec<StockMovementDto>,
    /// O recebimento, já `posted`.
    pub receipt: Option<StockReceiptDto>,
    /// Sugestão de conta a pagar criada no `pay`, quando pedida; `null`
    /// quando não foi pedida.
    pub suggested_payable_id: Option<String>,
}

string_enum! {
    /// Como o recebimento nasceu: só documenta os valores, o fio é texto.
    pub enum StockReceiptSource {
        Dfe = "dfe",
        ManualXml = "manual_xml",
        Manual = "manual",
    }
}

string_enum! {
    /// Situação do recebimento: só documenta os valores, o fio é texto.
    pub enum StockReceiptStatus {
        Open = "open",
        Checked = "checked",
        Posted = "posted",
        Cancelled = "cancelled",
    }
}

/// As duas pernas de uma mudança de posição.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct StockRelocationDto {
    /// Entrada na posição de destino.
    pub in_leg: Option<StockBinMovementDto>,
    /// Saída da posição de origem.
    pub out_leg: Option<StockBinMovementDto>,
}

/// Uma tentativa de emissão da nota de remessa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockRemittanceAttemptDto {
    /// Número da tentativa, a partir de 1.
    pub attempt: i32,
    /// cStat e xMotivo, quando falhou.
    pub failure_reason: Option<String>,
    /// Documento no `fiscal`, depois que a chamada voltou.
    pub fiscal_document_id: Option<String>,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Quando a emissão foi pedida (RFC 3339).
    pub requested_at: DateTime<Utc>,
    /// Quem pediu a emissão; `null` quando foi o sistema.
    pub requested_by: Option<String>,
    /// Quando a tentativa terminou (RFC 3339); `null` enquanto em andamento.
    pub settled_at: Option<DateTime<Utc>>,
    /// requested | authorized | failed.
    pub status: StockRemittanceAttemptStatus,
}

string_enum! {
    /// Situação da tentativa de emissão da nota de remessa: só documenta os valores, o fio é texto.
    pub enum StockRemittanceAttemptStatus {
        Requested = "requested",
        Authorized = "authorized",
        Failed = "failed",
    }
}

/// Configuração de emissão da nota de remessa entre empresas do grupo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockRemittanceConfigDto {
    /// Vazio = regra automática do fiscal.
    pub cfop: Option<String>,
    /// false = a organização ainda não configurou, e a emissão é recusada.
    pub configured: bool,
    /// production | homologation.
    pub environment: Option<StockRemittanceEnvironment>,
    /// false = a organização ainda não configurou, e a emissão é recusada.
    pub series: Option<i32>,
    /// Última alteração (RFC 3339).
    pub updated_at: Option<DateTime<Utc>>,
}

string_enum! {
    /// Ambiente da emissão da nota de remessa: só documenta os valores, o fio é texto.
    pub enum StockRemittanceEnvironment {
        Production = "production",
        Homologation = "homologation",
    }
}

/// Política de reposição de uma variante: mínimo, máximo, ponto de pedido e a demanda que os sustenta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockReplenishmentPolicyDto {
    /// Nulo = NUNCA APURADO. Zero seria "não sai nada", que é outra coisa e
    /// leva a decisão oposta.
    #[serde(default, with = "crate::wire::exact")]
    pub average_daily_demand: Option<Decimal>,
    /// Quando o cálculo foi feito (RFC 3339).
    pub computed_at: Option<DateTime<Utc>>,
    /// Quando foi registrado (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// ⚠️ O denominador da média: dias COM SALDO, não o tamanho da janela.
    pub demand_days_with_stock: Option<String>,
    /// Desvio padrão da demanda diária (string decimal); `null` quando nunca apurado.
    #[serde(default, with = "crate::wire::exact")]
    pub demand_stddev: Option<Decimal>,
    /// Janela, em dias, usada para apurar a demanda.
    pub demand_window_days: i32,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// `false` = inativado; some das listas, mas o histórico fica.
    pub is_active: bool,
    /// ⚠️ O prazo é do par fornecedor × item na vida real; aqui é do item
    /// enquanto não houver fornecedor por item, e a tela escreve isso.
    pub lead_time_days: i32,
    /// Estoque máximo, em string decimal.
    #[serde(default, with = "crate::wire::exact")]
    pub max_quantity: Option<Decimal>,
    /// Estoque mínimo, em string decimal.
    #[serde(default, with = "crate::wire::exact")]
    pub min_quantity: Option<Decimal>,
    /// Ponto de pedido, em string decimal.
    #[serde(default, with = "crate::wire::exact")]
    pub reorder_point: Option<Decimal>,
    /// Lote de compra: a sugestão é arredondada PARA CIMA a um múltiplo dele.
    #[serde(default, with = "crate::wire::exact")]
    pub reorder_quantity: Option<Decimal>,
    /// Dias de estoque de segurança, inteiro em texto.
    pub safety_days: Option<String>,
    /// Nível de serviço alvo, em fração (string decimal).
    #[serde(default, with = "crate::wire::exact")]
    pub service_level: Option<Decimal>,
    /// Origem dos parâmetros da política.
    ///
    /// Valores: `computed`, `manual`.
    pub source: StockPolicySource,
    /// Última alteração (RFC 3339).
    pub updated_at: Option<DateTime<Utc>>,
    /// Variante (SKU) do catálogo.
    pub variant_id: String,
    /// Nulo é o DEFAULT DO TENANT, não "sem depósito": a tela precisa
    /// mostrar que aquela linha governa todos os depósitos.
    pub warehouse_id: Option<String>,
}

/// Página de `StockReplenishmentPolicyDto`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockReplenishmentPolicyPageDto {
    /// Os itens desta página.
    pub items: Vec<StockReplenishmentPolicyDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for StockReplenishmentPolicyPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for StockReplenishmentPolicyPageDto {
    type Item = StockReplenishmentPolicyDto;
    fn into_items(self) -> Vec<StockReplenishmentPolicyDto> {
        self.items
    }
}

/// Sugestão de reposição de uma variante num depósito.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockReplenishmentSuggestionDto {
    /// Preenchido = este depósito já avisou e não repete até a histerese limpar.
    /// `null` = ainda não avisou. Instante em RFC 3339.
    pub alerted_at: Option<DateTime<Utc>>,
    /// Disponível projetado (físico menos reservado mais o que está a caminho), em string decimal.
    #[serde(with = "crate::wire::exact")]
    pub available_projected: Decimal,
    /// Demanda média diária (string decimal); `null` quando nunca apurada.
    #[serde(default, with = "crate::wire::exact")]
    pub average_daily_demand: Option<Decimal>,
    /// ⚠️ Aproximação DECLARADA: recebimento em aberto. Nota que o fornecedor
    /// ainda não emitiu não está em lugar nenhum, porque não há módulo de compras.
    #[serde(with = "crate::wire::exact")]
    pub inbound: Decimal,
    /// Prazo de entrega, em dias.
    pub lead_time_days: i32,
    /// Estoque mínimo da política, em string decimal.
    #[serde(default, with = "crate::wire::exact")]
    pub min_quantity: Option<Decimal>,
    /// Saldo físico, em string decimal.
    #[serde(with = "crate::wire::exact")]
    pub on_hand: Decimal,
    /// Política que gerou a sugestão.
    pub policy_id: String,
    /// `reorder_point` (previsão) ou `below_minimum` (fato consumado).
    pub reason: StockSuggestionReason,
    /// Ponto de pedido da política, em string decimal.
    #[serde(with = "crate::wire::exact")]
    pub reorder_point: Decimal,
    /// Requisição viva e pedido em rascunho ou na alçada.
    #[serde(with = "crate::wire::exact")]
    pub requested: Decimal,
    /// Quantidade reservada, em string decimal.
    #[serde(with = "crate::wire::exact")]
    pub reserved: Decimal,
    /// Quantidade sugerida para compra, já arredondada ao lote de compra (string decimal).
    #[serde(with = "crate::wire::exact")]
    pub suggested_quantity: Decimal,
    /// Quanto o depósito sugerido para transferência tem disponível (string decimal); `null` quando não há sugestão de transferência.
    #[serde(default, with = "crate::wire::exact")]
    pub transfer_available: Option<Decimal>,
    /// ⚠️ Só depósito da MESMA organização. Entre organizações é remessa entre
    /// CNPJs, com nota fiscal.
    pub transfer_from_warehouse_id: Option<String>,
    /// Variante (SKU) do catálogo.
    pub variant_id: String,
    /// Sempre preenchido, mesmo quando a política é o default do tenant: quem
    /// compra precisa saber PARA ONDE a mercadoria vai.
    pub warehouse_id: String,
}

/// Página de `StockReplenishmentSuggestionDto`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockReplenishmentSuggestionPageDto {
    /// Os itens desta página.
    pub items: Vec<StockReplenishmentSuggestionDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for StockReplenishmentSuggestionPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for StockReplenishmentSuggestionPageDto {
    type Item = StockReplenishmentSuggestionDto;
    fn into_items(self) -> Vec<StockReplenishmentSuggestionDto> {
        self.items
    }
}

/// Resultado do cancelamento de uma reserva.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockReservationCancelDto {
    /// `false` quando não havia o que cancelar (já consumida, vencida ou
    /// cancelada antes). Não é erro: o PDV trata limpeza normal assim.
    pub cancelled: bool,
}

/// Reserva de quantidade para um documento (pedido, separação), antes da saída.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockReservationDto {
    /// Por que foi liberada. Vazio quando a reserva nao foi cancelada.
    pub cancel_reason: Option<String>,
    /// Movimento de saída que consumiu a reserva; `null` enquanto ativa.
    pub consumed_movement_id: Option<String>,
    /// Quando foi registrado (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Prazo da reserva (RFC 3339). Obrigatório na criação. Expirar devolve o disponível sozinho.
    pub expires_at: DateTime<Utc>,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Lote; `null` quando o item não é controlado por lote.
    pub lot_id: Option<String>,
    /// Referência do documento de origem; `null` quando não há.
    pub origin_ref: Option<String>,
    /// ('pdv', order_id) - a referência externa que torna a reserva idempotente.
    ///
    /// Valores: `manual`, `receipt`, `sale`, `pdv`, `inventory`, `transfer`, `reversal`, `supplier_return`, `transformation`, `external_sync`, `transfer_order`.
    pub origin_type: StockOriginType,
    /// Quantidade, em string decimal (nunca float).
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Estado do registro.
    ///
    /// Valores: `active`, `consumed`, `expired`, `cancelled`.
    pub status: StockReservationStatus,
    /// Variante (SKU) do catálogo.
    pub variant_id: String,
    /// Depósito.
    pub warehouse_id: Option<String>,
}

/// Página de `StockReservationDto`, em ordem estável, com o cursor da próxima.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockReservationPageDto {
    /// Os itens desta página.
    pub items: Vec<StockReservationDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for StockReservationPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for StockReservationPageDto {
    type Item = StockReservationDto;
    fn into_items(self) -> Vec<StockReservationDto> {
        self.items
    }
}

string_enum! {
    /// Situação da reserva: só documenta os valores, o fio é texto.
    pub enum StockReservationStatus {
        Active = "active",
        Consumed = "consumed",
        Expired = "expired",
        Cancelled = "cancelled",
    }
}

/// Peça serializada (número de série) de uma variante.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockSerialDto {
    /// Campos personalizados da peça: quilometragem, horímetro, cor.
    /// Vazio quando o tenant não declarou campo de série.
    pub custom_values: Vec<StockLotCustomValueDto>,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Lote; `null` quando o item não é controlado por lote.
    pub lot_id: Option<String>,
    /// Número de série.
    pub serial: String,
    /// Estado do registro.
    ///
    /// Valores: `in_stock`, `sold`, `written_off`, `returned`.
    pub status: StockSerialStatus,
    /// Variante (SKU) do catálogo.
    pub variant_id: String,
    /// Preenchido se e somente se a peça está em estoque.
    pub warehouse_id: Option<String>,
}

/// Página de `StockSerialDto`, em ordem estável, com o cursor da próxima.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockSerialPageDto {
    /// Os itens desta página.
    pub items: Vec<StockSerialDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for StockSerialPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for StockSerialPageDto {
    type Item = StockSerialDto;
    fn into_items(self) -> Vec<StockSerialDto> {
        self.items
    }
}

string_enum! {
    /// Situação do número de série: só documenta os valores, o fio é texto.
    pub enum StockSerialStatus {
        InStock = "in_stock",
        Sold = "sold",
        WrittenOff = "written_off",
        Returned = "returned",
    }
}

/// O veículo de uma peça serializada (grupo `veicProd` da NF-e).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockSerialVehicleDto {
    /// `false` quando a peça ainda não tem veículo, e `vehicle` vem `null`.
    pub registered: bool,
    /// Peça serializada.
    pub serial_id: String,
    /// Última alteração (RFC 3339); `null` quando nunca foi gravado.
    pub updated_at: Option<DateTime<Utc>>,
    /// Os dados do veículo, com os mesmos nomes do corpo do `PUT`.
    pub vehicle: Option<SerialVehicleBody>,
}

string_enum! {
    /// Motivo da sugestão de reposição: só documenta os valores, o fio é texto.
    pub enum StockSuggestionReason {
        ReorderPoint = "reorder_point",
        BelowMinimum = "below_minimum",
    }
}

/// ── Condição por fornecedor e item ─────────────────────────────
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockSupplierItemDto {
    /// Quando foi registrado (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Derivado na leitura: a validade já passou.
    pub expired: bool,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Fornecedor reserva da variante.
    pub is_backup: bool,
    /// Fornecedor preferido da variante.
    pub is_preferred: bool,
    /// Prazo de entrega, em dias.
    pub lead_time_days: Option<i32>,
    /// Na unidade base. `null` = sem mínimo.
    #[serde(default, with = "crate::wire::exact")]
    pub min_quantity: Option<Decimal>,
    /// Observação livre; `null` quando não há.
    pub note: Option<String>,
    /// Fornecedor (pessoa do cadastro).
    pub supplier_person_id: String,
    /// Por unidade base.
    #[serde(with = "crate::wire::exact")]
    pub unit_price: Decimal,
    /// Última alteração (RFC 3339).
    pub updated_at: DateTime<Utc>,
    /// Usuário da última alteração; `null` quando foi o sistema.
    pub updated_by: Option<String>,
    /// Validade do preço (`AAAA-MM-DD`); `null` quando sem validade.
    pub valid_until: Option<NaiveDate>,
    /// Variante (SKU) do catálogo.
    pub variant_id: String,
}

/// Página de `StockSupplierItemDto`, em ordem estável, com o cursor da próxima.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockSupplierItemPageDto {
    /// Os itens desta página.
    pub items: Vec<StockSupplierItemDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for StockSupplierItemPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for StockSupplierItemPageDto {
    type Item = StockSupplierItemDto;
    fn into_items(self) -> Vec<StockSupplierItemDto> {
        self.items
    }
}

/// ─────────────────────────────────────────────────────────────────────────────
/// F16 - devolução ao fornecedor (P5)
/// ─────────────────────────────────────────────────────────────────────────────
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockSupplierReturnDto {
    /// Motivo do cancelamento; `null` se não foi cancelado.
    pub cancel_reason: Option<String>,
    /// Quando foi registrado (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Moeda ISO 4217.
    pub currency: String,
    /// Documento fiscal vinculado; `null` enquanto não há.
    pub fiscal_document_id: Option<String>,
    /// A última tentativa de pedir a NF-e de devolução ao módulo fiscal; `null` quando nunca foi pedida.
    pub fiscal_request: Option<StockSupplierReturnFiscalRequestDto>,
    /// pending | issued | waived (a mesma máquina da remessa).
    ///
    /// Valores: `not_applicable`, `pending`, `issued`, `waived`.
    pub fiscal_status: Option<StockFiscalStatus>,
    /// Motivo da dispensa do documento fiscal; `null` quando não dispensado.
    pub fiscal_waiver_reason: Option<String>,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Linhas do documento.
    pub items: Vec<StockSupplierReturnItemDto>,
    /// Data do FATO: decide a competência do lançamento.
    pub occurred_at: Option<DateTime<Utc>>,
    /// Organização dona do registro (Snowflake).
    pub organization_id: String,
    /// Quando foi efetivado (RFC 3339); `null` enquanto não efetivado.
    pub posted_at: Option<DateTime<Utc>>,
    /// POR QUE a mercadoria volta. Obrigatório.
    pub reason: String,
    /// O recebimento devolvido.
    pub receipt_id: String,
    /// draft | posted | cancelled.
    pub status: StockSupplierReturnStatus,
    /// CNPJ ou CPF do fornecedor como veio no documento; `null` quando não há.
    pub supplier_doc: Option<String>,
    /// Fornecedor (pessoa do cadastro).
    pub supplier_person_id: Option<String>,
    /// `null` = rascunho. Um zero aqui afirmaria que a devolução não vale
    /// nada, que é coisa diferente de "ainda não foi efetivada".
    #[serde(default, with = "crate::wire::exact")]
    pub total_amount: Option<Decimal>,
    /// Depósito.
    pub warehouse_id: String,
}

/// A tentativa de emissão da NF-e de devolução pelo estoque.
///
/// Cada tentativa tem chave própria no fiscal: repetir a mesma nunca gera outra
/// nota. `requested` é tentativa sem desfecho (o fiscal não respondeu ou a nota
/// está em processamento), e "atualizar" consulta de novo; `failed` fecha a
/// tentativa, e a próxima emissão abre outra; `authorized` já fechou a
/// obrigação com a nota.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockSupplierReturnFiscalRequestDto {
    /// Número da tentativa, a partir de 1.
    pub attempt: i32,
    /// O documento que o fiscal devolveu; `null` enquanto não devolveu.
    pub document_id: Option<String>,
    /// Motivo da falha, como o fiscal ou a SEFAZ deu; `null` sem falha.
    pub failure: Option<String>,
    /// Para que a compra foi feita: `resale`, `industrialization`,
    /// `consumption` ou `fixed_asset`. Decide o CFOP da devolução.
    pub purchase_use: Option<String>,
    /// Quando a tentativa foi aberta (RFC 3339).
    pub requested_at: Option<DateTime<Utc>>,
    /// `requested` | `failed` | `authorized`.
    pub status: StockSupplierReturnFiscalRequestStatus,
}

string_enum! {
    /// Situação da tentativa de emissão da NF-e de devolução: só
    /// documenta os valores, o fio é texto.
    pub enum StockSupplierReturnFiscalRequestStatus {
        Requested = "requested",
        Failed = "failed",
        Authorized = "authorized",
    }
}

/// Uma linha da devolução ao fornecedor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockSupplierReturnItemDto {
    /// A camada de origem viaja de propósito: é ela que explica o custo da
    /// linha, e sem o id a resposta afirmaria um valor sem dizer de onde ele
    /// veio.
    pub cost_layer_id: String,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Posição da linha no documento, a partir de 1.
    pub line_number: i32,
    /// Lote; `null` quando o item não é controlado por lote.
    pub lot_id: Option<String>,
    /// Movimento de estoque gerado; `null` enquanto não efetivado.
    pub movement_id: Option<String>,
    /// Quantidade, em string decimal (nunca float).
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// A linha do recebimento que está voltando.
    pub receipt_item_id: String,
    /// Congelado na efetivação, tirado da camada. `null` no rascunho: gravá-lo
    /// antes faria o documento afirmar um valor que a efetivação desmente.
    #[serde(default, with = "crate::wire::exact")]
    pub unit_cost: Option<Decimal>,
    /// Variante (SKU) do catálogo.
    pub variant_id: String,
}

/// Página de `StockSupplierReturnDto`, em ordem estável, com o cursor da próxima.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockSupplierReturnPageDto {
    /// Os itens desta página.
    pub items: Vec<StockSupplierReturnDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for StockSupplierReturnPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for StockSupplierReturnPageDto {
    type Item = StockSupplierReturnDto;
    fn into_items(self) -> Vec<StockSupplierReturnDto> {
        self.items
    }
}

string_enum! {
    /// Situação da devolução ao fornecedor: só documenta os valores, o fio é texto.
    pub enum StockSupplierReturnStatus {
        Draft = "draft",
        Posted = "posted",
        Cancelled = "cancelled",
    }
}

/// A avaliação de um fornecedor no período.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockSupplierScorecardDto {
    /// Média de dias do envio à última entrada; `null` sem entrega.
    #[serde(default, with = "crate::wire::exact")]
    pub avg_lead_days: Option<Decimal>,
    /// Moeda de `spend` e `returns_amount`.
    pub currency: String,
    /// Entregues até a previsão.
    #[serde(with = "crate::wire::exact")]
    pub delivered_on_time: i64,
    /// Entregues que tinham previsão.
    #[serde(with = "crate::wire::exact")]
    pub delivered_with_date: i64,
    /// Em quantas é o reserva.
    #[serde(with = "crate::wire::exact")]
    pub items_as_backup: i64,
    /// Em quantas variantes é o único fornecedor cadastrado.
    #[serde(with = "crate::wire::exact")]
    pub items_single_source: i64,
    /// Condições cadastradas deste fornecedor.
    #[serde(with = "crate::wire::exact")]
    pub items_supplied: i64,
    /// Último pedido enviado, em qualquer época (RFC 3339).
    pub last_order_sent_at: Option<DateTime<Utc>>,
    /// Última proposta em cotação, em qualquer época (RFC 3339).
    pub last_quotation_at: Option<DateTime<Utc>>,
    /// Enviados no período e já entregues.
    #[serde(with = "crate::wire::exact")]
    pub orders_delivered: i64,
    /// Enviados no período, ainda sem a mercadoria toda, com previsão vencida.
    #[serde(with = "crate::wire::exact")]
    pub orders_late_open: i64,
    /// Pedidos enviados no período.
    #[serde(with = "crate::wire::exact")]
    pub orders_sent: i64,
    /// Média de dias do envio à previsão; `null` sem previsão.
    #[serde(default, with = "crate::wire::exact")]
    pub promised_lead_days: Option<Decimal>,
    /// Desses, os efetivados com divergência aceita na conferência.
    #[serde(with = "crate::wire::exact")]
    pub receipts_divergent: i64,
    /// Recebimentos efetivados no período.
    #[serde(with = "crate::wire::exact")]
    pub receipts_posted: i64,
    /// Σ das devoluções (decimal em string).
    #[serde(default, with = "crate::wire::exact")]
    pub returns_amount: Option<Decimal>,
    /// Devoluções efetivadas no período.
    #[serde(with = "crate::wire::exact")]
    pub returns_posted: i64,
    /// 0 a 100 (50% pontualidade, 30% sem divergência, 20% sem devolução);
    /// `null` com menos de 3 entregas com previsão no período.
    pub score: Option<i32>,
    /// Σ dos pedidos enviados e não cancelados (decimal em string).
    #[serde(default, with = "crate::wire::exact")]
    pub spend: Option<Decimal>,
    /// Fornecedor (pessoa do cadastro).
    pub supplier_person_id: String,
}

/// Página da avaliação, com o período efetivamente lido.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockSupplierScorecardPageDto {
    /// Primeiro dia lido (`YYYY-MM-DD`).
    pub from: NaiveDate,
    /// Os fornecedores desta página, em ordem crescente de id.
    pub items: Vec<StockSupplierScorecardDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
    /// Último dia lido (`YYYY-MM-DD`).
    pub to: NaiveDate,
}

impl crate::Page for StockSupplierScorecardPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for StockSupplierScorecardPageDto {
    type Item = StockSupplierScorecardDto;
    fn into_items(self) -> Vec<StockSupplierScorecardDto> {
        self.items
    }
}

string_enum! {
    /// Regime de crédito do imposto na entrada: só documenta os valores, o fio é texto.
    pub enum StockTaxCreditMode {
        NoCredit = "no_credit",
        Credit = "credit",
    }
}

/// As duas pernas de uma transferência entre depósitos, gravadas num commit só.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct StockTransferDto {
    /// Entrada no depósito de destino.
    pub in_movement: Option<StockMovementDto>,
    /// Saída do depósito de origem.
    pub out_movement: Option<StockMovementDto>,
}

/// Ordem de transferência com os recebimentos parciais e as tentativas de emissão da nota de remessa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockTransferOrderDetailDto {
    /// A ordem; `null` quando o serviço não a devolveu.
    pub order: Option<StockTransferOrderDto>,
    /// Recebimentos registrados, na ordem em que aconteceram.
    pub receipts: Vec<StockTransferOrderReceiptDto>,
    /// Tentativas de emissão da nota. Vazia para quem recebe.
    pub remittance_attempts: Vec<StockRemittanceAttemptDto>,
}

/// Ordem de transferência entre depósitos, despachada e recebida em etapas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockTransferOrderDto {
    /// Motivo do cancelamento; `null` se não foi cancelado.
    pub cancel_reason: Option<String>,
    /// Quando foi cancelado (RFC 3339); `null` se não foi.
    pub cancelled_at: Option<DateTime<Utc>>,
    /// Quando foi registrado (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Usuário que registrou; `null` quando foi o sistema.
    pub created_by: Option<String>,
    /// Diferente de `organization_id` é remessa interempresa: a nota sai no
    /// despacho.
    pub cross_organization: bool,
    /// Quando foi despachada (RFC 3339); `null` antes do despacho.
    pub dispatched_at: Option<DateTime<Utc>>,
    /// Quem despachou; `null` antes do despacho.
    pub dispatched_by: Option<String>,
    /// Documento no `fiscal`, quando `issued`.
    pub fiscal_document_id: Option<String>,
    /// A obrigação fiscal da remessa, lida das pernas de saída do despacho. `not_applicable` dentro da organização e antes do despacho.
    ///
    /// Valores: `not_applicable`, `pending`, `issued`, `waived`.
    pub fiscal_status: Option<StockFiscalStatus>,
    /// Depósito de origem.
    pub from_warehouse_id: String,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Chave de idempotência enviada na criação; `null` quando não houve.
    pub idempotency_key: Option<String>,
    /// Linhas do documento.
    pub lines: Vec<StockTransferOrderLineDto>,
    /// Observação livre; `null` quando não há.
    pub note: Option<String>,
    /// Quem remete.
    pub organization_id: String,
    /// Quando foi recebida por inteiro (RFC 3339); `null` antes disso.
    pub received_at: Option<DateTime<Utc>>,
    /// draft | dispatched | partially_received | received | cancelled.
    pub status: StockTransferOrderStatus,
    /// Quem recebe. Diferente de `organization_id` é remessa interempresa
    /// : a nota sai no despacho.
    pub to_organization_id: String,
    /// Depósito de destino.
    pub to_warehouse_id: String,
    /// O trânsito da organização que recebe. Vazio antes do despacho.
    pub transit_warehouse_id: Option<String>,
}

/// Uma linha da ordem de transferência.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockTransferOrderLineDto {
    /// Movimento de entrada no trânsito; `null` antes do despacho.
    pub dispatch_in_movement_id: Option<String>,
    /// Movimento de saída do despacho; `null` antes do despacho.
    pub dispatch_out_movement_id: Option<String>,
    /// Posição de origem; `null` quando o depósito não é endereçado.
    pub from_bin_id: Option<String>,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Lote; `null` quando o item não é controlado por lote.
    pub lot_id: Option<String>,
    /// Unidade base, string decimal.
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Quantidade já recebida no destino, em string decimal.
    #[serde(with = "crate::wire::exact")]
    pub received_quantity: Decimal,
    /// Número de série da peça; `null` quando o item não é serializado.
    pub serial: Option<String>,
    /// Produto serializado: a peça da linha. Vazios nos demais.
    pub serial_id: Option<String>,
    /// Variante (SKU) do catálogo.
    pub variant_id: String,
}

/// Página de `StockTransferOrderDto`, em ordem estável, com o cursor da próxima.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockTransferOrderPageDto {
    /// Os itens desta página.
    pub items: Vec<StockTransferOrderDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for StockTransferOrderPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for StockTransferOrderPageDto {
    type Item = StockTransferOrderDto;
    fn into_items(self) -> Vec<StockTransferOrderDto> {
        self.items
    }
}

/// Um recebimento (parcial ou total) de uma linha da ordem de transferência.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockTransferOrderReceiptDto {
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Movimento de entrada no destino.
    pub in_movement_id: String,
    /// Linha da ordem recebida.
    pub line_id: String,
    /// Movimento de saída do trânsito.
    pub out_movement_id: String,
    /// Quantidade, em string decimal (nunca float).
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Quando foi recebido (RFC 3339).
    pub received_at: DateTime<Utc>,
    /// Quem recebeu; `null` quando foi o sistema.
    pub received_by: Option<String>,
}

string_enum! {
    /// Situação da ordem de transferência: só documenta os valores, o fio é texto.
    pub enum StockTransferOrderStatus {
        Draft = "draft",
        Dispatched = "dispatched",
        PartiallyReceived = "partially_received",
        Received = "received",
        Cancelled = "cancelled",
    }
}

string_enum! {
    /// Destino da saída da transformação: só documenta os valores, o fio é texto.
    pub enum StockTransformationDisposition {
        Stock = "stock",
        NormalLoss = "normal_loss",
    }
}

/// Transformação de estoque (montagem, desmontagem, desmembramento): consome entradas e produz saídas, redistribuindo o custo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockTransformationDto {
    /// O custo da perda ANORMAL, que virou despesa e NÃO entrou no rateio.
    #[serde(default, with = "crate::wire::exact")]
    pub abnormal_loss_cost: Option<Decimal>,
    /// Critério de rateio do custo entre as saídas.
    ///
    /// Valores: `declared_share`, `market_value`.
    pub allocation_criterion: StockAllocationCriterion,
    /// A ficha usada, quando houve uma. Vazio é legítimo e comum: o
    /// desmembramento roda sem ficha, porque cada peça rende diferente.
    pub bom_id: Option<String>,
    /// Motivo do cancelamento; `null` se não foi cancelado.
    pub cancel_reason: Option<String>,
    /// Quando foi registrado (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Moeda ISO 4217.
    pub currency: String,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Linhas do documento.
    pub lines: Vec<StockTransformationLineDto>,
    /// Observação livre; `null` quando não há.
    pub notes: Option<String>,
    /// Data do FATO: competência, eixo da demanda e fila do PEPS.
    pub occurred_at: Option<DateTime<Utc>>,
    /// Organização dona do registro (Snowflake).
    pub organization_id: String,
    /// Quando foi efetivado (RFC 3339); `null` enquanto não efetivado.
    pub posted_at: Option<DateTime<Utc>>,
    /// O documento que este estorna, quando é um estorno.
    pub reverses_id: Option<String>,
    /// draft | posted | cancelled | reversed (efetivada e depois estornada:
    /// derivado do estorno efetivado, não gravado na coluna).
    pub status: StockTransformationStatus,
    /// `null` = rascunho. Um zero aqui afirmaria que a transformação não
    /// consumiu valor nenhum, que é coisa diferente de "ainda não efetivada".
    #[serde(default, with = "crate::wire::exact")]
    pub total_cost: Option<Decimal>,
    /// Depósito.
    pub warehouse_id: String,
}

/// Uma linha da transformação, de entrada (consumida) ou de saída (produzida).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockTransformationLineDto {
    /// Só em ENTRADA: quanto foi destruído antes de virar produto. Sai como
    /// movimento de `loss` pela variante da matéria-prima e não entra no rateio.
    #[serde(with = "crate::wire::exact")]
    pub abnormal_quantity: Decimal,
    /// Destino da saída.
    ///
    /// Valores: `stock`, `normal_loss`.
    pub disposition: Option<StockTransformationDisposition>,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Posição da linha no documento, a partir de 1.
    pub line_number: i32,
    /// O movimento de perda ANORMAL, quando houve.
    pub loss_movement_id: Option<String>,
    /// Lote; `null` quando o item não é controlado por lote.
    pub lot_id: Option<String>,
    /// Movimento de estoque gerado; `null` enquanto não efetivado.
    pub movement_id: Option<String>,
    /// Quantidade, em string decimal (nunca float).
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Só em SAÍDA, e só no critério de cota declarada.
    #[serde(default, with = "crate::wire::exact")]
    pub share_percent: Option<Decimal>,
    /// Lado da linha.
    ///
    /// Valores: `input`, `output`.
    pub side: StockTransformationSide,
    /// Custo total da linha, congelado na efetivação (string decimal); `null` no rascunho.
    #[serde(default, with = "crate::wire::exact")]
    pub total_cost: Option<Decimal>,
    /// Congelados na efetivação. `null` no rascunho.
    #[serde(default, with = "crate::wire::exact")]
    pub unit_cost: Option<Decimal>,
    /// Variante (SKU) do catálogo.
    pub variant_id: String,
}

/// Página de `StockTransformationDto`, em ordem estável, com o cursor da próxima.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockTransformationPageDto {
    /// Os itens desta página.
    pub items: Vec<StockTransformationDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for StockTransformationPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for StockTransformationPageDto {
    type Item = StockTransformationDto;
    fn into_items(self) -> Vec<StockTransformationDto> {
        self.items
    }
}

string_enum! {
    /// Lado da linha da transformação ou da ordem de produção: só documenta os valores, o fio é texto.
    pub enum StockTransformationSide {
        Input = "input",
        Output = "output",
    }
}

string_enum! {
    /// Situação da transformação: só documenta os valores, o fio é texto.
    pub enum StockTransformationStatus {
        Draft = "draft",
        Posted = "posted",
        Cancelled = "cancelled",
        Reversed = "reversed",
    }
}

string_enum! {
    /// Condição do veículo (`condVeic`): só documenta os valores, o fio é texto.
    pub enum StockVehicleCondition {
        Finished = "finished",
        Unfinished = "unfinished",
        SemiFinished = "semi_finished",
    }
}

string_enum! {
    /// Restrição do veículo (`tpRest`): só documenta os valores, o fio é texto.
    pub enum StockVehicleRestriction {
        None = "none",
        FiduciaryAlienation = "fiduciary_alienation",
        Leasing = "leasing",
        RetentionOfTitle = "retention_of_title",
        Pledge = "pledge",
        Other = "other",
    }
}

string_enum! {
    /// Condição do VIN do veículo (`veicProd`): só documenta os valores, o fio é texto.
    pub enum StockVehicleVinCondition {
        Normal = "normal",
        Remarked = "remarked",
    }
}

/// ─────────────────────────────────────────────────────────────────────────────
/// Entidades
/// ─────────────────────────────────────────────────────────────────────────────
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockWarehouseDto {
    /// `none` ou `bins`. É opt-in POR DEPÓSITO: quem não liga
    /// não vê diferença em nenhuma rota.
    pub addressing_mode: StockAddressingMode,
    /// Código curto, único no escopo.
    pub code: String,
    /// Centro de custo do depósito (`pay_cost_centers`, no `pay`). Nulo
    /// quando a empresa não separa custo por frente.
    pub cost_center_id: Option<String>,
    /// Depósito externo (D6 do marketplace): espelho de um Full/FBA. O
    /// rótulo é nulo quando não é externo.
    pub external: bool,
    /// Rótulo livre do dono externo (`mercadolivre:full`). Vazio quando não é
    /// externo.
    pub external_ref: Option<String>,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// `false` = inativado; some das listas, mas o histórico fica.
    pub is_active: bool,
    /// O Depósito Principal. Movimento sem depósito informado cai nele.
    pub is_default: bool,
    /// Nome de exibição.
    pub name: String,
    /// CEP de origem do frete. Nulo quando o lojista não
    /// cadastrou: cotar por depósito recusa, e cotar por CEP avulso segue.
    pub postal_code: Option<String>,
    /// Depósito de trânsito: a mercadoria despachada por uma
    /// ordem de transferência. Só a ordem o movimenta.
    pub transit: bool,
}

/// Página de `StockWarehouseDto`, em ordem estável, com o cursor da próxima.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockWarehousePageDto {
    /// Os itens desta página.
    pub items: Vec<StockWarehouseDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for StockWarehousePageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for StockWarehousePageDto {
    type Item = StockWarehouseDto;
    fn into_items(self) -> Vec<StockWarehouseDto> {
        self.items
    }
}

/// Corpo do envio de uma rodada de contagem.
///
/// Enviar contagem ainda não ajusta saldo: o ajuste é a postagem do inventário, e
/// é essa separação que permite recontar antes de mexer no estoque.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SubmitCountBody {
    /// As linhas contadas nesta rodada.
    pub lines: Vec<CountLineBody>,
}

impl SubmitCountBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(lines: impl IntoIterator<Item = impl Into<CountLineBody>>) -> Self {
        Self {
            lines: lines.into_iter().map(Into::into).collect(),
        }
    }
}

/// Pedido do título a pagar de um documento posterior.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SuggestCostAdjustmentPayableBody {
    /// Vencimento combinado com o transportador, `YYYY-MM-DD`, nunca antes da
    /// data do documento. Obrigatório: título sem vencimento não entra em
    /// fluxo de caixa nenhum, e um "hoje" silencioso estouraria o caixa.
    pub due_date: NaiveDate,
}

impl SuggestCostAdjustmentPayableBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(due_date: NaiveDate) -> Self {
        Self { due_date }
    }
}

/// Uma linha pedida no corpo de `POST /v1/stock/supplier-returns`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SupplierReturnLineBody {
    /// Quantidade devolvida, na unidade base.
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// A linha do recebimento que está voltando.
    pub receipt_item_id: String,
}

impl SupplierReturnLineBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(quantity: Decimal, receipt_item_id: impl Into<String>) -> Self {
        Self {
            quantity,
            receipt_item_id: receipt_item_id.into(),
        }
    }
}

/// Corpo da transferência entre depósitos.
///
/// São duas pernas ligadas pelo mesmo par: saída de um depósito e entrada no outro,
/// na mesma transação. Transferência **entre organizações** não passa por aqui: ela
/// tem rota e permissão próprias, porque o ativo troca de balanço e exige nota.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TransferBody {
    /// Posição de **origem** no depósito de origem. Ausente percorre a
    /// rota.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub from_bin_id: Nullable<String>,
    /// Depósito de origem.
    pub from_warehouse_id: String,
    /// Chave de idempotência. Repetir devolve a transferência já gravada em vez de
    /// mover a mercadoria de novo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub idempotency_key: Nullable<String>,
    /// Lote a mover. **Obrigatório** quando o produto controla lote: a
    /// transferência não escolhe lote sozinha e recusa com 400 sem ele. Em
    /// produto sem lote, ausente.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub lot_id: Nullable<String>,
    /// Observação livre sobre a transferência.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub note: Nullable<String>,
    /// Quando a transferência ACONTECEU (RFC 3339). Ausente = agora.
    ///
    /// Vale para as DUAS pernas: a mercadoria não sai num mês e entra noutro.
    /// Data no futuro é recusada.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub occurred_at: Nullable<DateTime<Utc>>,
    /// Quantidade transferida, string decimal.
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Número de série da peça, **obrigatório** em produto serializado (com
    /// quantidade 1) e recusado nos demais. A peça sai pelo custo dela e troca
    /// de depósito na mesma transação.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub serial: Nullable<String>,
    /// Posição de **destino** no depósito de destino. Ausente cai em
    /// `NAO-ENDERECADO`.
    ///
    /// ⚠️ Origem e destino são resolvidos **separadamente**: a transferência
    /// pode sair de um depósito endereçado e cair num que não é, e o contrário
    /// também.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub to_bin_id: Nullable<String>,
    /// Depósito de destino.
    pub to_warehouse_id: String,
    /// Ausente = unidade base.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub uom_id: Nullable<String>,
    /// SKU transferido.
    pub variant_id: String,
}

impl TransferBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        from_warehouse_id: impl Into<String>,
        quantity: Decimal,
        to_warehouse_id: impl Into<String>,
        variant_id: impl Into<String>,
    ) -> Self {
        Self {
            from_warehouse_id: from_warehouse_id.into(),
            quantity,
            to_warehouse_id: to_warehouse_id.into(),
            variant_id: variant_id.into(),
            from_bin_id: Nullable::Absent,
            idempotency_key: Nullable::Absent,
            lot_id: Nullable::Absent,
            note: Nullable::Absent,
            occurred_at: Nullable::Absent,
            serial: Nullable::Absent,
            to_bin_id: Nullable::Absent,
            uom_id: Nullable::Absent,
        }
    }

    /// Preenche `from_bin_id`.
    #[must_use]
    #[inline]
    pub fn from_bin_id(mut self, from_bin_id: impl Into<Nullable<String>>) -> Self {
        self.from_bin_id = from_bin_id.into();
        self
    }

    /// Preenche `idempotency_key`.
    #[must_use]
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<Nullable<String>>) -> Self {
        self.idempotency_key = idempotency_key.into();
        self
    }

    /// Preenche `lot_id`.
    #[must_use]
    #[inline]
    pub fn lot_id(mut self, lot_id: impl Into<Nullable<String>>) -> Self {
        self.lot_id = lot_id.into();
        self
    }

    /// Preenche `note`.
    #[must_use]
    #[inline]
    pub fn note(mut self, note: impl Into<Nullable<String>>) -> Self {
        self.note = note.into();
        self
    }

    /// Preenche `occurred_at`.
    #[must_use]
    #[inline]
    pub fn occurred_at(mut self, occurred_at: impl Into<Nullable<DateTime<Utc>>>) -> Self {
        self.occurred_at = occurred_at.into();
        self
    }

    /// Preenche `serial`.
    #[must_use]
    #[inline]
    pub fn serial(mut self, serial: impl Into<Nullable<String>>) -> Self {
        self.serial = serial.into();
        self
    }

    /// Preenche `to_bin_id`.
    #[must_use]
    #[inline]
    pub fn to_bin_id(mut self, to_bin_id: impl Into<Nullable<String>>) -> Self {
        self.to_bin_id = to_bin_id.into();
        self
    }

    /// Preenche `uom_id`.
    #[must_use]
    #[inline]
    pub fn uom_id(mut self, uom_id: impl Into<Nullable<String>>) -> Self {
        self.uom_id = uom_id.into();
        self
    }
}

/// Uma linha no corpo de `POST /v1/stock/transfer-orders`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TransferOrderLineBody {
    /// Posição de origem, quando o depósito de origem é endereçado. Ausente, o
    /// sistema escolhe na ordem do percurso.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub from_bin_id: Nullable<String>,
    /// Lote a mover. **Obrigatório** quando o produto controla lote: a ordem
    /// não escolhe lote sozinha.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub lot_id: Nullable<String>,
    /// Quantidade (decimal em string).
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Número de série da peça, **obrigatório** em produto serializado, com
    /// quantidade 1.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub serial: Nullable<String>,
    /// Unidade da quantidade. Ausente, a unidade base.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub uom_id: Nullable<String>,
    /// SKU.
    pub variant_id: String,
}

impl TransferOrderLineBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(quantity: Decimal, variant_id: impl Into<String>) -> Self {
        Self {
            quantity,
            variant_id: variant_id.into(),
            from_bin_id: Nullable::Absent,
            lot_id: Nullable::Absent,
            serial: Nullable::Absent,
            uom_id: Nullable::Absent,
        }
    }

    /// Preenche `from_bin_id`.
    #[must_use]
    #[inline]
    pub fn from_bin_id(mut self, from_bin_id: impl Into<Nullable<String>>) -> Self {
        self.from_bin_id = from_bin_id.into();
        self
    }

    /// Preenche `lot_id`.
    #[must_use]
    #[inline]
    pub fn lot_id(mut self, lot_id: impl Into<Nullable<String>>) -> Self {
        self.lot_id = lot_id.into();
        self
    }

    /// Preenche `serial`.
    #[must_use]
    #[inline]
    pub fn serial(mut self, serial: impl Into<Nullable<String>>) -> Self {
        self.serial = serial.into();
        self
    }

    /// Preenche `uom_id`.
    #[must_use]
    #[inline]
    pub fn uom_id(mut self, uom_id: impl Into<Nullable<String>>) -> Self {
        self.uom_id = uom_id.into();
        self
    }
}

/// Uma linha no corpo de `POST /v1/stock/transformations`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TransformationLineBody {
    /// Só em entrada: quanto foi destruído antes de virar produto. Ausente = 0.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub abnormal_quantity: Nullable<Decimal>,
    /// Só em saída: `stock` (vira mercadoria) ou `normal_loss` (quebra
    /// esperada). Ausente = `stock`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub disposition: Nullable<StockTransformationDisposition>,
    /// Lote: restringe o consumo, ou nomeia o lote produzido.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub lot_id: Nullable<String>,
    /// Quantidade, na unidade base.
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Só em saída, e só com `declared_share`.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub share_percent: Nullable<Decimal>,
    /// `input` (consumido) ou `output` (resultante). Obrigatório.
    pub side: StockTransformationSide,
    /// SKU.
    pub variant_id: String,
}

impl TransformationLineBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        quantity: Decimal,
        side: StockTransformationSide,
        variant_id: impl Into<String>,
    ) -> Self {
        Self {
            quantity,
            side,
            variant_id: variant_id.into(),
            abnormal_quantity: Nullable::Absent,
            disposition: Nullable::Absent,
            lot_id: Nullable::Absent,
            share_percent: Nullable::Absent,
        }
    }

    /// Preenche `abnormal_quantity`.
    #[must_use]
    #[inline]
    pub fn abnormal_quantity(mut self, abnormal_quantity: impl Into<Nullable<Decimal>>) -> Self {
        self.abnormal_quantity = abnormal_quantity.into();
        self
    }

    /// Preenche `disposition`.
    #[must_use]
    #[inline]
    pub fn disposition(
        mut self,
        disposition: impl Into<Nullable<StockTransformationDisposition>>,
    ) -> Self {
        self.disposition = disposition.into();
        self
    }

    /// Preenche `lot_id`.
    #[must_use]
    #[inline]
    pub fn lot_id(mut self, lot_id: impl Into<Nullable<String>>) -> Self {
        self.lot_id = lot_id.into();
        self
    }

    /// Preenche `share_percent`.
    #[must_use]
    #[inline]
    pub fn share_percent(mut self, share_percent: impl Into<Nullable<Decimal>>) -> Self {
        self.share_percent = share_percent.into();
        self
    }
}

/// Corpo de `POST /v1/stock/transformations/{id}/cancel` e `/reverse`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TransformationReasonBody {
    /// Obrigatório (até 500 caracteres).
    pub reason: String,
}

impl TransformationReasonBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(reason: impl Into<String>) -> Self {
        Self {
            reason: reason.into(),
        }
    }
}

/// Corpo de alteração de posição.
///
/// ⚠️ O **pai não viaja aqui**: mudar de pai reescreve o caminho da subárvore
/// inteira, e é reorganização de galpão, não correção de cadastro.
///
/// É o **estado desejado** da posição: campo opcional ausente é gravado vazio,
/// e os três booleanos são obrigatórios para que uma omissão não reative nem
/// desmarque nada calada. Quem muda um campo só relê a posição e devolve o resto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UpdateBinBody {
    /// O que a posição FAZ (`storage`, `picking`, `bulk`, `receiving`,
    /// `shipping`, `quarantine`, `damaged`, `production`, `transit`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub bin_type: Nullable<StockBinType>,
    /// Preenchido **bloqueia** a posição, ausente **desbloqueia**. Não há
    /// booleano separado de propósito: bloqueio sem motivo é bloqueio que
    /// ninguém sabe desfazer.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub block_reason: Nullable<String>,
    /// O segmento deste nível. Renomear **cascateia** para a subárvore.
    pub code: String,
    /// Posição inativa sai do cadastro corrente sem sumir do histórico.
    pub is_active: bool,
    /// Teto de unidades. ⚠️ Peso e volume dependem de dado que o `catalog`
    /// ainda não guarda.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub max_units: Nullable<Decimal>,
    /// Rótulo legível, opcional.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub name: Nullable<String>,
    /// Ordem de percurso da separação. Ausente é sem preferência.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub pick_sequence: Nullable<i32>,
    /// A posição comporta um lote só.
    pub single_lot: bool,
    /// A posição comporta uma variante só.
    pub single_variant: bool,
}

impl UpdateBinBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        code: impl Into<String>,
        is_active: bool,
        single_lot: bool,
        single_variant: bool,
    ) -> Self {
        Self {
            code: code.into(),
            is_active,
            single_lot,
            single_variant,
            bin_type: Nullable::Absent,
            block_reason: Nullable::Absent,
            max_units: Nullable::Absent,
            name: Nullable::Absent,
            pick_sequence: Nullable::Absent,
        }
    }

    /// Preenche `bin_type`.
    #[must_use]
    #[inline]
    pub fn bin_type(mut self, bin_type: impl Into<Nullable<StockBinType>>) -> Self {
        self.bin_type = bin_type.into();
        self
    }

    /// Preenche `block_reason`.
    #[must_use]
    #[inline]
    pub fn block_reason(mut self, block_reason: impl Into<Nullable<String>>) -> Self {
        self.block_reason = block_reason.into();
        self
    }

    /// Preenche `max_units`.
    #[must_use]
    #[inline]
    pub fn max_units(mut self, max_units: impl Into<Nullable<Decimal>>) -> Self {
        self.max_units = max_units.into();
        self
    }

    /// Preenche `name`.
    #[must_use]
    #[inline]
    pub fn name(mut self, name: impl Into<Nullable<String>>) -> Self {
        self.name = name.into();
        self
    }

    /// Preenche `pick_sequence`.
    #[must_use]
    #[inline]
    pub fn pick_sequence(mut self, pick_sequence: impl Into<Nullable<i32>>) -> Self {
        self.pick_sequence = pick_sequence.into();
        self
    }
}

/// Corpo da conferência de uma linha do recebimento: o que o conferente encontrou
/// de fato, que pode divergir do que a nota declarou.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct UpdateReceiptItemBody {
    /// Moeda do custo unitário.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub currency: Nullable<String>,
    /// Desconto incondicional declarado para esta linha.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub discount_amount: Nullable<Decimal>,
    /// Frete **declarado para esta linha**, string decimal.
    ///
    /// Ausente ≠ `"0"`: ausente deixa o rateio decidir, e zero afirma que esta
    /// linha não tem frete.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub freight_amount: Nullable<Decimal>,
    /// Seguro declarado para esta linha.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub insurance_amount: Nullable<Decimal>,
    /// Lote da mercadoria recebida nesta linha.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub lot: Nullable<LotRefBody>,
    /// Outras despesas acessórias declaradas para esta linha.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub other_amount: Nullable<Decimal>,
    /// O que chegou de fato, **na unidade do fornecedor** que a linha já
    /// registrou.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub received_quantity: Nullable<Decimal>,
    /// Tributo recuperável desta linha, informado por **quem recebe**.
    ///
    /// ⚠️ Não sai da nota do fornecedor: o `<imposto>` do `<det>` é a apuração
    /// dele, e o que gera crédito depende do regime de quem recebe.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub recoverable_tax_amount: Nullable<Decimal>,
    /// Custo unitário conferido, string decimal.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub unit_cost: Nullable<Decimal>,
    /// Resolve o de-para "código do fornecedor → SKU".
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub variant_id: Nullable<String>,
}

impl UpdateReceiptItemBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            currency: Nullable::Absent,
            discount_amount: Nullable::Absent,
            freight_amount: Nullable::Absent,
            insurance_amount: Nullable::Absent,
            lot: Nullable::Absent,
            other_amount: Nullable::Absent,
            received_quantity: Nullable::Absent,
            recoverable_tax_amount: Nullable::Absent,
            unit_cost: Nullable::Absent,
            variant_id: Nullable::Absent,
        }
    }

    /// Preenche `currency`.
    #[must_use]
    #[inline]
    pub fn currency(mut self, currency: impl Into<Nullable<String>>) -> Self {
        self.currency = currency.into();
        self
    }

    /// Preenche `discount_amount`.
    #[must_use]
    #[inline]
    pub fn discount_amount(mut self, discount_amount: impl Into<Nullable<Decimal>>) -> Self {
        self.discount_amount = discount_amount.into();
        self
    }

    /// Preenche `freight_amount`.
    #[must_use]
    #[inline]
    pub fn freight_amount(mut self, freight_amount: impl Into<Nullable<Decimal>>) -> Self {
        self.freight_amount = freight_amount.into();
        self
    }

    /// Preenche `insurance_amount`.
    #[must_use]
    #[inline]
    pub fn insurance_amount(mut self, insurance_amount: impl Into<Nullable<Decimal>>) -> Self {
        self.insurance_amount = insurance_amount.into();
        self
    }

    /// Preenche `lot`.
    #[must_use]
    #[inline]
    pub fn lot(mut self, lot: impl Into<Nullable<LotRefBody>>) -> Self {
        self.lot = lot.into();
        self
    }

    /// Preenche `other_amount`.
    #[must_use]
    #[inline]
    pub fn other_amount(mut self, other_amount: impl Into<Nullable<Decimal>>) -> Self {
        self.other_amount = other_amount.into();
        self
    }

    /// Preenche `received_quantity`.
    #[must_use]
    #[inline]
    pub fn received_quantity(mut self, received_quantity: impl Into<Nullable<Decimal>>) -> Self {
        self.received_quantity = received_quantity.into();
        self
    }

    /// Preenche `recoverable_tax_amount`.
    #[must_use]
    #[inline]
    pub fn recoverable_tax_amount(
        mut self,
        recoverable_tax_amount: impl Into<Nullable<Decimal>>,
    ) -> Self {
        self.recoverable_tax_amount = recoverable_tax_amount.into();
        self
    }

    /// Preenche `unit_cost`.
    #[must_use]
    #[inline]
    pub fn unit_cost(mut self, unit_cost: impl Into<Nullable<Decimal>>) -> Self {
        self.unit_cost = unit_cost.into();
        self
    }

    /// Preenche `variant_id`.
    #[must_use]
    #[inline]
    pub fn variant_id(mut self, variant_id: impl Into<Nullable<String>>) -> Self {
        self.variant_id = variant_id.into();
        self
    }
}

/// Alteração do depósito. É o estado **desejado**, não um delta.
///
/// O `code` não está aqui de propósito: ele é a chave que integração de terceiro
/// usa, e trocá-lo renomearia o depósito na tela e o TROCARIA na API.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UpdateWarehouseBody {
    /// Centro de custo. Ausente ou vazio **desliga** a dimensão.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cost_center_id: Nullable<String>,
    /// Depósito externo (ver o cadastro). Ausente = `false`, e é estado
    /// desejado como os demais campos.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external: Option<bool>,
    /// Rótulo do dono externo. Ausente ou vazio limpa.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub external_ref: Nullable<String>,
    /// `false` aposenta o depósito: ele some das listas de destino e continua
    /// respondendo por tudo que já passou por ele. **Saldo não some.**
    pub is_active: bool,
    /// Nome exibível. Em branco é recusado.
    pub name: String,
    /// CEP de onde a mercadoria sai, oito dígitos. Ausente ou vazio
    /// limpa, como os demais campos: este corpo é o estado desejado.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub postal_code: Nullable<String>,
}

impl UpdateWarehouseBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(is_active: bool, name: impl Into<String>) -> Self {
        Self {
            is_active,
            name: name.into(),
            cost_center_id: Nullable::Absent,
            external: None,
            external_ref: Nullable::Absent,
            postal_code: Nullable::Absent,
        }
    }

    /// Preenche `cost_center_id`.
    #[must_use]
    #[inline]
    pub fn cost_center_id(mut self, cost_center_id: impl Into<Nullable<String>>) -> Self {
        self.cost_center_id = cost_center_id.into();
        self
    }

    /// Preenche `external`.
    #[must_use]
    #[inline]
    pub fn external(mut self, external: bool) -> Self {
        self.external = Some(external);
        self
    }

    /// Preenche `external_ref`.
    #[must_use]
    #[inline]
    pub fn external_ref(mut self, external_ref: impl Into<Nullable<String>>) -> Self {
        self.external_ref = external_ref.into();
        self
    }

    /// Preenche `postal_code`.
    #[must_use]
    #[inline]
    pub fn postal_code(mut self, postal_code: impl Into<Nullable<String>>) -> Self {
        self.postal_code = postal_code.into();
        self
    }
}

/// Preço de uma variante no pedido direto da requisição.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VariantPriceBody {
    /// Preço por unidade base (decimal em string).
    #[serde(with = "crate::wire::exact")]
    pub unit_price: Decimal,
    /// SKU, uma das linhas da requisição.
    pub variant_id: String,
}

impl VariantPriceBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(unit_price: Decimal, variant_id: impl Into<String>) -> Self {
        Self {
            unit_price,
            variant_id: variant_id.into(),
        }
    }
}

/// Corpo de `POST /v1/stock/remittances/{id}/waive`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WaiveRemittanceBody {
    /// Obrigatório. Uma dispensa sem motivo é indistinguível de alguém limpando
    /// a fila para ela parar de incomodar (até 500 caracteres).
    pub reason: String,
}

impl WaiveRemittanceBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(reason: impl Into<String>) -> Self {
        Self {
            reason: reason.into(),
        }
    }
}
