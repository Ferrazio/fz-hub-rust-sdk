//! Chamadas com parâmetros opcionais do módulo `billing`.
// Gerado por scripts/generate.ts. Não edite.

use super::{
    AiUsageBreakdownDto, AiUsageGroupDto, ExtraChargePageDto, InvoicePageDto,
    InvoiceSupportPageDto, LeadPackPurchaseResponseDto, LicenseActivationPageDto,
    LicenseHolderPageDto, LicensePurchaseResponseDto, ModulePurchaseResponseDto,
    PaymentMethodResponseDto, PurchasePageDto, ReportsUsageDto, WalletEntryPageDto,
    WalletTopUpResponseDto,
};
use crate::call::{operation, paginated};
use chrono::NaiveDate;

operation! {
    /// Chamada de `billing().get_ai_usage_breakdown`.
    GetAiUsageBreakdown -> AiUsageBreakdownDto
}
impl GetAiUsageBreakdown {
    /// Primeiro dia, inclusive (`AAAA-MM-DD`).
    #[inline]
    pub fn from(mut self, from: NaiveDate) -> Self {
        self.0.set_query("from", &from);
        self
    }

    /// Último dia, inclusive (`AAAA-MM-DD`).
    #[inline]
    pub fn to(mut self, to: NaiveDate) -> Self {
        self.0.set_query("to", &to);
        self
    }

    /// Fuso IANA que separa os dias. Ausente: `America/Sao_Paulo`.
    #[inline]
    pub fn timezone(mut self, timezone: &str) -> Self {
        self.0.set_query("timezone", &timezone);
        self
    }

    /// Agrupamento. Ausente: `feature`.
    #[inline]
    pub fn group(mut self, group: AiUsageGroupDto) -> Self {
        self.0.set_query("group", &group);
        self
    }

    /// Tamanho da página; ignorado em `feature`.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor **opaco**; ignorado em `feature`.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }

    /// `current` ou `previous`: o ciclo de cobrança da organização (o mesmo
    /// da fatura); não se mistura com `from`, `to` nem `timezone` (400).
    #[inline]
    pub fn cycle(mut self, cycle: &str) -> Self {
        self.0.set_query("cycle", &cycle);
        self
    }
}
paginated!(GetAiUsageBreakdown, AiUsageBreakdownDto, items);

operation! {
    /// Chamada de `billing().get_reports_usage`.
    GetReportsUsage -> ReportsUsageDto
}
impl GetReportsUsage {
    /// Mês da fatura AAAA-MM; vazio = a próxima fatura
    #[inline]
    pub fn period(mut self, period: &str) -> Self {
        self.0.set_query("period", &period);
        self
    }

    /// Tamanho da página (padrão 50, teto 200)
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
paginated!(GetReportsUsage, ReportsUsageDto, items);

operation! {
    /// Chamada de `billing().list_extra_charges`.
    ListExtraCharges -> ExtraChargePageDto
}
impl ListExtraCharges {
    /// Itens por página (clamp no núcleo financeiro)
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
paginated!(ListExtraCharges, ExtraChargePageDto, items);

operation! {
    /// Chamada de `billing().list_invoices`.
    ListInvoices -> InvoicePageDto
}
impl ListInvoices {
    /// Itens por página (clamp no serviço: padrão 12, teto 60)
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
paginated!(ListInvoices, InvoicePageDto, items);

operation! {
    /// Chamada de `billing().list_invoice_support`.
    ListInvoiceSupport -> InvoiceSupportPageDto
}
impl ListInvoiceSupport {
    /// `invoice` ou `extra_charge`
    #[inline]
    pub fn target_kind(mut self, target_kind: &str) -> Self {
        self.0.set_query("target_kind", &target_kind);
        self
    }

    /// Com `target_kind`: só os pedidos deste alvo
    #[inline]
    pub fn target_id(mut self, target_id: &str) -> Self {
        self.0.set_query("target_id", &target_id);
        self
    }

    /// Itens por página (padrão 20, teto 100)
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
paginated!(ListInvoiceSupport, InvoiceSupportPageDto, items);

operation! {
    /// Chamada de `billing().list_license_activations`.
    ListLicenseActivations -> LicenseActivationPageDto
}
impl ListLicenseActivations {
    /// users | members | marketing_members; vazio = todas
    #[inline]
    pub fn metric(mut self, metric: &str) -> Self {
        self.0.set_query("metric", &metric);
        self
    }

    /// Mês AAAA-MM; vazio = o corrente
    #[inline]
    pub fn period(mut self, period: &str) -> Self {
        self.0.set_query("period", &period);
        self
    }

    /// Tamanho da página (padrão 200, teto 500)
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
paginated!(ListLicenseActivations, LicenseActivationPageDto, items);

operation! {
    /// Chamada de `billing().list_license_holders`.
    ListLicenseHolders -> LicenseHolderPageDto
}
impl ListLicenseHolders {
    /// Tamanho da página (padrão 100, teto 500)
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
paginated!(ListLicenseHolders, LicenseHolderPageDto, items);

operation! {
    /// Chamada de `billing().list_purchases`.
    ListPurchases -> PurchasePageDto
}
impl ListPurchases {
    /// Itens por página (clamp no serviço: padrão 20, teto 100)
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
paginated!(ListPurchases, PurchasePageDto, items);

operation! {
    /// Chamada de `billing().list_wallet_entries`.
    ListWalletEntries -> WalletEntryPageDto
}
impl ListWalletEntries {
    /// Itens por página (clamp no serviço: padrão 20, teto 100)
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
paginated!(ListWalletEntries, WalletEntryPageDto, items);

operation! {
    /// Chamada de `billing().purchase_lead_packs`.
    PurchaseLeadPacks -> LeadPackPurchaseResponseDto
}
impl PurchaseLeadPacks {
    /// Opcional. Repetir o pedido com a mesma chave devolve a mesma compra, mesmo depois de paga, sem cobrar de novo
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `billing().purchase_licenses`.
    PurchaseLicenses -> LicensePurchaseResponseDto
}
impl PurchaseLicenses {
    /// Opcional, 1 a 128 caracteres ASCII visiveis. Repetir o pedido com a mesma chave devolve a mesma compra em qualquer estado, sem cobrar nem debitar o saldo de novo
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `billing().purchase_module`.
    PurchaseModule -> ModulePurchaseResponseDto
}
impl PurchaseModule {
    /// Opcional, 1 a 128 caracteres ASCII visiveis. Repetir o pedido com a mesma chave devolve a mesma compra em qualquer estado, sem cobrar de novo
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `billing().purchase_package`.
    PurchasePackage -> ModulePurchaseResponseDto
}
impl PurchasePackage {
    /// Opcional, 1 a 128 caracteres ASCII visiveis. Repetir o pedido com a mesma chave devolve a mesma compra em qualquer estado, sem cobrar de novo
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `billing().set_payment_method`.
    SetPaymentMethod -> PaymentMethodResponseDto
}
impl SetPaymentMethod {
    /// Opcional, 1 a 128 caracteres ASCII visiveis. Repetir a troca com a mesma chave devolve a conta como ficou, sem levar o token de cartao (de uso unico) de novo ao cofre
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `billing().top_up_wallet`.
    TopUpWallet -> WalletTopUpResponseDto
}
impl TopUpWallet {
    /// Opcional, 1 a 128 caracteres ASCII visiveis. Repetir o pedido com a mesma chave devolve a mesma recarga em qualquer estado, sem cobrar de novo
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}
