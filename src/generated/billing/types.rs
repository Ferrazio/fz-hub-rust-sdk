//! Tipos do módulo `billing`.
// Gerado por scripts/generate.ts. Não edite.

use crate::generated::shared::{
    AiUsageTotalsDto, BillingPersonType, BillingPurchaseMethod, BillingPurchaseStatus,
    PayerAddressBody, PurchasePayerBody,
};
use crate::types::{Nullable, Secret, string_enum};
use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

/// O consumo de I.A. da organização numa janela, agrupado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiUsageBreakdownDto {
    /// Primeiro dia lido.
    pub from: NaiveDate,
    /// O agrupamento lido.
    pub group: AiUsageGroupDto,
    /// Cursor da próxima página; vazio na última e sempre em `feature`.
    pub next_page_token: String,
    /// Quem gastou mais tokens primeiro.
    pub slices: Vec<AiUsageSliceDto>,
    /// O fuso resolvido.
    pub timezone: String,
    /// Último dia lido.
    pub to: NaiveDate,
    /// A janela inteira, todos os grupos e o consumo sem origem.
    pub totals: AiUsageTotalsDto,
    /// O valor da janela inteira, em reais.
    #[serde(with = "crate::wire::exact")]
    pub value_brl: Decimal,
}

impl crate::Page for AiUsageBreakdownDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for AiUsageBreakdownDto {
    type Item = AiUsageSliceDto;
    fn into_items(self) -> Vec<AiUsageSliceDto> {
        self.slices
    }
}

string_enum! {
    /// Como o detalhe do consumo de I.A. é agrupado.
    pub enum AiUsageGroupDto {
        Feature = "feature",
        Connection = "connection",
        Campaign = "campaign",
        Conversation = "conversation",
    }
}

/// Um grupo do detalhe do consumo de I.A.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AiUsageSliceDto {
    /// Só em `feature`: o valor sai do saldo pré-pago (classificação de
    /// lead). Os outros recursos estão na mensalidade do módulo, e o valor é o
    /// que custariam pelo preço do modelo.
    pub billed_on_balance: bool,
    /// Em `feature`: `attendance`, `vision`, `assistant`,
    /// `campaign_classification`, `ig_label` ou `ig_match` (vazio nas linhas
    /// antigas sem recurso). Nos outros grupos, o id (Snowflake) da conexão do
    /// Social, da campanha do Marketing ou da conversa do Social.
    pub key: String,
    /// O gasto.
    pub totals: AiUsageTotalsDto,
    /// Chamadas sem preço (a visão, modelo fora do catálogo): fora do valor.
    #[serde(with = "crate::wire::exact")]
    pub unpriced_calls: i64,
    /// Soma de cada chamada pelo preço ao cliente congelado nela, em reais.
    #[serde(with = "crate::wire::exact")]
    pub value_brl: Decimal,
}

/// O que o cliente manda para escolher quem paga a licença de uma pessoa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AssignLicenseBody {
    /// Organização do tenant que passa a pagar a licença.
    pub organization_id: String,
}

impl AssignLicenseBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(organization_id: impl Into<String>) -> Self {
        Self {
            organization_id: organization_id.into(),
        }
    }
}

/// A conta de cobrança do tenant/org da sessão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BillingAccountDto {
    /// Débito automático no cartão ligado e funcionando.
    pub auto_charge: bool,
    /// Quando a conta foi encerrada (RFC 3339). `null` = não está encerrada.
    pub closed_at: Option<DateTime<Utc>>,
    /// Arquivos que o encerramento mandou para a lixeira.
    #[serde(with = "crate::wire::exact")]
    pub closed_files: i64,
    /// Dívida cancelada no encerramento, decimal em texto. Vazio sem
    /// encerramento.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub closed_written_off: Option<Decimal>,
    /// Dia em que a conta suspensa vai ser encerrada (`YYYY-MM-DD`). `null` =
    /// não está suspensa.
    pub closes_on: Option<NaiveDate>,
    /// Moeda ISO 4217.
    pub currency: String,
    /// Fechamento e vencimento da próxima fatura. Só leitura: a
    /// régua é do tenant ou da organização e quem muda é o dono da
    /// plataforma. Ausente quando o servidor não mandou.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cycle: Option<BillingCycleDto>,
    /// A conta não paga a plataforma: a marcada isenta e a do tenant da
    /// Ferrazio, que é quem cobra. A tela diz "isenta" em vez de
    /// pedir forma de pagamento.
    pub exempt: bool,
    /// A próxima fatura como ela sairia hoje, calculada pelo servidor com as
    /// mesmas regras da apuração.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forecast: Option<InvoiceDto>,
    /// Há cartão guardado no cofre.
    pub has_card: bool,
    /// `pix` | `boleto` | `card` | `pix_automatic`. Vazio = ainda não escolhido.
    pub method: BillingChargeMethod,
    /// Menor total que vira cobrança, decimal em texto. Abaixo dele a fatura
    /// acumula para o mês seguinte.
    #[serde(with = "crate::wire::exact")]
    pub min_amount: Decimal,
    /// O mês corrente: total, pago, o que falta e cada cobrança.
    /// Ausente na resposta da troca de meio de pagamento.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub month: Option<BillingMonthDto>,
    /// Primeiro dia do próximo mês a faturar (`YYYY-MM-DD`).
    pub next_period: String,
    /// Soma das faturas em aberto, decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub open_amount: Decimal,
    /// Quem paga. Ausente enquanto ninguém informou.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payer: Option<BillingPayerDto>,
    /// Pix Automático da assinatura. A oferta aqui é a do
    /// adquirente que cobra a assinatura (o da Ferrazio); a do tenant, para
    /// cobranças do próprio tenant, é `GET /v1/pay/pix-automatic/offer`.
    /// Ausente na troca de meio de pagamento ou quando o pay não respondeu.
    pub pix_automatic: Option<PixAutomaticStatusDto>,
    /// `none` (nunca comprou nem foi medida) | `active` | `overdue` (fatura
    /// vencida, acesso mantido) | `suspended` (módulos pagos fechados) |
    /// `closed` (encerrada depois de 180 dias suspensa).
    pub status: BillingAccountStatus,
    /// RFC 3339. `null` = não suspensa.
    pub suspended_at: Option<DateTime<Utc>>,
    /// O teste grátis da conta. Ausente = nunca testou.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trial: Option<TrialDto>,
    /// Uso medido agora, por faixa.
    pub usage: Vec<UsageReadingDto>,
}

string_enum! {
    /// Meio com que a conta paga as faturas: os da compra mais o Pix Automático.
    /// Só documenta os valores, o fio é texto.
    pub enum BillingAccountMethod {
        Pix = "pix",
        Boleto = "boleto",
        Card = "card",
        PixAutomatic = "pix_automatic",
    }
}

string_enum! {
    /// Estado da conta de cobrança: só documenta os valores, o fio é texto.
    pub enum BillingAccountStatus {
        None = "none",
        Active = "active",
        Overdue = "overdue",
        Suspended = "suspended",
        Closed = "closed",
    }
}

string_enum! {
    /// Origem do registro de ativação: só documenta os valores, o fio é texto.
    pub enum BillingActivationSource {
        Live = "live",
        Backfill = "backfill",
    }
}

string_enum! {
    /// Estado do envelope do termo do teste enterprise no Assinador: só documenta os valores, o fio é texto.
    pub enum BillingAgreementStatus {
        Draft = "draft",
        Sent = "sent",
        Completed = "completed",
        Declined = "declined",
        Expired = "expired",
        Cancelled = "cancelled",
        Empty = "",
    }
}

/// Chave pública do adquirente para tokenizar o cartão no navegador.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BillingCardKeyDto {
    /// Conta conectada do recebedor, quando o adquirente usa uma. Vazio =
    /// a plataforma recebe direto.
    pub connected_account: String,
    /// Adquirente (`stripe`): o front escolhe o SDK por ele.
    pub provider_code: String,
    /// Chave **pública**. Não é segredo.
    pub public_key: String,
}

string_enum! {
    /// Tipo de compra avulsa: só documenta os valores, o fio é texto.
    pub enum BillingChargeKind {
        Module = "module",
        Package = "package",
        LeadPacks = "lead_packs",
        InstagramBlocks = "instagram_blocks",
        WalletTopUp = "wallet_top_up",
    }
}

string_enum! {
    /// Meio guardado na conta ou usado na compra do mês: só documenta os valores, o fio é texto.
    pub enum BillingChargeMethod {
        Pix = "pix",
        Boleto = "boleto",
        Card = "card",
        PixAutomatic = "pix_automatic",
        Empty = "",
    }
}

/// Fechamento e vencimento de uma fatura.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BillingCycleDto {
    /// Dia em que ela fecha, 00:00 em America/Sao_Paulo (`YYYY-MM-DD`).
    pub closes_on: NaiveDate,
    /// Dia do fechamento na régua, 1 a 28.
    pub closing_day: i32,
    /// Dia do vencimento na régua, 1 a 28.
    pub due_day: i32,
    /// Vencimento, já em dia útil (`YYYY-MM-DD`).
    pub due_on: NaiveDate,
    /// A fatura (`YYYY-MM-01`).
    pub period: NaiveDate,
    /// De que camada veio: `platform`, `tenant`, `organization` ou `fallback`.
    pub source: String,
}

string_enum! {
    /// Estado do teste enterprise: só documenta os valores, o fio é texto.
    pub enum BillingEnterpriseTrialStatus {
        AwaitingSignature = "awaiting_signature",
        Running = "running",
        Ended = "ended",
        Converted = "converted",
        AgreementRefused = "agreement_refused",
        Canceled = "canceled",
    }
}

string_enum! {
    /// Meio de um instrumento ou de uma baixa da cobrança adicional: só
    /// documenta os valores, o fio é texto. `customer_credit` é o saldo
    /// pré-pago; `manual`, baixa registrada à mão ou fora do adquirente.
    pub enum BillingExtraChargeMethod {
        Pix = "pix",
        Boleto = "boleto",
        Card = "card",
        Crypto = "crypto",
        CustomerCredit = "customer_credit",
        Manual = "manual",
    }
}

string_enum! {
    /// Situação de uma parcela da cobrança adicional: só documenta os valores, o
    /// fio é texto. `overdue` é derivado do calendário.
    pub enum BillingExtraChargeStatus {
        Open = "open",
        Partial = "partial",
        Overdue = "overdue",
        Paid = "paid",
        Canceled = "canceled",
        Refunded = "refunded",
    }
}

string_enum! {
    /// Meio da recarga do saldo: só documenta os valores, o fio
    /// é texto. Boleto só a partir de R$ 100.
    pub enum BillingInstantMethod {
        Pix = "pix",
        Boleto = "boleto",
        Card = "card",
    }
}

string_enum! {
    /// Por onde a fatura é cobrada: só documenta os valores, o fio é texto.
    pub enum BillingInvoiceCollection {
        Subscription = "subscription",
        OnDemand = "on_demand",
        Pending = "pending",
    }
}

string_enum! {
    /// Tipo de linha da fatura: só documenta os valores, o fio é texto.
    pub enum BillingInvoiceLineKind {
        Module = "module",
        Usage = "usage",
        Carryover = "carryover",
        Overage = "overage",
        SplitRetention = "split_retention",
        WalletPayment = "wallet_payment",
        WalletInvoiced = "wallet_invoiced",
        AiFxAdjustment = "ai_fx_adjustment",
        Service = "service",
    }
}

string_enum! {
    /// Meio do pagamento avulso de uma fatura. Só documenta os
    /// valores, o fio é texto.
    pub enum BillingInvoicePayMethod {
        Pix = "pix",
        Boleto = "boleto",
    }
}

string_enum! {
    /// Estado da fatura: só documenta os valores, o fio é texto.
    pub enum BillingInvoiceStatus {
        Open = "open",
        Paid = "paid",
        Exempt = "exempt",
        Carried = "carried",
        Waived = "waived",
        Canceled = "canceled",
        Forecast = "forecast",
    }
}

string_enum! {
    /// Origem de uma vaga de licença: só documenta os valores, o fio é texto.
    pub enum BillingLicenseSeatKind {
        Free = "free",
        Purchased = "purchased",
        Overage = "overage",
    }
}

string_enum! {
    /// Situação de uma vaga de licença: só documenta os valores, o fio é texto.
    pub enum BillingLicenseSeatState {
        InUse = "in_use",
        Reserved = "reserved",
    }
}

string_enum! {
    /// O que uma compra de módulo leva: só documenta os valores, o fio é texto.
    pub enum BillingModulePurchaseKind {
        Module = "module",
        Package = "package",
    }
}

string_enum! {
    /// Tipo de cobrança do mês: só documenta os valores, o fio é texto.
    pub enum BillingMonthChargeKind {
        Invoice = "invoice",
        Module = "module",
        Package = "package",
        LeadPacks = "lead_packs",
        InstagramBlocks = "instagram_blocks",
        WalletTopUp = "wallet_top_up",
    }
}

string_enum! {
    /// Situação de uma cobrança do mês: só documenta os valores, o fio é texto.
    pub enum BillingMonthChargeState {
        Paid = "paid",
        Open = "open",
        Overdue = "overdue",
        Carried = "carried",
    }
}

/// O mês corrente da conta. `total` = `paid` + `remaining` +
/// `carried`, decimais em texto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BillingMonthDto {
    /// Fatura abaixo do mínimo que foi para a do mês seguinte.
    #[serde(with = "crate::wire::exact")]
    pub carried: Decimal,
    /// As cobranças, da mais nova para a mais velha.
    pub charges: Vec<MonthChargeDto>,
    /// Parte de `remaining` com o prazo vencido.
    #[serde(with = "crate::wire::exact")]
    pub overdue: Decimal,
    /// O que já foi pago.
    #[serde(with = "crate::wire::exact")]
    pub paid: Decimal,
    /// Primeiro dia do mês (`YYYY-MM-DD`).
    pub period: String,
    /// O que falta pagar, vencido ou não, contando faturas abertas de meses
    /// anteriores.
    #[serde(with = "crate::wire::exact")]
    pub remaining: Decimal,
    /// Tudo o que o mês juntou.
    #[serde(with = "crate::wire::exact")]
    pub total: Decimal,
    /// As compras do mês passaram do teto de leitura: os totais não contam
    /// todas. A tela manda para o histórico.
    pub truncated: bool,
}

/// Pagador guardado na conta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BillingPayerDto {
    /// Endereço de cobrança, guardado no primeiro boleto. `null` = nunca
    /// informado.
    pub address: Option<PayerAddressBody>,
    /// CPF/CNPJ.
    pub document: String,
    /// E-mail de cobrança.
    pub email: String,
    /// Nome.
    pub name: String,
    /// `natural` (CPF) ou `legal` (CNPJ).
    pub person_type: BillingPersonType,
    /// Telefone com DDD. Vazio no pagador guardado antes de o campo existir:
    /// a próxima cobrança pede o pagador de novo.
    pub phone: String,
}

string_enum! {
    /// Situação da autorização de Pix Automático: só documenta os valores, o fio é texto.
    pub enum BillingPixAutomaticStatus {
        Pending = "pending",
        Active = "active",
        Cancelled = "cancelled",
    }
}

string_enum! {
    /// Situação do pedido de proposta: só documenta os valores, o fio é texto.
    pub enum BillingQuoteStatus {
        Open = "open",
        Answered = "answered",
        Canceled = "canceled",
    }
}

string_enum! {
    /// Meio da compra de módulo: o boleto entra ao lado do Pix e do
    /// cartão. Só documenta os valores, o fio é texto.
    pub enum BillingSubscriptionMethod {
        Pix = "pix",
        Boleto = "boleto",
        Card = "card",
    }
}

string_enum! {
    /// Estado do pedido de suporte, espelhado do chamado: só documenta os
    /// valores, o fio é texto.
    pub enum BillingSupportStatus {
        Open = "open",
        Pending = "pending",
        Resolved = "resolved",
        Closed = "closed",
    }
}

string_enum! {
    /// Sobre o que é o pedido de suporte: só documenta os valores, o fio é texto.
    pub enum BillingSupportTargetKind {
        Invoice = "invoice",
        ExtraCharge = "extra_charge",
    }
}

/// Um bônus com resto no saldo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BillingWalletBonusDto {
    /// O valor dado, decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Até quando vale (RFC 3339); `null` quando não vence. Vencido, o resto
    /// sai do saldo numa linha `bonus_expiry` do extrato.
    pub expires_at: Option<DateTime<Utc>>,
    /// Id do bônus (Snowflake em texto); o mesmo `bonus_id` do extrato.
    pub id: String,
    /// O motivo do bônus ("bônus parceiro").
    pub reason: String,
    /// O que ainda resta dele no saldo, decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub remaining: Decimal,
}

/// O saldo pré-pago da conta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BillingWalletDto {
    /// Quanto a conta pode gastar agora, decimal em texto. Igual a `balance`
    /// na conta comum; é o que a compra confere antes de pedir recarga.
    #[serde(with = "crate::wire::exact")]
    pub available: Decimal,
    /// Saldo de agora, decimal em texto. `0` para quem nunca recarregou.
    #[serde(with = "crate::wire::exact")]
    pub balance: Decimal,
    /// A parte do saldo que é bônus, já contida em `balance`:
    /// cada bônus com resto e ainda válido, do que sai primeiro (vence antes)
    /// para o que sai por último. Toda compra gasta o bônus antes da recarga
    /// paga. Vazia quando não há bônus.
    pub bonuses: Vec<BillingWalletBonusDto>,
    /// Moeda ISO 4217.
    pub currency: String,
    /// Saldo livre para a cobrança adicional, decimal em texto: o saldo menos
    /// as recargas pagas com destino (fatura, licença, pacote) ainda não
    /// consumidas, nunca negativo e sem o limite do pós-pago. É o que o
    /// "pagar com saldo" da cobrança adicional e a baixa automática tiram;
    /// `available` pode ser maior. Mostre este número na promessa "sai do
    /// saldo".
    #[serde(with = "crate::wire::exact")]
    pub free: Decimal,
    /// Há cartão guardado na conta: libera a recarga no cartão e o "pagar e
    /// rodar".
    pub has_card: bool,
    /// Maior recarga aceita, decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub max_top_up: Decimal,
    /// Menor recarga aceita, decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub min_top_up: Decimal,
}

string_enum! {
    /// Tipo de movimento do saldo pré-pago: só documenta os valores, o fio é texto.
    pub enum BillingWalletMovementKind {
        TopUp = "top_up",
        Spend = "spend",
        Hold = "hold",
        Release = "release",
        Refund = "refund",
        Bonus = "bonus",
        BonusExpiry = "bonus_expiry",
        InvoicePayment = "invoice_payment",
        BonusRevoke = "bonus_revoke",
        Invoiced = "invoiced",
        DoublePayment = "double_payment",
        AiFxAdjustment = "ai_fx_adjustment",
    }
}

/// Catálogo comercial inteiro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CatalogDto {
    /// Módulos avulsos, com a mensalidade de cada um.
    pub modules: Vec<ModulePriceDto>,
    /// Pacotes fechados, com o preço mensal do conjunto.
    pub packages: Vec<PackageDto>,
    /// Planos à venda: a edição corrente de cada nível de cada módulo. Módulo
    /// sem plano aqui é vendido pelo `base_price_month`.
    pub plans: Vec<ModulePlanDto>,
    /// Unidades vendidas avulsas, compra única (ex.: `lead_pack`).
    pub unit_prices: Vec<UnitPriceDto>,
    /// Faixas de cobrança por uso (GB, licença), sempre em regime de penhasco.
    pub usage_tiers: Vec<UsageTierDto>,
}

/// Uso do mês corrente de uma métrica do plano de uma contratação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ContractUsageDto {
    /// Métrica do plano (`PlanLimitDto.metric`: `transactions`, `invoices`).
    pub metric: String,
    /// Quantidade usada desde o início do mês (ou da contratação), decimal
    /// em texto.
    #[serde(with = "crate::wire::exact")]
    pub used_qty: Decimal,
}

/// Teste empresarial com termo assinado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EnterpriseTrialDto {
    /// RFC 3339; `null` enquanto o termo não foi assinado.
    pub agreement_signed_at: Option<DateTime<Utc>>,
    /// Estado do envelope do termo no Assinador (`draft`, `sent`,
    /// `completed`, `declined`, `expired` ou `cancelled`); vazio antes de sair.
    pub agreement_status: BillingAgreementStatus,
    /// Empresa que testa, como vai no termo.
    pub company_name: String,
    /// Fim do teste, RFC 3339; `null` antes da assinatura.
    pub ends_at: Option<DateTime<Utc>>,
    /// Módulos que o teste abre.
    pub modules: Vec<String>,
    /// E-mail de quem assina, mascarado (`a***@acme.com.br`).
    pub signer_email_masked: String,
    /// Quem assina o termo.
    pub signer_name: String,
    /// Começo do teste, RFC 3339; `null` antes da assinatura.
    pub started_at: Option<DateTime<Utc>>,
    /// `awaiting_signature`, `running`, `ended`, `converted`,
    /// `agreement_refused` ou `canceled`.
    pub status: BillingEnterpriseTrialStatus,
    /// Dias de teste.
    pub trial_days: i32,
}

/// Uma parcela de cobrança adicional paga com o saldo pré-pago.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ExtraChargeBalancePaymentDto {
    /// Quanto saiu do saldo, decimal em texto: o que faltava da parcela.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Saldo da conta logo depois, decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub balance: Decimal,
    /// Moeda ISO 4217.
    pub currency: String,
    /// Id da parcela paga (Snowflake em texto).
    pub installment_id: String,
}

/// Uma cobrança adicional com todas as parcelas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ExtraChargeDetailDto {
    /// O resumo, como na listagem.
    pub charge: ExtraChargeDto,
    /// Parcelas em ordem de número.
    pub installments: Vec<ExtraChargeInstallmentDto>,
}

/// Uma cobrança adicional da Ferrazio, resumida na parcela corrente (a mais
/// antiga ainda em aberto; se todas fecharam, a última).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ExtraChargeDto {
    /// Moeda ISO 4217.
    pub currency: String,
    /// Valor da parcela corrente, decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub current_amount: Decimal,
    /// Vencimento da parcela corrente (`YYYY-MM-DD`).
    pub current_due_date: NaiveDate,
    /// Número da parcela corrente (1 no avulso).
    pub current_installment: i32,
    /// Quanto falta da parcela corrente, decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub current_open_amount: Decimal,
    /// Situação efetiva da parcela corrente.
    pub current_status: BillingExtraChargeStatus,
    /// Descrição. `null` = sem.
    pub description: Option<String>,
    /// Id da cobrança (Snowflake em texto): o de
    /// `GET /v1/billing/extra-charges/{id}`.
    pub id: String,
    /// Total de parcelas (1 no avulso).
    pub installment_total: i32,
    /// `true` = parcelamento ou série; `false` = título avulso.
    pub is_group: bool,
    /// Total em aberto da cobrança, decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub open_amount: Decimal,
}

/// Uma parcela da cobrança adicional.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ExtraChargeInstallmentDto {
    /// Valor, decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Vencimento (`YYYY-MM-DD`).
    pub due_date: NaiveDate,
    /// Id do título (Snowflake em texto).
    pub id: String,
    /// Instrumentos vivos, do mais novo para o mais antigo. Vazio = nada
    /// pagável agora.
    pub instruments: Vec<ExtraChargeInstrumentDto>,
    /// Número da parcela.
    pub number: i32,
    /// Em aberto, decimal em texto (`0` fechada).
    #[serde(with = "crate::wire::exact")]
    pub open_amount: Decimal,
    /// Já pago, decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub paid_amount: Decimal,
    /// Última baixa (RFC 3339). `null` = nunca pago.
    pub paid_at: Option<DateTime<Utc>>,
    /// Token do link de pagamento vivo (a URL é montada por quem publica).
    /// `null` = sem link vivo.
    pub payment_link_token: Option<String>,
    /// Baixas, da mais antiga para a mais nova.
    pub payments: Vec<ExtraChargePaymentDto>,
    /// Situação efetiva.
    pub status: BillingExtraChargeStatus,
}

/// Instrumento ainda pagável de uma parcela.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ExtraChargeInstrumentDto {
    /// Valor, decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Linha digitável do boleto. `null` fora do boleto.
    pub boleto_line: Option<String>,
    /// PDF ou página do boleto. `null` fora do boleto.
    pub boleto_url: Option<String>,
    /// Vencimento (`YYYY-MM-DD`). `null` = o meio não tem.
    pub due_date: Option<NaiveDate>,
    /// Quando deixa de valer (RFC 3339). `null` = sem prazo declarado.
    pub expires_at: Option<DateTime<Utc>>,
    /// Meio do instrumento (`pix`, `boleto`, `card` ou `crypto`).
    pub method: BillingExtraChargeMethod,
    /// Copia e cola do Pix. `null` fora do Pix.
    pub pix_qr_code: Option<String>,
}

/// Página de cobranças adicionais + cursor (envelope keyset).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ExtraChargePageDto {
    /// Cobranças desta página, da mais nova para a mais antiga.
    pub items: Vec<ExtraChargeDto>,
    /// Cursor **opaco** da próxima página (vazio = última).
    pub next_page_token: String,
}

impl crate::Page for ExtraChargePageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for ExtraChargePageDto {
    type Item = ExtraChargeDto;
    fn into_items(self) -> Vec<ExtraChargeDto> {
        self.items
    }
}

/// Uma baixa de parcela.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ExtraChargePaymentDto {
    /// Quanto, decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Por onde.
    pub method: BillingExtraChargeMethod,
    /// Quando (RFC 3339).
    pub paid_at: DateTime<Utc>,
    /// `true` = a baixa foi estornada depois.
    pub reversed: bool,
}

/// Fatura de um mês da conta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct InvoiceDto {
    /// Linha digitável do boleto em aberto. Vazio = não há boleto
    /// vivo.
    pub boleto_line: String,
    /// PDF do boleto em aberto. Vazio = não há boleto vivo.
    pub boleto_url: String,
    /// Na fatura `carried`, a fatura que levou o saldo. Vazio = o saldo ainda
    /// espera o mês seguinte, ou a fatura não foi acumulada.
    pub carried_into: String,
    /// Meses que o total junta: 1, mais os das faturas acumuladas que esta
    /// absorveu. `0` na previsão.
    pub carried_months: i32,
    /// Quando a cobrança deixa de valer (RFC 3339): no boleto, o vencimento.
    /// `null` = sem prazo conhecido.
    pub charge_expires_at: Option<DateTime<Utc>>,
    /// RFC 3339. `null` na previsão.
    pub created_at: Option<DateTime<Utc>>,
    /// Moeda ISO 4217.
    pub currency: String,
    /// Vencimento (`YYYY-MM-DD`).
    pub due_on: NaiveDate,
    /// Id da fatura (Snowflake em texto). Vazio na previsão.
    pub id: String,
    /// As linhas, na ordem em que foram apuradas.
    pub lines: Vec<InvoiceLineDto>,
    /// Por onde a fatura é cobrada: `subscription` (assinatura da conta, Pix
    /// ou débito no cartão), `on_demand` (o cliente paga pela tela) ou
    /// `pending` (ainda não entregue à cobrança).
    pub method: BillingInvoiceCollection,
    /// Aberta e vencida, pelo dia de hoje no fuso da cobrança.
    pub overdue: bool,
    /// RFC 3339. `null` = não paga.
    pub paid_at: Option<DateTime<Utc>>,
    /// Valor do código vivo (`qr_code`, `boleto_line`), decimal em texto: o da
    /// recarga quando há `top_up_id` (total menos o saldo, no mínimo R$ 5,00),
    /// senão o `total`. É o que a tela mostra ao lado do código.
    #[serde(with = "crate::wire::exact")]
    pub payment_amount: Decimal,
    /// Primeiro dia do mês cobrado (`YYYY-MM-DD`).
    pub period: String,
    /// Copia e cola do Pix em aberto. Vazio = não há Pix vivo; peça um em
    /// `POST /v1/billing/invoices/{id}/pay`.
    pub qr_code: String,
    /// `open` | `paid` | `exempt` (total zero) | `carried` (abaixo do mínimo
    /// cobrável: o valor foi para a fatura seguinte) | `waived` (três meses e
    /// ainda abaixo do mínimo: perdoada) | `canceled` (dívida cancelada no
    /// encerramento da conta) | `forecast` (ainda não emitida). Só `open` é
    /// cobrada.
    pub status: BillingInvoiceStatus,
    /// A recarga aberta pelo Pagar: o valor entra no saldo e o
    /// saldo quita a fatura. O `qr_code` e o `boleto_line` são dela. Vazio =
    /// sem recarga.
    pub top_up_id: String,
    /// Soma das linhas, decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub total: Decimal,
}

/// Uma linha de fatura: o porquê de cada real.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct InvoiceLineDto {
    /// Valor da linha, decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Só na linha de armazenamento (`archive`): a parte dos arquivos, em GB,
    /// decimal em texto. Vazio nas outras linhas.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub files_qty: Option<Decimal>,
    /// Módulo que já cobre este (linha a zero). Vazio = cobrado normalmente.
    pub included_in: String,
    /// Franquia incluída, na mesma unidade. Decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub included_qty: Decimal,
    /// `module_key` do (ex.: `pay`, `iam`, `archive`). No
    /// `carryover`, o mês da fatura acumulada (`YYYY-MM-DD`).
    pub key: String,
    /// `module` (mensalidade de um módulo), `usage` (faixa de uso),
    /// `carryover` (saldo de uma fatura acumulada), `overage`
    /// (excedente do plano), `split_retention` (o retido nas vendas, negativa),
    /// `wallet_payment` ("Pago com saldo", negativa),
    /// `wallet_invoiced` ("Consumo lançado na fatura"),
    /// `ai_fx_adjustment` (diferença do câmbio da I.A. cobrada a menos no
    /// ciclo, acima de R$ 5,00; `key` = `AAAA-MM`) ou `service`
    /// (mensalidade fixa de serviço contratado; `key` = `dedicated_agent`).
    pub kind: BillingInvoiceLineKind,
    /// Pacote de onde a contratação veio. Vazio = avulso.
    pub package_key: String,
    /// Linha cobrada pelo valor promocional do pacote.
    pub promotional: bool,
    /// Quantidade cobrada: `1` na mensalidade, o medido na faixa de uso
    /// (usuários ativos, GB). Decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Valor de uma unidade, decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub unit_amount: Decimal,
    /// Nome da unidade (`usuário`, `GB`). Vazio na mensalidade.
    pub unit_label: String,
    /// Só na linha de armazenamento: a parte do armazenamento dos dados do
    /// usuário (o banco), em GB. Com `files_qty`, soma `quantity`.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub user_data_qty: Option<Decimal>,
}

/// Página de faturas + cursor (envelope keyset).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct InvoicePageDto {
    /// Faturas desta página, da mais nova para a mais antiga.
    pub items: Vec<InvoiceDto>,
    /// Cursor **opaco** da próxima página (vazio = última).
    pub next_page_token: String,
}

impl crate::Page for InvoicePageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for InvoicePageDto {
    type Item = InvoiceDto;
    fn into_items(self) -> Vec<InvoiceDto> {
        self.items
    }
}

/// Resultado da abertura.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct InvoiceSupportOpenedDto {
    /// `false` = a mesma `Idempotency-Key`, ou já havia um pedido aberto sobre
    /// o mesmo alvo (é ele que volta).
    pub created: bool,
    /// O pedido.
    pub request: InvoiceSupportRequestDto,
}

/// Página de pedidos + cursor (envelope keyset).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct InvoiceSupportPageDto {
    /// Pedidos desta página, do mais novo para o mais antigo.
    pub items: Vec<InvoiceSupportRequestDto>,
    /// Cursor **opaco** da próxima página (vazio = última).
    pub next_page_token: String,
}

impl crate::Page for InvoiceSupportPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for InvoiceSupportPageDto {
    type Item = InvoiceSupportRequestDto;
    fn into_items(self) -> Vec<InvoiceSupportRequestDto> {
        self.items
    }
}

/// Um pedido de suporte sobre fatura.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct InvoiceSupportRequestDto {
    /// Valor do alvo quando o pedido foi aberto, decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Cobrança da parcela. `null` na fatura.
    pub charge_id: Option<String>,
    /// Abertura (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Moeda ISO 4217.
    pub currency: String,
    /// O que o cliente escreveu.
    pub details: String,
    /// Vencimento do alvo (`YYYY-MM-DD`).
    pub due_date: NaiveDate,
    /// O comprovante enviado. `null` = sem anexo.
    pub file_id: Option<String>,
    /// Id do pedido (Snowflake em texto).
    pub id: String,
    /// Protocolo do atendimento. `null` = ainda chegando ao atendimento.
    pub protocol: Option<String>,
    /// Estado do atendimento.
    pub status: BillingSupportStatus,
    /// Id da fatura ou da parcela.
    pub target_id: String,
    /// Fatura ou parcela.
    pub target_kind: BillingSupportTargetKind,
    /// Última mudança (RFC 3339).
    pub updated_at: DateTime<Utc>,
}

/// Um par nicho x município pedido na compra.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LeadPackPairBody {
    /// Código IBGE do município, 7 dígitos.
    pub city_ibge: String,
    /// Modo da coleta: `quick` (R$ 50, até 120 leads, sem
    /// ficha) ou `medium` (R$ 100, até 500, sem ficha). `deep` (todos, com a
    /// ficha) está fora de venda e é recusado com 422. Ausente é `quick`. O
    /// preço de cada modo está no catálogo (`unit_prices`, chaves
    /// `lead_pack_<modo>`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    /// Slug do nicho no catálogo do Marketing (`dentistas`).
    pub niche_slug: String,
}

impl LeadPackPairBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(city_ibge: impl Into<String>, niche_slug: impl Into<String>) -> Self {
        Self {
            city_ibge: city_ibge.into(),
            niche_slug: niche_slug.into(),
            mode: None,
        }
    }

    /// Preenche `mode`.
    #[must_use]
    #[inline]
    pub fn mode(mut self, mode: impl Into<String>) -> Self {
        self.mode = Some(mode.into());
        self
    }
}

/// Uma ativação de licença: quem consumiu a licença do mês, quando e por quem.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LicenseActivationDto {
    /// RFC 3339.
    pub activated_at: DateTime<Utc>,
    /// Quem ativou. Vazio quando a trilha não identifica quem fez.
    pub activated_by: String,
    /// Nome de quem ativou. Vazio quando a trilha não identifica quem fez.
    pub activated_by_name: String,
    /// RFC 3339. `null` = segue ativa.
    pub deactivated_at: Option<DateTime<Utc>>,
    /// Quem desativou. Vazio enquanto ativa ou quando a trilha não identifica.
    pub deactivated_by: String,
    /// Nome de quem desativou. Vazio enquanto ativa ou quando a trilha não
    /// identifica.
    pub deactivated_by_name: String,
    /// Id da ativação.
    pub id: String,
    /// `users` | `members` | `marketing_members`.
    pub metric: String,
    /// Vazio na licença de usuário (é do tenant).
    pub organization_id: String,
    /// Pessoa que ocupa a licença.
    pub person_id: String,
    /// Nome da pessoa que ocupa a licença.
    pub person_name: String,
    /// `live` | `backfill` (já estava ativa quando o registro começou).
    pub source: BillingActivationSource,
}

/// Página de ativações.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LicenseActivationPageDto {
    /// Ativações do mês, nesta página.
    pub items: Vec<LicenseActivationDto>,
    /// Cursor da próxima página. Vazio = acabou.
    pub next_page_token: String,
    /// O mês devolvido, `AAAA-MM`.
    pub period: String,
}

impl crate::Page for LicenseActivationPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for LicenseActivationPageDto {
    type Item = LicenseActivationDto;
    fn into_items(self) -> Vec<LicenseActivationDto> {
        self.items
    }
}

/// Uma pessoa com licença no tenant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LicenseHolderDto {
    /// A organização que alguém escolheu para pagar. Vazio = escolha do
    /// sistema.
    pub assigned_organization_id: String,
    /// `free` | `purchased` | `overage`.
    pub kind: BillingLicenseSeatKind,
    /// A licença.
    pub license_id: String,
    /// A organização que paga a licença dela.
    pub organization_id: String,
    /// A pessoa.
    pub person_id: String,
    /// `in_use` | `reserved`.
    pub state: BillingLicenseSeatState,
}

/// Página de pessoas com licença.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LicenseHolderPageDto {
    /// Pessoas desta página, por id.
    pub items: Vec<LicenseHolderDto>,
    /// Cursor da próxima página. Vazio = acabou.
    pub next_page_token: String,
}

impl crate::Page for LicenseHolderPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for LicenseHolderPageDto {
    type Item = LicenseHolderDto;
    fn into_items(self) -> Vec<LicenseHolderDto> {
        self.items
    }
}

/// Uma compra de licenças.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LicensePurchaseDto {
    /// `quantity` x `months` x `unit_price`.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Linha digitável do boleto (47 dígitos). Vazio fora do boleto.
    pub boleto_line: String,
    /// PDF do boleto. Vazio fora do boleto.
    pub boleto_url: String,
    /// Quando a compra foi aberta (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Moeda ISO 4217.
    pub currency: String,
    /// Quando a cobrança deixa de valer (RFC 3339). `null` = sem prazo conhecido.
    pub expires_at: Option<DateTime<Utc>>,
    /// Quando as licenças nasceram (RFC 3339). `null` com `paid` = nascendo.
    pub fulfilled_at: Option<DateTime<Utc>>,
    /// Id da compra.
    pub id: String,
    /// `pix`, `boleto`, `card` ou `wallet`.
    pub method: BillingPurchaseMethod,
    /// Meses pagos de cada uma.
    pub months: i32,
    /// A organização que comprou.
    pub organization_id: String,
    /// Copia e cola do Pix. Vazio fora do Pix.
    pub qr_code: String,
    /// Quantas licenças.
    pub quantity: i32,
    /// `pending` | `paid` | `expired` | `failed`.
    pub status: BillingPurchaseStatus,
    /// Recarga do "pagar e rodar". Vazio sem recarga.
    pub top_up_id: String,
    /// Preço de uma licença por mês, congelado.
    #[serde(with = "crate::wire::exact")]
    pub unit_price: Decimal,
}

/// Resposta das rotas de compra de licenças.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LicensePurchaseResponseDto {
    /// Segredo do desafio 3-D Secure. Uso único.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card_authentication: Option<String>,
    /// A compra.
    pub purchase: LicensePurchaseDto,
}

/// O quadro de licenças de uma organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LicenseSummaryDto {
    /// Livres para o próximo usuário.
    pub available: i32,
    /// Moeda ISO 4217.
    pub currency: String,
    /// Grátis.
    pub free: i32,
    /// Ocupadas por quem está ativo (cobradas).
    pub in_use: i32,
    /// `true` = é a matriz do tenant, onde ficam as 5 grátis.
    pub is_root: bool,
    /// Teto de meses por compra.
    pub max_months: i32,
    /// Teto de licenças por compra.
    pub max_per_purchase: i32,
    /// Quanto o uso do mês corrente custa até agora, decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub month_to_date: Decimal,
    /// A organização do contexto.
    pub organization_id: String,
    /// Ocupadas sem compra, cobradas por dia de uso.
    pub overage: i32,
    /// Compradas com mês pago ainda por consumir.
    pub prepaid: i32,
    /// Ocupadas por convite ou cadastro em andamento (não cobradas).
    pub reserved: i32,
    /// Licenças da organização, de todo tipo.
    pub total: i32,
    /// Preço de uma licença por mês, decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub unit_price: Decimal,
}

/// Contratação de um módulo: o que o tenant ligou, desde quando, até quando.
///
/// ⚠️ Não confundir com `GET /v1/modules`, que responde o **acesso** (o que
/// abre a porta agora). Este é o fato comercial; aquele é o entitlement.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ModuleContractDto {
    /// Moeda ISO 4217 da mensalidade. Vazio junto com ela.
    pub currency: String,
    /// RFC 3339. `null` = contratação em aberto.
    pub ends_at: Option<DateTime<Utc>>,
    /// RFC 3339. `null` = a concessão de acesso não foi confirmada.
    pub entitlement_synced_at: Option<DateTime<Utc>>,
    /// Id da contratação (Snowflake em texto).
    pub id: String,
    /// `module_key` do (ex.: `"pay"`, `"stock"`).
    pub module_key: String,
    /// Mensalidade congelada na contratação, decimal em texto. Vazio =
    /// contratação sem preço (cortesia do operador): não entra em fatura.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub monthly_amount: Option<Decimal>,
    /// Pacote de onde a contratação veio. Vazio = módulo comprado avulso.
    pub package_key: String,
    /// Plano exato, com a edição (`marketing_essential_2026`). A contratação
    /// fica nele mesmo depois que a revisão anual o tira de venda.
    pub plan_id: String,
    /// Nível contratado (`essential`, `professional`...). Vazio = pacote,
    /// cortesia ou módulo sem planos.
    pub plan_key: String,
    /// Parte do preço do pacote que cabe a este módulo enquanto a promoção
    /// vale, decimal em texto. Vazio fora de pacote.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub promo_amount: Option<Decimal>,
    /// Primeiro dia (`YYYY-MM-DD`) cobrado pelo valor cheio. `null` fora de
    /// pacote.
    pub promo_until: Option<NaiveDate>,
    /// RFC 3339. `null` = não há janela de leitura agendada.
    pub read_only_until: Option<DateTime<Utc>>,
    /// RFC 3339.
    pub started_at: DateTime<Utc>,
    /// Uso do mês corrente de cada métrica medida do plano. Vazio =
    /// sem plano, métrica ainda não medida, ou o módulo dono não respondeu.
    pub usage: Vec<ContractUsageDto>,
}

/// Envelope da listagem de contratações.
///
/// Sem paginação de propósito: o tamanho é o número de módulos que existem, e
/// não cresce com o dado do cliente (mesmo raciocínio do catálogo).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ModuleContractsDto {
    /// Uma entrada por módulo já contratado alguma vez pelo escopo.
    pub contracts: Vec<ModuleContractDto>,
}

/// Plano: um nível de um módulo numa edição anual ("Essencial Marketing
/// 2026"), com limites por mês. Passar do limite não trava: o excedente é
/// cobrado no fechamento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ModulePlanDto {
    /// Ano da tabela de preços.
    pub edition: i32,
    /// Mínimo de unidades do plano por unidade, decimal em texto.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub from_qty: Option<Decimal>,
    /// Limites por mês, na ordem de exibição.
    pub limits: Vec<PlanLimitDto>,
    /// `module_key` do.
    pub module_key: String,
    /// Nome de vitrine. Vazio = a tela usa o nome padrão do nível.
    pub name: String,
    /// Código do plano, com a edição (`marketing_essential_2026`).
    pub plan_id: String,
    /// Nível, igual em todas as edições. É o que a compra pede.
    pub plan_key: String,
    /// Ordem do nível: maior = plano mais alto.
    pub position: i32,
    /// Mensalidade, decimal em texto. Vazio = sob consulta ou por unidade.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub price_month: Option<Decimal>,
    /// Sob consulta: não se compra pela vitrine.
    pub quote: bool,
    /// Dias do teste do plano grátis de um módulo que tem plano pago: a vitrine mostra "Grátis por N dias". Zero = sem prazo (plano pago,
    /// a cotar, ou grátis de módulo sem plano pago).
    pub trial_days: i32,
    /// Preço por unidade/mês, decimal em texto. Vazio fora do plano por unidade.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub unit_price: Option<Decimal>,
}

/// Preço de módulo avulso (fora de qualquer pacote).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ModulePriceDto {
    /// Módulo base: sustenta a assinatura da conta, que exige pelo menos um
    /// contratado. A loja mostra a etiqueta "Módulo base", citada no contrato.
    pub base_module: bool,
    /// Decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub base_price_month: Decimal,
    /// Módulo que já traz este. Quem tem o outro já tem este, e não o compra
    /// de novo. Vazio = nenhum.
    pub included_in: String,
    /// `module_key` do (ex.: `"pay"`, `"stock"`).
    pub module_key: String,
    /// Nome de vitrine do módulo.
    pub name: String,
    /// Decimal em texto; vazio = não cobra por usuário.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub price_per_user: Option<Decimal>,
    /// Módulo sem o qual este não pode ser comprado (adicional). Vazio =
    /// nenhum.
    pub requires: String,
}

/// Uma compra de módulo: o que foi pedido, por quanto, e em que pé está.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ModulePurchaseDto {
    /// Valor cobrado agora: o pró-rata do ciclo corrente, decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Linha digitável do boleto (47 dígitos). Vazio fora do boleto, ou
    /// depois de pago.
    pub boleto_line: String,
    /// PDF do boleto. Vazio fora do boleto, ou depois de pago.
    pub boleto_url: String,
    /// Dias do ciclo corrente que este valor cobre.
    pub covered_days: i32,
    /// Quando a compra foi aberta (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Moeda ISO 4217.
    pub currency: String,
    /// Fim do ciclo corrente (RFC 3339). A mensalidade cheia começa depois.
    pub cycle_ends_at: DateTime<Utc>,
    /// Quando a cobrança deixa de valer (RFC 3339): no boleto, o vencimento.
    /// `null` = sem prazo conhecido.
    pub expires_at: Option<DateTime<Utc>>,
    /// Id da compra (Snowflake em texto).
    pub id: String,
    /// `module` (um módulo avulso) ou `package` (um pacote inteiro).
    pub kind: BillingModulePurchaseKind,
    /// `pix`, `boleto` ou `card`.
    pub method: BillingSubscriptionMethod,
    /// `module_key` do. Na compra de pacote, a chave do pacote.
    pub module_key: String,
    /// Mensalidade que serviu de base ao pró-rata. Do mês seguinte em diante
    /// quem cobra é a fatura da conta, com o preço congelado na contratação.
    #[serde(with = "crate::wire::exact")]
    pub monthly_amount: Decimal,
    /// Plano exato, com a edição. Vazio junto com `plan_key`.
    pub plan_id: String,
    /// Nível comprado. Vazio = pacote ou módulo sem planos.
    pub plan_key: String,
    /// Copia e cola do Pix. Vazio fora do Pix, ou depois de pago.
    pub qr_code: String,
    /// `pending` | `paid` | `expired` | `failed`.
    ///
    /// ⚠️ `expired` e `failed` são desfechos **normais**: desistir antes de
    /// pagar é o caminho previsto, e não deixa dívida nenhuma para trás.
    pub status: BillingPurchaseStatus,
    /// Sempre vazio desde a fatura mensal: a assinatura é da conta, e não de
    /// cada compra. O campo fica para o cliente antigo não quebrar
    /// (: descontinuado, sai depois de medir o uso).
    pub subscription_id: String,
}

/// Resposta das duas rotas de compra.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ModulePurchaseResponseDto {
    /// Segredo do desafio 3-D Secure, quando o emissor exigiu.
    ///
    /// ⚠️ Uso único: sai desta resposta e de nenhuma leitura posterior.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card_authentication: Option<String>,
    /// A contratação, presente **só** depois que a compra pagou e o módulo
    /// ligou. Ausente enquanto ela está pendente.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contract: Option<ModuleContractDto>,
    /// A compra.
    pub purchase: ModulePurchaseDto,
}

/// Uma cobrança do mês: fatura mensal ou compra na hora. A compra paga com o
/// saldo não entra (o dinheiro dela entrou pela recarga).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MonthChargeDto {
    /// Valor, decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// RFC 3339.
    pub created_at: DateTime<Utc>,
    /// Vencimento da fatura (`YYYY-MM-DD`). `null` na compra.
    pub due_on: Option<NaiveDate>,
    /// Prazo da cobrança da compra (RFC 3339). `null` quando não há.
    pub expires_at: Option<DateTime<Utc>>,
    /// Id da fatura (`GET /v1/billing/invoices/{id}`) ou da compra.
    pub id: String,
    /// `invoice` | `module` | `package` | `lead_packs` | `instagram_blocks` |
    /// `wallet_top_up`.
    pub kind: BillingMonthChargeKind,
    /// `pix` | `card` da compra. Vazio na fatura.
    pub method: BillingChargeMethod,
    /// `module_key` da compra de módulo. Vazio nos demais.
    pub module_key: String,
    /// RFC 3339. `null` = não paga.
    pub paid_at: Option<DateTime<Utc>>,
    /// Mês faturado (`YYYY-MM-DD`). Vazio na compra.
    pub period: String,
    /// Pares nicho x cidade, ou blocos do Instagram. Zero nos demais.
    pub quantity: i32,
    /// `paid` | `open` | `overdue` | `carried`.
    pub state: BillingMonthChargeState,
}

/// Pedido de suporte sobre uma fatura ou parcela.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OpenInvoiceSupportBody {
    /// Obrigatório em `extra_charge`: o id da cobrança da parcela.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub charge_id: Nullable<String>,
    /// O que aconteceu, de 3 a 4000 caracteres.
    pub details: String,
    /// Comprovante já enviado ao Files (`POST /v1/archive/files` com
    /// `managed_kind=billing_support`): PDF, PNG ou JPEG, até 10 MiB, já
    /// liberado pelo antivírus.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub file_id: Nullable<String>,
    /// Id da fatura, ou da parcela (`installments[].id` da cobrança
    /// adicional).
    pub target_id: String,
    /// `invoice` (fatura do sistema) ou `extra_charge` (parcela de cobrança
    /// adicional).
    pub target_kind: BillingSupportTargetKind,
}

impl OpenInvoiceSupportBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        details: impl Into<String>,
        target_id: impl Into<String>,
        target_kind: BillingSupportTargetKind,
    ) -> Self {
        Self {
            details: details.into(),
            target_id: target_id.into(),
            target_kind,
            charge_id: Nullable::Absent,
            file_id: Nullable::Absent,
        }
    }

    /// Preenche `charge_id`.
    #[must_use]
    #[inline]
    pub fn charge_id(mut self, charge_id: impl Into<Nullable<String>>) -> Self {
        self.charge_id = charge_id.into();
        self
    }

    /// Preenche `file_id`.
    #[must_use]
    #[inline]
    pub fn file_id(mut self, file_id: impl Into<Nullable<String>>) -> Self {
        self.file_id = file_id.into();
        self
    }
}

/// Pacote no catálogo: conjunto fechado de módulos por um preço mensal único.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PackageDto {
    /// Texto de vitrine do que o pacote entrega.
    pub description: String,
    /// `module_key` de cada módulo incluído.
    pub included_modules: Vec<String>,
    /// Chave estável do pacote (ex.: `"mei"`). Não é `module_key`:
    /// um pacote agrupa módulos, não é um módulo.
    pub key: String,
    /// Nome de vitrine.
    pub name: String,
    /// Decimal em texto, ex.: `"300.00"`.
    #[serde(with = "crate::wire::exact")]
    pub price_month: Decimal,
    /// Dias de teste grátis do pacote inteiro. Zero = sem teste.
    pub trial_days: i32,
}

/// O que o cliente manda para gerar o Pix de uma fatura.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct PayInvoiceBody {
    /// `pix` (padrão) ou `boleto` (exige endereço do pagador e
    /// fatura a partir de R$ 100).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub method: Nullable<BillingInvoicePayMethod>,
    /// Quem paga. Opcional quando a conta já tem pagador.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub payer: Nullable<PurchasePayerBody>,
}

impl PayInvoiceBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            method: Nullable::Absent,
            payer: Nullable::Absent,
        }
    }

    /// Preenche `method`.
    #[must_use]
    #[inline]
    pub fn method(mut self, method: impl Into<Nullable<BillingInvoicePayMethod>>) -> Self {
        self.method = method.into();
        self
    }

    /// Preenche `payer`.
    #[must_use]
    #[inline]
    pub fn payer(mut self, payer: impl Into<Nullable<PurchasePayerBody>>) -> Self {
        self.payer = payer.into();
        self
    }
}

/// O que o cliente manda para escolher como paga as faturas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PaymentMethodBody {
    /// Token de uso único do cartão, criado no navegador com a chave de
    /// `GET /v1/billing/card-key`. Obrigatório em `card`, recusado em `pix`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub card_token: Nullable<Secret>,
    /// `pix` (um Pix por fatura), `boleto` (um boleto por fatura,
    /// exige endereço do pagador), `card` (débito automático) ou
    /// `pix_automatic` (débito autorizado no banco, só quando o adquirente da
    /// Ferrazio oferece).
    pub method: BillingAccountMethod,
    /// Quem paga. Opcional quando a conta já tem pagador.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub payer: Nullable<PurchasePayerBody>,
}

impl PaymentMethodBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(method: BillingAccountMethod) -> Self {
        Self {
            method,
            card_token: Nullable::Absent,
            payer: Nullable::Absent,
        }
    }

    /// Preenche `card_token`.
    #[must_use]
    #[inline]
    pub fn card_token(mut self, card_token: impl Into<Nullable<Secret>>) -> Self {
        self.card_token = card_token.into();
        self
    }

    /// Preenche `payer`.
    #[must_use]
    #[inline]
    pub fn payer(mut self, payer: impl Into<Nullable<PurchasePayerBody>>) -> Self {
        self.payer = payer.into();
        self
    }
}

/// Resposta da troca de meio de pagamento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PaymentMethodResponseDto {
    /// A conta depois da troca.
    pub account: BillingAccountDto,
    /// Segredo do desafio 3-D Secure, quando o emissor exigiu. Com ele
    /// presente a conta **não** mudou: conclua o desafio e repita o pedido.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card_authentication: Option<String>,
    /// Pix Copia e Cola que autoriza o Pix Automático no banco do pagador. Ausente quando a autorização já estava em vigor ou o meio
    /// é outro.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pix_automatic_copy_paste: Option<String>,
}

/// Pix Automático visto pela conta do billing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PixAutomaticStatusDto {
    /// Copia e cola para aprovar, só em `pending`.
    pub copy_paste: Option<String>,
    /// Autorização mais recente da assinatura; `null` se nunca houve.
    pub mandate_id: Option<String>,
    /// O adquirente da Ferrazio oferece o meio.
    pub offered: bool,
    /// `pending` | `active` | `cancelled`; `null` sem autorização.
    pub status: Option<BillingPixAutomaticStatus>,
}

/// Limite de um plano, na janela de `period`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PlanLimitDto {
    /// `true` = tem preço de excedente, mas trava no incluído até a empresa
    /// escolher pagar excedente (`PUT /v1/billing/plan-policies/...`).
    pub blocks_by_default: bool,
    /// Quanto o plano inclui, decimal em texto. Vazio = sob medida.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub included_qty: Option<Decimal>,
    /// Métrica medida (`sales`, `messages`).
    pub metric: String,
    /// Preço de cada passo acima do incluído, decimal em texto. Vazio = sem
    /// excedente cobrado.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub overage_price: Option<Decimal>,
    /// Unidades em cada passo, decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub overage_step_qty: Decimal,
    /// Janela do incluído: `month` (por mês) ou `day` (por dia).
    pub period: String,
    /// Unidade de vitrine.
    pub unit_label: String,
}

/// Envelope da listagem de políticas. Sem paginação: uma linha por métrica
/// com limite nos planos contratados.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PlanPoliciesDto {
    /// Uma por métrica com limite e preço de excedente nos planos contratados.
    pub policies: Vec<PlanPolicyDto>,
}

/// O que acontece quando o uso de uma métrica do plano chega ao incluído.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PlanPolicyDto {
    /// `false` = ninguém escolheu: vale o padrão da métrica no plano.
    pub chosen: bool,
    /// Incluído no plano contratado, decimal em texto.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub included_qty: Option<Decimal>,
    /// `PlanLimitDto.metric` (`panels`, `refreshes`).
    pub metric: String,
    /// `block`: para no incluído, sem cobrança a mais (a tela segue com o
    /// último dado). `overage`: passa do incluído até `overage_cap` a mais, e
    /// o excedente entra na fatura pelo preço do plano.
    pub mode: String,
    /// `module_key` do.
    pub module_key: String,
    /// Quanto a mais o excedente aceita na janela. `0` = sem teto (só no
    /// padrão de métrica que não trava).
    #[serde(with = "crate::wire::exact")]
    pub overage_cap: i64,
    /// Preço de cada passo acima do incluído, decimal em texto.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub overage_price: Option<Decimal>,
    /// Unidades em cada passo, decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub overage_step_qty: Decimal,
    /// Janela da métrica: `month` ou `day`.
    pub period: String,
    /// Plano contratado (`ModulePlanDto.plan_key`).
    pub plan_key: String,
    /// Última escolha, RFC 3339. `null` = padrão.
    pub updated_at: Option<DateTime<Utc>>,
}

/// Uma linha do histórico de compras da conta.
///
/// Só o que a lista precisa. O detalhe de cada compra (QR do Pix, pares do
/// pacote) continua na consulta por id do tipo dela.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PurchaseEntryDto {
    /// Valor cobrado, decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Dias do ciclo que o valor cobre quando `kind = module`. Zero no pacote.
    pub covered_days: i32,
    /// RFC 3339.
    pub created_at: DateTime<Utc>,
    /// Moeda ISO 4217.
    pub currency: String,
    /// RFC 3339. `null` = sem prazo conhecido.
    pub expires_at: Option<DateTime<Utc>>,
    /// Id da compra (Snowflake em texto).
    pub id: String,
    /// `module` (compra de módulo), `package` (compra de pacote),
    /// `lead_packs` (pacotes de leads), `instagram_blocks` (blocos de perfis
    /// do Instagram) ou `wallet_top_up` (recarga do saldo).
    pub kind: BillingChargeKind,
    /// `pix`, `boleto`, `card` ou `wallet`.
    pub method: BillingPurchaseMethod,
    /// `module_key` do quando `kind = module`, chave do pacote quando
    /// `kind = package`. Vazio no pacote de leads.
    pub module_key: String,
    /// RFC 3339. `null` = não pagou.
    pub paid_at: Option<DateTime<Utc>>,
    /// Pares nicho x cidade cobrados quando `kind = lead_packs`, blocos quando
    /// `kind = instagram_blocks`. Zero no módulo.
    pub quantity: i32,
    /// `pending` | `paid` | `expired` | `failed`.
    pub status: BillingPurchaseStatus,
}

/// O que o cliente manda para comprar pacotes de leads.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PurchaseLeadPacksBody {
    /// Só em `wallet`: o saldo que não basta é recarregado no cartão guardado
    /// da conta antes do desconto ("pagar e rodar"). Falso (padrão) = saldo
    /// curto é recusado com 422.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_top_up: Option<bool>,
    /// A campanha aberta (rascunho, enviando ou pausada) em que a captação
    /// roda: os leads entregues entram nela.
    pub campaign_id: String,
    /// Token de uso único do cartão. Obrigatório em `card`,
    /// recusado em `pix`, `boleto` e `wallet`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub card_token: Nullable<Secret>,
    /// `pix`, `boleto` (a partir de R$ 100), `card` ou `wallet`
    /// (saldo pré-pago da conta).
    pub method: BillingPurchaseMethod,
    /// Pares do carrinho. Repetição conta uma vez; o teto por compra está no
    /// catálogo (`unit_prices[].max_per_purchase`).
    pub pairs: Vec<LeadPackPairBody>,
    /// Quem paga. Obrigatório em `pix`, `boleto` (com endereço) e `card`;
    /// ignorado em `wallet`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub payer: Nullable<PurchasePayerBody>,
}

impl PurchaseLeadPacksBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        campaign_id: impl Into<String>,
        method: BillingPurchaseMethod,
        pairs: impl IntoIterator<Item = impl Into<LeadPackPairBody>>,
    ) -> Self {
        Self {
            campaign_id: campaign_id.into(),
            method,
            pairs: pairs.into_iter().map(Into::into).collect(),
            auto_top_up: None,
            card_token: Nullable::Absent,
            payer: Nullable::Absent,
        }
    }

    /// Preenche `auto_top_up`.
    #[must_use]
    #[inline]
    pub fn auto_top_up(mut self, auto_top_up: bool) -> Self {
        self.auto_top_up = Some(auto_top_up);
        self
    }

    /// Preenche `card_token`.
    #[must_use]
    #[inline]
    pub fn card_token(mut self, card_token: impl Into<Nullable<Secret>>) -> Self {
        self.card_token = card_token.into();
        self
    }

    /// Preenche `payer`.
    #[must_use]
    #[inline]
    pub fn payer(mut self, payer: impl Into<Nullable<PurchasePayerBody>>) -> Self {
        self.payer = payer.into();
        self
    }
}

/// O que o cliente manda para comprar licenças.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PurchaseLicensesBody {
    /// Só em `wallet`: recarrega a falta no cartão guardado.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_top_up: Option<bool>,
    /// Token de uso único do cartão. Obrigatório em `card`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub card_token: Nullable<Secret>,
    /// `pix`, `boleto` (a partir de R$ 100), `card` ou `wallet`.
    pub method: BillingPurchaseMethod,
    /// Meses pagos de cada licença, de 1 a 12.
    pub months: i32,
    /// Quem paga. Obrigatório em `pix`, `boleto` (com endereço) e `card`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub payer: Nullable<PurchasePayerBody>,
    /// Quantas licenças, de 1 ao teto do catálogo.
    pub quantity: i32,
}

impl PurchaseLicensesBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(method: BillingPurchaseMethod, months: i32, quantity: i32) -> Self {
        Self {
            method,
            months,
            quantity,
            auto_top_up: None,
            card_token: Nullable::Absent,
            payer: Nullable::Absent,
        }
    }

    /// Preenche `auto_top_up`.
    #[must_use]
    #[inline]
    pub fn auto_top_up(mut self, auto_top_up: bool) -> Self {
        self.auto_top_up = Some(auto_top_up);
        self
    }

    /// Preenche `card_token`.
    #[must_use]
    #[inline]
    pub fn card_token(mut self, card_token: impl Into<Nullable<Secret>>) -> Self {
        self.card_token = card_token.into();
        self
    }

    /// Preenche `payer`.
    #[must_use]
    #[inline]
    pub fn payer(mut self, payer: impl Into<Nullable<PurchasePayerBody>>) -> Self {
        self.payer = payer.into();
        self
    }
}

/// O que o cliente manda para comprar um módulo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PurchaseModuleBody {
    /// Token de uso único do cartão, criado no navegador com a chave pública do
    /// adquirente. Obrigatório em `card`, recusado em `pix`.
    ///
    /// 🚨 Não existe campo de PAN aqui, e a ausência dele é o controle: um
    /// número de cartão que chegasse ao servidor poria a plataforma no escopo
    /// caro da norma, mesmo que ninguém o gravasse.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub card_token: Nullable<Secret>,
    /// `pix`, `boleto` ou `card`.
    ///
    /// No boleto a compra fica pendente até o boleto pagar, e só
    /// então o módulo liga. Exige `payer.address` e pró-rata a partir de
    /// R$ 100.
    pub method: BillingSubscriptionMethod,
    /// Quem paga, como o adquirente exige.
    pub payer: PurchasePayerBody,
    /// Nível do plano (`catalog.plans[].plan_key`). Ausente = o plano de
    /// entrada. Com o módulo já contratado, é a troca para um nível acima,
    /// que cobra o pró-rata da diferença.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub plan_key: Nullable<String>,
}

impl PurchaseModuleBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(method: BillingSubscriptionMethod, payer: PurchasePayerBody) -> Self {
        Self {
            method,
            payer,
            card_token: Nullable::Absent,
            plan_key: Nullable::Absent,
        }
    }

    /// Preenche `card_token`.
    #[must_use]
    #[inline]
    pub fn card_token(mut self, card_token: impl Into<Nullable<Secret>>) -> Self {
        self.card_token = card_token.into();
        self
    }

    /// Preenche `plan_key`.
    #[must_use]
    #[inline]
    pub fn plan_key(mut self, plan_key: impl Into<Nullable<String>>) -> Self {
        self.plan_key = plan_key.into();
        self
    }
}

/// Página do histórico de compras + cursor (envelope keyset).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PurchasePageDto {
    /// Compras desta página, da mais nova para a mais velha.
    pub items: Vec<PurchaseEntryDto>,
    /// Cursor **opaco** da próxima página (vazio = última). O cliente devolve
    /// este valor em `page_token`; nunca o decodifica nem o monta.
    pub next_page_token: String,
}

impl crate::Page for PurchasePageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for PurchasePageDto {
    type Item = PurchaseEntryDto;
    fn into_items(self) -> Vec<PurchaseEntryDto> {
        self.items
    }
}

/// Um pedido de proposta. A nota não volta: o comercial lê no painel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct QuoteRequestDto {
    /// RFC 3339.
    pub created_at: DateTime<Utc>,
    /// Id do pedido (Snowflake em texto).
    pub id: String,
    /// Módulo do plano pedido.
    pub module_key: String,
    /// Plano pedido.
    pub plan_key: String,
    /// `open`, `answered` ou `canceled`.
    pub status: BillingQuoteStatus,
}

/// Uma métrica do plano de Relatórios como a fatura a cobra. Decimais em
/// texto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReportsUsageChargeDto {
    /// O que vai para a fatura.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Parte do incluído que veio dos relatórios personalizados.
    #[serde(with = "crate::wire::exact")]
    pub bonus: Decimal,
    /// Incluído no plano, já com o bônus.
    #[serde(with = "crate::wire::exact")]
    pub included: Decimal,
    /// Tamanho do passo.
    #[serde(with = "crate::wire::exact")]
    pub step_qty: Decimal,
    /// Preço de cada passo além do incluído.
    #[serde(with = "crate::wire::exact")]
    pub unit_amount: Decimal,
    /// Unidade.
    pub unit_label: String,
    /// Quanto foi usado no mês.
    #[serde(with = "crate::wire::exact")]
    pub used: i64,
}

/// Um relatório personalizado do mês.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReportsUsageCustomReportDto {
    /// RFC 3339.
    pub created_at: DateTime<Utc>,
    /// Quem criou.
    pub created_by: String,
    /// Nome de quem criou.
    pub created_by_name: String,
    /// RFC 3339. `null` = ainda existe.
    pub deleted_at: Option<DateTime<Utc>>,
    /// Id do relatório.
    pub id: String,
    /// Nome.
    pub name: String,
}

/// Um download do resultado de uma exportação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReportsUsageDownloadDto {
    /// Bytes do arquivo.
    #[serde(with = "crate::wire::exact")]
    pub bytes: i64,
    /// RFC 3339.
    pub downloaded_at: DateTime<Utc>,
    /// `json` | `csv`.
    pub format: String,
    /// Quem baixou.
    pub user_id: String,
    /// Nome de quem baixou; vazio se a pessoa não foi achada.
    pub user_name: String,
}

/// Detalhe da cobrança de Relatórios de uma fatura.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReportsUsageDto {
    /// Moeda da conta, a mesma da fatura.
    pub currency: String,
    /// Relatórios personalizados que existiram no mês.
    pub custom_report_list: Vec<ReportsUsageCustomReportDto>,
    /// Relatórios personalizados; ausente quando o plano não os cobra.
    pub custom_reports: Option<ReportsUsageChargeDto>,
    /// Exportações; ausente quando o plano não as cobra.
    pub exports: Option<ReportsUsageChargeDto>,
    /// Exportações desta página, na ordem da conta.
    pub items: Vec<ReportsUsageExportDto>,
    /// Cursor da próxima página. Vazio = acabou.
    pub next_page_token: String,
    /// Mês da fatura `AAAA-MM`.
    pub period: String,
    /// Plano de Relatórios do mês; vazio = sem plano, nada é cobrado.
    pub plan_id: String,
    /// Exportações do mês inteiro.
    #[serde(with = "crate::wire::exact")]
    pub total: i64,
    /// Excedente de Relatórios na fatura.
    #[serde(with = "crate::wire::exact")]
    pub total_amount: Decimal,
    /// Começo da medição (RFC 3339): a fatura cobra o mês anterior.
    pub usage_from: DateTime<Utc>,
    /// Fim da medição (RFC 3339).
    pub usage_to: DateTime<Utc>,
}

impl crate::Page for ReportsUsageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for ReportsUsageDto {
    type Item = ReportsUsageExportDto;
    fn into_items(self) -> Vec<ReportsUsageExportDto> {
        self.items
    }
}

/// Uma exportação contada na fatura.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReportsUsageExportDto {
    /// Regra de alerta que pediu a conferência; vazio = pedido de pessoa.
    pub alert_rule_id: String,
    /// Quanto esta exportação pôs na fatura.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Pedido, RFC 3339.
    pub created_at: DateTime<Utc>,
    /// Bytes do CSV.
    #[serde(with = "crate::wire::exact")]
    pub csv_bytes: i64,
    /// Quem baixou o resultado e quando.
    pub downloads: Vec<ReportsUsageDownloadDto>,
    /// Fim, RFC 3339.
    pub finished_at: DateTime<Utc>,
    /// Dentro da franquia do plano.
    pub included: bool,
    /// Job da exportação.
    pub job_id: String,
    /// Bytes do JSON.
    #[serde(with = "crate::wire::exact")]
    pub json_bytes: i64,
    /// Posição na conta do mês (1 = a primeira).
    #[serde(with = "crate::wire::exact")]
    pub ordinal: i64,
    /// Consulta, em milissegundos; 0 = exportação anterior à medição.
    #[serde(with = "crate::wire::exact")]
    pub query_ms: i64,
    /// Nome do modelo ou do relatório personalizado.
    pub report_name: String,
    /// Tipo do relatório (`balancete`, `saved:<id>`...).
    pub report_type: String,
    /// Quem executou.
    pub requested_by: String,
    /// Nome de quem executou; vazio se a pessoa não foi achada.
    pub requested_by_name: String,
    /// Linhas.
    #[serde(with = "crate::wire::exact")]
    pub row_count: i64,
    /// Início, RFC 3339. `null` quando o job não registrou o início.
    pub started_at: Option<DateTime<Utc>>,
    /// O resultado bateu no teto de linhas.
    pub truncated: bool,
    /// Escrita dos arquivos, em milissegundos.
    #[serde(with = "crate::wire::exact")]
    pub write_ms: i64,
}

/// O que o cliente manda para pedir preço de um plano sob consulta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RequestQuoteBody {
    /// `module_key` do catálogo.
    pub module_key: String,
    /// Texto livre de quem pede (quantas pessoas, prazo), até 1000 caracteres.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub note: Nullable<String>,
    /// `catalog.plans[].plan_key` de um plano com `quote: true`.
    pub plan_key: String,
}

impl RequestQuoteBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(module_key: impl Into<String>, plan_key: impl Into<String>) -> Self {
        Self {
            module_key: module_key.into(),
            plan_key: plan_key.into(),
            note: Nullable::Absent,
        }
    }

    /// Preenche `note`.
    #[must_use]
    #[inline]
    pub fn note(mut self, note: impl Into<Nullable<String>>) -> Self {
        self.note = note.into();
        self
    }
}

/// A escolha da empresa para uma métrica do plano.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SetPlanPolicyBody {
    /// `block` ou `overage`.
    pub mode: String,
    /// Obrigatório em `overage`: quanto a mais aceitar na janela da métrica.
    /// Ignorado em `block`.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub overage_cap: Option<i64>,
}

impl SetPlanPolicyBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(mode: impl Into<String>) -> Self {
        Self {
            mode: mode.into(),
            overage_cap: None,
        }
    }

    /// Preenche `overage_cap`.
    #[must_use]
    #[inline]
    pub fn overage_cap(mut self, overage_cap: i64) -> Self {
        self.overage_cap = Some(overage_cap);
        self
    }
}

/// O que o cliente manda para começar o teste.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StartTrialBody {
    /// Quem vai pagar quando o cliente comprar. O documento dele é o que
    /// limita o teste a um por CPF/CNPJ.
    pub payer: PurchasePayerBody,
}

impl StartTrialBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(payer: PurchasePayerBody) -> Self {
        Self { payer }
    }
}

/// O que o cliente manda para recarregar o saldo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TopUpWalletBody {
    /// Valor, decimal em texto com no máximo duas casas (`"150"`, `"150.00"`),
    /// entre `min_top_up` e `max_top_up`.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// `pix`, `boleto` (a partir de R$ 100, com endereço do pagador)
    /// ou `card`. `card` é o cartão guardado da conta: não há token aqui.
    pub method: BillingInstantMethod,
    /// Quem paga. Opcional quando a conta já tem pagador.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub payer: Nullable<PurchasePayerBody>,
}

impl TopUpWalletBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(amount: Decimal, method: BillingInstantMethod) -> Self {
        Self {
            amount,
            method,
            payer: Nullable::Absent,
        }
    }

    /// Preenche `payer`.
    #[must_use]
    #[inline]
    pub fn payer(mut self, payer: impl Into<Nullable<PurchasePayerBody>>) -> Self {
        self.payer = payer.into();
        self
    }
}

/// Um teste grátis de pacote.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TrialDto {
    /// Fim do acesso completo, RFC 3339.
    pub ends_at: DateTime<Utc>,
    /// `module_key` de cada módulo que o teste abriu.
    pub modules: Vec<String>,
    /// Pacote testado.
    pub package_key: String,
    /// Fim da leitura depois do teste, RFC 3339.
    pub read_only_until: DateTime<Utc>,
    /// O teste ainda dá acesso completo agora.
    pub running: bool,
    /// RFC 3339.
    pub started_at: DateTime<Utc>,
}

/// Preço de uma unidade vendida avulsa, sem mensalidade.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UnitPriceDto {
    /// Moeda ISO 4217.
    pub currency: String,
    /// Chave estável (`lead_pack`).
    pub key: String,
    /// Teto de unidades numa compra.
    pub max_per_purchase: i32,
    /// Nome de vitrine.
    pub name: String,
    /// Preço de uma unidade, decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub price: Decimal,
    /// Nome da unidade (`nicho x cidade`).
    pub unit_label: String,
}

/// Uso medido de uma faixa, agora.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UsageReadingDto {
    /// Quanto esta faixa custaria se a fatura fechasse agora, decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Só no armazenamento (`archive`): a parte dos arquivos, em GB. Vazio
    /// nas outras faixas.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub files_qty: Option<Decimal>,
    /// Franquia incluída, decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub included_qty: Decimal,
    /// Quando foi medido (RFC 3339).
    pub measured_at: DateTime<Utc>,
    /// `module_key` da faixa (`iam` = usuários ativos, `archive` = disco).
    pub module_key: String,
    /// Quantidade medida, decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Nome da unidade.
    pub unit_label: String,
    /// Medição do banco mais recente que entrou na soma (RFC 3339). `null` =
    /// nenhum serviço mediu ainda.
    pub user_data_measured_at: Option<DateTime<Utc>>,
    /// Só no armazenamento: a parte do armazenamento dos dados do usuário (o
    /// banco), em GB. Com `files_qty`, soma `quantity`.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub user_data_qty: Option<Decimal>,
}

/// Faixa de cobrança por uso (ex.: `archive`/Files em GB, `iam`/licença de
/// usuário).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UsageTierDto {
    /// Decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub base_price_month: Decimal,
    /// Sobre o que o preço do excedente recai: `"cliff"` = sobre o TOTAL
    /// usado (Files, licença); `"marginal"` = só sobre o que passou da
    /// franquia (mensagens de WhatsApp).
    pub charge_mode: String,
    /// Tamanho de cada faixa excedente, na unidade de `unit_label` (decimal
    /// em texto).
    #[serde(with = "crate::wire::exact")]
    pub extra_step_qty: Decimal,
    /// Franquia incluída na mensalidade base, na unidade de `unit_label`
    /// (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub included_qty: Decimal,
    /// `module_key` do a que a faixa se aplica (ex.: `"archive"`).
    pub module_key: String,
    /// Nome de vitrine da faixa.
    pub name: String,
    /// Preço por unidade acima da franquia, decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub price_per_extra_step: Decimal,
    /// Nome da unidade pro texto de vitrine (ex.: `"GB"`, `"usuário"`).
    pub unit_label: String,
}

/// Uma linha do extrato do saldo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WalletEntryDto {
    /// Sempre positivo: o sentido é o `kind`. Decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Saldo logo depois desta linha, decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub balance_after: Decimal,
    /// O bônus, quando `kind = bonus`, `bonus_expiry` ou `bonus_revoke`.
    pub bonus_id: String,
    /// RFC 3339.
    pub created_at: DateTime<Utc>,
    /// Moeda ISO 4217.
    pub currency: String,
    /// O que a reserva descreveu (`hold`, `release`), o motivo do bônus
    /// (`bonus`, `bonus_expiry`) ou o motivo do estorno (`bonus_revoke`).
    /// Vazio nas demais.
    pub description: String,
    /// Id da linha (Snowflake em texto).
    pub id: String,
    /// A fatura que o saldo pagou, quando `kind = invoice_payment`.
    pub invoice_id: String,
    /// `top_up` (entrou) | `spend` (saiu) | `hold` (reservou) | `release`
    /// (voltou da reserva) | `refund` (o que a compra de blocos do Instagram
    /// não entregou no prazo voltou ao saldo) | `bonus` (crédito
    /// dado pela Ferrazio, sem cobrança) | `bonus_expiry` (o
    /// resto de um bônus com validade saiu do saldo ao vencer) |
    /// `invoice_payment` (o saldo pagou uma fatura inteira) |
    /// `bonus_revoke` (o resto de um bônus estornado pela Ferrazio saiu do
    /// saldo; o que já foi gasto fica gasto) | `invoiced` (o
    /// consumo foi lançado na fatura e o saldo voltou a zero) |
    /// `double_payment` (pagamento em dobro devolvido ao saldo) |
    /// `ai_fx_adjustment` (a I.A. cobrou a mais no ciclo pelo câmbio
    /// provisório e a diferença voltou ao saldo no fechamento).
    pub kind: BillingWalletMovementKind,
    /// A compra de pacotes de leads, quando `kind = spend`.
    pub lead_pack_purchase_id: String,
    /// A compra de licenças de usuário, quando `kind = spend`.
    pub license_purchase_id: String,
    /// Perfis que faltaram e voltaram em dinheiro, quando `kind = refund`.
    /// Zero nas demais.
    pub refund_profiles: i32,
    /// A compra de blocos do Instagram devolvida, quando `kind = refund`.
    pub refund_purchase_id: String,
    /// A recarga, quando `kind = top_up`.
    pub top_up_id: String,
}

/// Página do extrato + cursor (envelope keyset).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WalletEntryPageDto {
    /// Linhas desta página, da mais nova para a mais velha.
    pub items: Vec<WalletEntryDto>,
    /// Cursor **opaco** da próxima página (vazio = última).
    pub next_page_token: String,
}

impl crate::Page for WalletEntryPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for WalletEntryPageDto {
    type Item = WalletEntryDto;
    fn into_items(self) -> Vec<WalletEntryDto> {
        self.items
    }
}

/// Uma recarga do saldo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WalletTopUpDto {
    /// Valor, decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Linha digitável do boleto (47 dígitos). Vazio fora do boleto.
    pub boleto_line: String,
    /// PDF do boleto. Vazio fora do boleto.
    pub boleto_url: String,
    /// RFC 3339.
    pub created_at: DateTime<Utc>,
    /// Moeda ISO 4217.
    pub currency: String,
    /// Quando a cobrança deixa de valer (RFC 3339). `null` = sem prazo conhecido.
    pub expires_at: Option<DateTime<Utc>>,
    /// Id da recarga (Snowflake em texto).
    pub id: String,
    /// `pix`, `boleto` ou `card`.
    pub method: BillingInstantMethod,
    /// Quando pagou e entrou no saldo (RFC 3339). `null` = não pagou.
    pub paid_at: Option<DateTime<Utc>>,
    /// Copia e cola do Pix. Vazio fora do Pix.
    pub qr_code: String,
    /// `pending` | `paid` | `expired` | `failed`.
    pub status: BillingPurchaseStatus,
}

/// Resposta das rotas de recarga.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WalletTopUpResponseDto {
    /// Saldo da conta agora, já com a recarga se ela pagou.
    #[serde(with = "crate::wire::exact")]
    pub balance: Decimal,
    /// A recarga.
    pub top_up: WalletTopUpDto,
}
