//! Tipos do módulo `pay`.
// Gerado por scripts/generate.ts. Não edite.

use crate::generated::shared::{
    CardChallengeDto, PayPayableStatus, PaySandboxScenario, PowSolutionBody,
};
use crate::types::{Nullable, Secret, string_enum};
use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Não logue, não guarde e não devolva em
/// lista: o `client_secret` dá acesso à conta conectada pelo browser de quem o
/// tiver, e é de vida curta justamente porque circula pelo front.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AccountSessionDto {
    /// Segredo de vida curta para o `loadConnectAndInitialize` do adquirente.
    pub client_secret: Secret,
    /// Componentes habilitados, no nome que o `create` do Connect.js espera
    /// (`account-onboarding`, `payments`, `disputes-list`,
    /// `notification-banner`, `account-management`).
    pub components: Vec<PayEmbeddedComponent>,
    /// Quando ele expira (RFC3339) - a tela renova antes de quebrar.
    pub expires_at: DateTime<Utc>,
    /// Chave **publicável** (`pk_…`) do adquirente que emitiu o segredo.
    ///
    /// Publicável é o que o nome diz: ela vive no bundle do navegador em
    /// qualquer integração de checkout. Vem junto do segredo para que os dois
    /// não possam ser de plataformas diferentes.
    pub publishable_key: String,
}

/// Uma conta patrimonial no balanço.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AccountingBalanceLineDto {
    /// Conta.
    pub account_id: String,
    /// Ativo devedor positivo; passivo e PL credores positivos.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Código.
    pub code: String,
    /// Nome.
    pub name: String,
}

/// Balanço patrimonial numa data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AccountingBalanceSheetDto {
    /// Data de corte (YYYY-MM-DD).
    pub as_of: NaiveDate,
    /// Contas de ativo.
    pub asset_accounts: Vec<AccountingBalanceLineDto>,
    /// Saldo das carteiras próprias.
    #[serde(with = "crate::wire::exact")]
    pub cash: Decimal,
    /// Moeda.
    pub currency: String,
    /// Resultado do ano da data de corte.
    #[serde(with = "crate::wire::exact")]
    pub current_year_result: Decimal,
    /// Ativo menos passivo menos PL; zero por construção.
    #[serde(with = "crate::wire::exact")]
    pub difference: Decimal,
    /// Contas de patrimônio líquido.
    pub equity_accounts: Vec<AccountingBalanceLineDto>,
    /// Contas de passivo.
    pub liability_accounts: Vec<AccountingBalanceLineDto>,
    /// Contrapartidas classificadas fora das carteiras próprias.
    #[serde(with = "crate::wire::exact")]
    pub off_wallet_counterparts: Decimal,
    /// A pagar em aberto na data, fora dos totais.
    #[serde(with = "crate::wire::exact")]
    pub open_payable: Decimal,
    /// A receber em aberto na data, fora dos totais.
    #[serde(with = "crate::wire::exact")]
    pub open_receivable: Decimal,
    /// Resultado acumulado dos anos anteriores.
    #[serde(with = "crate::wire::exact")]
    pub prior_years_result: Decimal,
    /// Ativo total (caixa mais contas de ativo).
    #[serde(with = "crate::wire::exact")]
    pub total_assets: Decimal,
    /// Patrimônio líquido total.
    #[serde(with = "crate::wire::exact")]
    pub total_equity: Decimal,
    /// Passivo total.
    #[serde(with = "crate::wire::exact")]
    pub total_liabilities: Decimal,
    /// Movimento de caixa sem conta contábil.
    #[serde(with = "crate::wire::exact")]
    pub unclassified_cash_movements: Decimal,
}

/// Uma conta do plano com a classe gravada e a efetiva.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AccountingDreClassAccountDto {
    /// De onde veio a efetiva: `own`, `inherited` ou `default`.
    pub class_source: Option<PayDreClassSource>,
    /// Código.
    pub code: String,
    /// Classe gravada na própria conta, `null` = nenhuma.
    pub dre_class: Option<PayDreClass>,
    /// Classe que vale, `null` fora de receita e despesa.
    pub effective_dre_class: Option<PayDreClass>,
    /// Conta (Snowflake decimal).
    pub id: String,
    /// Nome.
    pub name: String,
    /// Natureza (`asset`, `liability`, `equity`, `revenue`, `expense`, `result`).
    pub nature: PayChartNature,
    /// Conta mãe, `null` na raiz.
    pub parent_id: Option<String>,
}

/// O plano com as classes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AccountingDreClassListDto {
    /// Contas em ordem de código.
    pub accounts: Vec<AccountingDreClassAccountDto>,
}

/// Linhas da DRE gerencial. Receitas e despesas positivas; os subtotais
/// podem ser negativos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AccountingIncomeLinesDto {
    /// CMV / CPV.
    #[serde(with = "crate::wire::exact")]
    pub cogs: Decimal,
    /// Deduções da receita.
    #[serde(with = "crate::wire::exact")]
    pub deductions: Decimal,
    /// Depreciação e amortização.
    #[serde(with = "crate::wire::exact")]
    pub depreciation: Decimal,
    /// EBIT (resultado operacional).
    #[serde(with = "crate::wire::exact")]
    pub ebit: Decimal,
    /// EBITDA.
    #[serde(with = "crate::wire::exact")]
    pub ebitda: Decimal,
    /// Despesas financeiras.
    #[serde(with = "crate::wire::exact")]
    pub financial_expense: Decimal,
    /// Receitas financeiras.
    #[serde(with = "crate::wire::exact")]
    pub financial_revenue: Decimal,
    /// Lucro bruto.
    #[serde(with = "crate::wire::exact")]
    pub gross_profit: Decimal,
    /// Receita bruta.
    #[serde(with = "crate::wire::exact")]
    pub gross_revenue: Decimal,
    /// IR e CSLL.
    #[serde(with = "crate::wire::exact")]
    pub income_tax: Decimal,
    /// Resultado líquido (sempre receita menos despesa).
    #[serde(with = "crate::wire::exact")]
    pub net_income: Decimal,
    /// Receita líquida.
    #[serde(with = "crate::wire::exact")]
    pub net_revenue: Decimal,
    /// Despesas operacionais.
    #[serde(with = "crate::wire::exact")]
    pub operating_expense: Decimal,
    /// Outras receitas operacionais.
    #[serde(with = "crate::wire::exact")]
    pub other_revenue: Decimal,
    /// Resultado antes do IR.
    #[serde(with = "crate::wire::exact")]
    pub pre_tax_income: Decimal,
}

/// DRE gerencial.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AccountingIncomeStatementDto {
    /// Contas que somaram.
    pub accounts: Vec<AccountingStatementAccountDto>,
    /// Moeda.
    pub currency: String,
    /// Primeiro mês.
    pub from_month: String,
    /// Linhas.
    pub lines: AccountingIncomeLinesDto,
    /// Último mês.
    pub to_month: String,
    /// Despesa em contas sem classe gravada nem herdada (caiu no padrão).
    #[serde(with = "crate::wire::exact")]
    pub unclassified_expense: Decimal,
    /// Receita em contas sem classe gravada nem herdada (caiu no padrão).
    #[serde(with = "crate::wire::exact")]
    pub unclassified_revenue: Decimal,
}

/// Corpo da classificação de uma conta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct AccountingSetDreClassBody {
    /// Classe da DRE. Receita: `gross_revenue`, `financial_revenue`,
    /// `other_revenue`. Despesa: `revenue_deduction`, `cogs`,
    /// `operating_expense`, `depreciation`, `financial_expense`, `income_tax`.
    /// Ausente ou `null` limpa: a conta volta a herdar da ancestral.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub dre_class: Nullable<PayDreClass>,
}

impl AccountingSetDreClassBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            dre_class: Nullable::Absent,
        }
    }

    /// Preenche `dre_class`.
    #[must_use]
    #[inline]
    pub fn dre_class(mut self, dre_class: impl Into<Nullable<PayDreClass>>) -> Self {
        self.dre_class = dre_class.into();
        self
    }
}

/// Uma conta que somou na DRE.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AccountingStatementAccountDto {
    /// Conta.
    pub account_id: String,
    /// Valor positivo de leitura.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// `own`, `inherited` ou `default`.
    pub class_source: Option<PayDreClassSource>,
    /// Código.
    pub code: String,
    /// Classe efetiva.
    pub dre_class: Option<PayDreClass>,
    /// Nome.
    pub name: String,
    /// `revenue` ou `expense`.
    pub nature: PayChartNature,
}

/// Capital de giro e NCG por finalidade.
///
/// Necessidade recorrente = CMV + despesa operacional + deduções + IRPJ/CSLL
/// da janela; depreciação e despesa financeira ficam fora. NCG do estoque =
/// CMV diário x (PME + PMR - PMP); NCG da operação = o resto por dia x
/// (PMR - PMP). Negativa quer dizer que o fornecedor financia. Prazos e NCG
/// vêm `null` sem baixa na janela, nunca zero.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AccountingWorkingCapitalDto {
    /// PMP em dias.
    #[serde(default, with = "crate::wire::exact")]
    pub average_payment_days: Option<Decimal>,
    /// PMR em dias.
    #[serde(default, with = "crate::wire::exact")]
    pub average_receipt_days: Option<Decimal>,
    /// PME em dias; `null` enquanto o giro de estoque não existe.
    #[serde(default, with = "crate::wire::exact")]
    pub average_stock_days: Option<Decimal>,
    /// Ciclo financeiro em dias (PME + PMR - PMP).
    #[serde(default, with = "crate::wire::exact")]
    pub cash_cycle_days: Option<Decimal>,
    /// CMV da janela.
    #[serde(with = "crate::wire::exact")]
    pub cogs: Decimal,
    /// Moeda.
    pub currency: String,
    /// CMV por dia.
    #[serde(with = "crate::wire::exact")]
    pub daily_cogs: Decimal,
    /// Necessidade recorrente por dia.
    #[serde(with = "crate::wire::exact")]
    pub daily_need: Decimal,
    /// Despesa operacional, deduções e IR por dia.
    #[serde(with = "crate::wire::exact")]
    pub daily_operating: Decimal,
    /// Dias da média diária (o mês corrente conta até hoje).
    pub days: i32,
    /// Deduções da receita da janela.
    #[serde(with = "crate::wire::exact")]
    pub deductions: Decimal,
    /// Primeiro mês.
    pub from_month: String,
    /// IRPJ e CSLL da janela.
    #[serde(with = "crate::wire::exact")]
    pub income_tax: Decimal,
    /// Despesa operacional da janela.
    #[serde(with = "crate::wire::exact")]
    pub operating_expense: Decimal,
    /// NCG da operação.
    #[serde(default, with = "crate::wire::exact")]
    pub operating_need: Option<Decimal>,
    /// Títulos a pagar baixados na janela (amostra do PMP).
    pub payable_settled_count: i32,
    /// Títulos a receber baixados na janela (amostra do PMR).
    pub receivable_settled_count: i32,
    /// Soma das quatro linhas acima.
    #[serde(with = "crate::wire::exact")]
    pub recurring_need: Decimal,
    /// NCG do estoque.
    #[serde(default, with = "crate::wire::exact")]
    pub stock_need: Option<Decimal>,
    /// Último mês.
    pub to_month: String,
    /// NCG total.
    #[serde(default, with = "crate::wire::exact")]
    pub total_need: Option<Decimal>,
}

/// Título a pagar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AccountsPayableDto {
    /// Chave de acesso (44 dígitos) do documento fiscal que originou o título.
    /// Vazio = título sem documento fiscal.
    ///
    /// É por ela que se concilia nota↔título: `document_number` é texto livre
    /// que o usuário digita, a chave identifica o documento na SEFAZ. Numa nota
    /// parcelada todas as parcelas trazem a MESMA chave.
    pub access_key: String,
    /// Valor efetivo (= original + fine + interest − discount).
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Categoria de lançamento do título (vazio = sem classificação).
    pub category_id: String,
    /// Conta contábil de despesa. **Derivada da categoria** - a tela não
    /// a escolhe diretamente.
    pub chart_of_account_id: String,
    /// Mês de competência (`YYYY-MM`). `null` se não definido.
    pub competence_date: Option<String>,
    /// Centro de custo.
    pub cost_center_id: String,
    /// Criação (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Membro que cadastrou o título. Vazio = sistema.
    pub created_by_member_id: String,
    /// Moeda.
    pub currency: String,
    /// Descrição.
    pub description: String,
    /// Desconto aplicado.
    #[serde(with = "crate::wire::exact")]
    pub discount_amount: Decimal,
    /// Data limite do desconto por antecipação do fornecedor (`YYYY-MM-DD`). Vazio = título sem desconto por antecipação.
    pub discount_deadline: String,
    /// Valor a pagar até `discount_deadline` (menor que `amount`). Vazio junto
    /// com `discount_deadline` - os dois sempre andam em par.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub discounted_amount: Option<Decimal>,
    /// Documento.
    pub document_number: String,
    /// Vencimento (`YYYY-MM-DD`).
    pub due_date: NaiveDate,
    /// Operação financeira da baixa.
    pub financial_operation_id: String,
    /// Multa aplicada.
    #[serde(with = "crate::wire::exact")]
    pub fine_amount: Decimal,
    /// Credor.
    pub iam_person_id: String,
    /// Snowflake.
    pub id: String,
    /// Grupo de parcelamento (vazio = título avulso).
    pub installment_group_id: String,
    /// Número da parcela (0 = avulso).
    pub installment_number: i32,
    /// Total de parcelas (0 = avulso).
    pub installment_total: i32,
    /// Juros aplicados.
    #[serde(with = "crate::wire::exact")]
    pub interest_amount: Decimal,
    /// Data de emissão da fatura/documento (`YYYY-MM-DD`; `null` = ausente).
    pub issue_date: Option<NaiveDate>,
    /// Organização.
    pub organization_id: String,
    /// Valor original imutável.
    #[serde(with = "crate::wire::exact")]
    pub original_amount: Decimal,
    /// Total pago; vazio enquanto não há baixa.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub paid_amount: Option<Decimal>,
    /// Timestamp da baixa (RFC 3339; `null` = sem baixa).
    pub paid_at: Option<DateTime<Utc>>,
    /// Instruções de pagamento. Vazio se não definido.
    pub payment_instructions: String,
    /// Forma de pagamento usada na baixa: `"pix"` | `"ted"` | `"boleto"` |
    /// `"cash"` | `"other"`. Vazio enquanto não liquidado.
    pub payment_method: String,
    /// Data de lançamento contábil (`YYYY-MM-DD`; `null` = ausente).
    pub posting_date: Option<NaiveDate>,
    /// Prioridade: `"normal"` | `"high"` | `"critical"`.
    pub priority: PayPayablePriority,
    /// Wallet de origem.
    pub source_wallet_id: String,
    /// Categoria.
    /// Estado.
    pub status: PayPayableStatus,
    /// Última atualização (RFC 3339; `null` = nunca atualizado).
    pub updated_at: Option<DateTime<Utc>>,
}

/// Título a receber.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AccountsReceivableDto {
    /// `original + juros + multa − desconto`.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Régua do título: cobrança automática no fechamento
    /// (vencimento menos `closing_days_before` dias). Criação, detalhe, listagem e edição trazem
    /// o valor; `null` = esta resposta não leu a marcação (nunca "desligada").
    pub auto_collect: Option<bool>,
    /// Categoria de lançamento do título (vazio = sem classificação). A conta
    /// contábil de receita é derivada dela.
    pub category_id: String,
    /// Conta contábil de receita.
    pub chart_of_account_id: String,
    /// Dias antes do vencimento em que o título fecha (1 a 28,
    /// padrão 5): vence dia 10 com 9 = fecha dia 1. Mesma semântica de
    /// `null` de `auto_collect`.
    pub closing_days_before: Option<i32>,
    /// Mês de competência (`YYYY-MM`). `null` se não definido.
    pub competence_date: Option<String>,
    /// Centro de custo.
    pub cost_center_id: String,
    /// Criação (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Membro que cadastrou o título. Vazio = sistema.
    pub created_by_member_id: String,
    /// Moeda.
    pub currency: String,
    /// Descrição.
    pub description: String,
    /// Wallet de destino.
    pub destination_wallet_id: String,
    /// Desconto.
    #[serde(with = "crate::wire::exact")]
    pub discount_amount: Decimal,
    /// Vencimento para desconto (`YYYY-MM-DD`; vazio = sem desconto).
    pub discount_deadline: String,
    /// Valor a receber se o cliente quitar até `discount_deadline` (C12c).
    /// Vazio junto com o prazo - os dois sempre andam em par.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub discounted_amount: Option<Decimal>,
    /// Documento (NF/boleto).
    pub document_number: String,
    /// Vencimento (`YYYY-MM-DD`).
    pub due_date: NaiveDate,
    /// Identificador do **cliente final** no seu sistema. Vazio = ausente.
    ///
    /// É herdado pela cobrança emitida a partir deste título, e é o que faz o
    /// seu relatório filtrar por cliente sem depender do documento do pagador.
    pub external_client_id: String,
    /// Referência do **título** no seu sistema. Vazio = ausente.
    ///
    /// Única por `(tenant, organização)`. **Não** é herdada pela cobrança
    /// emitida a partir dele: título e cobrança são objetos diferentes, e
    /// reemitir (boleto vencido, segundo boleto do mesmo título) colidiria. O
    /// vínculo entre os dois é o `accounts_receivable_id` da cobrança.
    pub external_ref: String,
    /// Operação financeira da baixa (vazia enquanto aberto).
    pub financial_operation_id: String,
    /// Multa.
    #[serde(with = "crate::wire::exact")]
    pub fine_amount: Decimal,
    /// % multa; vazio = não definido.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub fine_rate: Option<Decimal>,
    /// Tipo de multa: `"percent_once"` | `"fixed_once"`.
    pub fine_type: PayFineType,
    /// Devedor.
    pub iam_person_id: String,
    /// Snowflake.
    pub id: String,
    /// Grupo de parcelamento (vazio = título avulso).
    pub installment_group_id: String,
    /// Número da parcela (0 = avulso).
    pub installment_number: i32,
    /// Total de parcelas (0 = avulso).
    pub installment_total: i32,
    /// Juros acumulados.
    #[serde(with = "crate::wire::exact")]
    pub interest_amount: Decimal,
    /// % juros ao dia; vazio = não definido.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub interest_rate: Option<Decimal>,
    /// Tipo de juros: `"percent_daily"` | `"percent_monthly"` | `"fixed_daily"`.
    pub interest_type: PayInterestType,
    /// Data de emissão da fatura/documento (`YYYY-MM-DD`; `null` = ausente).
    pub issue_date: Option<NaiveDate>,
    /// Anotação livre sua (texto ou JSON), até 511 caracteres. Vazio = ausente.
    ///
    /// Copiada para a cobrança na emissão (snapshot: alterá-la depois não
    /// reescreve cobrança já emitida). Campo interno: não aparece na página
    /// pública do link de pagamento.
    pub observation: String,
    /// Organização (vazio = escopo tenant).
    pub organization_id: String,
    /// Valor original.
    #[serde(with = "crate::wire::exact")]
    pub original_amount: Decimal,
    /// Soma das baixas; vazio enquanto não há baixa.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub paid_amount: Option<Decimal>,
    /// Timestamp da última baixa (RFC 3339; `null` = sem baixa).
    pub paid_at: Option<DateTime<Utc>>,
    /// Instruções de cobrança livres. Vazio se não definido.
    pub payment_instructions: String,
    /// Data de lançamento contábil (`YYYY-MM-DD`; `null` = ausente).
    pub posting_date: Option<NaiveDate>,
    /// Total já devolvido ao pagador, decimal (`"0"` sem estorno). Numa
    /// devolução parcial fica entre zero e `paid_amount` com o título ainda
    /// pago; é o único lugar em que a devolução parcial aparece.
    #[serde(with = "crate::wire::exact")]
    pub refunded_amount: Decimal,
    /// Avisos da régua por e-mail. Mesma semântica de `null` de
    /// `auto_collect`.
    pub remind_email: Option<bool>,
    /// Avisos da régua por WhatsApp. Mesma semântica de `null` de
    /// `auto_collect`.
    pub remind_whatsapp: Option<bool>,
    /// Estado.
    pub status: PayReceivableStatus,
    /// Última atualização (RFC 3339; `null` = nunca atualizado).
    pub updated_at: Option<DateTime<Utc>>,
}

/// Adquirente fixado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AcquirerPinDto {
    /// `pix` | `boleto` | `card`.
    pub method: PayPinMethod,
    /// `single` | `installments`.
    pub modality: PayChargeModality,
    /// Escopo (ausente = tenant).
    pub organization_id: Option<String>,
    /// Adquirente (Snowflake decimal).
    pub provider_id: String,
}

/// Lista de fixações.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AcquirerPinsDto {
    /// Fixações do escopo.
    pub pins: Vec<AcquirerPinDto>,
}

/// O painel "onde está meu dinheiro".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AcquirerReceivablesBoardDto {
    /// Um item por adquirente e moeda com algo a liberar.
    pub acquirers: Vec<AcquirerReceivablesDto>,
    /// Os próximos dias de liberação, do mais perto ao mais longe.
    pub upcoming: Vec<ReleaseDayDto>,
}

/// Onde está o dinheiro num adquirente: a liberar e já disponível.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AcquirerReceivablesDto {
    /// Já liberado nas carteiras do cliente nesse adquirente (decimal string).
    #[serde(with = "crate::wire::exact")]
    pub available_net: Decimal,
    /// Moeda ISO-4217.
    pub currency: String,
    /// Próxima liberação, `YYYY-MM-DD`.
    pub next_release_on: Option<NaiveDate>,
    /// Adquirente (Snowflake decimal).
    pub provider_id: String,
    /// Nome do adquirente.
    pub provider_name: String,
    /// Parcelas esperando o repasse.
    pub waiting_count: i32,
    /// Líquido a liberar (decimal string).
    #[serde(with = "crate::wire::exact")]
    pub waiting_net: Decimal,
}

/// Preço do lojista em um número de parcelas no cartão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AcquiringInstallmentPriceDto {
    /// Número de parcelas.
    pub installments: i32,
    /// Percentual final do bruto; a parte fixa é o `fee_fixed` da opção.
    #[serde(with = "crate::wire::exact")]
    pub percentage: Decimal,
}

/// Uma opção de adquirente para o escopo, com o custo vigente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AcquiringOptionDto {
    /// Se este adquirente antecipa recebível de cartão: `unsupported` |
    /// `provider_api`.
    ///
    /// Escolher um adquirente que não antecipa é abrir mão do D+1 nas vendas
    /// futuras, e trocar depois **não** conserta as parcelas já emitidas: elas
    /// ficam presas ao prazo do adquirente que as criou.
    pub anticipation: PayAnticipationCapability,
    /// `true` quando o adquirente tem **painel embarcado** (cadastro,
    /// pendências, pagamentos, disputas e conta dentro da tela), declarado
    /// pelo adapter. Em `false` a sessão de componentes
    /// (`account-session`) devolve `422`: a tela não monta o painel.
    pub embedded_panel: bool,
    /// Parte fixa da tarifa que o **lojista paga** (decimal string).
    #[serde(with = "crate::wire::exact")]
    pub fee_fixed: Decimal,
    /// Percentual da tarifa que o **lojista paga** neste adquirente/método
    /// (decimal string).
    ///
    /// É o preço do operador, não o custo da adquirente. Os dois são
    /// números diferentes, e o custo **não** atravessa esta fronteira: ele ao
    /// lado do que o lojista paga revelaria a margem da plataforma.
    #[serde(with = "crate::wire::exact")]
    pub fee_percent: Decimal,
    /// Preço do lojista por número de parcelas, de 2x ao teto do adquirente, só
    /// no cartão.
    pub installment_prices: Vec<AcquiringInstallmentPriceDto>,
    /// `true` no adquirente escolhido hoje no escopo.
    pub is_selected: bool,
    /// Quem coleta o KYC deste adquirente: `platform` (nós, no payload de
    /// criação da subconta) | `provider` (ele, por onboarding embarcado).
    ///
    /// É o campo que decide **qual tela de cadastro** o front renderiza: em
    /// `platform`, o formulário com documento e conta bancária; em `provider`,
    /// a moldura embarcada do adquirente e **nenhuma PII**. Sem ele o front
    /// descobria o modelo por tentativa e erro, e a tentativa errada nesta
    /// direção manda CPF/CNPJ e conta bancária para um terceiro que não pediu.
    pub kyc_collector: String,
    /// Quem aplica multa e juros de atraso neste método: `provider` (o
    /// adquirente imprime e atualiza) | `platform` (não há mecanismo lá; o
    /// encargo é apurado na baixa) -.
    ///
    /// **Não é propriedade do método**: `boleto` é `provider` na Pagar.me e não
    /// necessariamente em outro adquirente.
    pub late_charge_enforcement: String,
    /// Teto do método neste adquirente (decimal string; vazio = sem teto).
    ///
    /// Vai junto com a tarifa porque trocar de adquirente troca **limites**, não
    /// só preço: sem isto a tela sugeriria uma migração que faria o adquirente
    /// novo recusar a cobrança que o antigo aceitava.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub max_charge_amount: Option<Decimal>,
    /// Trava de mínimo do método (decimal string; vazio = só a global).
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub min_charge_amount: Option<Decimal>,
    /// Tarifa fixa que o **lojista paga** por saque neste adquirente (decimal
    /// string; vazio = não cadastrada, diferente de `"0"`, saque grátis).
    ///
    /// É do adquirente e não do método: repete em todas as opções dele.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub payout_fee_fixed: Option<Decimal>,
    /// Tarifa percentual por saque (decimal string, 0-100; vazio = não
    /// cadastrada).
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub payout_fee_percent: Option<Decimal>,
    /// Código (`pluggo`, `pagarme`).
    pub provider_code: String,
    /// Id do adquirente (Snowflake decimal).
    pub provider_id: String,
    /// Nome de exibição.
    pub provider_name: String,
    /// Se e como este adquirente estorna o método consultado:
    /// `unsupported` | `full_only` | `full_or_partial`.
    ///
    /// Declarado pelo adapter do provedor, não pelo cadastro. A tela precisa
    /// disto **antes** da emissão: até aqui a incapacidade de estornar só
    /// aparecia quando o comando de estorno era dado - depois de o operador já
    /// ter prometido a devolução ao pagador.
    pub refund_capability: PayRefundCapability,
    /// `true` quando o adquirente abre conta por lojista (subconta com
    /// cadastro próprio). É o que o põe na habilitação para receber: provedor
    /// de bolsão responde `false` e não tem cadastro a abrir.
    pub supports_recipients: bool,
}

/// Chave pública do PSP para tokenização client-side do cartão (publicável).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AcquiringPublicKeyDto {
    /// Conta conectada em que a cobrança vai nascer (vazio = plataforma).
    ///
    /// ⚠️ O SDK do navegador PRECISA ser inicializado com ela quando presente:
    /// em direct charge o `PaymentIntent` vive DENTRO da conta conectada, e um
    /// token criado no contexto da plataforma é recusado lá com
    /// `Invalid token id` - o portador vê recusa do emissor num cartão bom.
    pub connected_account: String,
    /// Provedor roteado (o front escolhe o endpoint de tokenização por ele).
    pub provider_code: String,
    /// A chave publicável do adquirente.
    ///
    /// Publicável é o que o nome diz: ela vive no bundle do navegador em qualquer
    /// integração de checkout, e é com ela que o cartão é tokenizado sem que o número
    /// passe pelo Ferrazio. Adquirente sem chave configurada responde ausência, nunca
    /// uma chave vazia.
    pub public_key: String,
}

/// Aging Report (envelhecimento de AR/AP por faixa de vencimento - Grupo A).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgingReportDto {
    /// Moeda do somatório.
    pub currency: String,
    /// Não vencido (`due_date >= reference_date`).
    #[serde(with = "crate::wire::exact")]
    pub current: Decimal,
    /// Timestamp de geração (RFC 3339 UTC).
    pub generated_at: DateTime<Utc>,
    /// Vencido 1..30 dias.
    #[serde(with = "crate::wire::exact")]
    pub overdue_1_30: Decimal,
    /// Vencido 31..60 dias.
    #[serde(with = "crate::wire::exact")]
    pub overdue_31_60: Decimal,
    /// Vencido 61..90 dias.
    #[serde(with = "crate::wire::exact")]
    pub overdue_61_90: Decimal,
    /// Vencido mais de 90 dias.
    #[serde(with = "crate::wire::exact")]
    pub overdue_90_plus: Decimal,
    /// Data base do envelhecimento (`YYYY-MM-DD`).
    pub reference_date: NaiveDate,
    /// Soma das faixas = saldo total em aberto.
    #[serde(with = "crate::wire::exact")]
    pub total: Decimal,
}

/// Uma linha de rateio persistida.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AllocationDto {
    /// Base: `"percent"` | `"amount"`.
    pub basis: PayAllocationBasis,
    /// Centro de custo.
    pub cost_center_id: String,
    /// Snowflake da linha.
    pub id: String,
    /// Peso (decimal em string).
    #[serde(with = "crate::wire::exact")]
    pub weight: Decimal,
}

/// Uma linha do plano de rateio no corpo da requisição.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AllocationLineBody {
    /// Centro de custo (Snowflake decimal).
    pub cost_center_id: String,
    /// Peso: percentual (`basis=percent`) ou valor (`basis=amount`), decimal em string.
    #[serde(with = "crate::wire::exact")]
    pub weight: Decimal,
}

impl AllocationLineBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(cost_center_id: impl Into<String>, weight: Decimal) -> Self {
        Self {
            cost_center_id: cost_center_id.into(),
            weight,
        }
    }
}

/// Plano de rateio paginado (resposta de Get e Set).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AllocationsListDto {
    /// Linhas do plano.
    pub items: Vec<AllocationDto>,
    /// Cursor opaco da próxima página (vazio = última).
    pub next_page_token: String,
}

impl crate::Page for AllocationsListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for AllocationsListDto {
    type Item = AllocationDto;
    fn into_items(self) -> Vec<AllocationDto> {
        self.items
    }
}

/// Corpo da antecipação de uma parcela do cronograma.
///
/// A tarifa é **entrada**, não consulta: o parceiro financeiro do adquirente só
/// a informa no instante do pedido, e ela varia por conta, por prazo e por
/// parceiro. Quem chama precisa tê-la obtido antes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AnticipateReceivableBody {
    /// Tarifa cobrada pelo parceiro NESTE pedido (decimal, > 0).
    #[serde(with = "crate::wire::exact")]
    pub fee: Decimal,
    /// Quem arca com a tarifa: `merchant` (regra de produto) | `platform`.
    ///
    /// ⚠️ `platform` é aceito pelo contrato e **recusado** pela emissão hoje:
    /// postá-lo exigiria debitar carteira do operador como origem, que o razão
    /// proíbe. Recusar é melhor do que escolher uma conta por conta própria.
    pub fee_payer: String,
}

impl AnticipateReceivableBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(fee: Decimal, fee_payer: impl Into<String>) -> Self {
        Self {
            fee,
            fee_payer: fee_payer.into(),
        }
    }
}

/// Corpo para aplicar encargos (multa/juros/desconto) a um título a pagar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ApplyChargesBody {
    /// Valor do desconto como string decimal (subtrai do total).
    #[serde(with = "crate::wire::exact")]
    pub discount_amount: Decimal,
    /// Valor da multa como string decimal.
    #[serde(with = "crate::wire::exact")]
    pub fine_amount: Decimal,
    /// Valor dos juros acumulados como string decimal.
    #[serde(with = "crate::wire::exact")]
    pub interest_amount: Decimal,
}

impl ApplyChargesBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(discount_amount: Decimal, fine_amount: Decimal, interest_amount: Decimal) -> Self {
        Self {
            discount_amount,
            fine_amount,
            interest_amount,
        }
    }
}

/// Fluxo de aprovação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ApprovalFlowDto {
    /// Criação (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Snowflake.
    pub id: String,
    /// Fluxo ativo.
    pub is_active: bool,
    /// Piso de valor (decimal; vazio = sem piso).
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub min_amount: Option<Decimal>,
    /// Nome do fluxo.
    pub name: String,
    /// Organização dona (vazio = escopo tenant).
    pub organization_id: String,
    /// Id da BU ou do CC ancorado.
    pub scope_id: String,
    /// Escopo: `business_unit` | `cost_center`.
    pub scope_kind: PayApprovalScopeKind,
    /// Etapas ordenadas.
    pub steps: Vec<ApprovalFlowStepDto>,
    /// Alvo: `payable` | `receivable` | `both` | `purchase_order`.
    pub target_kind: PayApprovalTarget,
    /// Última atualização (`null` = nunca).
    pub updated_at: Option<DateTime<Utc>>,
}

/// Etapa de criação de fluxo de aprovação.
///
/// `approver_role_name` e `approver_member_id` são XOR: informe exatamente um.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ApprovalFlowStepBody {
    /// Membro aprovador específico (XOR `approver_role_name`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub approver_member_id: Nullable<String>,
    /// Papel RBAC aprovador (XOR `approver_member_id`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub approver_role_name: Nullable<String>,
    /// Quórum mínimo de aprovações (`>=1`).
    pub min_approvals: i32,
    /// Ordem da etapa (`1..=n`).
    pub step_order: i32,
}

impl ApprovalFlowStepBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(min_approvals: i32, step_order: i32) -> Self {
        Self {
            min_approvals,
            step_order,
            approver_member_id: Nullable::Absent,
            approver_role_name: Nullable::Absent,
        }
    }

    /// Preenche `approver_member_id`.
    #[must_use]
    #[inline]
    pub fn approver_member_id(mut self, approver_member_id: impl Into<Nullable<String>>) -> Self {
        self.approver_member_id = approver_member_id.into();
        self
    }

    /// Preenche `approver_role_name`.
    #[must_use]
    #[inline]
    pub fn approver_role_name(mut self, approver_role_name: impl Into<Nullable<String>>) -> Self {
        self.approver_role_name = approver_role_name.into();
        self
    }
}

/// Etapa de um fluxo de aprovação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ApprovalFlowStepDto {
    /// Membro aprovador específico (vazio = usa `approver_role_name`).
    pub approver_member_id: String,
    /// Papel RBAC aprovador (vazio = usa `approver_member_id`).
    pub approver_role_name: String,
    /// Snowflake.
    pub id: String,
    /// Quórum mínimo de aprovações (`>=1`).
    pub min_approvals: i32,
    /// Ordem da etapa (`1..=n`).
    pub step_order: i32,
}

/// Lista paginada de fluxos de aprovação (envelope keyset).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ApprovalFlowsListDto {
    /// Fluxos da página atual.
    pub items: Vec<ApprovalFlowDto>,
    /// Cursor opaco da próxima página (`""` = última página).
    pub next_page_token: String,
}

impl crate::Page for ApprovalFlowsListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for ApprovalFlowsListDto {
    type Item = ApprovalFlowDto;
    fn into_items(self) -> Vec<ApprovalFlowDto> {
        self.items
    }
}

/// Instância de aprovação (execução de um fluxo contra um título).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ApprovalInstanceDto {
    /// Criação (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Ordem da etapa em avaliação.
    pub current_step_order: i32,
    /// Fluxo aplicado (Snowflake).
    pub flow_id: String,
    /// Snowflake.
    pub id: String,
    /// Organização dona (vazio = escopo tenant).
    pub organization_id: String,
    /// `pending` | `approved` | `rejected`.
    pub status: PayApprovalStatus,
    /// Etapas da instância (ordenadas).
    pub steps: Vec<ApprovalStepInstanceDto>,
    /// Quem submeteu (vazio = desconhecido).
    pub submitter_member_id: String,
    /// Valor de face do título, decimal string (vazio = não resolvido).
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub target_amount: Option<Decimal>,
    /// Contraparte (credor no AP, devedor no AR) - id de pessoa no `iam`.
    pub target_counterpart_person_id: String,
    /// Descrição do título (vazio = não resolvido).
    pub target_description: String,
    /// Vencimento do título, `YYYY-MM-DD` (`null` = não resolvido).
    pub target_due_date: Option<NaiveDate>,
    /// Id do título submetido (AP/AR; Snowflake decimal).
    pub target_id: String,
    /// Alvo: `payable` | `receivable` | `both` | `purchase_order`.
    pub target_kind: PayApprovalTarget,
    /// Última atualização (`null` = nunca).
    pub updated_at: Option<DateTime<Utc>>,
}

/// Lista paginada de instâncias de aprovação (envelope keyset).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ApprovalInstancesListDto {
    /// Instâncias da página atual.
    pub items: Vec<ApprovalInstanceDto>,
    /// Cursor opaco da próxima página (`next_page_token`). Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for ApprovalInstancesListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for ApprovalInstancesListDto {
    type Item = ApprovalInstanceDto;
    fn into_items(self) -> Vec<ApprovalInstanceDto> {
        self.items
    }
}

/// Decisão registrada numa etapa (trilho append-only).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ApprovalStepDecisionDto {
    /// Membro que decidiu (Snowflake).
    pub approver_member_id: String,
    /// Comentário (vazio = sem comentário).
    pub comment: String,
    /// Criação (RFC3339).
    pub created_at: DateTime<Utc>,
    /// `approve` | `reject`.
    pub decision: PayApprovalDecision,
    /// Snowflake.
    pub id: String,
}

/// Etapa de uma instância de aprovação (snapshot da etapa do fluxo + decisões).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ApprovalStepInstanceDto {
    /// Aprovações coletadas até agora.
    pub approvals_collected: i32,
    /// Membro aprovador direto (vazio = usa `approver_role_name`).
    pub approver_member_id: String,
    /// Papel RBAC aprovador (vazio = usa `approver_member_id`).
    pub approver_role_name: String,
    /// Decisões registradas nesta etapa (ordenadas).
    pub decisions: Vec<ApprovalStepDecisionDto>,
    /// Snowflake.
    pub id: String,
    /// Quórum mínimo de aprovações.
    pub min_approvals: i32,
    /// `pending` | `approved` | `rejected`.
    pub status: PayApprovalStatus,
    /// Ordem (`1..=n`).
    pub step_order: i32,
}

/// Corpo de `AttachFile` - linka um arquivo do cofre à entidade da rota.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AttachFileBody {
    /// Id do `StoredFile` no `archive` (obtido no upload).
    pub archive_file_id: String,
    /// Content-type (opcional, denormalizado), até 255 caracteres.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
    /// Nome de exibição (opcional, denormalizado), até 255 caracteres.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
}

impl AttachFileBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(archive_file_id: impl Into<String>) -> Self {
        Self {
            archive_file_id: archive_file_id.into(),
            content_type: None,
            display_name: None,
        }
    }

    /// Preenche `content_type`.
    #[must_use]
    #[inline]
    pub fn content_type(mut self, content_type: impl Into<String>) -> Self {
        self.content_type = Some(content_type.into());
        self
    }

    /// Preenche `display_name`.
    #[must_use]
    #[inline]
    pub fn display_name(mut self, display_name: impl Into<String>) -> Self {
        self.display_name = Some(display_name.into());
        self
    }
}

/// Um anexo (link título ↔ arquivo do cofre).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AttachmentDto {
    /// Arquivo no cofre.
    pub archive_file_id: String,
    /// Content-type.
    pub content_type: String,
    /// Criação, RFC 3339 em UTC (: era epoch em segundos, a única
    /// data do módulo nessa forma).
    pub created_at: DateTime<Utc>,
    /// Nome de exibição.
    pub display_name: String,
    /// Snowflake do anexo.
    pub id: String,
    /// Id da entidade de origem.
    pub reference_id: String,
    /// `accounts_payable` | `accounts_receivable` | `approval_request`.
    pub reference_kind: PayAttachmentReferenceKind,
    /// Usuário que linkou.
    pub uploaded_by: String,
}

/// Lista paginada de anexos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AttachmentsListDto {
    /// Itens (mais recentes primeiro).
    pub items: Vec<AttachmentDto>,
    /// Cursor opaco da próxima página (vazio = última).
    pub next_page_token: String,
}

impl crate::Page for AttachmentsListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for AttachmentsListDto {
    type Item = AttachmentDto;
    fn into_items(self) -> Vec<AttachmentDto> {
        self.items
    }
}

/// Conta bancária.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BankAccountDto {
    /// Dígito da conta (vazio = banco não usa).
    pub account_digit: String,
    /// Número da conta.
    pub account_number: String,
    /// Natureza: `checking` | `savings` | `payment`.
    pub account_type: PayBankAccountType,
    /// Apelido exibido (ex.: `"Itaú - conta principal"`).
    pub alias: String,
    /// Código do banco (COMPE ou ISPB).
    pub bank_code: String,
    /// Nome do banco (vazio = não informado).
    pub bank_name: String,
    /// Agência.
    pub branch: String,
    /// Dígito da agência (vazio = banco não usa).
    pub branch_digit: String,
    /// Criação (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Moeda (ISO-4217).
    pub currency: String,
    /// Rótulo pronto para exibição, montado no domínio.
    pub display_label: String,
    /// Snowflake.
    pub id: String,
    /// Organização dona (vazio = escopo tenant, conta compartilhada).
    pub organization_id: String,
    /// Última atualização (RFC3339); `null` quando nunca foi atualizada.
    pub updated_at: Option<DateTime<Utc>>,
}

/// Lista paginada de contas bancárias (envelope keyset).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BankAccountsListDto {
    /// Contas da página atual.
    pub items: Vec<BankAccountDto>,
    /// Cursor opaco da próxima página (`next_page_token`). Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for BankAccountsListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for BankAccountsListDto {
    type Item = BankAccountDto;
    fn into_items(self) -> Vec<BankAccountDto> {
        self.items
    }
}

/// Conciliação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BankReconciliationDto {
    /// Linha de extrato.
    pub bank_statement_line_id: String,
    /// Criação (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Snowflake.
    pub id: String,
    /// Valor do lançamento pareado (decimal; vazio = indisponível).
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub ledger_entry_amount: Option<Decimal>,
    /// Data do lançamento pareado (RFC3339; `null` = indisponível).
    pub ledger_entry_date: Option<DateTime<Utc>>,
    /// Descrição do lançamento pareado (vazio = sem descrição). Existe para
    /// que a tela não precise exibir o Snowflake cru.
    pub ledger_entry_description: String,
    /// Lançamento interno; no grupo, o primeiro (menor id).
    pub ledger_entry_id: String,
    /// Todos os lançamentos da conciliação, em ordem crescente de id. No
    /// grupo, `ledger_entry_amount` é a soma, `ledger_entry_date` a do mais
    /// recente e `ledger_entry_description` vem vazia.
    pub ledger_entry_ids: Vec<String>,
    /// Campo `matched_by`.
    pub matched_by: String,
    /// Justificativa.
    pub notes: String,
    /// Status (`matched`/`divergent`/`unmatched`).
    pub status: PayReconciliationStatus,
    /// Última atualização (RFC 3339; `null` = nunca atualizada).
    pub updated_at: Option<DateTime<Utc>>,
}

/// Linha de extrato.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BankStatementLineDto {
    /// Valor com sinal.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Conta bancária de origem (cadastro do `pay`, C07/C09).
    pub bank_account_id: String,
    /// Rótulo da conta, já resolvido pelo serviço (vazio = conta arquivada
    /// depois da importação). A tela usa este campo - nunca o id cru.
    pub bank_account_label: String,
    /// Descrição.
    pub description: String,
    /// Documento.
    pub document_number: String,
    /// ID externo.
    pub external_id: String,
    /// Snowflake.
    pub id: String,
    /// Timestamp da importação (RFC 3339).
    pub imported_at: DateTime<Utc>,
    /// Tipo derivado do sinal (`credit`/`debit`).
    pub line_type: PayEntryType,
    /// Organização (vazio = escopo tenant).
    pub organization_id: String,
    /// Data de competência (`YYYY-MM-DD`).
    pub posted_on: NaiveDate,
    /// Fonte (`ofx`/`manual`/`api`/`cnab`).
    pub source: PayStatementSource,
}

/// Orçado x realizado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BudgetComparisonDto {
    /// Cabeçalho.
    pub budget: BudgetDto,
    /// Linhas em ordem (conta, tipo, centro).
    pub rows: Vec<BudgetComparisonRowDto>,
}

/// Uma linha do orçado x realizado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BudgetComparisonRowDto {
    /// Conta da linha.
    pub account_id: String,
    /// Realizado por mês na direção natural da conta (12 decimais string).
    #[serde(with = "crate::wire::exact")]
    pub actual: Vec<Decimal>,
    /// Orçado por mês, janeiro primeiro (12 decimais string).
    #[serde(with = "crate::wire::exact")]
    pub budget: Vec<Decimal>,
    /// Centro da linha. Em `unbudgeted` de conta orçada por centro, ausente =
    /// outros centros.
    pub cost_center_id: Option<String>,
    /// `budgeted` (linha orçada) ou `unbudgeted` (realizado sem orçamento).
    pub kind: PayBudgetRowKind,
    /// `revenue` ou `expense`.
    pub nature: PayChartNature,
}

/// Novo orçamento (sempre nasce rascunho).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BudgetCreateBody {
    /// Ano do realizado, com `actuals`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub actuals_year: Nullable<i32>,
    /// Reajuste em pontos percentuais (-100 a 1000, decimal), com `actuals`.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub adjust_percent: Nullable<Decimal>,
    /// Orçamento copiado, com `copy`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub copy_from_id: Nullable<String>,
    /// Moeda ISO 4217 (ausente = BRL).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub currency: Nullable<String>,
    /// Ano (2000 a 2100).
    pub fiscal_year: i32,
    /// Nome (até 120 caracteres).
    pub name: String,
    /// Observação (até 2000 caracteres).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub notes: Nullable<String>,
    /// Organização orçada (ausente = a da sessão; obrigatória numa sessão do
    /// tenant inteiro).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// `blank` (padrão), `copy` (linhas de outro orçamento) ou `actuals`
    /// (realizado de um ano com reajuste).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub source: Nullable<PayBudgetSource>,
}

impl BudgetCreateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(fiscal_year: i32, name: impl Into<String>) -> Self {
        Self {
            fiscal_year,
            name: name.into(),
            actuals_year: Nullable::Absent,
            adjust_percent: Nullable::Absent,
            copy_from_id: Nullable::Absent,
            currency: Nullable::Absent,
            notes: Nullable::Absent,
            organization_id: Nullable::Absent,
            source: Nullable::Absent,
        }
    }

    /// Preenche `actuals_year`.
    #[must_use]
    #[inline]
    pub fn actuals_year(mut self, actuals_year: impl Into<Nullable<i32>>) -> Self {
        self.actuals_year = actuals_year.into();
        self
    }

    /// Preenche `adjust_percent`.
    #[must_use]
    #[inline]
    pub fn adjust_percent(mut self, adjust_percent: impl Into<Nullable<Decimal>>) -> Self {
        self.adjust_percent = adjust_percent.into();
        self
    }

    /// Preenche `copy_from_id`.
    #[must_use]
    #[inline]
    pub fn copy_from_id(mut self, copy_from_id: impl Into<Nullable<String>>) -> Self {
        self.copy_from_id = copy_from_id.into();
        self
    }

    /// Preenche `currency`.
    #[must_use]
    #[inline]
    pub fn currency(mut self, currency: impl Into<Nullable<String>>) -> Self {
        self.currency = currency.into();
        self
    }

    /// Preenche `notes`.
    #[must_use]
    #[inline]
    pub fn notes(mut self, notes: impl Into<Nullable<String>>) -> Self {
        self.notes = notes.into();
        self
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }

    /// Preenche `source`.
    #[must_use]
    #[inline]
    pub fn source(mut self, source: impl Into<Nullable<PayBudgetSource>>) -> Self {
        self.source = source.into();
        self
    }
}

/// Confirmação da remoção.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BudgetDeletedDto {
    /// Rascunho apagado.
    pub id: String,
}

/// Orçamento com as linhas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BudgetDetailDto {
    /// Cabeçalho.
    pub budget: BudgetDto,
    /// Linhas em ordem (conta, centro, mês).
    pub lines: Vec<BudgetLineDto>,
}

/// Cabeçalho e totais de um orçamento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BudgetDto {
    /// Quando foi aprovado (RFC 3339).
    pub approved_at: Option<DateTime<Utc>>,
    /// Quem aprovou.
    pub approved_by_member_id: Option<String>,
    /// Orçamento de onde as linhas foram copiadas.
    pub copied_from_id: Option<String>,
    /// Criação (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Quem criou.
    pub created_by_member_id: Option<String>,
    /// Moeda.
    pub currency: String,
    /// Soma das linhas de despesa (decimal string).
    #[serde(with = "crate::wire::exact")]
    pub expense_total: Decimal,
    /// Ano.
    pub fiscal_year: i32,
    /// Id.
    pub id: String,
    /// Quantidade de linhas.
    pub line_count: i32,
    /// Nome.
    pub name: String,
    /// Observação.
    pub notes: Option<String>,
    /// Organização.
    pub organization_id: String,
    /// Soma das linhas de receita (decimal string).
    #[serde(with = "crate::wire::exact")]
    pub revenue_total: Decimal,
    /// `draft`, `approved` ou `archived`.
    pub status: PayBudgetStatus,
    /// Última alteração (RFC 3339).
    pub updated_at: DateTime<Utc>,
}

/// Uma célula do orçamento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BudgetLineDto {
    /// Conta do plano (receita ou despesa).
    pub account_id: String,
    /// Valor não negativo na direção natural da conta (decimal, até 2 casas).
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Centro de custo (ausente = a conta inteira).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cost_center_id: Nullable<String>,
    /// Mês (1 a 12).
    pub month: i32,
}

impl BudgetLineDto {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(account_id: impl Into<String>, amount: Decimal, month: i32) -> Self {
        Self {
            account_id: account_id.into(),
            amount,
            month,
            cost_center_id: Nullable::Absent,
        }
    }

    /// Preenche `cost_center_id`.
    #[must_use]
    #[inline]
    pub fn cost_center_id(mut self, cost_center_id: impl Into<Nullable<String>>) -> Self {
        self.cost_center_id = cost_center_id.into();
        self
    }
}

/// Todas as linhas de um rascunho (troca inteira).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BudgetLinesBody {
    /// Linhas (até 20 mil).
    pub lines: Vec<BudgetLineDto>,
}

impl BudgetLinesBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(lines: impl IntoIterator<Item = impl Into<BudgetLineDto>>) -> Self {
        Self {
            lines: lines.into_iter().map(Into::into).collect(),
        }
    }
}

/// Página de orçamentos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BudgetPageDto {
    /// Orçamentos da página.
    pub items: Vec<BudgetDto>,
    /// Cursor da próxima página (vazio = fim).
    pub next_page_token: String,
}

impl crate::Page for BudgetPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for BudgetPageDto {
    type Item = BudgetDto;
    fn into_items(self) -> Vec<BudgetDto> {
        self.items
    }
}

/// Nome e observação de um rascunho.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct BudgetUpdateBody {
    /// Limpa a observação.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clear_notes: Option<bool>,
    /// Nome novo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub name: Nullable<String>,
    /// Observação nova.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub notes: Nullable<String>,
}

impl BudgetUpdateBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            clear_notes: None,
            name: Nullable::Absent,
            notes: Nullable::Absent,
        }
    }

    /// Preenche `clear_notes`.
    #[must_use]
    #[inline]
    pub fn clear_notes(mut self, clear_notes: bool) -> Self {
        self.clear_notes = Some(clear_notes);
        self
    }

    /// Preenche `name`.
    #[must_use]
    #[inline]
    pub fn name(mut self, name: impl Into<Nullable<String>>) -> Self {
        self.name = name.into();
        self
    }

    /// Preenche `notes`.
    #[must_use]
    #[inline]
    pub fn notes(mut self, notes: impl Into<Nullable<String>>) -> Self {
        self.notes = notes.into();
        self
    }
}

/// Unidade de Negócio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BusinessUnitDto {
    /// Criação (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Snowflake.
    pub id: String,
    /// Nome (ex.: `"Logística"`).
    pub name: String,
    /// Organização dona (vazio = escopo tenant).
    pub organization_id: String,
    /// Membro responsável (`iam`; vazio = sem responsável).
    pub responsible_member_id: String,
    /// Última atualização (`null` = nunca).
    pub updated_at: Option<DateTime<Utc>>,
}

/// Lista de unidades de negócio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BusinessUnitsListDto {
    /// Unidades.
    pub items: Vec<BusinessUnitDto>,
    /// Cursor opaco para a próxima página (vazio = última página).
    pub next_page_token: String,
}

impl crate::Page for BusinessUnitsListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for BusinessUnitsListDto {
    type Item = BusinessUnitDto;
    fn into_items(self) -> Vec<BusinessUnitDto> {
        self.items
    }
}

/// Corpo do cancelamento em lote das parcelas em aberto de uma série.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct CancelPayableSeriesBody {
    /// Escopo: `"from_current"` (âncora + parcelas de número maior; padrão) |
    /// `"all_open"` (todas `open`/`overdue`). Outro valor é recusado com 400.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub scope: Nullable<PaySeriesUpdateScope>,
}

impl CancelPayableSeriesBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            scope: Nullable::Absent,
        }
    }

    /// Preenche `scope`.
    #[must_use]
    #[inline]
    pub fn scope(mut self, scope: impl Into<Nullable<PaySeriesUpdateScope>>) -> Self {
        self.scope = scope.into();
        self
    }
}

/// Corpo do cancelamento em lote das parcelas em aberto de uma série.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct CancelReceivableSeriesBody {
    /// Escopo: `"from_current"` (âncora + parcelas de número maior; padrão) |
    /// `"all_open"` (todas `open`/`overdue`). Outro valor é recusado com 400.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub scope: Nullable<PaySeriesUpdateScope>,
}

impl CancelReceivableSeriesBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            scope: Nullable::Absent,
        }
    }

    /// Preenche `scope`.
    #[must_use]
    #[inline]
    pub fn scope(mut self, scope: impl Into<Nullable<PaySeriesUpdateScope>>) -> Self {
        self.scope = scope.into();
        self
    }
}

/// Corpo da captura de cartão pré-autorizado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct CaptureChargeBody {
    /// Valor a capturar (decimal). Ausente = valor total autorizado.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub amount: Nullable<Decimal>,
}

impl CaptureChargeBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            amount: Nullable::Absent,
        }
    }

    /// Preenche `amount`.
    #[must_use]
    #[inline]
    pub fn amount(mut self, amount: impl Into<Nullable<Decimal>>) -> Self {
        self.amount = amount.into();
        self
    }
}

/// Desafio 3-D Secure a executar no navegador.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CardAuthenticationDto {
    /// Segredo do `PaymentIntent`, consumido pelo SDK da adquirente.
    pub client_secret: Secret,
    /// Conta conectada dona do intent (direct charge). Vazio = conta da
    /// plataforma. O SDK PRECISA ser inicializado com ela, senão procura o
    /// intent na plataforma e não o encontra.
    pub connected_account: String,
}

/// Intent de cartão visto pelo app.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CardIntentDto {
    /// Criação do intent (RFC 3339).
    pub created_at: String,
    /// Motivo normalizado da recusa. Nulo fora de `declined`.
    pub decline_code: Option<String>,
    /// Fim da validade do token da página (RFC 3339).
    pub expires_at: String,
    /// Página hospedada a abrir no navegador do sistema. Só na criação.
    pub hosted_url: Option<String>,
    /// Id do intent, o mesmo que volta no `intent_id` da `return_url`.
    pub id: String,
    /// Para que serve o cartão: `saved_card`, `store_purchase` ou `billing_method`.
    pub purpose: PayCardIntentPurpose,
    /// Cartão salvo, compra ou meio de pagamento que nasceu. Nulo até concluir.
    pub result_id: Option<String>,
    /// Estado do intent.
    pub status: PayCardIntentStatus,
}

/// Desfecho de concluir, confirmar ou cancelar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CardIntentOutcomeDto {
    /// Desafio 3-D Secure pendente: concluir no navegador e chamar `confirm`.
    pub card_authentication: Option<CardAuthenticationDto>,
    /// `return_url` com `status` e `intent_id` (nunca o token). Nulo enquanto
    /// não terminou.
    pub redirect_url: Option<String>,
    /// Estado do intent depois da ação.
    pub status: PayCardIntentStatus,
}

/// Condições de uma cobrança de cartão. PCI: o navegador tokeniza o cartão
/// direto no PSP (`card-public-key`) - aqui chega só o token de uso único.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CardPaymentBody {
    /// Token de uso único gerado client-side no PSP (~60s de validade).
    pub card_token: Secret,
    /// Parcelas (1..16). Ausente/0 = 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub installments: Option<i32>,
    /// `auth_and_capture` (default, venda direta) | `auth_only` (pré-autorização).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub operation_type: Option<PayCardOperationType>,
    /// O `provider_code` de `card-public-key` com que o cartão foi tokenizado.
    /// A emissão fica presa a esse adquirente.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub provider_code: Nullable<String>,
    /// Texto na fatura do portador (sanitizado/truncado a 13 na API).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub statement_descriptor: Nullable<String>,
}

impl CardPaymentBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(card_token: impl Into<Secret>) -> Self {
        Self {
            card_token: card_token.into(),
            installments: None,
            operation_type: None,
            provider_code: Nullable::Absent,
            statement_descriptor: Nullable::Absent,
        }
    }

    /// Preenche `installments`.
    #[must_use]
    #[inline]
    pub fn installments(mut self, installments: i32) -> Self {
        self.installments = Some(installments);
        self
    }

    /// Preenche `operation_type`.
    #[must_use]
    #[inline]
    pub fn operation_type(mut self, operation_type: PayCardOperationType) -> Self {
        self.operation_type = Some(operation_type);
        self
    }

    /// Preenche `provider_code`.
    #[must_use]
    #[inline]
    pub fn provider_code(mut self, provider_code: impl Into<Nullable<String>>) -> Self {
        self.provider_code = provider_code.into();
        self
    }

    /// Preenche `statement_descriptor`.
    #[must_use]
    #[inline]
    pub fn statement_descriptor(
        mut self,
        statement_descriptor: impl Into<Nullable<String>>,
    ) -> Self {
        self.statement_descriptor = statement_descriptor.into();
        self
    }
}

/// Ciclo financeiro: PMR, PMP e a diferenca entre eles (08/09).
///
/// Os prazos sao `Option<String>` de proposito: ausencia = "nao houve baixa na
/// janela". Zero significaria "recebe a vista", que e outra coisa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CashCycleDto {
    /// PMP - prazo medio de pagamento, em dias. `null` sem amostra.
    #[serde(default, with = "crate::wire::exact")]
    pub average_payment_days: Option<Decimal>,
    /// PMR - prazo medio de recebimento, em dias. `null` sem amostra.
    #[serde(default, with = "crate::wire::exact")]
    pub average_receipt_days: Option<Decimal>,
    /// PME - prazo medio de estocagem. Sempre `null` hoje (depende do `stock`).
    #[serde(default, with = "crate::wire::exact")]
    pub average_stock_days: Option<Decimal>,
    /// Ciclo financeiro em dias (`PME + PMR − PMP`). `null` sem uma das pontas.
    #[serde(default, with = "crate::wire::exact")]
    pub cash_cycle_days: Option<Decimal>,
    /// Moeda do agregado.
    pub currency: String,
    /// Inicio da janela de baixa (`YYYY-MM-DD`).
    pub from_date: NaiveDate,
    /// Timestamp de geracao (RFC 3339 UTC).
    pub generated_at: DateTime<Utc>,
    /// Σ do valor de AP baixado que entrou na media.
    #[serde(with = "crate::wire::exact")]
    pub payable_settled_amount: Decimal,
    /// Nº de titulos de AP na amostra.
    pub payable_settled_count: i32,
    /// Σ do valor de AR baixado que entrou na media.
    #[serde(with = "crate::wire::exact")]
    pub receivable_settled_amount: Decimal,
    /// Nº de titulos de AR na amostra.
    pub receivable_settled_count: i32,
    /// Fim da janela de baixa, inclusivo (`YYYY-MM-DD`).
    pub to_date: NaiveDate,
}

/// Fluxo de Caixa Previsto (Grupo A).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CashFlowForecastDto {
    /// Moeda do somatório.
    pub currency: String,
    /// Série diária no intervalo.
    pub forecast_by_day: Vec<ForecastDayDto>,
    /// Timestamp de geração (RFC 3339 UTC).
    pub generated_at: DateTime<Utc>,
}

/// Fluxo de Caixa Realizado (Grupo A, janela ≤ 31 dias).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CashFlowRealizedDto {
    /// Moeda do somatório.
    pub currency: String,
    /// Série diária no intervalo (até 31 dias).
    pub entries_by_day: Vec<RealizedDayDto>,
    /// Timestamp de geração (RFC 3339 UTC).
    pub generated_at: DateTime<Utc>,
}

/// Lista paginada de categorias (envelope keyset).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CategoriesListDto {
    /// Categorias da página atual.
    pub items: Vec<CategoryDto>,
    /// Cursor opaco da próxima página (`next_page_token`). Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for CategoriesListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for CategoriesListDto {
    type Item = CategoryDto;
    fn into_items(self) -> Vec<CategoryDto> {
        self.items
    }
}

/// Categoria de lançamento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CategoryDto {
    /// Alvo: `payable` | `receivable` | `both`.
    pub applies_to: PayCategoryTarget,
    /// Conta contábil mapeada (1:1).
    pub chart_of_account_id: String,
    /// Criação (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Snowflake.
    pub id: String,
    /// Título amigável (ex.: `"Fornecedores"`).
    pub name: String,
    /// Organização dona (vazio = escopo tenant).
    pub organization_id: String,
    /// Última atualização (`null` = nunca).
    pub updated_at: Option<DateTime<Utc>>,
}

/// Categoria sugerida pelo histórico da pessoa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CategorySuggestionDto {
    /// Categoria.
    pub category_id: String,
    /// Nome da categoria.
    pub category_name: String,
    /// `high`, `medium` ou `low`.
    pub confidence: PaySuggestionConfidence,
    /// Centro de custo, quando se repete em pelo menos metade dos usos.
    pub cost_center_id: Option<String>,
    /// Títulos lidos no histórico (até 100).
    pub history: i32,
    /// Uso mais recente, `YYYY-MM-DD`.
    pub last_used_on: NaiveDate,
    /// Títulos do histórico nesta categoria.
    pub uses: i32,
}

/// Categorias sugeridas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CategorySuggestionsDto {
    /// Até 3, a melhor primeiro. Vazia quando a pessoa não tem histórico.
    pub items: Vec<CategorySuggestionDto>,
}

/// Corpo de `PATCH /v1/pay/recurrence/subscriptions/{id}/plan`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChangeSubscriptionPlanBody {
    /// Método no plano de destino.
    ///
    /// Ausente mantém o atual se o destino o oferece, ou vale o único do
    /// destino; destino de vários métodos sem o atual exige a escolha (`412`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub method: Nullable<PayAcquiringMethod>,
    /// Organização dona (vazio = escopo tenant).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// Plano de destino: mesmo tenant, `active` e **mesma moeda** do atual.
    pub plan_id: String,
    /// Cartão salvo a cobrar quando o plano de destino é de cartão.
    ///
    /// Ausente mantém o cartão que a assinatura já tem; num plano que não é de
    /// cartão, informá-lo é recusado.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub saved_card_id: Nullable<String>,
}

impl ChangeSubscriptionPlanBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(plan_id: impl Into<String>) -> Self {
        Self {
            plan_id: plan_id.into(),
            method: Nullable::Absent,
            organization_id: Nullable::Absent,
            saved_card_id: Nullable::Absent,
        }
    }

    /// Preenche `method`.
    #[must_use]
    #[inline]
    pub fn method(mut self, method: impl Into<Nullable<PayAcquiringMethod>>) -> Self {
        self.method = method.into();
        self
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }

    /// Preenche `saved_card_id`.
    #[must_use]
    #[inline]
    pub fn saved_card_id(mut self, saved_card_id: impl Into<Nullable<String>>) -> Self {
        self.saved_card_id = saved_card_id.into();
        self
    }
}

/// Contas de classificação de encargo na baixa (C12b). Os quatro campos são
/// obrigatórios; `""` limpa a conta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChargeAccountsBody {
    /// Conta de descontos OBTIDOS (redutora de custo).
    pub ap_discount_chart_account_id: String,
    /// Conta de juros PAGOS (despesa financeira).
    pub ap_interest_chart_account_id: String,
    /// Conta de descontos CONCEDIDOS (redutora de receita).
    pub ar_discount_chart_account_id: String,
    /// Conta de juros RECEBIDOS (receita financeira). Snowflake decimal.
    pub ar_interest_chart_account_id: String,
}

impl ChargeAccountsBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        ap_discount_chart_account_id: impl Into<String>,
        ap_interest_chart_account_id: impl Into<String>,
        ar_discount_chart_account_id: impl Into<String>,
        ar_interest_chart_account_id: impl Into<String>,
    ) -> Self {
        Self {
            ap_discount_chart_account_id: ap_discount_chart_account_id.into(),
            ap_interest_chart_account_id: ap_interest_chart_account_id.into(),
            ar_discount_chart_account_id: ar_discount_chart_account_id.into(),
            ar_interest_chart_account_id: ar_interest_chart_account_id.into(),
        }
    }
}

/// Detalhes 1:1 de uma cobrança de cartão (campos vazios = ausente).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChargeCardDetailsDto {
    /// Identificador da transação no adquirente, o número citado numa contestação.
    pub acquirer_tid: String,
    /// Código de autorização devolvido pelo emissor.
    pub authorization_code: String,
    /// Valor autorizado, string decimal; vazio sem pré-autorização.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub authorized_amount: Option<Decimal>,
    /// Quando o emissor autorizou (RFC3339; `null` = ainda não autorizou).
    pub authorized_at: Option<DateTime<Utc>>,
    /// Quando a transação foi cancelada ou estornada (RFC3339; `null` = não cancelada).
    pub canceled_at: Option<DateTime<Utc>>,
    /// Valor efetivamente capturado, string decimal.
    ///
    /// Menor que o autorizado numa captura parcial: o restante deixa de estar reservado
    /// no limite do portador.
    #[serde(with = "crate::wire::exact")]
    pub captured_amount: Decimal,
    /// Quando a captura ocorreu (RFC3339; `null` = não capturada).
    pub captured_at: Option<DateTime<Utc>>,
    /// Bandeira do cartão.
    pub card_brand: String,
    /// Nome impresso no cartão.
    pub card_holder_name: String,
    /// Quatro últimos dígitos do cartão.
    ///
    /// É o que a tela mostra para o lojista reconhecer a transação; o número completo
    /// nunca passa pelo Ferrazio, porque a tokenização acontece no navegador direto no
    /// adquirente.
    pub card_last_four: String,
    /// Número de parcelas contratado pelo portador.
    pub installments: i32,
    /// `auth_and_capture` (venda direta) ou `auth_only` (pré-autorização).
    pub operation_type: PayCardOperationType,
    /// Valor estornado, string decimal.
    #[serde(with = "crate::wire::exact")]
    pub refunded_amount: Decimal,
    /// Texto que aparece na fatura do portador.
    pub statement_descriptor: String,
}

/// Ponta cripto de uma cobrança. Decimais em texto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChargeCryptoDetailsDto {
    /// Endereço exclusivo desta cobrança. É ele, e nunca a carteira de origem,
    /// que identifica o pagamento: pague sempre para este endereço.
    pub address: String,
    /// Ativo: `XMR`, `BTC`, `LTC` ou `DOGE`.
    pub asset: String,
    /// Menor número de confirmações entre as entradas vistas.
    pub confirmations: i32,
    /// Já creditado na carteira do lojista, string decimal. É o valor
    /// confirmado que chegou, não o travado.
    #[serde(with = "crate::wire::exact")]
    pub credited_amount: Decimal,
    /// Valor travado no ativo, string decimal.
    #[serde(with = "crate::wire::exact")]
    pub crypto_amount: Decimal,
    /// Fim da cotação travada (RFC3339). Depois dele, gere outra cobrança.
    pub expires_at: DateTime<Utc>,
    /// Pedido original em moeda fiduciária, string decimal.
    #[serde(with = "crate::wire::exact")]
    pub fiat_amount: Decimal,
    /// Moeda do pedido, ISO 4217 (ex.: `BRL`).
    pub fiat_currency: String,
    /// Fim da carência (RFC3339): pagamento atrasado ainda vale até aqui.
    pub grace_until: DateTime<Utc>,
    /// Link que as carteiras entendem, pronto para virar QR code (ex.:
    /// `monero:<endereço>?tx_amount=0.01`).
    pub payment_uri: String,
    /// Progresso visto na rede: `awaiting` (nada chegou), `detected` (chegou,
    /// faltam confirmações), `partial` (chegou menos; o resto vai para o MESMO
    /// endereço), `paid`, `expired` (passou do prazo, ainda vigiada até
    /// `grace_until`) ou `closed`.
    pub progress: PayCryptoProgress,
    /// Preço de 1 unidade do ativo em `fiat_currency` na emissão, string decimal.
    #[serde(with = "crate::wire::exact")]
    pub quote: Decimal,
    /// Soma vista na rede, confirmada ou não, string decimal.
    #[serde(with = "crate::wire::exact")]
    pub received_amount: Decimal,
    /// Quanto ainda falta chegar (nunca negativo), string decimal.
    #[serde(with = "crate::wire::exact")]
    pub remaining_amount: Decimal,
    /// Confirmações que a rede exige para liberar (BTC 1, LTC 3, DOGE 6, XMR 10).
    pub required_confirmations: i32,
    /// Hashes das transações vistas na rede.
    pub txids: Vec<String>,
}

/// Cobrança (resposta). Campos vazios = ausente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChargeDto {
    /// Título a receber que esta cobrança baixa quando paga.
    pub accounts_receivable_id: String,
    /// Valor da cobrança, string decimal. Em `crypto` é o valor travado no
    /// ativo; o pedido em moeda fiduciária está em `crypto.fiat_amount`.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Carteira creditada quando a cobrança for paga.
    pub beneficiary_wallet_id: String,
    /// Linha digitável do boleto. Só em `boleto`.
    pub boleto_barcode: String,
    /// Endereço do boleto para impressão. Só em `boleto`.
    pub boleto_url: String,
    /// Detalhes de cartão - presente só quando `method = card`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card: Option<ChargeCardDetailsDto>,
    /// Por que a cobrança fechou sem pagamento, em código estável e nunca o
    /// texto do adquirente. Só em `failed`, `expired` e
    /// `canceled`, e só na consulta por id; `null` na cobrança viva ou paga,
    /// na fechada antes do registro do motivo e nas outras respostas.
    pub closure_reason: Option<PayChargeClosureReason>,
    /// Quando a cobrança foi emitida (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Ponta cripto: presente só quando `method = crypto`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crypto: Option<ChargeCryptoDetailsDto>,
    /// Moeda da cobrança: ISO 4217, ou o código do ativo em `crypto` (`XMR`,
    /// `BTC`, `LTC`, `DOGE`).
    pub currency: String,
    /// Vencimento do boleto (`YYYY-MM-DD`; `null` = sem vencimento).
    pub due_date: Option<NaiveDate>,
    /// Identificador ponta a ponta do Pix pago, atribuído pelo Banco Central.
    pub end_to_end_id: String,
    /// Até quando o instrumento aceita pagamento, como o adquirente declarou na
    /// emissão (RFC3339; `null` = não declarado). Não é o `due_date`: o
    /// vencimento é a data do documento e sobrevive ao pagamento em atraso; a
    /// validade é o instante em que o adquirente para de aceitar o Pix ou o
    /// boleto.
    pub expires_at: Option<DateTime<Utc>>,
    /// Identificador do cliente final no sistema do chamador (vazio = ausente).
    pub external_client_id: String,
    /// Identificador da cobrança no adquirente. É por ele que a conciliação encontra a
    /// cobrança do lado de lá.
    pub external_id: String,
    /// Referência do chamador informada na emissão, usada para idempotência.
    pub external_ref: String,
    /// Identificador da cobrança no Ferrazio.
    pub id: String,
    /// Forma de pagamento: `pix`, `boleto`, `card` ou `crypto`.
    pub method: PayAcquiringMethod,
    /// Anotação livre do chamador (vazio = ausente).
    pub observation: String,
    /// Organização dona da cobrança. Vazio quando ela nasceu no escopo do tenant.
    pub organization_id: String,
    /// CPF/CNPJ do pagador, só dígitos (vazio = não informado).
    pub payer_document: String,
    /// Nome do pagador informado na emissão (vazio = não informado). É metadado
    /// da cobrança: o pagador não é cliente cadastrado do Ferrazio.
    pub payer_name: String,
    /// Adquirente que emitiu, escolhido pelo roteamento. O cliente não o escolhe na
    /// emissão: ele sai da capacidade do provedor, da moeda, do método e da preferência
    /// da organização.
    pub provider_id: String,
    /// Código Pix copia e cola. Só em `pix`.
    pub qr_code: String,
    /// Se e como o adquirente desta cobrança estorna o método dela:
    /// `unsupported` | `full_only` | `full_or_partial`, declarado
    /// pelo adapter, a mesma resposta que o estorno confere antes de agir.
    /// Parcial só no cartão: outro método sai no máximo
    /// `full_only`.
    ///
    /// Diz o que o adquirente aceita, não se esta cobrança, no estado de hoje,
    /// pode ser estornada (isso é o `status`). Vem só na consulta por id;
    /// `null` nas outras respostas ou quando o provedor não tem adapter.
    pub refund_capability: Option<PayRefundCapability>,
    /// Perfil de split fixado na emissão.
    pub split_profile_id: String,
    /// Versão exata do perfil usada. É ela, e não a versão ativa de hoje, que explica
    /// como o dinheiro foi dividido: a liquidação reproduz esta versão, e mudar a regra
    /// depois não reescreve o passado.
    pub split_profile_version: i32,
    /// Situação da cobrança no ciclo de vida: `created`, `pending`, `authorized`,
    /// `paid`, `failed`, `expired`, `canceled`, `refunded` ou `chargedback`.
    pub status: PayChargeStatus,
    /// Perfil de split que dividiu o TÍTULO desta cobrança. Quando
    /// a divisão vem das partes do título, a cobrança nasce sem
    /// `split_profile_id`; este campo diz que houve split e qual perfil. Só na
    /// consulta por id e só quando `split_profile_id` está vazio; `null` sem
    /// título, com título sem parte de perfil ou nas outras respostas.
    pub title_split_profile_id: Option<String>,
    /// Versão do perfil que dividiu o título (par de `title_split_profile_id`).
    pub title_split_profile_version: Option<i32>,
    /// Última alteração da cobrança (RFC3339; `null` = nunca alterada).
    pub updated_at: Option<DateTime<Utc>>,
}

/// Instrução de cobrança.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChargeInstructionDto {
    /// Texto de instrução exibido na cobrança.
    pub instructions: String,
    /// Forma de cobrança: `pix` | `boleto` | `bank_transfer` | `card` | `other`.
    pub method: PayChargeInstructionMethod,
}

/// Lista paginada de Instruções de cobrança (envelope keyset - ).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChargeInstructionsListDto {
    /// Instruções de cobrança (uma por forma de pagamento).
    pub items: Vec<ChargeInstructionDto>,
    /// Cursor opaco da próxima página (`next_page_token`); vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for ChargeInstructionsListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for ChargeInstructionsListDto {
    type Item = ChargeInstructionDto;
    fn into_items(self) -> Vec<ChargeInstructionDto> {
        self.items
    }
}

/// Uma cobrança na listagem por adquirente. Só o que é do cliente: a taxa é o
/// total descontado do lojista, sem o custo do adquirente nem a margem.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChargeOverviewDto {
    /// Valor emitido (decimal string).
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// RFC3339.
    pub created_at: DateTime<Utc>,
    /// Moeda ISO-4217 (ou o ativo, na cripto).
    pub currency: String,
    /// Taxa total descontada do lojista (decimal string).
    #[serde(with = "crate::wire::exact")]
    pub fee_total: Decimal,
    /// Snowflake decimal.
    pub id: String,
    /// Parcelas (1 fora do cartão).
    pub installments: i32,
    /// `pix` | `boleto` | `card` | `crypto`.
    pub method: PayAcquiringMethod,
    /// `single` | `installments`.
    pub modality: PayChargeModality,
    /// Líquido do lojista (decimal string).
    #[serde(with = "crate::wire::exact")]
    pub net_total: Decimal,
    /// Próxima liberação prevista, `YYYY-MM-DD` (ausente = nada esperando).
    pub next_release_on: Option<NaiveDate>,
    /// Organização (ausente = do tenant).
    pub organization_id: Option<String>,
    /// RFC3339 (ausente = não paga).
    pub paid_at: Option<DateTime<Utc>>,
    /// Adquirente que processou (Snowflake decimal).
    pub provider_id: String,
    /// Nome do adquirente.
    pub provider_name: String,
    /// Líquido já liberado na carteira (decimal string).
    #[serde(with = "crate::wire::exact")]
    pub released_net: Decimal,
    /// Estado da cobrança.
    pub status: PayChargeStatus,
    /// Líquido que ainda espera o repasse (decimal string).
    #[serde(with = "crate::wire::exact")]
    pub waiting_net: Decimal,
}

/// Página da listagem por adquirente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChargeOverviewPageDto {
    /// Itens, da cobrança mais nova para a mais antiga.
    pub items: Vec<ChargeOverviewDto>,
    /// Cursor da próxima página (vazio = acabou).
    pub next_page_token: String,
}

impl crate::Page for ChargeOverviewPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for ChargeOverviewPageDto {
    type Item = ChargeOverviewDto;
    fn into_items(self) -> Vec<ChargeOverviewDto> {
        self.items
    }
}

/// Endereço do pagador - obrigatório para **boleto registrado** (a API
/// rejeita `422` se o método exigir e faltar).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChargePayerAddressBody {
    /// Cidade.
    pub city: String,
    /// Complemento.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub complement: Option<String>,
    /// País ISO 3166-1 alpha-2 (vazio = BR).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// Bairro.
    pub neighborhood: String,
    /// Número.
    pub number: String,
    /// UF (2 letras).
    pub state: String,
    /// Logradouro.
    pub street: String,
    /// CEP (só dígitos).
    pub zip_code: String,
}

impl ChargePayerAddressBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(required: ChargePayerAddressBodyRequired) -> Self {
        Self {
            city: required.city,
            neighborhood: required.neighborhood,
            number: required.number,
            state: required.state,
            street: required.street,
            zip_code: required.zip_code,
            complement: None,
            country: None,
        }
    }

    /// Preenche `complement`.
    #[must_use]
    #[inline]
    pub fn complement(mut self, complement: impl Into<String>) -> Self {
        self.complement = Some(complement.into());
        self
    }

    /// Preenche `country`.
    #[must_use]
    #[inline]
    pub fn country(mut self, country: impl Into<String>) -> Self {
        self.country = Some(country.into());
        self
    }
}

/// Campos obrigatórios de [`ChargePayerAddressBody`].
#[derive(Debug, Clone, PartialEq)]
pub struct ChargePayerAddressBodyRequired {
    /// Cidade.
    pub city: String,
    /// Bairro.
    pub neighborhood: String,
    /// Número.
    pub number: String,
    /// UF (2 letras).
    pub state: String,
    /// Logradouro.
    pub street: String,
    /// CEP (só dígitos).
    pub zip_code: String,
}

/// Pagador de uma cobrança (metadado; não é cliente do Ferrazio).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChargePayerBody {
    /// Endereço (boleto registrado).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub address: Nullable<ChargePayerAddressBody>,
    /// Documento (CPF/CNPJ, só dígitos).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document: Option<String>,
    /// Email.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Nome.
    pub name: String,
    /// Telefone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
}

impl ChargePayerBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            address: Nullable::Absent,
            document: None,
            email: None,
            phone: None,
        }
    }

    /// Preenche `address`.
    #[must_use]
    #[inline]
    pub fn address(mut self, address: impl Into<Nullable<ChargePayerAddressBody>>) -> Self {
        self.address = address.into();
        self
    }

    /// Preenche `document`.
    #[must_use]
    #[inline]
    pub fn document(mut self, document: impl Into<String>) -> Self {
        self.document = Some(document.into());
        self
    }

    /// Preenche `email`.
    #[must_use]
    #[inline]
    pub fn email(mut self, email: impl Into<String>) -> Self {
        self.email = Some(email.into());
        self
    }

    /// Preenche `phone`.
    #[must_use]
    #[inline]
    pub fn phone(mut self, phone: impl Into<String>) -> Self {
        self.phone = Some(phone.into());
        self
    }
}

/// Recebível de cartão: parcela do cronograma "a liquidar".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChargeReceivableDto {
    /// Quando a antecipação foi contratada (RFC3339). `null` = parcela não
    /// antecipada, seguindo o prazo do adquirente.
    pub anticipated_at: Option<DateTime<Utc>>,
    /// Tarifa que o parceiro financeiro cobrou pela antecipação. Vazio quando a
    /// parcela não foi antecipada.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub anticipation_fee: Option<Decimal>,
    /// Quem arca com a tarifa: `merchant` | `platform`. Vazio quando a parcela
    /// não foi antecipada.
    pub anticipation_fee_payer: String,
    /// Cobrança de cartão a que esta parcela pertence.
    pub charge_id: String,
    /// Quando a parcela foi criada (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Data prevista de liberação (`YYYY-MM-DD`).
    pub expected_at: NaiveDate,
    /// Tarifa retida nesta parcela.
    #[serde(with = "crate::wire::exact")]
    pub fee_amount: Decimal,
    /// Valor bruto da parcela, antes das tarifas.
    #[serde(with = "crate::wire::exact")]
    pub gross_amount: Decimal,
    /// Identificador da parcela do recebível.
    pub id: String,
    /// Número desta parcela no cronograma, começando em 1.
    pub installment: i32,
    /// Valor líquido que será liberado: bruto menos tarifa. É este que chega à carteira
    /// do lojista na liberação.
    #[serde(with = "crate::wire::exact")]
    pub net_amount: Decimal,
    /// Prazo do **adquirente** (`YYYY-MM-DD`), fixado na captura e nunca
    /// reescrito. Antecipar move `expected_at`, não este: é a diferença entre
    /// os dois que mostra quantos dias foram comprados.
    pub original_expected_at: NaiveDate,
    /// `waiting_funds` | `released` | `refunded` | `chargedback`.
    pub status: PayChargeReceivableStatus,
    /// Total de parcelas do cronograma.
    pub total_installments: i32,
    /// Última alteração da parcela (RFC3339; `null` = nunca alterada).
    pub updated_at: Option<DateTime<Utc>>,
}

/// Página de recebíveis de uma cobrança.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChargeReceivablesPageDto {
    /// As parcelas do cronograma nesta página.
    pub items: Vec<ChargeReceivableDto>,
    /// Cursor da próxima página (vazio = fim).
    pub next_page_token: String,
}

impl crate::Page for ChargeReceivablesPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for ChargeReceivablesPageDto {
    type Item = ChargeReceivableDto;
    fn into_items(self) -> Vec<ChargeReceivableDto> {
        self.items
    }
}

/// Corpo de `POST.../periods/{period}/charge`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct ChargeSubscriptionCycleBody {
    /// Organização dona (vazio = escopo tenant).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
}

impl ChargeSubscriptionCycleBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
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

/// Resultado de `POST.../periods/{period}/charge`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChargeSubscriptionCycleDto {
    /// `charged`, `declined_again` ou `skipped`.
    pub outcome: PayCycleChargeOutcome,
}

/// Condições de cobrança nomeadas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChargeTermsTemplateDto {
    /// Criação (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Taxa de multa (decimal string). Vazio = sem multa.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub fine_rate: Option<Decimal>,
    /// Como a multa é interpretada: `percent_once` | `fixed_once`. Vazio quando
    /// não há multa.
    pub fine_type: PayTermsFineType,
    /// Dias de carência antes de qualquer encargo.
    pub grace_days: i32,
    /// Identificador (Snowflake decimal).
    pub id: String,
    /// Texto impresso na cobrança.
    pub instructions: String,
    /// Taxa de juros de mora (decimal string). Vazio = sem juros.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub interest_rate: Option<Decimal>,
    /// Como a taxa de juros é interpretada: `percent_daily` | `percent_monthly`
    /// | `fixed_daily`. Vazio quando não há juros.
    pub interest_type: PayTermsInterestType,
    /// Template desativado não é oferecido em novas emissões.
    pub is_active: bool,
    /// Aplicado quando o emissor não escolhe um template explicitamente.
    pub is_default: bool,
    /// Nome exibido na emissão.
    pub name: String,
    /// Organização dona. Vazio = vale para o tenant inteiro.
    pub organization_id: String,
    /// Última atualização (RFC3339); `null` = nunca.
    pub updated_at: Option<DateTime<Utc>>,
}

/// Lista paginada de Condições de cobrança (envelope keyset - ).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChargeTermsTemplatesListDto {
    /// Condições do escopo (organização + tenant), ativas primeiro.
    pub items: Vec<ChargeTermsTemplateDto>,
    /// Cursor opaco da próxima página; vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for ChargeTermsTemplatesListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for ChargeTermsTemplatesListDto {
    type Item = ChargeTermsTemplateDto;
    fn into_items(self) -> Vec<ChargeTermsTemplateDto> {
        self.items
    }
}

/// Conta contábil (Plano de Contas).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChartAccountDto {
    /// Código hierárquico (`1.2.01`).
    pub code: String,
    /// Criação (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Snowflake.
    pub id: String,
    /// Aceita lançamento (analítica).
    pub is_analytic: bool,
    /// Nome.
    pub name: String,
    /// Natureza (`asset`, `liability`, `equity`, `revenue`, `expense`, `result`).
    pub nature: PayChartNature,
    /// Organização dona (vazio = escopo tenant).
    pub organization_id: String,
    /// Conta pai (vazio = raiz da árvore).
    pub parent_id: String,
    /// Última atualização (RFC3339; `null` = nunca atualizada).
    pub updated_at: Option<DateTime<Utc>>,
}

/// Árvore plana ordenada por `code` asc.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChartAccountTreeDto {
    /// Contas (cliente reconstrói hierarquia via `parent_id`).
    pub accounts: Vec<ChartAccountDto>,
}

/// Lista paginada de contas contábeis (envelope keyset).
///
/// Espelha `PayablesListDto`: `items` + `next_page_token` opaco. `next_page_token`
/// vazio sinaliza última página.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChartAccountsListDto {
    /// Contas da página atual.
    pub items: Vec<ChartAccountDto>,
    /// Cursor opaco da próxima página (vazio = última página).
    pub next_page_token: String,
}

impl crate::Page for ChartAccountsListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for ChartAccountsListDto {
    type Item = ChartAccountDto;
    fn into_items(self) -> Vec<ChartAccountDto> {
        self.items
    }
}

/// Corpo de fechamento de período fiscal por intervalo de datas (flexível). `organization_id` opcional refina o escopo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CloseFiscalPeriodRangeBody {
    /// Término do intervalo (`YYYY-MM-DD`, inclusive).
    pub end_date: NaiveDate,
    /// Rótulo do período (ex.: `"Quinzena 02-25/05"`).
    pub name: String,
    /// Organização dona (Snowflake decimal). Ausente = organização ativa da
    /// requisição (`X-Organization-Id`). Não existe período da empresa toda:
    /// sem organização ativa o `pay` recusa.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// Início do intervalo (`YYYY-MM-DD`, inclusive).
    pub start_date: NaiveDate,
}

impl CloseFiscalPeriodRangeBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(end_date: NaiveDate, name: impl Into<String>, start_date: NaiveDate) -> Self {
        Self {
            end_date,
            name: name.into(),
            start_date,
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

/// O pedido de saída, como a página do portal o manda.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ClosePortalSessionBody {
    /// O token da própria sessão. É o portão: não há sessão de operador aqui.
    pub session_token: Secret,
}

impl ClosePortalSessionBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(session_token: impl Into<Secret>) -> Self {
        Self {
            session_token: session_token.into(),
        }
    }
}

/// O desfecho da saída.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ClosedPortalSessionDto {
    /// `false` quando não havia sessão viva naquele token.
    pub closed: bool,
}

/// CNAE.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CnaeDto {
    /// Código do CNAE.
    pub code: String,
    /// Descrição da atividade.
    pub description: String,
}

/// Dados cadastrais de um CNPJ.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CnpjInfoDto {
    /// CNPJ consultado (somente dígitos).
    pub cnpj: String,
    /// Aviso: algum CNAE é de restaurante (561x) - não deveria emitir nota de serviço.
    pub has_restaurant_cnae: bool,
    /// Razão social.
    pub legal_name: String,
    /// Natureza jurídica.
    pub legal_nature: String,
    /// Enquadrado como MEI.
    pub mei: bool,
    /// CNAE principal (ausente = `null`).
    pub primary_cnae: Option<CnaeDto>,
    /// Situação cadastral.
    pub registration_status: String,
    /// CNAEs secundários.
    pub secondary_cnaes: Vec<CnaeDto>,
    /// Optante pelo Simples Nacional.
    pub simples_optant: bool,
    /// Porte.
    pub size: String,
    /// Nome fantasia.
    pub trade_name: String,
}

/// Lista de comentários (com paginação).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CommentsListDto {
    /// Comentários (mais recentes primeiro).
    pub items: Vec<TitleCommentDto>,
    /// Cursor opaco da próxima página (vazio = última página).
    pub next_page_token: String,
}

impl crate::Page for CommentsListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for CommentsListDto {
    type Item = TitleCommentDto;
    fn into_items(self) -> Vec<TitleCommentDto> {
        self.items
    }
}

/// Corpo de `POST /v1/pay/public/card-intents/{token}/complete`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CompleteCardIntentBody {
    /// Provedor que emitiu o token (o da `card-key`).
    pub card_provider_code: String,
    /// Token de uso único do adquirente (nunca o número do cartão).
    pub card_token: Secret,
    /// Pagador (exigido pelo cofre e pela compra; o serviço recusa se faltar).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub payer: Nullable<ChargePayerBody>,
}

impl CompleteCardIntentBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(card_provider_code: impl Into<String>, card_token: impl Into<Secret>) -> Self {
        Self {
            card_provider_code: card_provider_code.into(),
            card_token: card_token.into(),
            payer: Nullable::Absent,
        }
    }

    /// Preenche `payer`.
    #[must_use]
    #[inline]
    pub fn payer(mut self, payer: impl Into<Nullable<ChargePayerBody>>) -> Self {
        self.payer = payer.into();
        self
    }
}

/// A confirmação da entrada, com o código que chegou ao e-mail do cadastro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ConfirmPortalAccessBody {
    /// O código de seis dígitos.
    pub code: String,
    /// O mesmo e-mail do pedido: é ele que aponta para a pessoa.
    pub email: String,
    /// A mesma chave pública do pedido.
    pub public_key: String,
}

impl ConfirmPortalAccessBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        code: impl Into<String>,
        email: impl Into<String>,
        public_key: impl Into<String>,
    ) -> Self {
        Self {
            code: code.into(),
            email: email.into(),
            public_key: public_key.into(),
        }
    }
}

/// A confirmação da troca, com o código que chegou ao canal antigo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ConfirmPortalContactBody {
    /// O mesmo canal do pedido: `email` ou `phone`.
    pub channel: PortalContactChannel,
    /// O código de seis dígitos.
    pub code: String,
    /// O mesmo valor novo do pedido: outro valor não acha desafio nenhum.
    pub new_value: String,
}

impl ConfirmPortalContactBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        channel: PortalContactChannel,
        code: impl Into<String>,
        new_value: impl Into<String>,
    ) -> Self {
        Self {
            channel,
            code: code.into(),
            new_value: new_value.into(),
        }
    }
}

/// Novo contrato sobre uma assinatura.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ContractCreateBody {
    /// Assinatura (uma por contrato).
    pub subscription_id: String,
    /// Termos.
    pub terms: ContractTermsDto,
}

impl ContractCreateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(subscription_id: impl Into<String>, terms: ContractTermsDto) -> Self {
        Self {
            subscription_id: subscription_id.into(),
            terms,
        }
    }
}

/// Contrato com itens e eventos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ContractDetailDto {
    /// Contrato.
    pub contract: ContractDto,
    /// Fim do termo corrente hoje (YYYY-MM-DD).
    pub current_ends_on: Option<NaiveDate>,
    /// Eventos, do mais novo para o mais antigo (os 50 últimos).
    pub events: Vec<ContractEventDto>,
    /// Itens.
    pub items: Vec<ContractItemDto>,
    /// Aniversário de reajuste já chegou.
    pub readjust_due: bool,
}

/// Contrato.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ContractDto {
    /// Criação (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Quem criou.
    pub created_by_member_id: Option<String>,
    /// Moeda (a do plano).
    pub currency: String,
    /// Id.
    pub id: String,
    /// Próximo aniversário de reajuste (YYYY-MM-DD).
    pub next_readjust_on: Option<NaiveDate>,
    /// Organização.
    pub organization_id: Option<String>,
    /// Por que o reajuste do aniversário está pendente.
    pub readjust_pending: Option<String>,
    /// Assinatura.
    pub subscription_id: String,
    /// Termos.
    pub terms: ContractTermsDto,
    /// Última alteração (RFC 3339).
    pub updated_at: DateTime<Utc>,
}

/// Evento do contrato.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ContractEventDto {
    /// Quando (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Detalhe.
    pub detail: Option<String>,
    /// Data em que vale (YYYY-MM-DD).
    pub effective_on: Option<NaiveDate>,
    /// Fator aplicado.
    #[serde(default, with = "crate::wire::exact")]
    pub factor: Option<Decimal>,
    /// Id.
    pub id: String,
    /// `created`, `amended`, `readjusted`, `readjust_pending`, `renewed`,
    /// `non_renewal`, `ended` ou `measurement_approved`.
    pub kind: PayContractEventKind,
    /// Quem fez (ausente = a emissão do ciclo).
    pub member_id: Option<String>,
    /// Valor depois.
    #[serde(default, with = "crate::wire::exact")]
    pub new_amount: Option<Decimal>,
    /// Valor antes.
    #[serde(default, with = "crate::wire::exact")]
    pub old_amount: Option<Decimal>,
}

/// Item novo do contrato.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ContractItemCreateBody {
    /// Descrição (até 200 caracteres).
    pub description: String,
    /// Unidade (até 20 caracteres).
    pub unit: String,
    /// Preço unitário (decimal, até 4 casas).
    #[serde(with = "crate::wire::exact")]
    pub unit_price: Decimal,
}

impl ContractItemCreateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        description: impl Into<String>,
        unit: impl Into<String>,
        unit_price: Decimal,
    ) -> Self {
        Self {
            description: description.into(),
            unit: unit.into(),
            unit_price,
        }
    }
}

/// Item do contrato.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ContractItemDto {
    /// Ativo.
    pub active: bool,
    /// Descrição.
    pub description: String,
    /// Id.
    pub id: String,
    /// Unidade.
    pub unit: String,
    /// Preço unitário.
    #[serde(with = "crate::wire::exact")]
    pub unit_price: Decimal,
}

/// Item alterado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ContractItemUpdateBody {
    /// Inativo some do boletim novo e fica nos antigos.
    pub active: bool,
    /// Descrição.
    pub description: String,
    /// Unidade.
    pub unit: String,
    /// Preço unitário.
    #[serde(with = "crate::wire::exact")]
    pub unit_price: Decimal,
}

impl ContractItemUpdateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        active: bool,
        description: impl Into<String>,
        unit: impl Into<String>,
        unit_price: Decimal,
    ) -> Self {
        Self {
            active,
            description: description.into(),
            unit: unit.into(),
            unit_price,
        }
    }
}

/// Página de contratos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ContractPageDto {
    /// Contratos.
    pub items: Vec<ContractDto>,
    /// Cursor da próxima página (vazio = fim).
    pub next_page_token: String,
}

impl crate::Page for ContractPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for ContractPageDto {
    type Item = ContractDto;
    fn into_items(self) -> Vec<ContractDto> {
        self.items
    }
}

/// Reajuste a aplicar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ContractReadjustApplyBody {
    /// Aniversário que a prévia mostrou (YYYY-MM-DD). Com mais de um
    /// aniversário vencido, a repetição do mesmo pedido encontra o seguinte
    /// guardado e volta `409` `contract_readjust_stale`, em vez de aplicar
    /// dois índices de uma vez.
    pub anniversary: NaiveDate,
}

impl ContractReadjustApplyBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(anniversary: NaiveDate) -> Self {
        Self { anniversary }
    }
}

/// Prévia do reajuste do aniversário.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ContractReadjustPreviewDto {
    /// Aniversário (YYYY-MM-DD).
    pub anniversary: Option<NaiveDate>,
    /// Fator aplicado (6 casas).
    #[serde(default, with = "crate::wire::exact")]
    pub factor: Option<Decimal>,
    /// Meses sem taxa na tabela.
    pub missing_months: Vec<String>,
    /// Valor depois.
    #[serde(default, with = "crate::wire::exact")]
    pub new_amount: Option<Decimal>,
    /// Aniversário seguinte (YYYY-MM-DD).
    pub next_anniversary: Option<NaiveDate>,
    /// Valor antes.
    #[serde(default, with = "crate::wire::exact")]
    pub old_amount: Option<Decimal>,
    /// Fator antes do piso de 1.
    #[serde(default, with = "crate::wire::exact")]
    pub raw_factor: Option<Decimal>,
    /// `ready`, `missing` ou `not_applicable`.
    pub status: PayContractReadjustPreviewStatus,
    /// Meses da janela do índice.
    pub window: Vec<String>,
}

/// Resultado do reajuste.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ContractReadjustResultDto {
    /// Aniversário (YYYY-MM-DD).
    pub anniversary: Option<NaiveDate>,
    /// Contrato depois.
    pub contract: ContractDetailDto,
    /// Fator aplicado.
    #[serde(default, with = "crate::wire::exact")]
    pub factor: Option<Decimal>,
    /// Meses sem taxa (com `pending`).
    pub missing_months: Vec<String>,
    /// Valor depois.
    #[serde(default, with = "crate::wire::exact")]
    pub new_amount: Option<Decimal>,
    /// Valor antes.
    #[serde(default, with = "crate::wire::exact")]
    pub old_amount: Option<Decimal>,
    /// `applied`, `pending` ou `not_applicable`.
    pub status: PayContractReadjustResultStatus,
}

/// Termos do contrato.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ContractTermsDto {
    /// Aceita índice acumulado negativo (sem isto o fator para em 1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_decrease: Option<bool>,
    /// Valor por ciclo (decimal, 2 casas); ausente em plano apurado.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub amount: Nullable<Decimal>,
    /// Fim do primeiro termo (YYYY-MM-DD; ausente = prazo indeterminado).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub ends_on: Nullable<NaiveDate>,
    /// Defasagem do índice em meses (0 a 12).
    pub index_lag_months: i32,
    /// Observação (até 2000 caracteres).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub notes: Nullable<String>,
    /// Dias de aviso prévio para não renovar (0 a 365).
    pub notice_days: i32,
    /// Número do contrato (até 40 caracteres, único no tenant).
    pub number: String,
    /// Meses entre reajustes (1 a 120).
    pub readjust_every_months: i32,
    /// Percentual da regra `fixed` (decimal).
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub readjust_fixed_pct: Nullable<Decimal>,
    /// `none`, `ipca`, `igpm`, `inpc` ou `fixed`.
    pub readjust_index: PayContractReadjustIndex,
    /// `none` ou `auto`.
    pub renewal: PayContractRenewal,
    /// Meses de cada renovação (1 a 120).
    pub renewal_months: i32,
    /// Início da vigência (YYYY-MM-DD).
    pub starts_on: NaiveDate,
    /// Objeto do contrato (até 200 caracteres).
    pub title: String,
}

impl ContractTermsDto {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(required: ContractTermsDtoRequired) -> Self {
        Self {
            index_lag_months: required.index_lag_months,
            notice_days: required.notice_days,
            number: required.number,
            readjust_every_months: required.readjust_every_months,
            readjust_index: required.readjust_index,
            renewal: required.renewal,
            renewal_months: required.renewal_months,
            starts_on: required.starts_on,
            title: required.title,
            allow_decrease: None,
            amount: Nullable::Absent,
            ends_on: Nullable::Absent,
            notes: Nullable::Absent,
            readjust_fixed_pct: Nullable::Absent,
        }
    }

    /// Preenche `allow_decrease`.
    #[must_use]
    #[inline]
    pub fn allow_decrease(mut self, allow_decrease: bool) -> Self {
        self.allow_decrease = Some(allow_decrease);
        self
    }

    /// Preenche `amount`.
    #[must_use]
    #[inline]
    pub fn amount(mut self, amount: impl Into<Nullable<Decimal>>) -> Self {
        self.amount = amount.into();
        self
    }

    /// Preenche `ends_on`.
    #[must_use]
    #[inline]
    pub fn ends_on(mut self, ends_on: impl Into<Nullable<NaiveDate>>) -> Self {
        self.ends_on = ends_on.into();
        self
    }

    /// Preenche `notes`.
    #[must_use]
    #[inline]
    pub fn notes(mut self, notes: impl Into<Nullable<String>>) -> Self {
        self.notes = notes.into();
        self
    }

    /// Preenche `readjust_fixed_pct`.
    #[must_use]
    #[inline]
    pub fn readjust_fixed_pct(mut self, readjust_fixed_pct: impl Into<Nullable<Decimal>>) -> Self {
        self.readjust_fixed_pct = readjust_fixed_pct.into();
        self
    }
}

/// Campos obrigatórios de [`ContractTermsDto`].
#[derive(Debug, Clone, PartialEq)]
pub struct ContractTermsDtoRequired {
    /// Defasagem do índice em meses (0 a 12).
    pub index_lag_months: i32,
    /// Dias de aviso prévio para não renovar (0 a 365).
    pub notice_days: i32,
    /// Número do contrato (até 40 caracteres, único no tenant).
    pub number: String,
    /// Meses entre reajustes (1 a 120).
    pub readjust_every_months: i32,
    /// `none`, `ipca`, `igpm`, `inpc` ou `fixed`.
    pub readjust_index: PayContractReadjustIndex,
    /// `none` ou `auto`.
    pub renewal: PayContractRenewal,
    /// Meses de cada renovação (1 a 120).
    pub renewal_months: i32,
    /// Início da vigência (YYYY-MM-DD).
    pub starts_on: NaiveDate,
    /// Objeto do contrato (até 200 caracteres).
    pub title: String,
}

/// Troca dos termos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ContractUpdateBody {
    /// Termos novos.
    pub terms: ContractTermsDto,
}

impl ContractUpdateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(terms: ContractTermsDto) -> Self {
        Self { terms }
    }
}

/// Centro de custo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CostCenterDto {
    /// Setor (unidade de negócio) do centro; vazio = sem setor.
    pub business_unit_id: String,
    /// Código.
    pub code: String,
    /// Criação (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Momento do soft-delete (RFC3339; `null` = ativo).
    pub deleted_at: Option<DateTime<Utc>>,
    /// ID personalizado do usuário (vazio = exibir `id`/`code`).
    pub external_code: String,
    /// Snowflake.
    pub id: String,
    /// Nome.
    pub name: String,
    /// Organização (vazio = escopo tenant).
    pub organization_id: String,
    /// Pai (vazio = raiz).
    pub parent_id: String,
    /// Estado: `"active"` | `"deleted"`. Centros deletados continuam listados
    /// (com esta tag) e ficam fora dos relatórios por padrão.
    pub status: PayCostCenterStatus,
    /// Última atualização (`null` = nunca).
    pub updated_at: Option<DateTime<Utc>>,
}

/// Árvore plana ordenada por `code` asc.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CostCenterTreeDto {
    /// Centros.
    pub centers: Vec<CostCenterDto>,
}

/// Lista paginada de centros de custo (envelope keyset).
///
/// Espelha `PayablesListDto`: `items` + cursor opaco `next_page_token`
/// (vazio = última página).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CostCentersListDto {
    /// Centros da página atual.
    pub items: Vec<CostCenterDto>,
    /// Cursor opaco da próxima página (vazio = última página).
    pub next_page_token: String,
}

impl crate::Page for CostCentersListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for CostCentersListDto {
    type Item = CostCenterDto;
    fn into_items(self) -> Vec<CostCenterDto> {
        self.items
    }
}

/// Corpo de criação de Fluxo de Aprovação. `organization_id` opcional refina o escopo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateApprovalFlowBody {
    /// Piso de valor (decimal string; ausente = sem piso).
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub min_amount: Nullable<Decimal>,
    /// Nome do fluxo.
    pub name: String,
    /// Organização dona (Snowflake decimal). Ausente = escopo tenant.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// Id da BU ou do CC ancorado (Snowflake decimal).
    pub scope_id: String,
    /// Escopo: `business_unit` | `cost_center`.
    pub scope_kind: PayApprovalScopeKind,
    /// Etapas do fluxo (≥1).
    pub steps: Vec<ApprovalFlowStepBody>,
    /// Alvo: `payable` | `receivable` | `both` | `purchase_order`.
    pub target_kind: PayApprovalTarget,
}

impl CreateApprovalFlowBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        name: impl Into<String>,
        scope_id: impl Into<String>,
        scope_kind: PayApprovalScopeKind,
        steps: impl IntoIterator<Item = impl Into<ApprovalFlowStepBody>>,
        target_kind: PayApprovalTarget,
    ) -> Self {
        Self {
            name: name.into(),
            scope_id: scope_id.into(),
            scope_kind,
            steps: steps.into_iter().map(Into::into).collect(),
            target_kind,
            min_amount: Nullable::Absent,
            organization_id: Nullable::Absent,
        }
    }

    /// Preenche `min_amount`.
    #[must_use]
    #[inline]
    pub fn min_amount(mut self, min_amount: impl Into<Nullable<Decimal>>) -> Self {
        self.min_amount = min_amount.into();
        self
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }
}

/// Corpo de cadastro de Conta bancária. `organization_id` opcional refina o escopo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateBankAccountBody {
    /// Dígito da conta.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub account_digit: Nullable<String>,
    /// Número da conta.
    pub account_number: String,
    /// Natureza: `checking` | `savings` | `payment`.
    pub account_type: PayBankAccountType,
    /// Apelido exibido no picker e na lista.
    pub alias: String,
    /// Código do banco (COMPE de 3 dígitos ou ISPB).
    pub bank_code: String,
    /// Nome do banco (exibição).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub bank_name: Nullable<String>,
    /// Agência.
    pub branch: String,
    /// Dígito da agência.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub branch_digit: Nullable<String>,
    /// Moeda (ISO-4217). Ausente = `BRL`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub currency: Nullable<String>,
    /// Organização dona (Snowflake decimal). Ausente = organização ativa.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
}

impl CreateBankAccountBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        account_number: impl Into<String>,
        account_type: PayBankAccountType,
        alias: impl Into<String>,
        bank_code: impl Into<String>,
        branch: impl Into<String>,
    ) -> Self {
        Self {
            account_number: account_number.into(),
            account_type,
            alias: alias.into(),
            bank_code: bank_code.into(),
            branch: branch.into(),
            account_digit: Nullable::Absent,
            bank_name: Nullable::Absent,
            branch_digit: Nullable::Absent,
            currency: Nullable::Absent,
            organization_id: Nullable::Absent,
        }
    }

    /// Preenche `account_digit`.
    #[must_use]
    #[inline]
    pub fn account_digit(mut self, account_digit: impl Into<Nullable<String>>) -> Self {
        self.account_digit = account_digit.into();
        self
    }

    /// Preenche `bank_name`.
    #[must_use]
    #[inline]
    pub fn bank_name(mut self, bank_name: impl Into<Nullable<String>>) -> Self {
        self.bank_name = bank_name.into();
        self
    }

    /// Preenche `branch_digit`.
    #[must_use]
    #[inline]
    pub fn branch_digit(mut self, branch_digit: impl Into<Nullable<String>>) -> Self {
        self.branch_digit = branch_digit.into();
        self
    }

    /// Preenche `currency`.
    #[must_use]
    #[inline]
    pub fn currency(mut self, currency: impl Into<Nullable<String>>) -> Self {
        self.currency = currency.into();
        self
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }
}

/// Corpo de criação de Unidade de Negócio. `organization_id` opcional refina o escopo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateBusinessUnitBody {
    /// Nome de exibição.
    pub name: String,
    /// Organização dona (Snowflake decimal). Ausente = escopo tenant.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// Membro responsável (Snowflake decimal). Ausente = sem responsável.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub responsible_member_id: Nullable<String>,
}

impl CreateBusinessUnitBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            organization_id: Nullable::Absent,
            responsible_member_id: Nullable::Absent,
        }
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }

    /// Preenche `responsible_member_id`.
    #[must_use]
    #[inline]
    pub fn responsible_member_id(
        mut self,
        responsible_member_id: impl Into<Nullable<String>>,
    ) -> Self {
        self.responsible_member_id = responsible_member_id.into();
        self
    }
}

/// Corpo de `POST /v1/pay/card-intents`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateCardIntentBody {
    /// `saved_card`: carteira beneficiária que roteia o adquirente.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub beneficiary_wallet_id: Nullable<String>,
    /// `saved_card`: dono do cartão (pessoa IAM).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub iam_person_id: Nullable<String>,
    /// `store_purchase`: módulo comprado na loja do Billing.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub module_key: Nullable<String>,
    /// Organização dona (vazio = escopo tenant).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// `store_purchase`: plano do módulo (compra de plano pago ou subida de
    /// plano). Ausente = o plano de entrada.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub plan_key: Nullable<String>,
    /// `saved_card`, `store_purchase` ou `billing_method`.
    pub purpose: PayCardIntentPurpose,
    /// Para onde a página devolve o navegador (deep link do app). Fora da
    /// lista da marca: 422 `return_url_not_allowed`.
    pub return_url: String,
}

impl CreateCardIntentBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(purpose: PayCardIntentPurpose, return_url: impl Into<String>) -> Self {
        Self {
            purpose,
            return_url: return_url.into(),
            beneficiary_wallet_id: Nullable::Absent,
            iam_person_id: Nullable::Absent,
            module_key: Nullable::Absent,
            organization_id: Nullable::Absent,
            plan_key: Nullable::Absent,
        }
    }

    /// Preenche `beneficiary_wallet_id`.
    #[must_use]
    #[inline]
    pub fn beneficiary_wallet_id(
        mut self,
        beneficiary_wallet_id: impl Into<Nullable<String>>,
    ) -> Self {
        self.beneficiary_wallet_id = beneficiary_wallet_id.into();
        self
    }

    /// Preenche `iam_person_id`.
    #[must_use]
    #[inline]
    pub fn iam_person_id(mut self, iam_person_id: impl Into<Nullable<String>>) -> Self {
        self.iam_person_id = iam_person_id.into();
        self
    }

    /// Preenche `module_key`.
    #[must_use]
    #[inline]
    pub fn module_key(mut self, module_key: impl Into<Nullable<String>>) -> Self {
        self.module_key = module_key.into();
        self
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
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

/// Corpo de criação de Categoria. `organization_id` opcional refina o escopo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateCategoryBody {
    /// Alvo: `payable` | `receivable` | `both`.
    pub applies_to: PayCategoryTarget,
    /// Conta contábil mapeada (Snowflake decimal).
    pub chart_of_account_id: String,
    /// Título amigável da categoria.
    pub name: String,
    /// Organização dona (Snowflake decimal). Ausente = escopo tenant.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
}

impl CreateCategoryBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        applies_to: PayCategoryTarget,
        chart_of_account_id: impl Into<String>,
        name: impl Into<String>,
    ) -> Self {
        Self {
            applies_to,
            chart_of_account_id: chart_of_account_id.into(),
            name: name.into(),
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

/// Corpo de criação de cobrança.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateChargeBody {
    /// Título a receber a baixar quando paga.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub accounts_receivable_id: Nullable<String>,
    /// Valor (decimal). Em `crypto` é o pedido em moeda fiduciária (ex.: R$
    /// 10,00): a API cota e trava o valor no ativo.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Person beneficiária (carteira JIT): a API resolve - e cria, se
    /// preciso - a wallet `(conta da person, provider roteado, moeda)` na
    /// emissão. Alternativa a `beneficiary_wallet_id`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub beneficiary_person_id: Nullable<String>,
    /// Wallet do cliente a creditar quando paga (Snowflake decimal). Alternativa
    /// a `beneficiary_person_id` - exatamente UM dos dois (validado na API).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub beneficiary_wallet_id: Option<String>,
    /// Cartão: obrigatório quando `method = card`; proibido nos demais.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub card: Nullable<CardPaymentBody>,
    /// Ativo cripto: `XMR` | `BTC` | `LTC` | `DOGE`. Obrigatório
    /// quando `method = crypto`; proibido nos demais (validado na API).
    ///
    /// A cotação fica travada por 30 minutos e o valor sobe arredondado no
    /// passo do ativo. A resposta traz o endereço exclusivo da cobrança e o
    /// link de pagamento em `crypto`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub crypto_asset: Nullable<String>,
    /// Moeda ISO 4217. Em `crypto` é a moeda do pedido (ex.: `BRL`), não o ativo.
    pub currency: String,
    /// Vencimento do boleto (`YYYY-MM-DD`). Ausente ⇒ default da plataforma
    /// (emissão + 3 dias). Ignorado para `pix`/`card`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub due_date: Nullable<String>,
    /// Identificador do **cliente final** no seu sistema.
    ///
    /// Não é único: o mesmo cliente final tem várias cobranças. Existe para
    /// você reconciliar o seu relatório sem depender do documento do pagador,
    /// que é dado pessoal e nem sempre é a chave que você usa. Até 128
    /// caracteres.
    ///
    /// Entra na comparação de idempotência: repetir o mesmo `external_ref`
    /// declarando outro cliente final é conflito, não repetição.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub external_client_id: Nullable<String>,
    /// Referência da **transação** no sistema do chamador, e chave de
    /// idempotência.
    ///
    /// Mesma referência com os mesmos parâmetros devolve a cobrança **já
    /// existente**, com sucesso: é o que torna seguro repetir a chamada depois
    /// de um timeout, sem cobrar o pagador duas vezes. Mesma referência com
    /// parâmetros diferentes é recusada, porque aí a chave descreveria duas
    /// cobranças.
    ///
    /// Única por `(tenant, organização)`. O prefixo `fz:` é **reservado** às
    /// referências geradas pela plataforma (recorrência, link público) e é
    /// recusado aqui.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub external_ref: Nullable<String>,
    /// Método: `pix` | `boleto` | `card` | `crypto`.
    pub method: PayAcquiringMethod,
    /// Anotação livre sua (texto ou JSON), até 511 caracteres.
    ///
    /// Campo interno e de relatório: **não** aparece na página pública do link
    /// de pagamento, que qualquer um com a URL abre.
    ///
    /// Não entra na comparação de idempotência: repetir a chamada mudando só a
    /// anotação continua sendo a mesma cobrança.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub observation: Nullable<String>,
    /// Organização dona (vazio = escopo tenant).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// Pagador.
    pub payer: ChargePayerBody,
    /// Perfil de split versionado a fixar na emissão. Exclusivo com
    /// `accounts_receivable_id`; a liquidação reproduz a versão exata.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub split_profile_id: Nullable<String>,
}

impl CreateChargeBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        amount: Decimal,
        currency: impl Into<String>,
        method: PayAcquiringMethod,
        payer: ChargePayerBody,
    ) -> Self {
        Self {
            amount,
            currency: currency.into(),
            method,
            payer,
            accounts_receivable_id: Nullable::Absent,
            beneficiary_person_id: Nullable::Absent,
            beneficiary_wallet_id: None,
            card: Nullable::Absent,
            crypto_asset: Nullable::Absent,
            due_date: Nullable::Absent,
            external_client_id: Nullable::Absent,
            external_ref: Nullable::Absent,
            observation: Nullable::Absent,
            organization_id: Nullable::Absent,
            split_profile_id: Nullable::Absent,
        }
    }

    /// Preenche `accounts_receivable_id`.
    #[must_use]
    #[inline]
    pub fn accounts_receivable_id(
        mut self,
        accounts_receivable_id: impl Into<Nullable<String>>,
    ) -> Self {
        self.accounts_receivable_id = accounts_receivable_id.into();
        self
    }

    /// Preenche `beneficiary_person_id`.
    #[must_use]
    #[inline]
    pub fn beneficiary_person_id(
        mut self,
        beneficiary_person_id: impl Into<Nullable<String>>,
    ) -> Self {
        self.beneficiary_person_id = beneficiary_person_id.into();
        self
    }

    /// Preenche `beneficiary_wallet_id`.
    #[must_use]
    #[inline]
    pub fn beneficiary_wallet_id(mut self, beneficiary_wallet_id: impl Into<String>) -> Self {
        self.beneficiary_wallet_id = Some(beneficiary_wallet_id.into());
        self
    }

    /// Preenche `card`.
    #[must_use]
    #[inline]
    pub fn card(mut self, card: impl Into<Nullable<CardPaymentBody>>) -> Self {
        self.card = card.into();
        self
    }

    /// Preenche `crypto_asset`.
    #[must_use]
    #[inline]
    pub fn crypto_asset(mut self, crypto_asset: impl Into<Nullable<String>>) -> Self {
        self.crypto_asset = crypto_asset.into();
        self
    }

    /// Preenche `due_date`.
    #[must_use]
    #[inline]
    pub fn due_date(mut self, due_date: impl Into<Nullable<String>>) -> Self {
        self.due_date = due_date.into();
        self
    }

    /// Preenche `external_client_id`.
    #[must_use]
    #[inline]
    pub fn external_client_id(mut self, external_client_id: impl Into<Nullable<String>>) -> Self {
        self.external_client_id = external_client_id.into();
        self
    }

    /// Preenche `external_ref`.
    #[must_use]
    #[inline]
    pub fn external_ref(mut self, external_ref: impl Into<Nullable<String>>) -> Self {
        self.external_ref = external_ref.into();
        self
    }

    /// Preenche `observation`.
    #[must_use]
    #[inline]
    pub fn observation(mut self, observation: impl Into<Nullable<String>>) -> Self {
        self.observation = observation.into();
        self
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }

    /// Preenche `split_profile_id`.
    #[must_use]
    #[inline]
    pub fn split_profile_id(mut self, split_profile_id: impl Into<Nullable<String>>) -> Self {
        self.split_profile_id = split_profile_id.into();
        self
    }
}

/// Corpo de criação de Condição de cobrança.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateChargeTermsTemplateBody {
    /// Taxa de multa (decimal string). Vazio/ausente = sem multa.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub fine_rate: Option<Decimal>,
    /// `percent_once` | `fixed_once`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fine_type: Option<PayFineType>,
    /// Dias de carência antes de qualquer encargo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grace_days: Option<i32>,
    /// Texto impresso na cobrança.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
    /// Taxa de juros de mora (decimal string). Vazio/ausente = sem juros.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub interest_rate: Option<Decimal>,
    /// `percent_daily` | `percent_monthly` | `fixed_daily`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub interest_type: Option<PayInterestType>,
    /// Nasce como o padrão do escopo (rebaixa o padrão anterior).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_default: Option<bool>,
    /// Nome exibido na emissão (único por escopo).
    pub name: String,
    /// Organização dona (Snowflake decimal). Ausente = escopo tenant.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
}

impl CreateChargeTermsTemplateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            fine_rate: None,
            fine_type: None,
            grace_days: None,
            instructions: None,
            interest_rate: None,
            interest_type: None,
            is_default: None,
            organization_id: Nullable::Absent,
        }
    }

    /// Preenche `fine_rate`.
    #[must_use]
    #[inline]
    pub fn fine_rate(mut self, fine_rate: Decimal) -> Self {
        self.fine_rate = Some(fine_rate);
        self
    }

    /// Preenche `fine_type`.
    #[must_use]
    #[inline]
    pub fn fine_type(mut self, fine_type: PayFineType) -> Self {
        self.fine_type = Some(fine_type);
        self
    }

    /// Preenche `grace_days`.
    #[must_use]
    #[inline]
    pub fn grace_days(mut self, grace_days: i32) -> Self {
        self.grace_days = Some(grace_days);
        self
    }

    /// Preenche `instructions`.
    #[must_use]
    #[inline]
    pub fn instructions(mut self, instructions: impl Into<String>) -> Self {
        self.instructions = Some(instructions.into());
        self
    }

    /// Preenche `interest_rate`.
    #[must_use]
    #[inline]
    pub fn interest_rate(mut self, interest_rate: Decimal) -> Self {
        self.interest_rate = Some(interest_rate);
        self
    }

    /// Preenche `interest_type`.
    #[must_use]
    #[inline]
    pub fn interest_type(mut self, interest_type: PayInterestType) -> Self {
        self.interest_type = Some(interest_type);
        self
    }

    /// Preenche `is_default`.
    #[must_use]
    #[inline]
    pub fn is_default(mut self, is_default: bool) -> Self {
        self.is_default = Some(is_default);
        self
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }
}

/// Corpo de criação de conta contábil no Plano de Contas. `organization_id` é opcional e refina o escopo dentro
/// do tenant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateChartAccountBody {
    /// Código hierárquico de classificação (ex: `1.2.01`). Deve ser único
    /// no escopo tenant/organização. A API rejeita duplicatas com `ALREADY_EXISTS`.
    pub code: String,
    /// Quando `true` (default), a conta é analítica e aceita lançamentos
    /// diretos. Quando `false`, é sintética (agrega saldos das filhas) e
    /// não aceita lançamentos.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub is_analytic: Nullable<bool>,
    /// Nome de exibição da conta contábil.
    pub name: String,
    /// Natureza contábil. Valores válidos: `asset`, `liability`, `equity`,
    /// `revenue`, `expense`, `result`.
    pub nature: PayChartNature,
    /// Organização dona (Snowflake decimal). Quando ausente, pertence ao
    /// escopo do tenant.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// Conta pai (Snowflake decimal). Quando ausente, a conta é raiz da árvore.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub parent_id: Nullable<String>,
}

impl CreateChartAccountBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(code: impl Into<String>, name: impl Into<String>, nature: PayChartNature) -> Self {
        Self {
            code: code.into(),
            name: name.into(),
            nature,
            is_analytic: Nullable::Absent,
            organization_id: Nullable::Absent,
            parent_id: Nullable::Absent,
        }
    }

    /// Preenche `is_analytic`.
    #[must_use]
    #[inline]
    pub fn is_analytic(mut self, is_analytic: impl Into<Nullable<bool>>) -> Self {
        self.is_analytic = is_analytic.into();
        self
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }

    /// Preenche `parent_id`.
    #[must_use]
    #[inline]
    pub fn parent_id(mut self, parent_id: impl Into<Nullable<String>>) -> Self {
        self.parent_id = parent_id.into();
        self
    }
}

/// Corpo de criação de comentário.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct CreateCommentBody {
    /// Texto do comentário (1..=4096 caracteres).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
}

impl CreateCommentBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self { content: None }
    }

    /// Preenche `content`.
    #[must_use]
    #[inline]
    pub fn content(mut self, content: impl Into<String>) -> Self {
        self.content = Some(content.into());
        self
    }
}

/// Corpo de criação de Centro de Custo. `organization_id` é opcional e refina o escopo dentro
/// do tenant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateCostCenterBody {
    /// Setor (unidade de negócio) do centro, Snowflake decimal.
    /// Ausente/vazio = sem setor. É este vínculo que faz um fluxo de aprovação
    /// com escopo `business_unit` chegar a alcançar o título.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub business_unit_id: Nullable<String>,
    /// Código único no escopo tenant/organização (ex: `"OPS.LOG"`).
    /// A API rejeita duplicatas com `ALREADY_EXISTS` (409).
    pub code: String,
    /// ID personalizado opcional definido pelo usuário. Quando ausente, a UI
    /// exibe o `id`/`code`; quando presente, exibe este no lugar.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub external_code: Nullable<String>,
    /// Nome de exibição do centro de custo.
    pub name: String,
    /// Organização dona (Snowflake decimal). Quando ausente, pertence ao
    /// escopo do tenant.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// Centro pai (Snowflake decimal). Quando ausente, o centro é raiz da árvore.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub parent_id: Nullable<String>,
}

impl CreateCostCenterBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(code: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            name: name.into(),
            business_unit_id: Nullable::Absent,
            external_code: Nullable::Absent,
            organization_id: Nullable::Absent,
            parent_id: Nullable::Absent,
        }
    }

    /// Preenche `business_unit_id`.
    #[must_use]
    #[inline]
    pub fn business_unit_id(mut self, business_unit_id: impl Into<Nullable<String>>) -> Self {
        self.business_unit_id = business_unit_id.into();
        self
    }

    /// Preenche `external_code`.
    #[must_use]
    #[inline]
    pub fn external_code(mut self, external_code: impl Into<Nullable<String>>) -> Self {
        self.external_code = external_code.into();
        self
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }

    /// Preenche `parent_id`.
    #[must_use]
    #[inline]
    pub fn parent_id(mut self, parent_id: impl Into<Nullable<String>>) -> Self {
        self.parent_id = parent_id.into();
        self
    }
}

/// Corpo de criação de conta gráfica. O campo `organization_id` é opcional e refina o escopo
/// dentro do tenant quando fornecido.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateFinancialAccountBody {
    /// Papel contábil da conta. Valores válidos: `customer`, `beneficiary`,
    /// `platform`, `fee`, `escrow`, `reserve`, `external`.
    pub account_role: PayAccountRole,
    /// Pessoa dona (Snowflake decimal do `iam`). Para contas do sistema,
    /// usar o Snowflake da person da plataforma.
    pub iam_person_id: String,
    /// Quando `true`, marca esta conta como padrão da pessoa.
    /// A API garante unicidade de conta padrão por pessoa via
    /// `ALREADY_EXISTS` (409) se já existir outra conta padrão.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub is_default: Nullable<bool>,
    /// Quando `true`, marca a conta como interna da própria organização -
    /// disponível como Wallet de Origem/Destino em contas a pagar/receber.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub is_internal: Nullable<bool>,
    /// `true` = conta gerenciada pelo Ferrazio.
    /// `false` = conta de integração com sistema de terceiro.
    /// Ausente: `false` para `account_role=external` (o tenant só cria conta externa
    /// não gerenciada) e `true` para os outros papéis.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub managed: Nullable<bool>,
    /// Nome de exibição para UI e relatórios.
    pub name: String,
    /// Organização dona (Snowflake decimal). Quando ausente, a conta pertence
    /// ao escopo do tenant.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
}

impl CreateFinancialAccountBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        account_role: PayAccountRole,
        iam_person_id: impl Into<String>,
        name: impl Into<String>,
    ) -> Self {
        Self {
            account_role,
            iam_person_id: iam_person_id.into(),
            name: name.into(),
            is_default: Nullable::Absent,
            is_internal: Nullable::Absent,
            managed: Nullable::Absent,
            organization_id: Nullable::Absent,
        }
    }

    /// Preenche `is_default`.
    #[must_use]
    #[inline]
    pub fn is_default(mut self, is_default: impl Into<Nullable<bool>>) -> Self {
        self.is_default = is_default.into();
        self
    }

    /// Preenche `is_internal`.
    #[must_use]
    #[inline]
    pub fn is_internal(mut self, is_internal: impl Into<Nullable<bool>>) -> Self {
        self.is_internal = is_internal.into();
        self
    }

    /// Preenche `managed`.
    #[must_use]
    #[inline]
    pub fn managed(mut self, managed: impl Into<Nullable<bool>>) -> Self {
        self.managed = managed.into();
        self
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }
}

/// Corpo de criação de Agenda de envio ao contador.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateFiscalDispatchScheduleBody {
    /// Nome do contador/escritório destinatário.
    pub accountant_name: String,
    /// Documentos enviados (≥1; ver enum).
    pub document_kinds: Vec<PayFiscalDocumentKind>,
    /// Observação.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub note: Nullable<String>,
    /// Organização dona (Snowflake decimal). Ausente = escopo tenant.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// E-mails destinatários (≥1).
    pub recipient_emails: Vec<String>,
    /// Dias do mês em que o envio ocorre (≥1; cada dia em 1..=31).
    pub send_days: Vec<i32>,
}

impl CreateFiscalDispatchScheduleBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        accountant_name: impl Into<String>,
        document_kinds: impl IntoIterator<Item = impl Into<PayFiscalDocumentKind>>,
        recipient_emails: impl IntoIterator<Item = impl Into<String>>,
        send_days: impl IntoIterator<Item = impl Into<i32>>,
    ) -> Self {
        Self {
            accountant_name: accountant_name.into(),
            document_kinds: document_kinds.into_iter().map(Into::into).collect(),
            recipient_emails: recipient_emails.into_iter().map(Into::into).collect(),
            send_days: send_days.into_iter().map(Into::into).collect(),
            note: Nullable::Absent,
            organization_id: Nullable::Absent,
        }
    }

    /// Preenche `note`.
    #[must_use]
    #[inline]
    pub fn note(mut self, note: impl Into<Nullable<String>>) -> Self {
        self.note = note.into();
        self
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }
}

/// Corpo de criação de Plano fiscal.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateFiscalPlanBody {
    /// Início da vigência (`YYYY-MM-DD`).
    pub effective_from: NaiveDate,
    /// Fim da vigência (`YYYY-MM-DD`). Ausente = vigência aberta.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub effective_to: Nullable<NaiveDate>,
    /// Observação.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub note: Nullable<String>,
    /// Organização dona (Snowflake decimal). Ausente = escopo tenant.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// Regime tributário (ver enum).
    pub regime: PayTaxRegime,
    /// **Inscrição Estadual** (com ou sem máscara - o serviço normaliza para
    /// dígitos). Ausente/vazia = isenta ou não informada.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub state_registration: Nullable<String>,
}

impl CreateFiscalPlanBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(effective_from: NaiveDate, regime: PayTaxRegime) -> Self {
        Self {
            effective_from,
            regime,
            effective_to: Nullable::Absent,
            note: Nullable::Absent,
            organization_id: Nullable::Absent,
            state_registration: Nullable::Absent,
        }
    }

    /// Preenche `effective_to`.
    #[must_use]
    #[inline]
    pub fn effective_to(mut self, effective_to: impl Into<Nullable<NaiveDate>>) -> Self {
        self.effective_to = effective_to.into();
        self
    }

    /// Preenche `note`.
    #[must_use]
    #[inline]
    pub fn note(mut self, note: impl Into<Nullable<String>>) -> Self {
        self.note = note.into();
        self
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }

    /// Preenche `state_registration`.
    #[must_use]
    #[inline]
    pub fn state_registration(mut self, state_registration: impl Into<Nullable<String>>) -> Self {
        self.state_registration = state_registration.into();
        self
    }
}

/// Corpo de criação de Conta a Pagar. O título é criado com status `open`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreatePayableBody {
    /// Chave de acesso (44 dígitos) do DF-e que originou o título; ausente =
    /// título sem documento fiscal.
    ///
    /// Aceita a chave crua, com o prefixo `NFe` do XML ou em grupos separados
    /// por espaço, como o DANFE imprime - daí o limite folgado de tamanho. O
    /// `pay` recusa o que não tiver exatamente 44 dígitos.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub access_key: Nullable<String>,
    /// Valor do título como string decimal.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Categoria de lançamento (Snowflake decimal). Deriva a conta contábil 1:1.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub category_id: Nullable<String>,
    /// Conta contábil de despesa (Snowflake decimal). Necessária para o DRE.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub chart_of_account_id: Nullable<String>,
    /// **Legado**: mês de competência `YYYY-MM`. A competência
    /// que vale é a `posting_date`; este campo só é lido quando ela falta, e
    /// nenhuma tela o envia. Sai na próxima mudança que quebra do módulo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub competence_date: Nullable<String>,
    /// Centro de custo (Snowflake decimal).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cost_center_id: Nullable<String>,
    /// Moeda ISO 4217 (3 letras maiúsculas, ex: `"BRL"`).
    pub currency: String,
    /// Descrição livre para auditoria e UI.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
    /// Data limite do desconto por antecipação concedido pelo fornecedor
    /// (`YYYY-MM-DD`). Anda **em par** com `discounted_amount`:
    /// mandar só um dos dois é rejeitado com `400`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub discount_deadline: Nullable<NaiveDate>,
    /// Valor a pagar se quitado até `discount_deadline` (decimal, menor que
    /// `amount`). Anda em par com `discount_deadline`.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub discounted_amount: Nullable<Decimal>,
    /// Número do documento de referência (NF/recibo/contrato).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub document_number: Nullable<String>,
    /// Data de vencimento no formato `YYYY-MM-DD`.
    pub due_date: NaiveDate,
    /// Credor (Snowflake decimal do `iam`).
    pub iam_person_id: String,
    /// Chave de idempotência da criação, gerada pelo formulário.
    ///
    /// Repetir a mesma chave devolve o título já criado em vez de criar outro:
    /// é o que sobrevive ao clique duplo e ao reenvio de rede. Obrigatória
    /// : sem ela a repetição criava um segundo título. Num
    /// parcelamento ou numa série a chave vale para a chamada inteira e a
    /// repetição devolve o grupo, nunca uma parcela solta.
    /// A chave vale 30 dias; usada antes noutro tipo de criação (título a
    /// pagar contra a receber, título avulso contra parcelamento) é `409`
    /// `idempotency_key_reused`.
    pub idempotency_key: String,
    /// Data de emissão da fatura/documento (`YYYY-MM-DD`). Quando presente, deve
    /// ter exatamente 10 chars (rejeita string vazia/parcial); ausente = `None`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub issue_date: Nullable<NaiveDate>,
    /// Organização dona (Snowflake decimal). Quando ausente, pertence ao
    /// escopo do tenant.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// Instruções de pagamento livres (PIX, dados bancários, etc.).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub payment_instructions: Nullable<String>,
    /// Data de lançamento contábil (`YYYY-MM-DD`). Quando presente, exatamente
    /// 10 chars; ausente = `None`.
    ///
    /// Com o mês desta data fechado, a criação é recusada com 412,
    /// salvo para quem tem `pay.fiscal_period.maintain_closed`; a baixa segue
    /// travada pelo período do lançamento no ledger.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub posting_date: Nullable<NaiveDate>,
    /// Prioridade operacional: `"normal"` | `"high"` | `"critical"`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub priority: Nullable<PayPayablePriority>,
    /// Wallet de onde sairá o dinheiro na baixa (Snowflake decimal).
    /// Geralmente uma wallet interna com papel `platform` ou `external`.
    pub source_wallet_id: String,
}

impl CreatePayableBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(required: CreatePayableBodyRequired) -> Self {
        Self {
            amount: required.amount,
            currency: required.currency,
            due_date: required.due_date,
            iam_person_id: required.iam_person_id,
            idempotency_key: required.idempotency_key,
            source_wallet_id: required.source_wallet_id,
            access_key: Nullable::Absent,
            category_id: Nullable::Absent,
            chart_of_account_id: Nullable::Absent,
            competence_date: Nullable::Absent,
            cost_center_id: Nullable::Absent,
            description: Nullable::Absent,
            discount_deadline: Nullable::Absent,
            discounted_amount: Nullable::Absent,
            document_number: Nullable::Absent,
            issue_date: Nullable::Absent,
            organization_id: Nullable::Absent,
            payment_instructions: Nullable::Absent,
            posting_date: Nullable::Absent,
            priority: Nullable::Absent,
        }
    }

    /// Preenche `access_key`.
    #[must_use]
    #[inline]
    pub fn access_key(mut self, access_key: impl Into<Nullable<String>>) -> Self {
        self.access_key = access_key.into();
        self
    }

    /// Preenche `category_id`.
    #[must_use]
    #[inline]
    pub fn category_id(mut self, category_id: impl Into<Nullable<String>>) -> Self {
        self.category_id = category_id.into();
        self
    }

    /// Preenche `chart_of_account_id`.
    #[must_use]
    #[inline]
    pub fn chart_of_account_id(mut self, chart_of_account_id: impl Into<Nullable<String>>) -> Self {
        self.chart_of_account_id = chart_of_account_id.into();
        self
    }

    /// Preenche `competence_date`.
    #[must_use]
    #[inline]
    pub fn competence_date(mut self, competence_date: impl Into<Nullable<String>>) -> Self {
        self.competence_date = competence_date.into();
        self
    }

    /// Preenche `cost_center_id`.
    #[must_use]
    #[inline]
    pub fn cost_center_id(mut self, cost_center_id: impl Into<Nullable<String>>) -> Self {
        self.cost_center_id = cost_center_id.into();
        self
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<Nullable<String>>) -> Self {
        self.description = description.into();
        self
    }

    /// Preenche `discount_deadline`.
    #[must_use]
    #[inline]
    pub fn discount_deadline(mut self, discount_deadline: impl Into<Nullable<NaiveDate>>) -> Self {
        self.discount_deadline = discount_deadline.into();
        self
    }

    /// Preenche `discounted_amount`.
    #[must_use]
    #[inline]
    pub fn discounted_amount(mut self, discounted_amount: impl Into<Nullable<Decimal>>) -> Self {
        self.discounted_amount = discounted_amount.into();
        self
    }

    /// Preenche `document_number`.
    #[must_use]
    #[inline]
    pub fn document_number(mut self, document_number: impl Into<Nullable<String>>) -> Self {
        self.document_number = document_number.into();
        self
    }

    /// Preenche `issue_date`.
    #[must_use]
    #[inline]
    pub fn issue_date(mut self, issue_date: impl Into<Nullable<NaiveDate>>) -> Self {
        self.issue_date = issue_date.into();
        self
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }

    /// Preenche `payment_instructions`.
    #[must_use]
    #[inline]
    pub fn payment_instructions(
        mut self,
        payment_instructions: impl Into<Nullable<String>>,
    ) -> Self {
        self.payment_instructions = payment_instructions.into();
        self
    }

    /// Preenche `posting_date`.
    #[must_use]
    #[inline]
    pub fn posting_date(mut self, posting_date: impl Into<Nullable<NaiveDate>>) -> Self {
        self.posting_date = posting_date.into();
        self
    }

    /// Preenche `priority`.
    #[must_use]
    #[inline]
    pub fn priority(mut self, priority: impl Into<Nullable<PayPayablePriority>>) -> Self {
        self.priority = priority.into();
        self
    }
}

/// Campos obrigatórios de [`CreatePayableBody`].
#[derive(Debug, Clone, PartialEq)]
pub struct CreatePayableBodyRequired {
    /// Valor do título como string decimal.
    pub amount: Decimal,
    /// Moeda ISO 4217 (3 letras maiúsculas, ex: `"BRL"`).
    pub currency: String,
    /// Data de vencimento no formato `YYYY-MM-DD`.
    pub due_date: NaiveDate,
    /// Credor (Snowflake decimal do `iam`).
    pub iam_person_id: String,
    /// Chave de idempotência da criação, gerada pelo formulário.
    ///
    /// Repetir a mesma chave devolve o título já criado em vez de criar outro:
    /// é o que sobrevive ao clique duplo e ao reenvio de rede. Obrigatória
    /// : sem ela a repetição criava um segundo título. Num
    /// parcelamento ou numa série a chave vale para a chamada inteira e a
    /// repetição devolve o grupo, nunca uma parcela solta.
    /// A chave vale 30 dias; usada antes noutro tipo de criação (título a
    /// pagar contra a receber, título avulso contra parcelamento) é `409`
    /// `idempotency_key_reused`.
    pub idempotency_key: String,
    /// Wallet de onde sairá o dinheiro na baixa (Snowflake decimal).
    /// Geralmente uma wallet interna com papel `platform` ou `external`.
    pub source_wallet_id: String,
}

/// Corpo da criação de um título a pagar parcelado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreatePayableInstallmentBody {
    /// Campos-base do título (o `amount` é o total a parcelar).
    pub base: CreatePayableBody,
    /// Configuração do parcelamento.
    pub config: InstallmentConfigBody,
}

impl CreatePayableInstallmentBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(base: CreatePayableBody, config: InstallmentConfigBody) -> Self {
        Self { base, config }
    }
}

/// Corpo de criação de Condição de pagamento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreatePaymentConditionBody {
    /// Parcelas (`d+N` × % do total); a soma dos percentuais deve ser 100.
    pub installments: Vec<PaymentConditionInstallmentBody>,
    /// Nome da condição (ex.: `"30/60/90"`).
    pub name: String,
    /// Observação.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub note: Nullable<String>,
    /// Organização dona (Snowflake decimal). Ausente = escopo tenant.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
}

impl CreatePaymentConditionBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        installments: impl IntoIterator<Item = impl Into<PaymentConditionInstallmentBody>>,
        name: impl Into<String>,
    ) -> Self {
        Self {
            installments: installments.into_iter().map(Into::into).collect(),
            name: name.into(),
            note: Nullable::Absent,
            organization_id: Nullable::Absent,
        }
    }

    /// Preenche `note`.
    #[must_use]
    #[inline]
    pub fn note(mut self, note: impl Into<Nullable<String>>) -> Self {
        self.note = note.into();
        self
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }
}

/// Corpo de `POST /v1/pay/payment-links`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreatePaymentLinkBody {
    /// Título a receber que este link vai cobrar (Snowflake decimal).
    pub accounts_receivable_id: String,
    /// Métodos oferecidos ao pagador: `pix`, `boleto`, `card` e/ou `crypto`.
    ///
    /// O cartão entra tokenizado no adquirente, com teto próprio de três
    /// tentativas por link: é o que impede a página anônima de virar
    /// endereço de teste de cartão roubado.
    pub allowed_methods: Vec<PayAcquiringMethod>,
    /// Prazo próprio do link (RFC3339). Vazio = só o título manda.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub expires_at: Nullable<String>,
    /// Teto de parcelas do cartão neste link, abaixo da política do
    /// lojista. Só com `card` entre os métodos. Ausente = só a política manda.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub max_installments: Nullable<i32>,
    /// Organização dona (vazio = escopo tenant).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
}

impl CreatePaymentLinkBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        accounts_receivable_id: impl Into<String>,
        allowed_methods: impl IntoIterator<Item = impl Into<PayAcquiringMethod>>,
    ) -> Self {
        Self {
            accounts_receivable_id: accounts_receivable_id.into(),
            allowed_methods: allowed_methods.into_iter().map(Into::into).collect(),
            expires_at: Nullable::Absent,
            max_installments: Nullable::Absent,
            organization_id: Nullable::Absent,
        }
    }

    /// Preenche `expires_at`.
    #[must_use]
    #[inline]
    pub fn expires_at(mut self, expires_at: impl Into<Nullable<String>>) -> Self {
        self.expires_at = expires_at.into();
        self
    }

    /// Preenche `max_installments`.
    #[must_use]
    #[inline]
    pub fn max_installments(mut self, max_installments: impl Into<Nullable<i32>>) -> Self {
        self.max_installments = max_installments.into();
        self
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }
}

/// Resposta de `POST /v1/pay/payment-links`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreatePaymentLinkResponseDto {
    /// `false` quando o título já tinha este link.
    ///
    /// A criação é idempotente por título de propósito: um título tem no máximo
    /// um link vivo, senão duas URLs diferentes cobrariam a mesma dívida.
    pub created: bool,
    /// O link vivo do título.
    pub link: PaymentLinkDto,
    /// Métodos pedidos que o link devolvido NÃO oferece, na ordem
    /// do pedido. Vazio = o link cobre tudo o que foi pedido.
    ///
    /// Pelo lojista o pedido com métodos diferentes do link vivo é recusado
    /// com 409 `payment_link_methods_differ`, então aqui só aparece
    /// o que a automação do Pay tirou por falta de cadastro do pagador.
    pub missing_methods: Vec<PayAcquiringMethod>,
}

/// Pedido de autorização para uma assinatura.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreatePixMandateBody {
    /// Valor fixo de cada parcela (decimal string).
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// CPF ou CNPJ do titular.
    pub debtor_document: String,
    /// Nome do titular como aparece no banco dele.
    pub debtor_name: String,
    /// Último vencimento coberto; ausente = prazo indeterminado.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub end: Nullable<NaiveDate>,
    /// Descrição curta que o pagador vê.
    pub object: String,
    /// Periodicidade.
    pub periodicity: PayPixMandatePeriodicity,
    /// Retentativa (padrão `none`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub retry: Nullable<PayPixMandateRetry>,
    /// Primeiro vencimento coberto (`YYYY-MM-DD`).
    pub start: NaiveDate,
    /// Assinatura coberta (Snowflake decimal).
    pub subscription_id: String,
}

impl CreatePixMandateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(required: CreatePixMandateBodyRequired) -> Self {
        Self {
            amount: required.amount,
            debtor_document: required.debtor_document,
            debtor_name: required.debtor_name,
            object: required.object,
            periodicity: required.periodicity,
            start: required.start,
            subscription_id: required.subscription_id,
            end: Nullable::Absent,
            retry: Nullable::Absent,
        }
    }

    /// Preenche `end`.
    #[must_use]
    #[inline]
    pub fn end(mut self, end: impl Into<Nullable<NaiveDate>>) -> Self {
        self.end = end.into();
        self
    }

    /// Preenche `retry`.
    #[must_use]
    #[inline]
    pub fn retry(mut self, retry: impl Into<Nullable<PayPixMandateRetry>>) -> Self {
        self.retry = retry.into();
        self
    }
}

/// Campos obrigatórios de [`CreatePixMandateBody`].
#[derive(Debug, Clone, PartialEq)]
pub struct CreatePixMandateBodyRequired {
    /// Valor fixo de cada parcela (decimal string).
    pub amount: Decimal,
    /// CPF ou CNPJ do titular.
    pub debtor_document: String,
    /// Nome do titular como aparece no banco dele.
    pub debtor_name: String,
    /// Descrição curta que o pagador vê.
    pub object: String,
    /// Periodicidade.
    pub periodicity: PayPixMandatePeriodicity,
    /// Primeiro vencimento coberto (`YYYY-MM-DD`).
    pub start: NaiveDate,
    /// Assinatura coberta (Snowflake decimal).
    pub subscription_id: String,
}

/// Corpo de criação de Conta a Receber. O título é criado com status `open`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateReceivableBody {
    /// "Cobrança automática" (régua do título). Ligada, o título
    /// fecha às 08h de Brasília de `closing_days_before` dias antes do
    /// vencimento (padrão 5; boleto com o
    /// vencimento do título e link de pagamento para Pix ou cartão), lembra às
    /// 08h do dia do vencimento e avisa às 14h do dia seguinte se não pago.
    /// Só em `BRL`. Parcelamento e série aplicam a todas as parcelas. Ausente =
    /// `false`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_collect: Option<bool>,
    /// Categoria de lançamento (Snowflake decimal). Deriva a conta contábil 1:1.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub category_id: Nullable<String>,
    /// Conta contábil de receita (Snowflake decimal). Necessária para
    /// aparecer no Razão/Balancete/DRE.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub chart_of_account_id: Nullable<String>,
    /// Dias antes do vencimento em que o título fecha: boleto,
    /// link e aviso às 08h de Brasília desse dia. De 1 a 28; ausente = 5.
    /// Vence dia 10 com 9 = fecha dia 1.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub closing_days_before: Nullable<i32>,
    /// **Legado**: mês de competência `YYYY-MM`. A competência
    /// que vale é a `posting_date`; este campo só é lido quando ela falta, e
    /// nenhuma tela o envia. Sai na próxima mudança que quebra do módulo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub competence_date: Nullable<String>,
    /// Centro de custo (Snowflake decimal).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cost_center_id: Nullable<String>,
    /// Moeda ISO 4217 (3 letras maiúsculas, ex: `"BRL"`).
    pub currency: String,
    /// Descrição livre para auditoria e UI.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
    /// Wallet que receberá o crédito na baixa (Snowflake decimal).
    pub destination_wallet_id: String,
    /// Data limite para aplicação de desconto no formato `YYYY-MM-DD`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub discount_deadline: Nullable<String>,
    /// Valor a receber se o cliente quitar até `discount_deadline` - "R$900 se
    /// pago até 10/03" (C12c). Exige o prazo junto; tem de ser positivo e menor
    /// que `amount`.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub discounted_amount: Option<Decimal>,
    /// Número do documento de referência (boleto/NF/contrato).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub document_number: Nullable<String>,
    /// Data de vencimento no formato `YYYY-MM-DD`.
    pub due_date: NaiveDate,
    /// Identificador do **cliente final** no seu sistema. É herdado pela
    /// cobrança emitida a partir deste título.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub external_client_id: Nullable<String>,
    /// Referência do **título** no seu sistema. Única por
    /// `(tenant, organização)`; ausente = sem referência.
    ///
    /// Não é herdada pela cobrança emitida a partir dele (título e cobrança são
    /// objetos diferentes, e reemitir colidiria). Em lançamento **parcelado**
    /// ela fica com a **primeira** parcela: repeti-la em todas colidiria no
    /// índice único e o parcelamento inteiro falharia; o vínculo entre as
    /// parcelas é o `installment_group_id`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub external_ref: Nullable<String>,
    /// Percentual de multa como string decimal (ex: `"2.0"` = 2%).
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub fine_rate: Nullable<Decimal>,
    /// Tipo de multa: `"percent_once"` (padrão) | `"fixed_once"`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub fine_type: Nullable<PayFineType>,
    /// Devedor (Snowflake decimal do `iam`).
    pub iam_person_id: String,
    /// Chave de idempotência da criação, gerada pelo formulário.
    ///
    /// Repetir a mesma chave devolve o título já criado em vez de criar outro:
    /// é o que sobrevive ao clique duplo e ao reenvio de rede. Obrigatória
    /// : sem ela a repetição criava um segundo título. Num
    /// parcelamento a chave vale para a chamada inteira e a repetição devolve
    /// o grupo, nunca uma parcela solta.
    /// A chave vale 30 dias; usada antes noutro tipo de criação (título a
    /// pagar contra a receber, título avulso contra parcelamento) é `409`
    /// `idempotency_key_reused`.
    pub idempotency_key: String,
    /// Percentual de juros ao dia como string decimal (ex: `"0.033"` = 0,033%/dia).
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub interest_rate: Nullable<Decimal>,
    /// Tipo de juros: `"percent_daily"` (padrão) | `"percent_monthly"` | `"fixed_daily"`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub interest_type: Nullable<PayInterestType>,
    /// Data de emissão da fatura/documento (`YYYY-MM-DD`). Quando presente, deve
    /// ter exatamente 10 chars (rejeita string vazia/parcial); ausente = `None`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub issue_date: Nullable<NaiveDate>,
    /// Anotação livre sua (texto ou JSON), até 511 caracteres. Copiada para a
    /// cobrança na emissão. Não aparece na página pública do link de pagamento.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub observation: Nullable<String>,
    /// Organização dona (Snowflake decimal). Quando ausente, pertence ao
    /// escopo do tenant.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// Valor original do título como string decimal.
    #[serde(with = "crate::wire::exact")]
    pub original_amount: Decimal,
    /// Instruções de cobrança livres (PIX, boleto, etc.).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub payment_instructions: Nullable<String>,
    /// Data de lançamento contábil (`YYYY-MM-DD`). Quando presente, exatamente
    /// 10 chars; ausente = `None`.
    ///
    /// Com o mês desta data fechado, a criação é recusada com 412,
    /// salvo para quem tem `pay.fiscal_period.maintain_closed`; a baixa segue
    /// travada pelo período do lançamento no ledger.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub posting_date: Nullable<NaiveDate>,
    /// Avisos da régua por e-mail, com o boleto anexo. Exige `auto_collect`.
    /// Ausente = `false`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remind_email: Option<bool>,
    /// Avisos da régua por WhatsApp. Exige `auto_collect`. Ausente = `false`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remind_whatsapp: Option<bool>,
}

impl CreateReceivableBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(required: CreateReceivableBodyRequired) -> Self {
        Self {
            currency: required.currency,
            destination_wallet_id: required.destination_wallet_id,
            due_date: required.due_date,
            iam_person_id: required.iam_person_id,
            idempotency_key: required.idempotency_key,
            original_amount: required.original_amount,
            auto_collect: None,
            category_id: Nullable::Absent,
            chart_of_account_id: Nullable::Absent,
            closing_days_before: Nullable::Absent,
            competence_date: Nullable::Absent,
            cost_center_id: Nullable::Absent,
            description: Nullable::Absent,
            discount_deadline: Nullable::Absent,
            discounted_amount: None,
            document_number: Nullable::Absent,
            external_client_id: Nullable::Absent,
            external_ref: Nullable::Absent,
            fine_rate: Nullable::Absent,
            fine_type: Nullable::Absent,
            interest_rate: Nullable::Absent,
            interest_type: Nullable::Absent,
            issue_date: Nullable::Absent,
            observation: Nullable::Absent,
            organization_id: Nullable::Absent,
            payment_instructions: Nullable::Absent,
            posting_date: Nullable::Absent,
            remind_email: None,
            remind_whatsapp: None,
        }
    }

    /// Preenche `auto_collect`.
    #[must_use]
    #[inline]
    pub fn auto_collect(mut self, auto_collect: bool) -> Self {
        self.auto_collect = Some(auto_collect);
        self
    }

    /// Preenche `category_id`.
    #[must_use]
    #[inline]
    pub fn category_id(mut self, category_id: impl Into<Nullable<String>>) -> Self {
        self.category_id = category_id.into();
        self
    }

    /// Preenche `chart_of_account_id`.
    #[must_use]
    #[inline]
    pub fn chart_of_account_id(mut self, chart_of_account_id: impl Into<Nullable<String>>) -> Self {
        self.chart_of_account_id = chart_of_account_id.into();
        self
    }

    /// Preenche `closing_days_before`.
    #[must_use]
    #[inline]
    pub fn closing_days_before(mut self, closing_days_before: impl Into<Nullable<i32>>) -> Self {
        self.closing_days_before = closing_days_before.into();
        self
    }

    /// Preenche `competence_date`.
    #[must_use]
    #[inline]
    pub fn competence_date(mut self, competence_date: impl Into<Nullable<String>>) -> Self {
        self.competence_date = competence_date.into();
        self
    }

    /// Preenche `cost_center_id`.
    #[must_use]
    #[inline]
    pub fn cost_center_id(mut self, cost_center_id: impl Into<Nullable<String>>) -> Self {
        self.cost_center_id = cost_center_id.into();
        self
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<Nullable<String>>) -> Self {
        self.description = description.into();
        self
    }

    /// Preenche `discount_deadline`.
    #[must_use]
    #[inline]
    pub fn discount_deadline(mut self, discount_deadline: impl Into<Nullable<String>>) -> Self {
        self.discount_deadline = discount_deadline.into();
        self
    }

    /// Preenche `discounted_amount`.
    #[must_use]
    #[inline]
    pub fn discounted_amount(mut self, discounted_amount: Decimal) -> Self {
        self.discounted_amount = Some(discounted_amount);
        self
    }

    /// Preenche `document_number`.
    #[must_use]
    #[inline]
    pub fn document_number(mut self, document_number: impl Into<Nullable<String>>) -> Self {
        self.document_number = document_number.into();
        self
    }

    /// Preenche `external_client_id`.
    #[must_use]
    #[inline]
    pub fn external_client_id(mut self, external_client_id: impl Into<Nullable<String>>) -> Self {
        self.external_client_id = external_client_id.into();
        self
    }

    /// Preenche `external_ref`.
    #[must_use]
    #[inline]
    pub fn external_ref(mut self, external_ref: impl Into<Nullable<String>>) -> Self {
        self.external_ref = external_ref.into();
        self
    }

    /// Preenche `fine_rate`.
    #[must_use]
    #[inline]
    pub fn fine_rate(mut self, fine_rate: impl Into<Nullable<Decimal>>) -> Self {
        self.fine_rate = fine_rate.into();
        self
    }

    /// Preenche `fine_type`.
    #[must_use]
    #[inline]
    pub fn fine_type(mut self, fine_type: impl Into<Nullable<PayFineType>>) -> Self {
        self.fine_type = fine_type.into();
        self
    }

    /// Preenche `interest_rate`.
    #[must_use]
    #[inline]
    pub fn interest_rate(mut self, interest_rate: impl Into<Nullable<Decimal>>) -> Self {
        self.interest_rate = interest_rate.into();
        self
    }

    /// Preenche `interest_type`.
    #[must_use]
    #[inline]
    pub fn interest_type(mut self, interest_type: impl Into<Nullable<PayInterestType>>) -> Self {
        self.interest_type = interest_type.into();
        self
    }

    /// Preenche `issue_date`.
    #[must_use]
    #[inline]
    pub fn issue_date(mut self, issue_date: impl Into<Nullable<NaiveDate>>) -> Self {
        self.issue_date = issue_date.into();
        self
    }

    /// Preenche `observation`.
    #[must_use]
    #[inline]
    pub fn observation(mut self, observation: impl Into<Nullable<String>>) -> Self {
        self.observation = observation.into();
        self
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }

    /// Preenche `payment_instructions`.
    #[must_use]
    #[inline]
    pub fn payment_instructions(
        mut self,
        payment_instructions: impl Into<Nullable<String>>,
    ) -> Self {
        self.payment_instructions = payment_instructions.into();
        self
    }

    /// Preenche `posting_date`.
    #[must_use]
    #[inline]
    pub fn posting_date(mut self, posting_date: impl Into<Nullable<NaiveDate>>) -> Self {
        self.posting_date = posting_date.into();
        self
    }

    /// Preenche `remind_email`.
    #[must_use]
    #[inline]
    pub fn remind_email(mut self, remind_email: bool) -> Self {
        self.remind_email = Some(remind_email);
        self
    }

    /// Preenche `remind_whatsapp`.
    #[must_use]
    #[inline]
    pub fn remind_whatsapp(mut self, remind_whatsapp: bool) -> Self {
        self.remind_whatsapp = Some(remind_whatsapp);
        self
    }
}

/// Campos obrigatórios de [`CreateReceivableBody`].
#[derive(Debug, Clone, PartialEq)]
pub struct CreateReceivableBodyRequired {
    /// Moeda ISO 4217 (3 letras maiúsculas, ex: `"BRL"`).
    pub currency: String,
    /// Wallet que receberá o crédito na baixa (Snowflake decimal).
    pub destination_wallet_id: String,
    /// Data de vencimento no formato `YYYY-MM-DD`.
    pub due_date: NaiveDate,
    /// Devedor (Snowflake decimal do `iam`).
    pub iam_person_id: String,
    /// Chave de idempotência da criação, gerada pelo formulário.
    ///
    /// Repetir a mesma chave devolve o título já criado em vez de criar outro:
    /// é o que sobrevive ao clique duplo e ao reenvio de rede. Obrigatória
    /// : sem ela a repetição criava um segundo título. Num
    /// parcelamento a chave vale para a chamada inteira e a repetição devolve
    /// o grupo, nunca uma parcela solta.
    /// A chave vale 30 dias; usada antes noutro tipo de criação (título a
    /// pagar contra a receber, título avulso contra parcelamento) é `409`
    /// `idempotency_key_reused`.
    pub idempotency_key: String,
    /// Valor original do título como string decimal.
    pub original_amount: Decimal,
}

/// Corpo da criação de um título a receber parcelado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateReceivableInstallmentBody {
    /// Campos-base do título (o `original_amount` é o total a parcelar).
    pub base: CreateReceivableBody,
    /// Configuração do parcelamento.
    pub config: InstallmentConfigBody,
}

impl CreateReceivableInstallmentBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(base: CreateReceivableBody, config: InstallmentConfigBody) -> Self {
        Self { base, config }
    }
}

/// Corpo de criação de uma **série de cobranças** recorrente.
///
/// Gera N títulos a receber de valor fixo (`base.original_amount`) espaçados
/// pela `frequency` entre `start_date` e `end_date` (término obrigatório). As
/// datas devem cair em ±10 anos da data atual, validado também no domínio do
/// `pay`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateReceivableSeriesBody {
    /// Campos-base do título (devedor, wallet, valor por ocorrência, etc.).
    pub base: CreateReceivableBody,
    /// Data de término (inclusiva) no formato `YYYY-MM-DD`, obrigatória.
    pub end_date: NaiveDate,
    /// Frequência: `"monthly"` | `"quarterly"` | `"semiannual"` | `"annual"`.
    pub frequency: PaySeriesFrequency,
    /// Nome da série (rótulo de negócio).
    pub name: String,
    /// Data da 1ª ocorrência no formato `YYYY-MM-DD`.
    pub start_date: NaiveDate,
}

impl CreateReceivableSeriesBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        base: CreateReceivableBody,
        end_date: NaiveDate,
        frequency: PaySeriesFrequency,
        name: impl Into<String>,
        start_date: NaiveDate,
    ) -> Self {
        Self {
            base,
            end_date,
            frequency,
            name: name.into(),
            start_date,
        }
    }
}

/// Corpo de `POST /v1/pay/recurrence/plans` - cria um plano de recorrência.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateRecurrencePlanBody {
    /// Valor fixo de cada ciclo (decimal string, `> 0` - ).
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Onde o ciclo ancora: `plan_day` (fechamento comum, ausente ⇒
    /// este) ou `subscription_day` (mês fluido: quem entrou em 14/07 paga em
    /// 14/08).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub anchor: Nullable<PayBillingAnchor>,
    /// Moeda ISO 4217.
    pub currency: String,
    /// Descrição livre.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
    /// Dia nominal de vencimento (1..=31; clamp de fim de mês na emissão).
    pub due_day: i32,
    /// Folga entre emissão e vencimento no mês fluido, em dias (0..=27).
    ///
    /// Ignorada quando a âncora é do plano, onde quem manda é o `due_day`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub due_lag_days: Nullable<i32>,
    /// Política de dia não útil: `advance` | `postpone` | `keep_date`
    /// (ausente ⇒ `advance`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub due_policy: Nullable<PayDuePolicy>,
    /// Dia nominal de emissão (1..=28).
    pub emission_day: i32,
    /// Valor fixo da primeira cobrança (decimal string). **Obrigatório** com
    /// `first_cycle_policy: "fixed"`, recusado fora dela.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub first_cycle_amount: Nullable<Decimal>,
    /// Piso de dias que faz a primeira cobrança existir (1..=27).
    /// **Obrigatório** com `first_cycle_policy: "skip_if_short"`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub first_cycle_min_days: Nullable<i32>,
    /// O que a **adesão** cobra quando cai no meio do período:
    /// `full` (ausente ⇒ este), `prorated`, `fixed` ou `skip_if_short`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub first_cycle_policy: Nullable<PayFirstCyclePolicy>,
    /// Frequência: `monthly` | `quarterly` | `semiannual` | `annual`
    /// (ausente ⇒ `monthly`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub frequency: Nullable<PaySeriesFrequency>,
    /// Métodos que o plano oferece, ao menos um e sem repetição: `pix` |
    /// `boleto` | `card`. A assinatura escolhe um na adesão.
    ///
    /// Assinatura de `card` exige um cartão do cofre (`saved_card_id`) e o
    /// ciclo debita o cartão na emissão.
    pub methods: Vec<PayAcquiringMethod>,
    /// Fidelidade em ciclos, de 0 a 120. Um pedido de
    /// cancelamento antes dela vale no fim dela. Ausente = sem fidelidade.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub min_cycles: Nullable<i32>,
    /// Nome de exibição do plano.
    pub name: String,
    /// E-mail 1 dia antes do vencimento (ausente ⇒ ligado).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub notify_due_soon: Nullable<bool>,
    /// E-mail no dia do vencimento (ausente ⇒ ligado).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub notify_due_today: Nullable<bool>,
    /// E-mail na emissão do ciclo (ausente ⇒ ligado).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub notify_on_emission: Nullable<bool>,
    /// E-mail 1 dia após o vencimento, se não pago (ausente ⇒ ligado).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub notify_overdue: Nullable<bool>,
    /// Organização dona (vazio = escopo tenant).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// Fase de preço: a partir do ciclo `from_cycle`, cada
    /// ciclo custa `amount`. Em ordem crescente, no máximo 12. Ausente =
    /// preço único. Ex.: R$ 100 no primeiro ano e R$ 150 depois é
    /// `amount = "100.00"` e `[{"from_cycle": 13, "amount": "150.00"}]`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price_steps: Option<Vec<PriceStepBody>>,
    /// A quantos dias DEPOIS do vencimento sai o aviso de atraso, se o ciclo
    /// segue em aberto: de 1 a 5 dias, cada um entre 1 e 30.
    /// Vazio ⇒ `[1]`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remind_days_after: Option<Vec<i32>>,
    /// A quantos dias ANTES do vencimento sai o aviso "vence em breve"
    /// : de 1 a 5 dias, cada um entre 1 e 30. Vazio ⇒ `[1]`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remind_days_before: Option<Vec<i32>>,
    /// Taxa de adesão (decimal string, `>= 0`), cobrada uma única vez no ato.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub setup_fee: Nullable<Decimal>,
    /// Perfil de split a aplicar por ciclo (a versão é fixada na adesão).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub split_profile_id: Nullable<String>,
    /// Período de teste em dias (0..=365). Durante ele a assinatura vale e a
    /// mensalidade não é cobrada.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub trial_days: Nullable<i32>,
}

impl CreateRecurrencePlanBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(required: CreateRecurrencePlanBodyRequired) -> Self {
        Self {
            amount: required.amount,
            currency: required.currency,
            due_day: required.due_day,
            emission_day: required.emission_day,
            methods: required.methods,
            name: required.name,
            anchor: Nullable::Absent,
            description: Nullable::Absent,
            due_lag_days: Nullable::Absent,
            due_policy: Nullable::Absent,
            first_cycle_amount: Nullable::Absent,
            first_cycle_min_days: Nullable::Absent,
            first_cycle_policy: Nullable::Absent,
            frequency: Nullable::Absent,
            min_cycles: Nullable::Absent,
            notify_due_soon: Nullable::Absent,
            notify_due_today: Nullable::Absent,
            notify_on_emission: Nullable::Absent,
            notify_overdue: Nullable::Absent,
            organization_id: Nullable::Absent,
            price_steps: None,
            remind_days_after: None,
            remind_days_before: None,
            setup_fee: Nullable::Absent,
            split_profile_id: Nullable::Absent,
            trial_days: Nullable::Absent,
        }
    }

    /// Preenche `anchor`.
    #[must_use]
    #[inline]
    pub fn anchor(mut self, anchor: impl Into<Nullable<PayBillingAnchor>>) -> Self {
        self.anchor = anchor.into();
        self
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<Nullable<String>>) -> Self {
        self.description = description.into();
        self
    }

    /// Preenche `due_lag_days`.
    #[must_use]
    #[inline]
    pub fn due_lag_days(mut self, due_lag_days: impl Into<Nullable<i32>>) -> Self {
        self.due_lag_days = due_lag_days.into();
        self
    }

    /// Preenche `due_policy`.
    #[must_use]
    #[inline]
    pub fn due_policy(mut self, due_policy: impl Into<Nullable<PayDuePolicy>>) -> Self {
        self.due_policy = due_policy.into();
        self
    }

    /// Preenche `first_cycle_amount`.
    #[must_use]
    #[inline]
    pub fn first_cycle_amount(mut self, first_cycle_amount: impl Into<Nullable<Decimal>>) -> Self {
        self.first_cycle_amount = first_cycle_amount.into();
        self
    }

    /// Preenche `first_cycle_min_days`.
    #[must_use]
    #[inline]
    pub fn first_cycle_min_days(mut self, first_cycle_min_days: impl Into<Nullable<i32>>) -> Self {
        self.first_cycle_min_days = first_cycle_min_days.into();
        self
    }

    /// Preenche `first_cycle_policy`.
    #[must_use]
    #[inline]
    pub fn first_cycle_policy(
        mut self,
        first_cycle_policy: impl Into<Nullable<PayFirstCyclePolicy>>,
    ) -> Self {
        self.first_cycle_policy = first_cycle_policy.into();
        self
    }

    /// Preenche `frequency`.
    #[must_use]
    #[inline]
    pub fn frequency(mut self, frequency: impl Into<Nullable<PaySeriesFrequency>>) -> Self {
        self.frequency = frequency.into();
        self
    }

    /// Preenche `min_cycles`.
    #[must_use]
    #[inline]
    pub fn min_cycles(mut self, min_cycles: impl Into<Nullable<i32>>) -> Self {
        self.min_cycles = min_cycles.into();
        self
    }

    /// Preenche `notify_due_soon`.
    #[must_use]
    #[inline]
    pub fn notify_due_soon(mut self, notify_due_soon: impl Into<Nullable<bool>>) -> Self {
        self.notify_due_soon = notify_due_soon.into();
        self
    }

    /// Preenche `notify_due_today`.
    #[must_use]
    #[inline]
    pub fn notify_due_today(mut self, notify_due_today: impl Into<Nullable<bool>>) -> Self {
        self.notify_due_today = notify_due_today.into();
        self
    }

    /// Preenche `notify_on_emission`.
    #[must_use]
    #[inline]
    pub fn notify_on_emission(mut self, notify_on_emission: impl Into<Nullable<bool>>) -> Self {
        self.notify_on_emission = notify_on_emission.into();
        self
    }

    /// Preenche `notify_overdue`.
    #[must_use]
    #[inline]
    pub fn notify_overdue(mut self, notify_overdue: impl Into<Nullable<bool>>) -> Self {
        self.notify_overdue = notify_overdue.into();
        self
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }

    /// Preenche `price_steps`.
    #[must_use]
    #[inline]
    pub fn price_steps(
        mut self,
        price_steps: impl IntoIterator<Item = impl Into<PriceStepBody>>,
    ) -> Self {
        self.price_steps = Some(price_steps.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `remind_days_after`.
    #[must_use]
    #[inline]
    pub fn remind_days_after(
        mut self,
        remind_days_after: impl IntoIterator<Item = impl Into<i32>>,
    ) -> Self {
        self.remind_days_after = Some(remind_days_after.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `remind_days_before`.
    #[must_use]
    #[inline]
    pub fn remind_days_before(
        mut self,
        remind_days_before: impl IntoIterator<Item = impl Into<i32>>,
    ) -> Self {
        self.remind_days_before = Some(remind_days_before.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `setup_fee`.
    #[must_use]
    #[inline]
    pub fn setup_fee(mut self, setup_fee: impl Into<Nullable<Decimal>>) -> Self {
        self.setup_fee = setup_fee.into();
        self
    }

    /// Preenche `split_profile_id`.
    #[must_use]
    #[inline]
    pub fn split_profile_id(mut self, split_profile_id: impl Into<Nullable<String>>) -> Self {
        self.split_profile_id = split_profile_id.into();
        self
    }

    /// Preenche `trial_days`.
    #[must_use]
    #[inline]
    pub fn trial_days(mut self, trial_days: impl Into<Nullable<i32>>) -> Self {
        self.trial_days = trial_days.into();
        self
    }
}

/// Campos obrigatórios de [`CreateRecurrencePlanBody`].
#[derive(Debug, Clone, PartialEq)]
pub struct CreateRecurrencePlanBodyRequired {
    /// Valor fixo de cada ciclo (decimal string, `> 0` - ).
    pub amount: Decimal,
    /// Moeda ISO 4217.
    pub currency: String,
    /// Dia nominal de vencimento (1..=31; clamp de fim de mês na emissão).
    pub due_day: i32,
    /// Dia nominal de emissão (1..=28).
    pub emission_day: i32,
    /// Métodos que o plano oferece, ao menos um e sem repetição: `pix` |
    /// `boleto` | `card`. A assinatura escolhe um na adesão.
    ///
    /// Assinatura de `card` exige um cartão do cofre (`saved_card_id`) e o
    /// ciclo debita o cartão na emissão.
    pub methods: Vec<PayAcquiringMethod>,
    /// Nome de exibição do plano.
    pub name: String,
}

/// Corpo de criação de uma **série de pagamentos** recorrente.
///
/// Gera N títulos a pagar de valor fixo (`base.amount`) espaçados pela
/// `frequency` entre `start_date` e `end_date` (término obrigatório). As datas
/// devem cair em ±10 anos da data atual - validado também no domínio do `pay`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateSeriesBody {
    /// Campos-base do título (credor, wallet, valor por ocorrência, etc.).
    pub base: CreatePayableBody,
    /// Data de término (inclusiva) no formato `YYYY-MM-DD` - obrigatória.
    pub end_date: NaiveDate,
    /// Frequência: `"monthly"` | `"quarterly"` | `"semiannual"` | `"annual"`.
    pub frequency: PaySeriesFrequency,
    /// Nome da série (rótulo de negócio).
    pub name: String,
    /// Data da 1ª ocorrência no formato `YYYY-MM-DD`.
    pub start_date: NaiveDate,
}

impl CreateSeriesBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        base: CreatePayableBody,
        end_date: NaiveDate,
        frequency: PaySeriesFrequency,
        name: impl Into<String>,
        start_date: NaiveDate,
    ) -> Self {
        Self {
            base,
            end_date,
            frequency,
            name: name.into(),
            start_date,
        }
    }
}

/// Corpo de criação de Pagamento a sócio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateSocioPaymentBody {
    /// Valor (decimal string, ex.: `"1500.00"`).
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Competência (`YYYY-MM-DD`).
    pub competence_date: NaiveDate,
    /// Chave de idempotência da criação, gerada pelo formulário.
    ///
    /// Repetir a mesma chave devolve o pagamento já lançado em vez de lançar
    /// outro: é o que sobrevive ao clique duplo e ao reenvio de rede, e o que
    /// impede o mesmo pró-labore de entrar duas vezes na base de INSS e IRRF.
    /// Ausente = sem proteção.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub idempotency_key: Nullable<String>,
    /// Observação.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub note: Nullable<String>,
    /// Organização dona (Snowflake decimal). Ausente = escopo tenant.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// Natureza do parceiro (ver enum).
    pub partner_kind: PaySocioPartnerKind,
    /// Nome do sócio/holding que recebe.
    pub partner_name: String,
    /// Natureza fiscal (ver enum).
    pub payment_kind: PaySocioPaymentKind,
}

impl CreateSocioPaymentBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        amount: Decimal,
        competence_date: NaiveDate,
        partner_kind: PaySocioPartnerKind,
        partner_name: impl Into<String>,
        payment_kind: PaySocioPaymentKind,
    ) -> Self {
        Self {
            amount,
            competence_date,
            partner_kind,
            partner_name: partner_name.into(),
            payment_kind,
            idempotency_key: Nullable::Absent,
            note: Nullable::Absent,
            organization_id: Nullable::Absent,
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

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }
}

/// Corpo de criação de Alíquota.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateTaxRateBody {
    /// Início da vigência (`YYYY-MM-DD`).
    pub effective_from: NaiveDate,
    /// Fim da vigência (`YYYY-MM-DD`). Ausente = vigência aberta.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub effective_to: Nullable<NaiveDate>,
    /// Modalidade (ver enum).
    pub modality: PayTaxModality,
    /// Observação.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub note: Nullable<String>,
    /// Organização dona (Snowflake decimal). Ausente = escopo tenant.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// Alíquota em % (decimal string, ex.: `"5"`).
    #[serde(with = "crate::wire::exact")]
    pub rate: Decimal,
    /// Imposto (ver enum).
    pub tax_kind: PayTaxKind,
}

impl CreateTaxRateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        effective_from: NaiveDate,
        modality: PayTaxModality,
        rate: Decimal,
        tax_kind: PayTaxKind,
    ) -> Self {
        Self {
            effective_from,
            modality,
            rate,
            tax_kind,
            effective_to: Nullable::Absent,
            note: Nullable::Absent,
            organization_id: Nullable::Absent,
        }
    }

    /// Preenche `effective_to`.
    #[must_use]
    #[inline]
    pub fn effective_to(mut self, effective_to: impl Into<Nullable<NaiveDate>>) -> Self {
        self.effective_to = effective_to.into();
        self
    }

    /// Preenche `note`.
    #[must_use]
    #[inline]
    pub fn note(mut self, note: impl Into<Nullable<String>>) -> Self {
        self.note = note.into();
        self
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }
}

/// Corpo de criação de wallet.
///
/// Uma wallet é a unidade de saldo: uma conta gráfica pode ter múltiplas
/// wallets (uma por par adquirente × moeda).
/// tenant_id NUNCA deve estar aqui.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateWalletBody {
    /// Moeda ISO 4217 (3 letras maiúsculas, ex: `"BRL"`, `"USD"`).
    pub currency: String,
    /// Adquirente (Snowflake decimal). O par `(provider_id, currency)` deve
    /// estar habilitado antes de criar a wallet.
    pub provider_id: String,
}

impl CreateWalletBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(currency: impl Into<String>, provider_id: impl Into<String>) -> Self {
        Self {
            currency: currency.into(),
            provider_id: provider_id.into(),
        }
    }
}

/// Resposta da EMISSÃO de cobrança: a cobrança mais o que só existe aqui.
///
/// A cobrança vem achatada (`flatten`), então quem já consumia `POST
/// /v1/pay/charges` continua lendo os mesmos campos na raiz. O que muda é o
/// acréscimo de `card_authentication`, presente só quando o emissor do cartão
/// exigiu 3-D Secure - nunca em `GET /v1/pay/charges/{id}`, porque é
/// credencial de uso único desta emissão e não estado da cobrança.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreatedChargeDto {
    /// Título a receber que esta cobrança baixa quando paga.
    pub accounts_receivable_id: String,
    /// Valor da cobrança, string decimal. Em `crypto` é o valor travado no
    /// ativo; o pedido em moeda fiduciária está em `crypto.fiat_amount`.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Carteira creditada quando a cobrança for paga.
    pub beneficiary_wallet_id: String,
    /// Linha digitável do boleto. Só em `boleto`.
    pub boleto_barcode: String,
    /// Endereço do boleto para impressão. Só em `boleto`.
    pub boleto_url: String,
    /// Detalhes de cartão - presente só quando `method = card`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card: Option<ChargeCardDetailsDto>,
    /// Por que a cobrança fechou sem pagamento, em código estável e nunca o
    /// texto do adquirente. Só em `failed`, `expired` e
    /// `canceled`, e só na consulta por id; `null` na cobrança viva ou paga,
    /// na fechada antes do registro do motivo e nas outras respostas.
    pub closure_reason: Option<PayChargeClosureReason>,
    /// Quando a cobrança foi emitida (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Ponta cripto: presente só quando `method = crypto`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crypto: Option<ChargeCryptoDetailsDto>,
    /// Moeda da cobrança: ISO 4217, ou o código do ativo em `crypto` (`XMR`,
    /// `BTC`, `LTC`, `DOGE`).
    pub currency: String,
    /// Vencimento do boleto (`YYYY-MM-DD`; `null` = sem vencimento).
    pub due_date: Option<NaiveDate>,
    /// Identificador ponta a ponta do Pix pago, atribuído pelo Banco Central.
    pub end_to_end_id: String,
    /// Até quando o instrumento aceita pagamento, como o adquirente declarou na
    /// emissão (RFC3339; `null` = não declarado). Não é o `due_date`: o
    /// vencimento é a data do documento e sobrevive ao pagamento em atraso; a
    /// validade é o instante em que o adquirente para de aceitar o Pix ou o
    /// boleto.
    pub expires_at: Option<DateTime<Utc>>,
    /// Identificador do cliente final no sistema do chamador (vazio = ausente).
    pub external_client_id: String,
    /// Identificador da cobrança no adquirente. É por ele que a conciliação encontra a
    /// cobrança do lado de lá.
    pub external_id: String,
    /// Referência do chamador informada na emissão, usada para idempotência.
    pub external_ref: String,
    /// Identificador da cobrança no Ferrazio.
    pub id: String,
    /// Forma de pagamento: `pix`, `boleto`, `card` ou `crypto`.
    pub method: PayAcquiringMethod,
    /// Anotação livre do chamador (vazio = ausente).
    pub observation: String,
    /// Organização dona da cobrança. Vazio quando ela nasceu no escopo do tenant.
    pub organization_id: String,
    /// CPF/CNPJ do pagador, só dígitos (vazio = não informado).
    pub payer_document: String,
    /// Nome do pagador informado na emissão (vazio = não informado). É metadado
    /// da cobrança: o pagador não é cliente cadastrado do Ferrazio.
    pub payer_name: String,
    /// Adquirente que emitiu, escolhido pelo roteamento. O cliente não o escolhe na
    /// emissão: ele sai da capacidade do provedor, da moeda, do método e da preferência
    /// da organização.
    pub provider_id: String,
    /// Código Pix copia e cola. Só em `pix`.
    pub qr_code: String,
    /// Se e como o adquirente desta cobrança estorna o método dela:
    /// `unsupported` | `full_only` | `full_or_partial`, declarado
    /// pelo adapter, a mesma resposta que o estorno confere antes de agir.
    /// Parcial só no cartão: outro método sai no máximo
    /// `full_only`.
    ///
    /// Diz o que o adquirente aceita, não se esta cobrança, no estado de hoje,
    /// pode ser estornada (isso é o `status`). Vem só na consulta por id;
    /// `null` nas outras respostas ou quando o provedor não tem adapter.
    pub refund_capability: Option<PayRefundCapability>,
    /// Perfil de split fixado na emissão.
    pub split_profile_id: String,
    /// Versão exata do perfil usada. É ela, e não a versão ativa de hoje, que explica
    /// como o dinheiro foi dividido: a liquidação reproduz esta versão, e mudar a regra
    /// depois não reescreve o passado.
    pub split_profile_version: i32,
    /// Situação da cobrança no ciclo de vida: `created`, `pending`, `authorized`,
    /// `paid`, `failed`, `expired`, `canceled`, `refunded` ou `chargedback`.
    pub status: PayChargeStatus,
    /// Perfil de split que dividiu o TÍTULO desta cobrança. Quando
    /// a divisão vem das partes do título, a cobrança nasce sem
    /// `split_profile_id`; este campo diz que houve split e qual perfil. Só na
    /// consulta por id e só quando `split_profile_id` está vazio; `null` sem
    /// título, com título sem parte de perfil ou nas outras respostas.
    pub title_split_profile_id: Option<String>,
    /// Versão do perfil que dividiu o título (par de `title_split_profile_id`).
    pub title_split_profile_version: Option<i32>,
    /// Última alteração da cobrança (RFC3339; `null` = nunca alterada).
    pub updated_at: Option<DateTime<Utc>>,
    /// Desafio do portador pendente. Presente ⇒ a cobrança está `pending` e só
    /// vira `paid` depois que o portador concluir o desafio no front.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card_authentication: Option<CardAuthenticationDto>,
}

/// Política de crédito do cliente.
/// Cada limiar `null` = regra desligada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct CreditPolicyDto {
    /// Piso de valor da regra combinada "valor X em atraso há Y dias" (decimal string).
    #[serde(default, with = "crate::wire::exact")]
    pub amount_for_days_floor: Option<Decimal>,
    /// Dias da regra combinada "valor X em atraso há Y dias".
    pub amount_for_days_over_days: Option<i32>,
    /// Teto de valor em aberto do cliente (decimal string).
    #[serde(default, with = "crate::wire::exact")]
    pub max_open_amount: Option<Decimal>,
    /// Atraso máximo tolerado (dias).
    pub max_overdue_days: Option<i32>,
}

/// Resultado da consulta de Política de crédito do escopo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreditPolicyLookupDto {
    /// `false` = nenhuma política em vigor, nem da organização nem da empresa.
    pub found: bool,
    /// Política vigente (`null` quando `found = false`).
    pub policy: Option<CreditPolicyDto>,
    /// C01 - de onde a política veio: `organization` (exceção desta
    /// organização) ou `tenant` (herdada da empresa). Vazio quando não há
    /// política nenhuma.
    pub scope: String,
}

/// Total por moeda (visão administrativa I16).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CurrencyTotalDto {
    /// Código ISO 4217.
    pub currency: String,
    /// Σ entradas no sistema.
    #[serde(with = "crate::wire::exact")]
    pub inflow: Decimal,
    /// Σ saídas do sistema.
    #[serde(with = "crate::wire::exact")]
    pub outflow: Decimal,
    /// Total sob gestão (`inflow − outflow`).
    #[serde(with = "crate::wire::exact")]
    pub tvl: Decimal,
}

/// Posição de crédito do cliente no escopo, numa moeda.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CustomerCreditDto {
    /// `false` = um título novo seria recusado agora.
    pub allowed: bool,
    /// Quanto ainda cabe no limite. `null` = sem limite.
    #[serde(default, with = "crate::wire::exact")]
    pub available: Option<Decimal>,
    /// Moeda da posição.
    pub currency: String,
    /// Limite que vale (da ficha ou da política). `null` = sem limite.
    #[serde(default, with = "crate::wire::exact")]
    pub limit: Option<Decimal>,
    /// Maior atraso em dias.
    pub max_overdue_days: i32,
    /// Por que seria recusado (vazio quando permitido).
    pub reason: String,
    /// Prazo de vencimento que a venda usa.
    pub receivable_due_days: Option<i32>,
    /// Total em aberto (decimal string).
    #[serde(with = "crate::wire::exact")]
    pub total_open: Decimal,
}

/// Contrato com parcelas e posição.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DebtContractDetailDto {
    /// Os termos do contrato.
    pub contract: DebtContractDto,
    /// As parcelas do cronograma, com os títulos e o pago de cada uma.
    pub installments: Vec<DebtInstallmentDto>,
    /// A posição de hoje, calculada dos títulos.
    pub position: DebtPositionDto,
}

/// Um contrato.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DebtContractDto {
    /// `price`, `sac` ou `bullet`.
    pub amortization_system: PayAmortizationSystem,
    /// Momento do cancelamento (RFC 3339); ausente enquanto vigente.
    pub cancelled_at: Option<DateTime<Utc>>,
    /// Momento do cadastro (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Membro que cadastrou o contrato.
    pub created_by_member_id: Option<String>,
    /// Moeda ISO 4217 do contrato.
    pub currency: String,
    /// Data da liberação (YYYY-MM-DD).
    pub disbursed_on: NaiveDate,
    /// Primeiro vencimento (YYYY-MM-DD).
    pub first_due_date: NaiveDate,
    /// Id do contrato.
    pub id: String,
    /// Número de parcelas mensais.
    pub installments: i32,
    /// Categoria dos títulos de juros, quando escolhida.
    pub interest_category_id: Option<String>,
    /// `loan` (empréstimo) ou `financing` (financiamento).
    pub kind: PayDebtKind,
    /// Credor (pessoa do IAM), favorecido dos títulos.
    pub lender_person_id: String,
    /// Nome dado ao contrato.
    pub name: String,
    /// Organização dona (ausente = contrato do tenant, sem organização).
    pub organization_id: Option<String>,
    /// Principal liberado (string decimal).
    #[serde(with = "crate::wire::exact")]
    pub principal: Decimal,
    /// Categoria dos títulos de amortização, quando escolhida.
    pub principal_category_id: Option<String>,
    /// Taxa em percentual, no período de `rate_period`.
    #[serde(with = "crate::wire::exact")]
    pub rate_percent: Decimal,
    /// `monthly` ou `annual`.
    pub rate_period: PayDebtRatePeriod,
    /// Número do contrato no banco, quando informado.
    pub reference: Option<String>,
    /// Carteira de onde as parcelas saem.
    pub source_wallet_id: String,
}

/// Página de contratos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DebtContractPageDto {
    /// Contratos desta página, mais novos primeiro.
    pub items: Vec<DebtContractDto>,
    /// Cursor da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for DebtContractPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for DebtContractPageDto {
    type Item = DebtContractDto;
    fn into_items(self) -> Vec<DebtContractDto> {
        self.items
    }
}

/// Contrato novo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DebtCreateBody {
    /// `price`, `sac` ou `bullet`.
    pub amortization_system: PayAmortizationSystem,
    /// Moeda ISO 4217 (default BRL).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub currency: Nullable<String>,
    /// Liberação (YYYY-MM-DD).
    pub disbursed_on: NaiveDate,
    /// Primeiro vencimento (YYYY-MM-DD).
    pub first_due_date: NaiveDate,
    /// Parcelas mensais (1..480).
    pub installments: i32,
    /// Categoria dos títulos de juros (de contas a pagar).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub interest_category_id: Nullable<String>,
    /// `loan` (empréstimo) ou `financing` (financiamento).
    pub kind: PayDebtKind,
    /// Credor (pessoa do IAM), favorecido dos títulos.
    pub lender_person_id: String,
    /// Nome (até 120).
    pub name: String,
    /// Organização dona (ausente = a da sessão).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// Principal (string decimal, até 2 casas).
    #[serde(with = "crate::wire::exact")]
    pub principal: Decimal,
    /// Categoria dos títulos de amortização (de contas a pagar).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub principal_category_id: Nullable<String>,
    /// Taxa em percentual.
    #[serde(with = "crate::wire::exact")]
    pub rate_percent: Decimal,
    /// `monthly` ou `annual`.
    pub rate_period: PayDebtRatePeriod,
    /// Número do contrato no banco (até 64).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub reference: Nullable<String>,
    /// Carteira de onde as parcelas saem (mesma moeda do contrato).
    pub source_wallet_id: String,
}

impl DebtCreateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(required: DebtCreateBodyRequired) -> Self {
        Self {
            amortization_system: required.amortization_system,
            disbursed_on: required.disbursed_on,
            first_due_date: required.first_due_date,
            installments: required.installments,
            kind: required.kind,
            lender_person_id: required.lender_person_id,
            name: required.name,
            principal: required.principal,
            rate_percent: required.rate_percent,
            rate_period: required.rate_period,
            source_wallet_id: required.source_wallet_id,
            currency: Nullable::Absent,
            interest_category_id: Nullable::Absent,
            organization_id: Nullable::Absent,
            principal_category_id: Nullable::Absent,
            reference: Nullable::Absent,
        }
    }

    /// Preenche `currency`.
    #[must_use]
    #[inline]
    pub fn currency(mut self, currency: impl Into<Nullable<String>>) -> Self {
        self.currency = currency.into();
        self
    }

    /// Preenche `interest_category_id`.
    #[must_use]
    #[inline]
    pub fn interest_category_id(
        mut self,
        interest_category_id: impl Into<Nullable<String>>,
    ) -> Self {
        self.interest_category_id = interest_category_id.into();
        self
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }

    /// Preenche `principal_category_id`.
    #[must_use]
    #[inline]
    pub fn principal_category_id(
        mut self,
        principal_category_id: impl Into<Nullable<String>>,
    ) -> Self {
        self.principal_category_id = principal_category_id.into();
        self
    }

    /// Preenche `reference`.
    #[must_use]
    #[inline]
    pub fn reference(mut self, reference: impl Into<Nullable<String>>) -> Self {
        self.reference = reference.into();
        self
    }
}

/// Campos obrigatórios de [`DebtCreateBody`].
#[derive(Debug, Clone, PartialEq)]
pub struct DebtCreateBodyRequired {
    /// `price`, `sac` ou `bullet`.
    pub amortization_system: PayAmortizationSystem,
    /// Liberação (YYYY-MM-DD).
    pub disbursed_on: NaiveDate,
    /// Primeiro vencimento (YYYY-MM-DD).
    pub first_due_date: NaiveDate,
    /// Parcelas mensais (1..480).
    pub installments: i32,
    /// `loan` (empréstimo) ou `financing` (financiamento).
    pub kind: PayDebtKind,
    /// Credor (pessoa do IAM), favorecido dos títulos.
    pub lender_person_id: String,
    /// Nome (até 120).
    pub name: String,
    /// Principal (string decimal, até 2 casas).
    pub principal: Decimal,
    /// Taxa em percentual.
    pub rate_percent: Decimal,
    /// `monthly` ou `annual`.
    pub rate_period: PayDebtRatePeriod,
    /// Carteira de onde as parcelas saem (mesma moeda do contrato).
    pub source_wallet_id: String,
}

/// Geração dos títulos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct DebtGenerateBody {
    /// Gera as parcelas que vencem até esta data, inclusive (YYYY-MM-DD);
    /// ausente = todas.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub through: Nullable<NaiveDate>,
}

impl DebtGenerateBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            through: Nullable::Absent,
        }
    }

    /// Preenche `through`.
    #[must_use]
    #[inline]
    pub fn through(mut self, through: impl Into<Nullable<NaiveDate>>) -> Self {
        self.through = through.into();
        self
    }
}

/// Uma parcela com os títulos e o pago.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DebtInstallmentDto {
    /// Parte da parcela que abate o principal (string decimal).
    #[serde(with = "crate::wire::exact")]
    pub amortization: Decimal,
    /// Saldo devedor depois de paga esta parcela (string decimal).
    #[serde(with = "crate::wire::exact")]
    pub balance_after: Decimal,
    /// Vencimento (YYYY-MM-DD).
    pub due_date: NaiveDate,
    /// Parte da parcela que é juro (string decimal).
    #[serde(with = "crate::wire::exact")]
    pub interest: Decimal,
    /// Número da parcela, a partir de 1.
    pub number: i32,
    /// Valor da parcela: amortização mais juros (string decimal).
    #[serde(with = "crate::wire::exact")]
    pub total: Decimal,
    /// Quanto dos juros já foi pago (string decimal).
    #[serde(with = "crate::wire::exact")]
    pub interest_paid: Decimal,
    /// Título a pagar dos juros, depois de gerado.
    pub interest_payable_id: Option<String>,
    /// Quanto da amortização já foi pago (string decimal).
    #[serde(with = "crate::wire::exact")]
    pub principal_paid: Decimal,
    /// Título a pagar da amortização, depois de gerado.
    pub principal_payable_id: Option<String>,
}

/// Títulos gerados.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DebtPayablesGeneratedDto {
    /// Títulos criados nesta chamada.
    pub created: i32,
    /// O contrato depois da geração, com os títulos de cada parcela.
    pub detail: DebtContractDetailDto,
}

/// Posição consolidada de uma moeda.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DebtPortfolioDto {
    /// Moeda ISO 4217 da posição.
    pub currency: String,
    /// Os contratos ativos nesta moeda, cada um com a sua posição.
    pub items: Vec<DebtPortfolioItemDto>,
    /// Soma dos juros a vencer (string decimal).
    #[serde(with = "crate::wire::exact")]
    pub total_interest_remaining: Decimal,
    /// Soma dos saldos devedores (string decimal).
    #[serde(with = "crate::wire::exact")]
    pub total_outstanding: Decimal,
    /// WACC, fração ao ano (só com o capital próprio informado).
    #[serde(default, with = "crate::wire::exact")]
    pub wacc: Option<Decimal>,
    /// Custo médio ponderado da dívida, fração ao ano (ausente sem saldo).
    #[serde(default, with = "crate::wire::exact")]
    pub weighted_cost_of_debt: Option<Decimal>,
}

/// Um contrato na posição consolidada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DebtPortfolioItemDto {
    /// Os termos do contrato.
    pub contract: DebtContractDto,
    /// A posição de hoje deste contrato.
    pub position: DebtPositionDto,
}

/// Posição de um contrato hoje.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DebtPositionDto {
    /// Fração ao ano, efetiva.
    #[serde(with = "crate::wire::exact")]
    pub annual_rate: Decimal,
    /// Vencimento da última parcela (YYYY-MM-DD).
    pub final_due_date: Option<NaiveDate>,
    /// Juros já pagos (string decimal).
    #[serde(with = "crate::wire::exact")]
    pub interest_paid: Decimal,
    /// Juros ainda a vencer nas parcelas em aberto (string decimal).
    #[serde(with = "crate::wire::exact")]
    pub interest_remaining: Decimal,
    /// Fração ao mês.
    #[serde(with = "crate::wire::exact")]
    pub monthly_rate: Decimal,
    /// Valor da próxima parcela em aberto; ausente com tudo quitado.
    #[serde(default, with = "crate::wire::exact")]
    pub next_due_amount: Option<Decimal>,
    /// Vencimento da próxima parcela em aberto (YYYY-MM-DD); ausente com tudo quitado.
    pub next_due_date: Option<NaiveDate>,
    /// Parcelas ainda não quitadas.
    pub open_installments: i32,
    /// Saldo devedor.
    #[serde(with = "crate::wire::exact")]
    pub outstanding: Decimal,
    /// Parcelas vencidas e não quitadas.
    pub overdue_installments: i32,
    /// Principal já pago (string decimal).
    #[serde(with = "crate::wire::exact")]
    pub principal_paid: Decimal,
}

/// Cronograma simulado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DebtScheduleDto {
    /// As parcelas, em ordem de vencimento.
    pub rows: Vec<DebtScheduleRowDto>,
    /// Soma dos juros de todas as parcelas (string decimal).
    #[serde(with = "crate::wire::exact")]
    pub total_interest: Decimal,
    /// Soma de todas as parcelas: principal mais juros (string decimal).
    #[serde(with = "crate::wire::exact")]
    pub total_paid: Decimal,
}

/// Uma linha do cronograma.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DebtScheduleRowDto {
    /// Parte da parcela que abate o principal (string decimal).
    #[serde(with = "crate::wire::exact")]
    pub amortization: Decimal,
    /// Saldo devedor depois de paga esta parcela (string decimal).
    #[serde(with = "crate::wire::exact")]
    pub balance_after: Decimal,
    /// Vencimento (YYYY-MM-DD).
    pub due_date: NaiveDate,
    /// Parte da parcela que é juro (string decimal).
    #[serde(with = "crate::wire::exact")]
    pub interest: Decimal,
    /// Número da parcela, a partir de 1.
    pub number: i32,
    /// Valor da parcela: amortização mais juros (string decimal).
    #[serde(with = "crate::wire::exact")]
    pub total: Decimal,
}

/// Termos financeiros comuns ao cadastro e à simulação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DebtSimulateBody {
    /// `price`, `sac` ou `bullet`.
    pub amortization_system: PayAmortizationSystem,
    /// Liberação (YYYY-MM-DD).
    pub disbursed_on: NaiveDate,
    /// Primeiro vencimento (YYYY-MM-DD), depois da liberação.
    pub first_due_date: NaiveDate,
    /// Parcelas mensais (1..480).
    pub installments: i32,
    /// Principal (string decimal, até 2 casas).
    #[serde(with = "crate::wire::exact")]
    pub principal: Decimal,
    /// Taxa em percentual (1.5 = 1,5%).
    #[serde(with = "crate::wire::exact")]
    pub rate_percent: Decimal,
    /// `monthly` ou `annual` (a anual vira mensal equivalente composta).
    pub rate_period: PayDebtRatePeriod,
}

impl DebtSimulateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(required: DebtSimulateBodyRequired) -> Self {
        Self {
            amortization_system: required.amortization_system,
            disbursed_on: required.disbursed_on,
            first_due_date: required.first_due_date,
            installments: required.installments,
            principal: required.principal,
            rate_percent: required.rate_percent,
            rate_period: required.rate_period,
        }
    }
}

/// Campos obrigatórios de [`DebtSimulateBody`].
#[derive(Debug, Clone, PartialEq)]
pub struct DebtSimulateBodyRequired {
    /// `price`, `sac` ou `bullet`.
    pub amortization_system: PayAmortizationSystem,
    /// Liberação (YYYY-MM-DD).
    pub disbursed_on: NaiveDate,
    /// Primeiro vencimento (YYYY-MM-DD), depois da liberação.
    pub first_due_date: NaiveDate,
    /// Parcelas mensais (1..480).
    pub installments: i32,
    /// Principal (string decimal, até 2 casas).
    pub principal: Decimal,
    /// Taxa em percentual (1.5 = 1,5%).
    pub rate_percent: Decimal,
    /// `monthly` ou `annual` (a anual vira mensal equivalente composta).
    pub rate_period: PayDebtRatePeriod,
}

/// Corpo de decisão sobre uma etapa de uma instância de aprovação. Quem decide é o member autenticado (resolvido na API).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DecideBody {
    /// Comentário opcional.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub comment: Nullable<String>,
    /// `approve` | `reject`.
    pub decision: PayApprovalDecision,
}

impl DecideBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(decision: PayApprovalDecision) -> Self {
        Self {
            decision,
            comment: Nullable::Absent,
        }
    }

    /// Preenche `comment`.
    #[must_use]
    #[inline]
    pub fn comment(mut self, comment: impl Into<Nullable<String>>) -> Self {
        self.comment = comment.into();
        self
    }
}

/// Resultado da remoção.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DeleteAcquirerPinDto {
    /// `false` quando não havia fixação.
    pub deleted: bool,
}

/// Resultado de remoção de fluxo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DeleteApprovalFlowResultDto {
    /// `true` se removido.
    pub deleted: bool,
}

/// Resultado do arquivamento de uma conta bancária.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DeleteBankAccountResultDto {
    /// `true` se arquivada.
    pub deleted: bool,
}

/// Resultado de remoção de unidade de negócio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DeleteBusinessUnitResultDto {
    /// `true` se removida.
    pub deleted: bool,
}

/// Resultado de remoção de categoria.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DeleteCategoryResultDto {
    /// `true` se removida.
    pub deleted: bool,
}

/// Resultado de remoção de Instrução de cobrança.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DeleteChargeInstructionResultDto {
    /// `true` se removida.
    pub deleted: bool,
}

/// Resultado de remoção de Condição de cobrança.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DeleteChargeTermsTemplateResultDto {
    /// `true` se removida.
    pub deleted: bool,
}

/// Resultado de remoção de agenda de envio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DeleteFiscalDispatchScheduleResultDto {
    /// `true` se removida.
    pub deleted: bool,
}

/// Resultado de remoção de plano fiscal.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DeleteFiscalPlanResultDto {
    /// `true` se removido.
    pub deleted: bool,
}

/// Resultado da remoção.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DeleteMethodDiscountDto {
    /// `false` quando não havia regra.
    pub deleted: bool,
}

/// Resultado de remoção de Condição de pagamento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DeletePaymentConditionResultDto {
    /// `true` se removida.
    pub deleted: bool,
}

/// Resultado de remoção de alçada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DeleteRolePaymentLimitResultDto {
    /// `true` se removida.
    pub deleted: bool,
}

/// Resultado de remoção de pagamento a sócio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DeleteSocioPaymentResultDto {
    /// `true` se removido.
    pub deleted: bool,
}

/// Resultado de remoção de alíquota.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DeleteTaxRateResultDto {
    /// `true` se removida.
    pub deleted: bool,
}

/// DRE simples do mês corrente (Grupo A).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DreCurrentDto {
    /// Moeda do somatório.
    pub currency: String,
    /// Σ despesa.
    #[serde(with = "crate::wire::exact")]
    pub expense: Decimal,
    /// Timestamp de geração (RFC 3339 UTC).
    pub generated_at: DateTime<Utc>,
    /// Mês em `YYYY-MM`.
    pub month: String,
    /// `revenue − expense`.
    #[serde(with = "crate::wire::exact")]
    pub result: Decimal,
    /// Σ receita.
    #[serde(with = "crate::wire::exact")]
    pub revenue: Decimal,
}

/// Conta gráfica.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FinancialAccountDto {
    /// Papel contábil (`customer`, `beneficiary`, `platform`, `fee`, `escrow`, `reserve`, `external`).
    pub account_role: PayAccountRole,
    /// Criação (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Pessoa dona (`iam`).
    pub iam_person_id: String,
    /// Snowflake.
    pub id: String,
    /// Conta padrão da pessoa.
    pub is_default: bool,
    /// Conta interna da própria organização (Wallet de Origem/Destino).
    pub is_internal: bool,
    /// Gerenciada vs integração de terceiro.
    pub managed: bool,
    /// Nome.
    pub name: String,
    /// Organização dona (vazio = escopo tenant).
    pub organization_id: String,
    /// Estado (`active`, `suspended`, `closed`).
    pub status: PayFinancialAccountStatus,
}

/// Lista paginada de contas gráficas (envelope keyset).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FinancialAccountsListDto {
    /// Contas da página.
    pub items: Vec<FinancialAccountDto>,
    /// Cursor opaco da próxima página (vazio = última página).
    pub next_page_token: String,
}

impl crate::Page for FinancialAccountsListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for FinancialAccountsListDto {
    type Item = FinancialAccountDto;
    fn into_items(self) -> Vec<FinancialAccountDto> {
        self.items
    }
}

/// Operação financeira (resposta canônica).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FinancialOperationDto {
    /// Criação (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Descrição livre.
    pub description: String,
    /// Snowflake da operação.
    pub id: String,
    /// Chave idempotente reconhecida.
    pub idempotency_key: String,
    /// Tipo (`deposit`/`payout`/`reversal`/…).
    pub operation_type: PayOperationType,
    /// Organização dona (vazio = escopo tenant).
    pub organization_id: String,
    /// ID da entidade de origem, Snowflake decimal em texto; `null` = sem
    /// origem. Texto porque passa de 2^53 e o `JSON.parse` comum arredondaria.
    pub reference_id: Option<String>,
    /// Origem (`accounts_receivable`/…) ou vazio.
    pub reference_kind: String,
    /// Descrição legível do documento de origem (vazio = não resolvido).
    pub reference_label: String,
    /// Operação original estornada (vazio se `operation_type != reversal`).
    pub reversal_of: String,
    /// Estado (`pending`/`processing`/`success`/`failed`/`reversed`).
    pub status: PayOperationStatus,
    /// Última transição de status (RFC3339, `null` se nunca alterada).
    pub updated_at: Option<DateTime<Utc>>,
}

/// Snapshot da posição financeira (Grupo A).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FinancialPositionDto {
    /// Saldo por wallet do escopo.
    pub cash_by_wallet: Vec<WalletBalanceLineDto>,
    /// Moeda do somatório.
    pub currency: String,
    /// Timestamp de geração (RFC 3339 UTC).
    pub generated_at: DateTime<Utc>,
    /// `cash + recv − pay`.
    #[serde(with = "crate::wire::exact")]
    pub liquid: Decimal,
    /// Σ AP aberto no escopo.
    #[serde(with = "crate::wire::exact")]
    pub payable_open: Decimal,
    /// Σ AR aberto no escopo.
    #[serde(with = "crate::wire::exact")]
    pub receivable_open: Decimal,
}

/// Configuração financeira de atraso.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FinancialSettingsDto {
    /// - adquirente escolhido pelo lojista (Snowflake decimal).
    /// String vazia = sem escolha (o roteamento usa o capaz de menor id).
    pub acquiring_provider_id: String,
    /// Conta de descontos obtidos.
    pub ap_discount_chart_account_id: String,
    /// Conta de juros pagos.
    pub ap_interest_chart_account_id: String,
    /// Conta de descontos concedidos.
    pub ar_discount_chart_account_id: String,
    /// Conta de juros recebidos (vazio = não configurada).
    pub ar_interest_chart_account_id: String,
    /// chargeback); `keep` deixa com ele, e o lojista assume o custo.
    pub commission_on_return: String,
    /// Dias de carência antes de aplicar multa/juros.
    pub grace_days: i32,
    /// - o que fazer quando o pagamento não cobre principal + encargo:
    /// `require_full` (só quita cobrindo os dois) ou `freeze_at_payment` (quita
    /// o principal; o encargo apurado fica em aberto e para de crescer).
    pub late_charge_policy: PayLateChargePolicy,
    /// Multa única em % (decimal string).
    #[serde(with = "crate::wire::exact")]
    pub late_fine_percent: Decimal,
    /// Juros de mora em %/mês (decimal string).
    #[serde(with = "crate::wire::exact")]
    pub late_interest_monthly_percent: Decimal,
    /// C01 - de onde vêm estes valores: `organization` (esta organização tem
    /// configuração própria) ou `tenant` (herdados da empresa toda). Gravar
    /// enquanto é `tenant` **cria** uma exceção desta organização.
    pub scope: String,
}

/// O que a adesão cobra no ato.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FirstChargeDto {
    /// Total no ato (ciclo + taxa). `null` = nada a cobrar na adesão.
    #[serde(default, with = "crate::wire::exact")]
    pub charge_amount: Option<Decimal>,
    /// Dias cobertos, só em `prorated` (0 nos demais).
    pub covered_days: i32,
    /// Só a mensalidade. `null` = mensalidade não cobrada na adesão.
    #[serde(default, with = "crate::wire::exact")]
    pub cycle_amount: Option<Decimal>,
    /// `full` | `prorated` | `fixed` | `trial` | `skipped`.
    pub kind: PayFirstChargeKind,
    /// Taxa de adesão embutida (`"0"` = sem taxa).
    #[serde(with = "crate::wire::exact")]
    pub setup_fee: Decimal,
}

/// Um envio da agenda.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FiscalDispatchRunDto {
    /// Mês enviado (`AAAA-MM`).
    pub competence: String,
    /// Notas no pacote (com `sent`).
    pub documents: i32,
    /// Motivo, vazio sem falha: `too_many_documents` | `too_large` |
    /// `package_dead` | `package_timeout` | `unavailable` | `no_fiscal` |
    /// `cancelled`.
    pub failure: String,
    /// Dia do envio em São Paulo (`AAAA-MM-DD`).
    pub run_date: NaiveDate,
    /// Quando o e-mail foi entregue para envio (RFC3339; `null` = não enviado).
    pub sent_at: Option<DateTime<Utc>>,
    /// `waiting` | `sent` | `failed` | `dead`.
    pub status: PayFiscalDispatchStatus,
}

/// Agenda de envio ao contador.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FiscalDispatchScheduleDto {
    /// Nome do contador/escritório destinatário.
    pub accountant_name: String,
    /// Agenda ativa.
    pub active: bool,
    /// Criação (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Documentos enviados: `xml_package` (pacote de XMLs do mês anterior).
    pub document_kinds: Vec<PayFiscalDocumentKind>,
    /// Snowflake.
    pub id: String,
    /// O último envio. `null` = nenhum dia marcado chegou ainda.
    pub last_run: Option<FiscalDispatchRunDto>,
    /// Observação (vazio = sem).
    pub note: String,
    /// Organização dona (vazio = escopo tenant).
    pub organization_id: String,
    /// E-mails destinatários.
    pub recipient_emails: Vec<String>,
    /// Dias do mês em que o envio ocorre (1..=31).
    pub send_days: Vec<i32>,
    /// Última atualização (`null` = nunca).
    pub updated_at: Option<DateTime<Utc>>,
}

/// Lista paginada de agendas de envio ao contador.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FiscalDispatchSchedulesListDto {
    /// Agendas da página atual.
    pub items: Vec<FiscalDispatchScheduleDto>,
    /// Cursor opaco da próxima página (`""` = última página).
    pub next_page_token: String,
}

impl crate::Page for FiscalDispatchSchedulesListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for FiscalDispatchSchedulesListDto {
    type Item = FiscalDispatchScheduleDto;
    fn into_items(self) -> Vec<FiscalDispatchScheduleDto> {
        self.items
    }
}

/// Corpo de fechamento/reabertura de período fiscal. `organization_id` opcional refina o escopo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FiscalPeriodBody {
    /// Mês da competência (1-12).
    pub month: i32,
    /// Organização dona (Snowflake decimal). Ausente = organização ativa da
    /// requisição (`X-Organization-Id`). Não existe período da empresa toda:
    /// sem organização ativa o `pay` recusa.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// Ano da competência (ex.: 2026).
    pub year: i32,
}

impl FiscalPeriodBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(month: i32, year: i32) -> Self {
        Self {
            month,
            year,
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

/// Período fiscal (fechamento de competência por organização - ).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FiscalPeriodDto {
    /// Último fechamento (RFC3339; `null` se nunca fechado).
    pub closed_at: Option<DateTime<Utc>>,
    /// Membro que fechou (vazio se ausente).
    pub closed_by_member_id: String,
    /// Término do intervalo (`YYYY-MM-DD`; `null` = período mensal).
    pub end_date: Option<NaiveDate>,
    /// Snowflake.
    pub id: String,
    /// Mês da competência (1-12).
    pub month: i32,
    /// Rótulo do período por intervalo (vazio = período mensal).
    pub name: String,
    /// Organização dona (vazio = escopo tenant).
    pub organization_id: String,
    /// Última reabertura (RFC3339; `null` se nunca reaberto).
    pub reopened_at: Option<DateTime<Utc>>,
    /// Membro que reabriu (vazio se ausente).
    pub reopened_by_member_id: String,
    /// Início do intervalo (`YYYY-MM-DD`; `null` = período mensal).
    pub start_date: Option<NaiveDate>,
    /// Estado (`open`, `closed`).
    pub status: PayFiscalPeriodStatus,
    /// Ano da competência.
    pub year: i32,
}

/// Lista paginada de períodos fiscais (envelope keyset).
///
/// Forma canônica `{ items, next_page_token }`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FiscalPeriodsListDto {
    /// Períodos fiscais da página (mais recentes primeiro).
    pub items: Vec<FiscalPeriodDto>,
    /// Cursor opaco da próxima página (vazio = última página).
    pub next_page_token: String,
}

impl crate::Page for FiscalPeriodsListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for FiscalPeriodsListDto {
    type Item = FiscalPeriodDto;
    fn into_items(self) -> Vec<FiscalPeriodDto> {
        self.items
    }
}

/// Plano fiscal.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FiscalPlanDto {
    /// Plano vigente hoje.
    pub active: bool,
    /// Criação (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Início da vigência (`YYYY-MM-DD`).
    pub effective_from: NaiveDate,
    /// Fim da vigência (`YYYY-MM-DD`; vazio = aberta).
    pub effective_to: String,
    /// Snowflake.
    pub id: String,
    /// Observação (vazio = sem).
    pub note: String,
    /// Organização dona (vazio = escopo tenant).
    pub organization_id: String,
    /// Regime: `mei` | `simples_nacional` | `lucro_presumido` | `lucro_real` | `ltda`.
    pub regime: PayTaxRegime,
    /// **Inscrição Estadual** do emitente, só dígitos (vazio = isenta/não
    /// informada). Consumida pela emissão de DF-e.
    pub state_registration: String,
    /// Última atualização (`null` = nunca).
    pub updated_at: Option<DateTime<Utc>>,
}

/// Lista de planos fiscais (envelope de paginação por cursor).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FiscalPlansListDto {
    /// Planos fiscais da página atual.
    pub items: Vec<FiscalPlanDto>,
    /// Cursor opaco da próxima página (`next_page_token`). Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for FiscalPlansListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for FiscalPlansListDto {
    type Item = FiscalPlanDto;
    fn into_items(self) -> Vec<FiscalPlanDto> {
        self.items
    }
}

/// Corpo do cadastro de um bem.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FixedAssetCreateBody {
    /// Depreciação acumulada (natureza `asset`, redutora).
    pub accumulated_account_id: String,
    /// Data de aquisição `AAAA-MM-DD`.
    pub acquisition_date: NaiveDate,
    /// Conta do bem (natureza `asset`).
    pub asset_account_id: String,
    /// Código único no tenant.
    pub code: String,
    /// Custo, decimal com até 2 casas.
    #[serde(with = "crate::wire::exact")]
    pub cost: Decimal,
    /// Centro de custo da despesa.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cost_center_id: Nullable<String>,
    /// Moeda ISO 4217, default BRL.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub currency: Nullable<String>,
    /// Despesa de depreciação (natureza `expense`).
    pub expense_account_id: String,
    /// Início de uso `AAAA-MM-DD`; a depreciação começa no mês dele.
    pub in_service_date: NaiveDate,
    /// Nome do bem.
    pub name: String,
    /// Organização dona. Ausente = a da sessão.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// Valor residual, default 0; menor que o custo.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub residual_value: Nullable<Decimal>,
    /// Vida útil em meses (1 a 1200).
    pub useful_life_months: i32,
}

impl FixedAssetCreateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(required: FixedAssetCreateBodyRequired) -> Self {
        Self {
            accumulated_account_id: required.accumulated_account_id,
            acquisition_date: required.acquisition_date,
            asset_account_id: required.asset_account_id,
            code: required.code,
            cost: required.cost,
            expense_account_id: required.expense_account_id,
            in_service_date: required.in_service_date,
            name: required.name,
            useful_life_months: required.useful_life_months,
            cost_center_id: Nullable::Absent,
            currency: Nullable::Absent,
            organization_id: Nullable::Absent,
            residual_value: Nullable::Absent,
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

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }

    /// Preenche `residual_value`.
    #[must_use]
    #[inline]
    pub fn residual_value(mut self, residual_value: impl Into<Nullable<Decimal>>) -> Self {
        self.residual_value = residual_value.into();
        self
    }
}

/// Campos obrigatórios de [`FixedAssetCreateBody`].
#[derive(Debug, Clone, PartialEq)]
pub struct FixedAssetCreateBodyRequired {
    /// Depreciação acumulada (natureza `asset`, redutora).
    pub accumulated_account_id: String,
    /// Data de aquisição `AAAA-MM-DD`.
    pub acquisition_date: NaiveDate,
    /// Conta do bem (natureza `asset`).
    pub asset_account_id: String,
    /// Código único no tenant.
    pub code: String,
    /// Custo, decimal com até 2 casas.
    pub cost: Decimal,
    /// Despesa de depreciação (natureza `expense`).
    pub expense_account_id: String,
    /// Início de uso `AAAA-MM-DD`; a depreciação começa no mês dele.
    pub in_service_date: NaiveDate,
    /// Nome do bem.
    pub name: String,
    /// Vida útil em meses (1 a 1200).
    pub useful_life_months: i32,
}

/// Bem apagado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FixedAssetDeletedDto {
    /// Bem.
    pub id: String,
}

/// Um mês lançado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FixedAssetDepreciationDto {
    /// Valor.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Quando entrou (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Operação no razão.
    pub financial_operation_id: String,
    /// Mês `AAAA-MM`.
    pub period: String,
}

/// Bem com os meses lançados.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FixedAssetDetailDto {
    /// O bem.
    pub asset: FixedAssetDto,
    /// Meses lançados, do mais antigo ao mais novo.
    pub depreciations: Vec<FixedAssetDepreciationDto>,
}

/// Corpo da baixa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FixedAssetDisposeBody {
    /// Conta de despesa que recebe o valor contábil restante.
    pub disposal_account_id: String,
    /// Data da baixa `AAAA-MM-DD`; depois do último mês lançado.
    pub disposed_on: NaiveDate,
    /// Motivo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub reason: Nullable<String>,
}

impl FixedAssetDisposeBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(disposal_account_id: impl Into<String>, disposed_on: NaiveDate) -> Self {
        Self {
            disposal_account_id: disposal_account_id.into(),
            disposed_on,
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

/// Resultado da baixa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FixedAssetDisposeDto {
    /// O bem baixado.
    pub asset: FixedAssetDto,
    /// Meses que faltavam e entraram antes da baixa.
    pub catch_up: FixedAssetRunDto,
}

/// Um bem com a posição de depreciação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FixedAssetDto {
    /// Depreciação lançada até agora.
    #[serde(with = "crate::wire::exact")]
    pub accumulated: Decimal,
    /// Depreciação acumulada.
    pub accumulated_account_id: String,
    /// Aquisição `AAAA-MM-DD`.
    pub acquisition_date: NaiveDate,
    /// Conta do bem.
    pub asset_account_id: String,
    /// Custo menos a acumulada.
    #[serde(with = "crate::wire::exact")]
    pub book_value: Decimal,
    /// Código.
    pub code: String,
    /// Custo.
    #[serde(with = "crate::wire::exact")]
    pub cost: Decimal,
    /// Centro de custo.
    pub cost_center_id: Option<String>,
    /// Criação (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Moeda.
    pub currency: String,
    /// Conta da perda na baixa.
    pub disposal_account_id: Option<String>,
    /// Operação da baixa no razão.
    pub disposal_operation_id: Option<String>,
    /// Motivo da baixa.
    pub disposal_reason: Option<String>,
    /// Data da baixa `AAAA-MM-DD`.
    pub disposed_on: Option<NaiveDate>,
    /// Despesa de depreciação.
    pub expense_account_id: String,
    /// Bem (Snowflake decimal).
    pub id: String,
    /// Início de uso `AAAA-MM-DD`.
    pub in_service_date: NaiveDate,
    /// Último mês lançado `AAAA-MM`.
    pub last_period: Option<String>,
    /// Parcela mensal (o último mês leva o resto).
    #[serde(with = "crate::wire::exact")]
    pub monthly_installment: Decimal,
    /// Meses lançados.
    pub months_posted: i32,
    /// Nome.
    pub name: String,
    /// Organização dona, `null` = tenant.
    pub organization_id: Option<String>,
    /// Valor residual.
    #[serde(with = "crate::wire::exact")]
    pub residual_value: Decimal,
    /// `active` ou `disposed`.
    pub status: PayFixedAssetStatus,
    /// Última alteração (RFC 3339).
    pub updated_at: DateTime<Utc>,
    /// Vida útil em meses.
    pub useful_life_months: i32,
}

/// Página de bens.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FixedAssetListDto {
    /// Bens, mais novos primeiro.
    pub items: Vec<FixedAssetDto>,
    /// Cursor da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for FixedAssetListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for FixedAssetListDto {
    type Item = FixedAssetDto;
    fn into_items(self) -> Vec<FixedAssetDto> {
        self.items
    }
}

/// Um mês lançado pela rodada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FixedAssetPostingDto {
    /// Valor.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Bem.
    pub asset_id: String,
    /// Código do bem.
    pub code: String,
    /// Operação no razão.
    pub operation_id: String,
    /// Mês `AAAA-MM`.
    pub period: String,
}

/// Corpo da rodada de depreciação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct FixedAssetRunBody {
    /// `own` (default) ou `subtree`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub org_scope: Nullable<PayOrgScope>,
    /// Organização. Ausente = a da sessão.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// Último mês a lançar `AAAA-MM`, incluso. Ausente = mês corrente; futuro
    /// é recusado.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub up_to_month: Nullable<String>,
}

impl FixedAssetRunBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            org_scope: Nullable::Absent,
            organization_id: Nullable::Absent,
            up_to_month: Nullable::Absent,
        }
    }

    /// Preenche `org_scope`.
    #[must_use]
    #[inline]
    pub fn org_scope(mut self, org_scope: impl Into<Nullable<PayOrgScope>>) -> Self {
        self.org_scope = org_scope.into();
        self
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }

    /// Preenche `up_to_month`.
    #[must_use]
    #[inline]
    pub fn up_to_month(mut self, up_to_month: impl Into<Nullable<String>>) -> Self {
        self.up_to_month = up_to_month.into();
        self
    }
}

/// Resultado da rodada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FixedAssetRunDto {
    /// `true` quando o teto da rodada parou antes do fim; rode de novo.
    pub more_pending: bool,
    /// Meses lançados.
    pub posted: Vec<FixedAssetPostingDto>,
    /// Meses pulados.
    pub skipped: Vec<FixedAssetSkipDto>,
    /// Soma lançada.
    #[serde(with = "crate::wire::exact")]
    pub total: Decimal,
}

/// Um mês que a rodada não lançou, com o motivo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FixedAssetSkipDto {
    /// Bem.
    pub asset_id: String,
    /// Código do bem.
    pub code: String,
    /// Mês `AAAA-MM`.
    pub period: String,
    /// Motivo (período fechado, conflito).
    pub reason: String,
}

/// Corpo da edição. Campo ausente fica como está. Cronograma (datas, custo,
/// residual, vida, contas) só muda antes do primeiro mês lançado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct FixedAssetUpdateBody {
    /// Depreciação acumulada.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub accumulated_account_id: Nullable<String>,
    /// Data de aquisição `AAAA-MM-DD`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub acquisition_date: Nullable<NaiveDate>,
    /// Conta do bem.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub asset_account_id: Nullable<String>,
    /// `true` tira o centro de custo; ganha de `cost_center_id`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clear_cost_center: Option<bool>,
    /// Código.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub code: Nullable<String>,
    /// Custo.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub cost: Nullable<Decimal>,
    /// Centro de custo novo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cost_center_id: Nullable<String>,
    /// Moeda ISO 4217.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub currency: Nullable<String>,
    /// Despesa de depreciação.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub expense_account_id: Nullable<String>,
    /// Início de uso `AAAA-MM-DD`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub in_service_date: Nullable<NaiveDate>,
    /// Nome.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub name: Nullable<String>,
    /// Valor residual.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub residual_value: Nullable<Decimal>,
    /// Vida útil em meses.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub useful_life_months: Nullable<i32>,
}

impl FixedAssetUpdateBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            accumulated_account_id: Nullable::Absent,
            acquisition_date: Nullable::Absent,
            asset_account_id: Nullable::Absent,
            clear_cost_center: None,
            code: Nullable::Absent,
            cost: Nullable::Absent,
            cost_center_id: Nullable::Absent,
            currency: Nullable::Absent,
            expense_account_id: Nullable::Absent,
            in_service_date: Nullable::Absent,
            name: Nullable::Absent,
            residual_value: Nullable::Absent,
            useful_life_months: Nullable::Absent,
        }
    }

    /// Preenche `accumulated_account_id`.
    #[must_use]
    #[inline]
    pub fn accumulated_account_id(
        mut self,
        accumulated_account_id: impl Into<Nullable<String>>,
    ) -> Self {
        self.accumulated_account_id = accumulated_account_id.into();
        self
    }

    /// Preenche `acquisition_date`.
    #[must_use]
    #[inline]
    pub fn acquisition_date(mut self, acquisition_date: impl Into<Nullable<NaiveDate>>) -> Self {
        self.acquisition_date = acquisition_date.into();
        self
    }

    /// Preenche `asset_account_id`.
    #[must_use]
    #[inline]
    pub fn asset_account_id(mut self, asset_account_id: impl Into<Nullable<String>>) -> Self {
        self.asset_account_id = asset_account_id.into();
        self
    }

    /// Preenche `clear_cost_center`.
    #[must_use]
    #[inline]
    pub fn clear_cost_center(mut self, clear_cost_center: bool) -> Self {
        self.clear_cost_center = Some(clear_cost_center);
        self
    }

    /// Preenche `code`.
    #[must_use]
    #[inline]
    pub fn code(mut self, code: impl Into<Nullable<String>>) -> Self {
        self.code = code.into();
        self
    }

    /// Preenche `cost`.
    #[must_use]
    #[inline]
    pub fn cost(mut self, cost: impl Into<Nullable<Decimal>>) -> Self {
        self.cost = cost.into();
        self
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

    /// Preenche `expense_account_id`.
    #[must_use]
    #[inline]
    pub fn expense_account_id(mut self, expense_account_id: impl Into<Nullable<String>>) -> Self {
        self.expense_account_id = expense_account_id.into();
        self
    }

    /// Preenche `in_service_date`.
    #[must_use]
    #[inline]
    pub fn in_service_date(mut self, in_service_date: impl Into<Nullable<NaiveDate>>) -> Self {
        self.in_service_date = in_service_date.into();
        self
    }

    /// Preenche `name`.
    #[must_use]
    #[inline]
    pub fn name(mut self, name: impl Into<Nullable<String>>) -> Self {
        self.name = name.into();
        self
    }

    /// Preenche `residual_value`.
    #[must_use]
    #[inline]
    pub fn residual_value(mut self, residual_value: impl Into<Nullable<Decimal>>) -> Self {
        self.residual_value = residual_value.into();
        self
    }

    /// Preenche `useful_life_months`.
    #[must_use]
    #[inline]
    pub fn useful_life_months(mut self, useful_life_months: impl Into<Nullable<i32>>) -> Self {
        self.useful_life_months = useful_life_months.into();
        self
    }
}

/// Um dia agregado no fluxo previsto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ForecastDayDto {
    /// Data de vencimento (`YYYY-MM-DD`).
    pub due_date: NaiveDate,
    /// Σ AR vencendo no dia.
    #[serde(with = "crate::wire::exact")]
    pub expected_in: Decimal,
    /// Σ AP vencendo no dia.
    #[serde(with = "crate::wire::exact")]
    pub expected_out: Decimal,
    /// Σ previsto das assinaturas de valor apurado cujo ciclo vence no dia e
    /// ainda não virou título. Estimativa de quem apura, fora de `expected_in`.
    #[serde(with = "crate::wire::exact")]
    pub expected_recurring_in: Decimal,
    /// `expected_in + expected_recurring_in − expected_out`.
    #[serde(with = "crate::wire::exact")]
    pub net: Decimal,
}

/// Detalhe completo de uma operação (operação + transações + lançamentos).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FullOperationDto {
    /// Os dados da operação: o fato financeiro que originou os lançamentos.
    pub operation: FinancialOperationDto,
    /// As transações da operação, cada uma com as próprias pernas.
    pub transactions: Vec<OperationTransactionDto>,
}

/// Resultado da consulta de Configuração financeira (resolução org→tenant).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct GetFinancialSettingsDto {
    /// `true` se existe configuração no escopo consultado.
    pub found: bool,
    /// Configuração resolvida (`null` quando `found = false`).
    pub settings: Option<FinancialSettingsDto>,
}

/// Estado da conta do tenant no adquirente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HolderAccountDto {
    /// Id da conta de pagamento, quando aberta.
    pub account_id: Option<String>,
    /// `pending_kyc`, `active`, `blocked` ou `closed`, quando há conta.
    pub account_status: Option<PayHolderAccountStatus>,
    /// `true` quando cobrança, saque, saldo e extrato já podem usar esta conta
    /// (falta ainda a chave da empresa cadastrada nas credenciais).
    pub active: bool,
    /// Id da empresa no adquirente.
    pub customer_id: String,
    /// Motivo da recusa do KYC, separado de `status_reason`.
    pub kyc_reason: Option<String>,
    /// `pending`, `under_review`, `approved` ou `rejected`.
    pub kyc_status: PayHolderKycStatus,
    /// O que o adquirente ainda pede para abrir a conta.
    pub opening_missing: Vec<String>,
    /// Estado da abertura informado pelo adquirente.
    pub opening_status: Option<String>,
    /// Código do adquirente (`ingot`).
    pub provider_code: String,
    /// Motivo de recusa, bloqueio ou ação pedida.
    pub status_reason: Option<String>,
    /// Última atualização (RFC 3339).
    pub updated_at: String,
}

/// Representante legal no cadastro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HolderRepresentativeBody {
    /// `YYYY-MM-DD`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub birth_date: Nullable<String>,
    /// CPF, só dígitos.
    pub document: String,
    /// E-mail do representante (até 160 caracteres).
    pub email: String,
    /// Nome completo (3 a 160 caracteres).
    pub name: String,
    /// Pessoa exposta politicamente.
    pub pep: bool,
    /// Telefone com DDD: 10 a 13 dígitos, aceita `+`, parênteses, hífen e espaço.
    pub phone: String,
    /// `partner` ou `representative`.
    pub role: String,
}

impl HolderRepresentativeBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(required: HolderRepresentativeBodyRequired) -> Self {
        Self {
            document: required.document,
            email: required.email,
            name: required.name,
            pep: required.pep,
            phone: required.phone,
            role: required.role,
            birth_date: Nullable::Absent,
        }
    }

    /// Preenche `birth_date`.
    #[must_use]
    #[inline]
    pub fn birth_date(mut self, birth_date: impl Into<Nullable<String>>) -> Self {
        self.birth_date = birth_date.into();
        self
    }
}

/// Campos obrigatórios de [`HolderRepresentativeBody`].
#[derive(Debug, Clone, PartialEq)]
pub struct HolderRepresentativeBodyRequired {
    /// CPF, só dígitos.
    pub document: String,
    /// E-mail do representante (até 160 caracteres).
    pub email: String,
    /// Nome completo (3 a 160 caracteres).
    pub name: String,
    /// Pessoa exposta politicamente.
    pub pep: bool,
    /// Telefone com DDD: 10 a 13 dígitos, aceita `+`, parênteses, hífen e espaço.
    pub phone: String,
    /// `partner` ou `representative`.
    pub role: String,
}

/// Corpo de importação de extrato bancário.
///
/// Importa um lote de movimentações bancárias para conciliação com o ledger
/// interno. Operação idempotente por `external_id` - linhas já importadas
/// são puladas. tenant_id NUNCA deve estar aqui.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ImportStatementBody {
    /// Conta bancária de origem (Snowflake decimal). Deve existir no cadastro
    /// `/v1/pay/bank-accounts` - o `pay` recusa id desconhecido.
    pub bank_account_id: String,
    /// Linhas a importar (1 a 20 000, o teto da importação por arquivo). O
    /// `dive` delega validação a `NewStatementLineBody`.
    pub lines: Vec<NewStatementLineBody>,
    /// Organização dona (Snowflake decimal). Quando ausente, pertence ao
    /// escopo do tenant.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// Fonte de importação: `"ofx"` (arquivo bancário), `"manual"` (entrada
    /// manual do operador), `"api"` (integração automática), `"cnab"` (arquivo
    /// CNAB).
    pub source: PayStatementSource,
}

impl ImportStatementBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        bank_account_id: impl Into<String>,
        lines: impl IntoIterator<Item = impl Into<NewStatementLineBody>>,
        source: PayStatementSource,
    ) -> Self {
        Self {
            bank_account_id: bank_account_id.into(),
            lines: lines.into_iter().map(Into::into).collect(),
            source,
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

/// Corpo da importação por arquivo. tenant_id NUNCA vem aqui.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ImportStatementFileBody {
    /// `true`: importa mesmo que a conta do arquivo seja outra.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_account_mismatch: Option<bool>,
    /// Conta bancária escolhida (Snowflake decimal, cadastro
    /// `/v1/pay/bank-accounts`).
    pub bank_account_id: String,
    /// Bytes do arquivo em base64 padrão (até 3 MiB decodificado).
    pub content_base64: String,
    /// `true`: só lê e devolve a prévia, sem gravar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
    /// Nome do arquivo, só para registro; o dialeto vem do conteúdo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub file_name: Nullable<String>,
    /// Organização dona (Snowflake decimal). Ausente: a da sessão.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
}

impl ImportStatementFileBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(bank_account_id: impl Into<String>, content_base64: impl Into<String>) -> Self {
        Self {
            bank_account_id: bank_account_id.into(),
            content_base64: content_base64.into(),
            allow_account_mismatch: None,
            dry_run: None,
            file_name: Nullable::Absent,
            organization_id: Nullable::Absent,
        }
    }

    /// Preenche `allow_account_mismatch`.
    #[must_use]
    #[inline]
    pub fn allow_account_mismatch(mut self, allow_account_mismatch: bool) -> Self {
        self.allow_account_mismatch = Some(allow_account_mismatch);
        self
    }

    /// Preenche `dry_run`.
    #[must_use]
    #[inline]
    pub fn dry_run(mut self, dry_run: bool) -> Self {
        self.dry_run = Some(dry_run);
        self
    }

    /// Preenche `file_name`.
    #[must_use]
    #[inline]
    pub fn file_name(mut self, file_name: impl Into<Nullable<String>>) -> Self {
        self.file_name = file_name.into();
        self
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }
}

/// Resultado de `ImportStatement`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ImportStatementResultDto {
    /// Linhas inseridas.
    pub inserted: i32,
    /// Linhas puladas por duplicidade.
    pub skipped: i32,
}

/// Um mês gravado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IndexRateDto {
    /// Mês (YYYY-MM-01).
    pub month: NaiveDate,
    /// Variação em pontos percentuais.
    #[serde(with = "crate::wire::exact")]
    pub rate_pct: Decimal,
    /// Quando (RFC 3339).
    pub updated_at: DateTime<Utc>,
    /// Quem gravou.
    pub updated_by: Option<String>,
}

/// Um mês da tabela de índices.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IndexRateInputDto {
    /// Mês (YYYY-MM-01).
    pub month: NaiveDate,
    /// Variação do mês em pontos percentuais (até 4 casas).
    #[serde(with = "crate::wire::exact")]
    pub rate_pct: Decimal,
}

impl IndexRateInputDto {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(month: NaiveDate, rate_pct: Decimal) -> Self {
        Self { month, rate_pct }
    }
}

/// Meses de um índice.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IndexRateListDto {
    /// Índice.
    pub index: PayContractPriceIndex,
    /// Meses em ordem.
    pub rates: Vec<IndexRateDto>,
}

/// Meses gravados de um índice.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IndexRatesBody {
    /// `ipca`, `igpm` ou `inpc`.
    pub index: PayContractPriceIndex,
    /// Meses (até 120).
    pub rates: Vec<IndexRateInputDto>,
}

impl IndexRatesBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        index: PayContractPriceIndex,
        rates: impl IntoIterator<Item = impl Into<IndexRateInputDto>>,
    ) -> Self {
        Self {
            index,
            rates: rates.into_iter().map(Into::into).collect(),
        }
    }
}

/// Configuração de um parcelamento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct InstallmentConfigBody {
    /// Quantidade de parcelas (ignorado quando há overrides).
    pub count: i32,
    /// Vencimento da 1ª parcela (`YYYY-MM-DD`).
    pub first_due_date: NaiveDate,
    /// Intervalo: `"monthly"` (default) | `"biweekly"` | `"weekly"`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub interval: Nullable<PayInstallmentInterval>,
    /// Overrides manuais; vazio = split automático.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub overrides: Option<Vec<InstallmentOverrideBody>>,
    /// Onde acumular o resto: `"last"` (default) | `"first"`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub remainder_target: Nullable<PayRemainderTarget>,
}

impl InstallmentConfigBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(count: i32, first_due_date: NaiveDate) -> Self {
        Self {
            count,
            first_due_date,
            interval: Nullable::Absent,
            overrides: None,
            remainder_target: Nullable::Absent,
        }
    }

    /// Preenche `interval`.
    #[must_use]
    #[inline]
    pub fn interval(mut self, interval: impl Into<Nullable<PayInstallmentInterval>>) -> Self {
        self.interval = interval.into();
        self
    }

    /// Preenche `overrides`.
    #[must_use]
    #[inline]
    pub fn overrides(
        mut self,
        overrides: impl IntoIterator<Item = impl Into<InstallmentOverrideBody>>,
    ) -> Self {
        self.overrides = Some(overrides.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `remainder_target`.
    #[must_use]
    #[inline]
    pub fn remainder_target(
        mut self,
        remainder_target: impl Into<Nullable<PayRemainderTarget>>,
    ) -> Self {
        self.remainder_target = remainder_target.into();
        self
    }
}

/// Uma opção de parcelamento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct InstallmentOptionDto {
    /// Cada parcela; a sobra do arredondamento fica na primeira.
    #[serde(with = "crate::wire::exact")]
    pub amounts: Vec<Decimal>,
    /// `true` quando o comprador paga a taxa de parcelamento nesta opção.
    pub buyer_pays_fee: bool,
    /// Valor de uma parcela cheia (decimal string).
    #[serde(with = "crate::wire::exact")]
    pub installment_amount: Decimal,
    /// Número de parcelas.
    pub installments: i32,
    /// Total que o portador paga (decimal string).
    #[serde(with = "crate::wire::exact")]
    pub total: Decimal,
}

/// Override manual de uma parcela.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct InstallmentOverrideBody {
    /// Valor editado (decimal string).
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Vencimento editado (`YYYY-MM-DD`).
    pub due_date: NaiveDate,
    /// Número da parcela (1..=n).
    pub number: i32,
}

impl InstallmentOverrideBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(amount: Decimal, due_date: NaiveDate, number: i32) -> Self {
        Self {
            amount,
            due_date,
            number,
        }
    }
}

/// Resposta da criação de parcelas a pagar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct InstallmentPlanPayableResponseDto {
    /// Id do grupo de parcelamento.
    pub installment_group_id: String,
    /// Títulos criados.
    pub installments: Vec<AccountsPayableDto>,
}

/// Resposta da criação de parcelas a receber.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct InstallmentPlanReceivableResponseDto {
    /// Id do grupo de parcelamento.
    pub installment_group_id: String,
    /// Títulos criados.
    pub installments: Vec<AccountsReceivableDto>,
}

/// Política de parcelamento do lojista.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct InstallmentPolicyDto {
    /// Quanto do acréscimo o comprador paga dali em diante, em percentual
    /// (decimal string, `0 < s <= 100`). Ausente = 100: o comprador
    /// paga tudo. O lojista absorve o resto.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub buyer_fee_share: Nullable<Decimal>,
    /// A partir de qual parcela o comprador paga a taxa de parcelamento.
    /// Ausente = o lojista absorve em todas.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub buyer_pays_from: Nullable<i32>,
    /// Parcelamento ligado. Desligado = só à vista.
    pub enabled: bool,
    /// Teto de parcelas (1..16).
    pub max_installments: i32,
    /// Valor mínimo de cada parcela (decimal string).
    #[serde(with = "crate::wire::exact")]
    pub min_installment_amount: Decimal,
}

impl InstallmentPolicyDto {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(enabled: bool, max_installments: i32, min_installment_amount: Decimal) -> Self {
        Self {
            enabled,
            max_installments,
            min_installment_amount,
            buyer_fee_share: Nullable::Absent,
            buyer_pays_from: Nullable::Absent,
        }
    }

    /// Preenche `buyer_fee_share`.
    #[must_use]
    #[inline]
    pub fn buyer_fee_share(mut self, buyer_fee_share: impl Into<Nullable<Decimal>>) -> Self {
        self.buyer_fee_share = buyer_fee_share.into();
        self
    }

    /// Preenche `buyer_pays_from`.
    #[must_use]
    #[inline]
    pub fn buyer_pays_from(mut self, buyer_pays_from: impl Into<Nullable<i32>>) -> Self {
        self.buyer_pays_from = buyer_pays_from.into();
        self
    }
}

/// Política lida: a gravada no escopo e a que vale.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct InstallmentPolicyViewDto {
    /// A que vale nas vendas do escopo.
    pub effective: InstallmentPolicyDto,
    /// `true` quando `effective` veio de uma política gravada.
    pub effective_is_configured: bool,
    /// Gravada exatamente no escopo pedido (ausente = nada gravado nele).
    pub scope: Option<InstallmentPolicyDto>,
}

/// Cotação de parcelas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct InstallmentQuoteDto {
    /// Quem limitou: `acquirer`, `merchant_disabled`, `merchant`, `sale`,
    /// `min_installment_amount`; ausente = nada abaixo da plataforma.
    pub limited_by: Option<PayInstallmentLimit>,
    /// Teto efetivo.
    pub max_installments: i32,
    /// Opções `1..=max`.
    pub options: Vec<InstallmentOptionDto>,
}

/// Corpo de aplicação de juros, multa e desconto a um título a receber.
///
/// Atualiza os valores de encargos/desconto sem realizar a baixa. Os valores
/// são strings decimais. Desconto reduz o valor final;
/// juros e multa aumentam. O campo `amount` do título será recalculado pela API como `original + interest + fine − discount`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct InterestFineBody {
    /// Data da apuração (`YYYY-MM-DD`). Obrigatória quando juros ou multa
    /// vêm ausentes (422 sem ela): o cálculo vai até a data pedida, nunca até
    /// o "hoje" do servidor, e a repetição em outro dia dá o mesmo valor.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub as_of: Nullable<NaiveDate>,
    /// Valor do desconto como string decimal (subtrai do total). Nunca é
    /// calculado: desconto é decisão comercial, não consequência do atraso.
    #[serde(with = "crate::wire::exact")]
    pub discount_amount: Decimal,
    /// Valor da multa como string decimal. Ausente = calculado, como acima.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub fine_amount: Nullable<Decimal>,
    /// Valor dos juros acumulados como string decimal. **Ausente = o serviço
    /// calcula** pelas condições congeladas no título (taxa, tipo e dias de
    /// atraso até `as_of`).
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub interest_amount: Nullable<Decimal>,
}

impl InterestFineBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(discount_amount: Decimal) -> Self {
        Self {
            discount_amount,
            as_of: Nullable::Absent,
            fine_amount: Nullable::Absent,
            interest_amount: Nullable::Absent,
        }
    }

    /// Preenche `as_of`.
    #[must_use]
    #[inline]
    pub fn as_of(mut self, as_of: impl Into<Nullable<NaiveDate>>) -> Self {
        self.as_of = as_of.into();
        self
    }

    /// Preenche `fine_amount`.
    #[must_use]
    #[inline]
    pub fn fine_amount(mut self, fine_amount: impl Into<Nullable<Decimal>>) -> Self {
        self.fine_amount = fine_amount.into();
        self
    }

    /// Preenche `interest_amount`.
    #[must_use]
    #[inline]
    pub fn interest_amount(mut self, interest_amount: impl Into<Nullable<Decimal>>) -> Self {
        self.interest_amount = interest_amount.into();
        self
    }
}

/// Lista de adquirentes que o lojista pode escolher.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ListAcquiringOptionsDto {
    /// Opções elegíveis, em ordem determinística.
    pub options: Vec<AcquiringOptionDto>,
}

/// Corpo de criação de conciliação bancária (match).
///
/// Vincula uma linha de extrato bancário a um lançamento interno do ledger.
/// Para status `divergent` (valores diferem), `notes` é obrigatória para
/// documentar a justificativa do operador.
/// tenant_id NUNCA deve estar aqui.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MatchReconciliationBody {
    /// Linha de extrato bancário (Snowflake decimal).
    pub bank_statement_line_id: String,
    /// Grupo dado pelas operações financeiras que o compõem (até 500, sem
    /// repetição), como as baixas dos pedidos de um repasse de marketplace
    /// (`GET /v1/marketplace/accounts/{id}/payouts/{payout_id}/operations`):
    /// de cada operação entra o lado com o sinal da linha, numa carteira só,
    /// e o grupo resolvido segue as regras de `ledger_entry_ids`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub financial_operation_ids: Nullable<Vec<String>>,
    /// Lançamento do ledger interno (Snowflake decimal). Um só; para vários,
    /// `ledger_entry_ids` ou `financial_operation_ids`. Exatamente um dos três.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub ledger_entry_id: Nullable<String>,
    /// Grupo de lançamentos contra a mesma linha (até 500, sem repetição): o
    /// repasse semanal de marketplace cai no banco como um crédito e soma a
    /// baixa de vários pedidos. `matched` exige a soma exata igual ao valor
    /// da linha e todos os lançamentos no sentido dela.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub ledger_entry_ids: Nullable<Vec<String>>,
    /// Justificativa do operador. Obrigatória quando `status = "divergent"`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub notes: Nullable<String>,
    /// Resultado da conciliação: `"matched"` (conciliado com precisão),
    /// `"divergent"` (vinculado mas com valor diferente), `"unmatched"`
    /// (linha sem par correspondente).
    pub status: PayReconciliationStatus,
}

impl MatchReconciliationBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(bank_statement_line_id: impl Into<String>, status: PayReconciliationStatus) -> Self {
        Self {
            bank_statement_line_id: bank_statement_line_id.into(),
            status,
            financial_operation_ids: Nullable::Absent,
            ledger_entry_id: Nullable::Absent,
            ledger_entry_ids: Nullable::Absent,
            notes: Nullable::Absent,
        }
    }

    /// Preenche `financial_operation_ids`.
    #[must_use]
    #[inline]
    pub fn financial_operation_ids(
        mut self,
        financial_operation_ids: impl Into<Nullable<Vec<String>>>,
    ) -> Self {
        self.financial_operation_ids = financial_operation_ids.into();
        self
    }

    /// Preenche `ledger_entry_id`.
    #[must_use]
    #[inline]
    pub fn ledger_entry_id(mut self, ledger_entry_id: impl Into<Nullable<String>>) -> Self {
        self.ledger_entry_id = ledger_entry_id.into();
        self
    }

    /// Preenche `ledger_entry_ids`.
    #[must_use]
    #[inline]
    pub fn ledger_entry_ids(mut self, ledger_entry_ids: impl Into<Nullable<Vec<String>>>) -> Self {
        self.ledger_entry_ids = ledger_entry_ids.into();
        self
    }

    /// Preenche `notes`.
    #[must_use]
    #[inline]
    pub fn notes(mut self, notes: impl Into<Nullable<String>>) -> Self {
        self.notes = notes.into();
        self
    }
}

/// Boletim novo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeasurementCreateBody {
    /// Linhas.
    pub lines: Vec<MeasurementLineInputDto>,
    /// Observação.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub notes: Nullable<String>,
    /// Mês medido (YYYY-MM-01).
    pub period: NaiveDate,
}

impl MeasurementCreateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        lines: impl IntoIterator<Item = impl Into<MeasurementLineInputDto>>,
        period: NaiveDate,
    ) -> Self {
        Self {
            lines: lines.into_iter().map(Into::into).collect(),
            period,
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

/// Boletim de medição.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeasurementDto {
    /// Quando foi aprovado (RFC 3339).
    pub approved_at: Option<DateTime<Utc>>,
    /// Quem aprovou.
    pub approved_by_member_id: Option<String>,
    /// Contrato.
    pub contract_id: String,
    /// Criação (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Quem criou.
    pub created_by_member_id: Option<String>,
    /// Id.
    pub id: String,
    /// Linhas (vazio na lista).
    pub lines: Vec<MeasurementLineDto>,
    /// Observação.
    pub notes: Option<String>,
    /// Mês medido (YYYY-MM-01).
    pub period: NaiveDate,
    /// `draft` ou `approved`.
    pub status: PayMeasurementStatus,
    /// Total.
    #[serde(with = "crate::wire::exact")]
    pub total: Decimal,
    /// Última alteração (RFC 3339).
    pub updated_at: DateTime<Utc>,
}

/// Linha de um boletim.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeasurementLineDto {
    /// Quantidade vezes preço, 2 casas.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Descrição do item.
    pub description: String,
    /// Item.
    pub item_id: String,
    /// Quantidade.
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Unidade.
    pub unit: String,
    /// Preço unitário (congelado no aprovado).
    #[serde(with = "crate::wire::exact")]
    pub unit_price: Decimal,
}

/// Quantidade medida de um item.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeasurementLineInputDto {
    /// Item do contrato.
    pub item_id: String,
    /// Quantidade (decimal, até 4 casas, não negativa).
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
}

impl MeasurementLineInputDto {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(item_id: impl Into<String>, quantity: Decimal) -> Self {
        Self {
            item_id: item_id.into(),
            quantity,
        }
    }
}

/// Boletins de um contrato.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeasurementListDto {
    /// Boletins, do mês mais novo para o mais antigo.
    pub items: Vec<MeasurementDto>,
}

/// Rascunho do boletim alterado (troca inteira das linhas).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MeasurementUpdateBody {
    /// Linhas.
    pub lines: Vec<MeasurementLineInputDto>,
    /// Observação.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub notes: Nullable<String>,
}

impl MeasurementUpdateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(lines: impl IntoIterator<Item = impl Into<MeasurementLineInputDto>>) -> Self {
        Self {
            lines: lines.into_iter().map(Into::into).collect(),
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

/// Regra de desconto de um meio. Valores em decimal string; só os campos do
/// `kind` vêm preenchidos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MethodDiscountDto {
    /// `fixed`: valor do desconto.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub amount: Nullable<Decimal>,
    /// Regra ligada. Desligada fica gravada para religar.
    pub enabled: bool,
    /// `percent`, `per_step` ou `fixed`.
    pub kind: PayDiscountKind,
    /// Teto do desconto por venda. Ausente = sem teto.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub max_discount: Nullable<Decimal>,
    /// `pix`, `boleto` ou `card` (cartão só à vista; parcelado nunca tem
    /// desconto).
    pub method: PayPinMethod,
    /// Valor mínimo dos produtos para o desconto valer. Ausente = qualquer.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub min_order: Nullable<Decimal>,
    /// `percent`: percentual dos produtos (`0 < p <= 100`).
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub percent: Nullable<Decimal>,
    /// `true`: soma com o cupom (calculado depois dele). `false`: vale o maior
    /// dos dois.
    pub stacks_with_coupon: bool,
    /// `per_step`: tamanho do degrau (a cada R$ X).
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub step_amount: Nullable<Decimal>,
    /// `per_step`: desconto por degrau completo (R$ Y off).
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub step_discount: Nullable<Decimal>,
}

impl MethodDiscountDto {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        enabled: bool,
        kind: PayDiscountKind,
        method: PayPinMethod,
        stacks_with_coupon: bool,
    ) -> Self {
        Self {
            enabled,
            kind,
            method,
            stacks_with_coupon,
            amount: Nullable::Absent,
            max_discount: Nullable::Absent,
            min_order: Nullable::Absent,
            percent: Nullable::Absent,
            step_amount: Nullable::Absent,
            step_discount: Nullable::Absent,
        }
    }

    /// Preenche `amount`.
    #[must_use]
    #[inline]
    pub fn amount(mut self, amount: impl Into<Nullable<Decimal>>) -> Self {
        self.amount = amount.into();
        self
    }

    /// Preenche `max_discount`.
    #[must_use]
    #[inline]
    pub fn max_discount(mut self, max_discount: impl Into<Nullable<Decimal>>) -> Self {
        self.max_discount = max_discount.into();
        self
    }

    /// Preenche `min_order`.
    #[must_use]
    #[inline]
    pub fn min_order(mut self, min_order: impl Into<Nullable<Decimal>>) -> Self {
        self.min_order = min_order.into();
        self
    }

    /// Preenche `percent`.
    #[must_use]
    #[inline]
    pub fn percent(mut self, percent: impl Into<Nullable<Decimal>>) -> Self {
        self.percent = percent.into();
        self
    }

    /// Preenche `step_amount`.
    #[must_use]
    #[inline]
    pub fn step_amount(mut self, step_amount: impl Into<Nullable<Decimal>>) -> Self {
        self.step_amount = step_amount.into();
        self
    }

    /// Preenche `step_discount`.
    #[must_use]
    #[inline]
    pub fn step_discount(mut self, step_discount: impl Into<Nullable<Decimal>>) -> Self {
        self.step_discount = step_discount.into();
        self
    }
}

/// Regras lidas: as gravadas no escopo e as que valem.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MethodDiscountsDto {
    /// As que valem nas vendas do escopo, uma por meio.
    pub effective: Vec<MethodDiscountDto>,
    /// Gravadas exatamente no escopo pedido.
    pub scope: Vec<MethodDiscountDto>,
}

/// Corpo da **migração** de sub-conta.
///
/// Descreve a conta **nova** - mesmas regras de modelo de KYC do
/// `RegisterRecipientBody`. Conta financeira e adquirente **não** aparecem
/// aqui: saem da sub-conta que está sendo aposentada, e é por isso que não
/// aparecem - deixar o corpo escolher a conta de destino seria deixar a
/// requisição mover o beneficiário do dinheiro sob o nome de "migração".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MigrateRecipientBody {
    /// Conta bancária de liquidação.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub bank_account: Nullable<RecipientBankAccountBody>,
    /// CPF/CNPJ - só no modelo "a plataforma submete o KYC".
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub document: Nullable<String>,
    /// Email de contato (KYC) da conta nova.
    pub email: String,
    /// Nome/razão social na conta nova.
    pub name: String,
    /// Gatilho da migração: `losses_collector_change` | `fees_collector_change`
    /// | `legal_entity_change` | `reonboarding_after_refusal`. Vocabulário
    /// fechado - valor desconhecido é `422`, não texto livre no banco.
    pub reason: PayRecipientMigrationReason,
    /// Cadastro de KYC do titular (pessoa ou empresa com sócios).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub register_information: Nullable<RecipientRegisterInformationBody>,
    /// Capabilities pedidas - só no modelo "o adquirente coleta o KYC".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requested_methods: Option<Vec<PayAcquiringMethod>>,
}

impl MigrateRecipientBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        email: impl Into<String>,
        name: impl Into<String>,
        reason: PayRecipientMigrationReason,
    ) -> Self {
        Self {
            email: email.into(),
            name: name.into(),
            reason,
            bank_account: Nullable::Absent,
            document: Nullable::Absent,
            register_information: Nullable::Absent,
            requested_methods: None,
        }
    }

    /// Preenche `bank_account`.
    #[must_use]
    #[inline]
    pub fn bank_account(
        mut self,
        bank_account: impl Into<Nullable<RecipientBankAccountBody>>,
    ) -> Self {
        self.bank_account = bank_account.into();
        self
    }

    /// Preenche `document`.
    #[must_use]
    #[inline]
    pub fn document(mut self, document: impl Into<Nullable<String>>) -> Self {
        self.document = document.into();
        self
    }

    /// Preenche `register_information`.
    #[must_use]
    #[inline]
    pub fn register_information(
        mut self,
        register_information: impl Into<Nullable<RecipientRegisterInformationBody>>,
    ) -> Self {
        self.register_information = register_information.into();
        self
    }

    /// Preenche `requested_methods`.
    #[must_use]
    #[inline]
    pub fn requested_methods(
        mut self,
        requested_methods: impl IntoIterator<Item = impl Into<PayAcquiringMethod>>,
    ) -> Self {
        self.requested_methods = Some(requested_methods.into_iter().map(Into::into).collect());
        self
    }
}

/// Lançamento individual (input).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NewEntryBody {
    /// Valor com sinal (`+` crédito, `−` débito) em string decimal.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Conta contábil (opcional; obrigatória para Razão/Balancete/DRE).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub chart_of_account_id: Nullable<String>,
    /// Centro de custo opcional.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cost_center_id: Nullable<String>,
    /// Descrição opcional.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
    /// Wallet afetada (Snowflake).
    pub wallet_id: String,
}

impl NewEntryBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(amount: Decimal, wallet_id: impl Into<String>) -> Self {
        Self {
            amount,
            wallet_id: wallet_id.into(),
            chart_of_account_id: Nullable::Absent,
            cost_center_id: Nullable::Absent,
            description: Nullable::Absent,
        }
    }

    /// Preenche `chart_of_account_id`.
    #[must_use]
    #[inline]
    pub fn chart_of_account_id(mut self, chart_of_account_id: impl Into<Nullable<String>>) -> Self {
        self.chart_of_account_id = chart_of_account_id.into();
        self
    }

    /// Preenche `cost_center_id`.
    #[must_use]
    #[inline]
    pub fn cost_center_id(mut self, cost_center_id: impl Into<Nullable<String>>) -> Self {
        self.cost_center_id = cost_center_id.into();
        self
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<Nullable<String>>) -> Self {
        self.description = description.into();
        self
    }
}

/// Linha individual de extrato bancário para importação.
///
/// Cada linha representa uma movimentação bancária. `external_id` é usado
/// pela API como chave anti-duplicata - linhas com o mesmo `external_id`
/// para a mesma conta são puladas (contadas em `skipped`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NewStatementLineBody {
    /// Valor com sinal como string decimal: positivo = crédito, negativo = débito.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Descrição do lançamento bancário.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
    /// Número do documento bancário.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub document_number: Nullable<String>,
    /// ID externo do banco - usado como chave de deduplicação. Linhas com
    /// o mesmo `external_id` para a mesma `bank_account_id` são puladas.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub external_id: Nullable<String>,
    /// Data de competência da movimentação no formato `YYYY-MM-DD`.
    pub posted_on: NaiveDate,
}

impl NewStatementLineBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(amount: Decimal, posted_on: NaiveDate) -> Self {
        Self {
            amount,
            posted_on,
            description: Nullable::Absent,
            document_number: Nullable::Absent,
            external_id: Nullable::Absent,
        }
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<Nullable<String>>) -> Self {
        self.description = description.into();
        self
    }

    /// Preenche `document_number`.
    #[must_use]
    #[inline]
    pub fn document_number(mut self, document_number: impl Into<Nullable<String>>) -> Self {
        self.document_number = document_number.into();
        self
    }

    /// Preenche `external_id`.
    #[must_use]
    #[inline]
    pub fn external_id(mut self, external_id: impl Into<Nullable<String>>) -> Self {
        self.external_id = external_id.into();
        self
    }
}

/// Perna mono-moeda (input).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NewTransactionBody {
    /// Moeda ISO 4217.
    pub currency: String,
    /// 2 a 500 lançamentos somando zero.
    pub entries: Vec<NewEntryBody>,
}

impl NewTransactionBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        currency: impl Into<String>,
        entries: impl IntoIterator<Item = impl Into<NewEntryBody>>,
    ) -> Self {
        Self {
            currency: currency.into(),
            entries: entries.into_iter().map(Into::into).collect(),
        }
    }
}

/// Perna (lançamento) de uma operação - detalhe completo (inclui externas).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OperationEntryDto {
    /// Valor com sinal, decimal em texto: positivo é crédito, negativo
    /// (`-`) é débito.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Conta do plano de contas debitada ou creditada.
    pub chart_of_account_id: String,
    /// Centro de custo a que a perna é atribuída. Vazio quando não há rateio.
    pub cost_center_id: String,
    /// Moeda do lançamento, ISO 4217.
    pub currency: String,
    /// Descrição do lançamento, como aparece no razão.
    pub description: String,
    /// `debit` | `credit`.
    pub entry_type: PayEntryType,
    /// Identificador do lançamento.
    pub id: String,
    /// Carteira movimentada por esta perna.
    pub wallet_id: String,
}

/// Item da listagem de operações: a operação (achatada) + agregados de
/// exibição calculados na API - a UI não reconstrói valor/pernas
/// varrendo extratos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OperationListItemDto {
    /// Criação (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Descrição livre.
    pub description: String,
    /// Snowflake da operação.
    pub id: String,
    /// Chave idempotente reconhecida.
    pub idempotency_key: String,
    /// Tipo (`deposit`/`payout`/`reversal`/…).
    pub operation_type: PayOperationType,
    /// Organização dona (vazio = escopo tenant).
    pub organization_id: String,
    /// ID da entidade de origem, Snowflake decimal em texto; `null` = sem
    /// origem. Texto porque passa de 2^53 e o `JSON.parse` comum arredondaria.
    pub reference_id: Option<String>,
    /// Origem (`accounts_receivable`/…) ou vazio.
    pub reference_kind: String,
    /// Descrição legível do documento de origem (vazio = não resolvido).
    pub reference_label: String,
    /// Operação original estornada (vazio se `operation_type != reversal`).
    pub reversal_of: String,
    /// Estado (`pending`/`processing`/`success`/`failed`/`reversed`).
    pub status: PayOperationStatus,
    /// Última transição de status (RFC3339, `null` se nunca alterada).
    pub updated_at: Option<DateTime<Utc>>,
    /// Moeda do lançamento (operações são mono-moeda no fluxo atual).
    pub currency: String,
    /// Quantidade de pernas (lançamentos) da operação.
    pub entry_count: i32,
    /// Valor LÍQUIDO que entrou na carteira do principal (beneficiário) = bruto − taxas.
    /// Vazio quando não se aplica (operação sem perna de fronteira).
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub net_amount: Option<Decimal>,
    /// Valor movimentado bruto (Σ créditos - um dos lados da dupla entrada).
    #[serde(with = "crate::wire::exact")]
    pub total_amount: Decimal,
}

/// Transação (perna mono-moeda) de uma operação + seus lançamentos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OperationTransactionDto {
    /// Moeda da transação. A transação é mono-moeda de propósito: uma operação que
    /// envolve duas moedas tem uma transação para cada, e é o que mantém a soma das
    /// pernas conferível dentro de cada moeda.
    pub currency: String,
    /// Os lançamentos desta transação. Em partidas dobradas eles somam zero.
    pub entries: Vec<OperationEntryDto>,
    /// Identificador da transação.
    pub id: String,
}

/// Lista paginada de operações financeiras (envelope cursor).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OperationsListDto {
    /// Operações (mais recentes primeiro), com agregados de exibição
    /// (valor movimentado, moeda, nº de pernas) calculados na API.
    pub items: Vec<OperationListItemDto>,
    /// Cursor opaco da próxima página (`next_page_token`). Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for OperationsListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for OperationsListDto {
    type Item = OperationListItemDto;
    fn into_items(self) -> Vec<OperationListItemDto> {
        self.items
    }
}

/// Corpo da gravação. Troca a ficha do escopo inteira: campo ausente fica vazio,
/// salvo os dois de controle de crédito (`credit_limit` e `credit_blocked`),
/// obrigatórios no corpo: ausentes, um PUT parcial desbloqueava o cliente e
/// tirava o limite sem ninguém pedir.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PartyTermsBody {
    /// Motivo do bloqueio, obrigatório quando bloqueado.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub credit_block_reason: Nullable<String>,
    /// Bloqueio manual: nenhum título novo para este cliente. Obrigatório.
    pub credit_blocked: bool,
    /// Limite de crédito do cliente (decimal, até 2 casas). Obrigatório no
    /// corpo: `null` = sem limite próprio, vale o da política. `0` recusa toda
    /// venda a prazo.
    #[serde(default, with = "crate::wire::exact")]
    pub credit_limit: Option<Decimal>,
    /// Observação livre.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub note: Nullable<String>,
    /// Organização da ficha. Ausente = a da sessão (ou a empresa).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// Condição de pagamento do fornecedor, em dias crescentes (até 12).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payable_term_days: Option<Vec<i32>>,
    /// Dias até o vencimento do título da venda a este cliente (0 a 3650).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub receivable_due_days: Nullable<i32>,
    /// Prazo de entrega do fornecedor em dias (0 a 3650).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub supplier_lead_time_days: Nullable<i32>,
}

impl PartyTermsBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(credit_blocked: bool) -> Self {
        Self {
            credit_blocked,
            credit_block_reason: Nullable::Absent,
            credit_limit: None,
            note: Nullable::Absent,
            organization_id: Nullable::Absent,
            payable_term_days: None,
            receivable_due_days: Nullable::Absent,
            supplier_lead_time_days: Nullable::Absent,
        }
    }

    /// Preenche `credit_block_reason`.
    #[must_use]
    #[inline]
    pub fn credit_block_reason(mut self, credit_block_reason: impl Into<Nullable<String>>) -> Self {
        self.credit_block_reason = credit_block_reason.into();
        self
    }

    /// Preenche `credit_limit`.
    #[must_use]
    #[inline]
    pub fn credit_limit(mut self, credit_limit: Decimal) -> Self {
        self.credit_limit = Some(credit_limit);
        self
    }

    /// Preenche `note`.
    #[must_use]
    #[inline]
    pub fn note(mut self, note: impl Into<Nullable<String>>) -> Self {
        self.note = note.into();
        self
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }

    /// Preenche `payable_term_days`.
    #[must_use]
    #[inline]
    pub fn payable_term_days(
        mut self,
        payable_term_days: impl IntoIterator<Item = impl Into<i32>>,
    ) -> Self {
        self.payable_term_days = Some(payable_term_days.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `receivable_due_days`.
    #[must_use]
    #[inline]
    pub fn receivable_due_days(mut self, receivable_due_days: impl Into<Nullable<i32>>) -> Self {
        self.receivable_due_days = receivable_due_days.into();
        self
    }

    /// Preenche `supplier_lead_time_days`.
    #[must_use]
    #[inline]
    pub fn supplier_lead_time_days(
        mut self,
        supplier_lead_time_days: impl Into<Nullable<i32>>,
    ) -> Self {
        self.supplier_lead_time_days = supplier_lead_time_days.into();
        self
    }
}

/// Confirmação da remoção.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PartyTermsDeletedDto {
    /// Pessoa cuja ficha saiu do escopo.
    pub person_id: String,
}

/// A ficha comercial gravada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PartyTermsDto {
    /// Motivo do bloqueio.
    pub credit_block_reason: Option<String>,
    /// Cliente bloqueado à mão.
    pub credit_blocked: bool,
    /// Limite de crédito (decimal string). `null` = sem limite próprio.
    #[serde(default, with = "crate::wire::exact")]
    pub credit_limit: Option<Decimal>,
    /// Observação.
    pub note: Option<String>,
    /// Condição de pagamento do fornecedor, em dias.
    pub payable_term_days: Vec<i32>,
    /// Pessoa da ficha.
    pub person_id: String,
    /// Dias até o vencimento do título da venda.
    pub receivable_due_days: Option<i32>,
    /// Prazo de entrega do fornecedor em dias.
    pub supplier_lead_time_days: Option<i32>,
}

/// Página de fichas, uma por pessoa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PartyTermsListDto {
    /// Fichas da página.
    pub items: Vec<PartyTermsViewDto>,
    /// Cursor da próxima página (vazio = fim).
    pub next_page_token: String,
}

impl crate::Page for PartyTermsListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for PartyTermsListDto {
    type Item = PartyTermsViewDto;
    fn into_items(self) -> Vec<PartyTermsViewDto> {
        self.items
    }
}

/// A ficha que vale para a pessoa, de onde veio e a posição de crédito.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PartyTermsViewDto {
    /// Posição de crédito; ausente na lista.
    pub credit: Option<CustomerCreditDto>,
    /// `organization` (exceção da organização) ou `tenant` (da empresa).
    /// Vazio sem ficha.
    pub scope: String,
    /// `null` = a pessoa não tem ficha neste escopo.
    pub terms: Option<PartyTermsDto>,
    /// Última gravação (RFC 3339). `null` sem ficha.
    pub updated_at: Option<DateTime<Utc>>,
}

string_enum! {
    /// Papel contábil da conta financeira: só documenta os valores, o fio é texto.
    pub enum PayAccountRole {
        Customer = "customer",
        Beneficiary = "beneficiary",
        Platform = "platform",
        Fee = "fee",
        Escrow = "escrow",
        Reserve = "reserve",
        External = "external",
    }
}

string_enum! {
    /// Meio de pagamento do adquirente: só documenta os valores, o fio é texto.
    pub enum PayAcquiringMethod {
        Pix = "pix",
        Boleto = "boleto",
        Card = "card",
        Crypto = "crypto",
    }
}

string_enum! {
    /// Base do rateio por centro de custo: só documenta os valores, o fio é texto.
    pub enum PayAllocationBasis {
        Percent = "percent",
        Amount = "amount",
    }
}

string_enum! {
    /// Sistema de amortização da dívida: só documenta os valores, o fio é texto.
    pub enum PayAmortizationSystem {
        Price = "price",
        Sac = "sac",
        Bullet = "bullet",
    }
}

string_enum! {
    /// Se o adquirente antecipa recebível de cartão: só documenta os valores, o fio é texto.
    pub enum PayAnticipationCapability {
        Unsupported = "unsupported",
        ProviderApi = "provider_api",
    }
}

string_enum! {
    /// Decisão de um aprovador: só documenta os valores, o fio é texto.
    pub enum PayApprovalDecision {
        Approve = "approve",
        Reject = "reject",
    }
}

string_enum! {
    /// Escopo do fluxo de aprovação: só documenta os valores, o fio é texto.
    pub enum PayApprovalScopeKind {
        BusinessUnit = "business_unit",
        CostCenter = "cost_center",
    }
}

string_enum! {
    /// Estado do pedido de aprovação e de cada etapa: só documenta os valores, o fio é texto.
    pub enum PayApprovalStatus {
        Pending = "pending",
        Approved = "approved",
        Rejected = "rejected",
    }
}

string_enum! {
    /// Alvo do fluxo ou do pedido de aprovação: só documenta os valores, o fio é texto.
    pub enum PayApprovalTarget {
        Payable = "payable",
        Receivable = "receivable",
        Both = "both",
        PurchaseOrder = "purchase_order",
    }
}

string_enum! {
    /// Registro a que o anexo pertence: só documenta os valores, o fio é texto.
    pub enum PayAttachmentReferenceKind {
        AccountsPayable = "accounts_payable",
        AccountsReceivable = "accounts_receivable",
        ApprovalRequest = "approval_request",
    }
}

string_enum! {
    /// Natureza da conta bancária: só documenta os valores, o fio é texto.
    pub enum PayBankAccountType {
        Checking = "checking",
        Savings = "savings",
        Payment = "payment",
    }
}

string_enum! {
    /// Onde o ciclo da assinatura ancora: só documenta os valores, o fio é texto.
    pub enum PayBillingAnchor {
        PlanDay = "plan_day",
        SubscriptionDay = "subscription_day",
    }
}

string_enum! {
    /// Tipo da linha do orçado contra realizado: só documenta os valores, o fio é texto.
    pub enum PayBudgetRowKind {
        Budgeted = "budgeted",
        Unbudgeted = "unbudgeted",
    }
}

string_enum! {
    /// De onde o orçamento novo tira as linhas: só documenta os valores, o fio é texto.
    pub enum PayBudgetSource {
        Blank = "blank",
        Copy = "copy",
        Actuals = "actuals",
    }
}

string_enum! {
    /// Estado do orçamento: só documenta os valores, o fio é texto.
    pub enum PayBudgetStatus {
        Draft = "draft",
        Approved = "approved",
        Archived = "archived",
    }
}

string_enum! {
    /// Para que serve o cartão tokenizado.
    pub enum PayCardIntentPurpose {
        SavedCard = "saved_card",
        StorePurchase = "store_purchase",
        BillingMethod = "billing_method",
    }
}

string_enum! {
    /// Estado do intent.
    pub enum PayCardIntentStatus {
        Pending = "pending",
        AwaitingAuthentication = "awaiting_authentication",
        Succeeded = "succeeded",
        Canceled = "canceled",
        Declined = "declined",
        Expired = "expired",
    }
}

string_enum! {
    /// Modo da cobrança de cartão: só documenta os valores, o fio é texto.
    pub enum PayCardOperationType {
        AuthAndCapture = "auth_and_capture",
        AuthOnly = "auth_only",
    }
}

string_enum! {
    /// Alvo da categoria financeira: só documenta os valores, o fio é texto.
    pub enum PayCategoryTarget {
        Payable = "payable",
        Receivable = "receivable",
        Both = "both",
    }
}

string_enum! {
    /// Por que a cobrança fechou sem pagamento: só documenta os
    /// valores, o fio é texto.
    ///
    /// - `acquirer_unavailable`: o adquirente estava fora do ar e nada foi
    ///  processado; a mesma `external_ref` pode ser reenviada.
    /// - `refused_at_issuance`: o adquirente recusou a emissão.
    /// - `declined`: o pagamento foi recusado ou falhou no adquirente.
    /// - `expired`: o prazo de pagamento acabou.
    /// - `boleto_written_off`: boleto baixado depois do prazo de baixa.
    /// - `superseded`: o título foi pago por outra cobrança.
    /// - `voided_by_merchant`: o lojista anulou a pré-autorização.
    /// - `canceled_by_acquirer`: o adquirente cancelou a cobrança.
    /// - `unknown_at_acquirer`: o adquirente não conhece a cobrança.
    pub enum PayChargeClosureReason {
        AcquirerUnavailable = "acquirer_unavailable",
        RefusedAtIssuance = "refused_at_issuance",
        Declined = "declined",
        Expired = "expired",
        BoletoWrittenOff = "boleto_written_off",
        Superseded = "superseded",
        VoidedByMerchant = "voided_by_merchant",
        CanceledByAcquirer = "canceled_by_acquirer",
        UnknownAtAcquirer = "unknown_at_acquirer",
    }
}

string_enum! {
    /// Forma de cobrança da instrução de cobrança: só documenta os valores, o fio é texto.
    pub enum PayChargeInstructionMethod {
        Pix = "pix",
        Boleto = "boleto",
        BankTransfer = "bank_transfer",
        Card = "card",
        Other = "other",
    }
}

string_enum! {
    /// Modalidade da cobrança: à vista ou parcelada: só documenta os valores, o fio é texto.
    pub enum PayChargeModality {
        Single = "single",
        Installments = "installments",
    }
}

string_enum! {
    /// Estado da parcela do cronograma de recebíveis do cartão: só documenta os valores, o fio é texto.
    pub enum PayChargeReceivableStatus {
        WaitingFunds = "waiting_funds",
        Released = "released",
        Refunded = "refunded",
        Chargedback = "chargedback",
    }
}

string_enum! {
    /// Estado da cobrança no adquirente: só documenta os valores, o fio é texto.
    pub enum PayChargeStatus {
        Created = "created",
        Pending = "pending",
        Authorized = "authorized",
        Paid = "paid",
        Failed = "failed",
        Expired = "expired",
        Canceled = "canceled",
        Refunded = "refunded",
        Chargedback = "chargedback",
    }
}

string_enum! {
    /// Natureza da conta do plano de contas: só documenta os valores, o fio é texto.
    pub enum PayChartNature {
        Asset = "asset",
        Liability = "liability",
        Equity = "equity",
        Revenue = "revenue",
        Expense = "expense",
        Result = "result",
    }
}

string_enum! {
    /// Título a que o comentário pertence: só documenta os valores, o fio é texto.
    pub enum PayCommentReferenceKind {
        AccountsPayable = "accounts_payable",
        AccountsReceivable = "accounts_receivable",
    }
}

string_enum! {
    /// Evento da linha do tempo do contrato: só documenta os valores, o fio é texto.
    pub enum PayContractEventKind {
        Created = "created",
        Amended = "amended",
        Readjusted = "readjusted",
        ReadjustPending = "readjust_pending",
        Renewed = "renewed",
        NonRenewal = "non_renewal",
        Ended = "ended",
        MeasurementApproved = "measurement_approved",
    }
}

string_enum! {
    /// Índice de preços com tabela mensal: só documenta os valores, o fio é texto.
    pub enum PayContractPriceIndex {
        Ipca = "ipca",
        Igpm = "igpm",
        Inpc = "inpc",
    }
}

string_enum! {
    /// Regra de reajuste do contrato: só documenta os valores, o fio é texto.
    pub enum PayContractReadjustIndex {
        None = "none",
        Ipca = "ipca",
        Igpm = "igpm",
        Inpc = "inpc",
        Fixed = "fixed",
    }
}

string_enum! {
    /// Resultado da prévia do reajuste: só documenta os valores, o fio é texto.
    pub enum PayContractReadjustPreviewStatus {
        Ready = "ready",
        Missing = "missing",
        NotApplicable = "not_applicable",
    }
}

string_enum! {
    /// Resultado da aplicação do reajuste: só documenta os valores, o fio é texto.
    pub enum PayContractReadjustResultStatus {
        Applied = "applied",
        Pending = "pending",
        NotApplicable = "not_applicable",
    }
}

string_enum! {
    /// Renovação do contrato: só documenta os valores, o fio é texto.
    pub enum PayContractRenewal {
        None = "none",
        Auto = "auto",
    }
}

string_enum! {
    /// Estado do centro de custo: só documenta os valores, o fio é texto.
    pub enum PayCostCenterStatus {
        Active = "active",
        Deleted = "deleted",
    }
}

string_enum! {
    /// Por quantos ciclos o desconto do cupom vale: só documenta os valores, o fio é texto.
    pub enum PayCouponScope {
        FirstCycle = "first_cycle",
        NCycles = "n_cycles",
        UntilDate = "until_date",
        Forever = "forever",
    }
}

string_enum! {
    /// Progresso da cobrança em cripto visto na rede: só documenta os valores, o fio é texto.
    pub enum PayCryptoProgress {
        Awaiting = "awaiting",
        Detected = "detected",
        Partial = "partial",
        Paid = "paid",
        Expired = "expired",
        Closed = "closed",
    }
}

string_enum! {
    /// O que aconteceu na cobrança do ciclo: só documenta os valores, o fio é texto.
    pub enum PayCycleChargeOutcome {
        Charged = "charged",
        DeclinedAgain = "declined_again",
        Skipped = "skipped",
    }
}

string_enum! {
    /// Tipo do contrato de dívida: só documenta os valores, o fio é texto.
    pub enum PayDebtKind {
        Loan = "loan",
        Financing = "financing",
    }
}

string_enum! {
    /// Período da taxa de juros da dívida: só documenta os valores, o fio é texto.
    pub enum PayDebtRatePeriod {
        Monthly = "monthly",
        Annual = "annual",
    }
}

/// Novo prazo do contrato.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PayDebtTermInput {
    /// Primeiro vencimento (`YYYY-MM-DD`), depois da liberação.
    pub first_due_date: NaiveDate,
    /// Número de parcelas.
    pub installments: i32,
}

impl PayDebtTermInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(first_due_date: NaiveDate, installments: i32) -> Self {
        Self {
            first_due_date,
            installments,
        }
    }
}

string_enum! {
    /// Como o desconto é calculado: só documenta os valores, o fio é texto.
    pub enum PayDiscountKind {
        Percent = "percent",
        PerStep = "per_step",
        Fixed = "fixed",
    }
}

string_enum! {
    /// Classe da conta na DRE gerencial: só documenta os valores, o fio é texto.
    pub enum PayDreClass {
        GrossRevenue = "gross_revenue",
        FinancialRevenue = "financial_revenue",
        OtherRevenue = "other_revenue",
        RevenueDeduction = "revenue_deduction",
        Cogs = "cogs",
        OperatingExpense = "operating_expense",
        Depreciation = "depreciation",
        FinancialExpense = "financial_expense",
        IncomeTax = "income_tax",
    }
}

string_enum! {
    /// De onde vem a classe efetiva da conta na DRE: só documenta os valores, o fio é texto.
    pub enum PayDreClassSource {
        Own = "own",
        Inherited = "inherited",
        Default = "default",
    }
}

string_enum! {
    /// Tratamento do vencimento em dia não útil: só documenta os valores, o fio é texto.
    pub enum PayDuePolicy {
        Advance = "advance",
        Postpone = "postpone",
        KeepDate = "keep_date",
    }
}

string_enum! {
    /// Componente embutido do adquirente, no nome do Connect.js: só documenta os valores, o fio é texto.
    pub enum PayEmbeddedComponent {
        AccountOnboarding = "account-onboarding",
        Payments = "payments",
        DisputesList = "disputes-list",
        NotificationBanner = "notification-banner",
        AccountManagement = "account-management",
    }
}

string_enum! {
    /// Lado do lançamento ou da linha de extrato: só documenta os valores, o fio é texto.
    pub enum PayEntryType {
        Debit = "debit",
        Credit = "credit",
    }
}

string_enum! {
    /// Estado da conta financeira: só documenta os valores, o fio é texto.
    pub enum PayFinancialAccountStatus {
        Active = "active",
        Suspended = "suspended",
        Closed = "closed",
    }
}

string_enum! {
    /// Como a multa do título é interpretada: só documenta os valores, o fio é texto.
    pub enum PayFineType {
        PercentOnce = "percent_once",
        FixedOnce = "fixed_once",
    }
}

string_enum! {
    /// Tipo da primeira cobrança da assinatura: só documenta os valores, o fio é texto.
    pub enum PayFirstChargeKind {
        Full = "full",
        Prorated = "prorated",
        Fixed = "fixed",
        Skipped = "skipped",
        Trial = "trial",
    }
}

string_enum! {
    /// O que a adesão cobra quando cai no meio do período: só documenta os valores, o fio é texto.
    pub enum PayFirstCyclePolicy {
        Full = "full",
        Prorated = "prorated",
        Fixed = "fixed",
        SkipIfShort = "skip_if_short",
    }
}

string_enum! {
    /// Estado de uma execução do envio ao contador: só documenta os valores, o fio é texto.
    pub enum PayFiscalDispatchStatus {
        Waiting = "waiting",
        Sent = "sent",
        Failed = "failed",
        Dead = "dead",
    }
}

string_enum! {
    /// Documento que o envio ao contador leva: só documenta os valores, o fio é texto.
    pub enum PayFiscalDocumentKind {
        XmlPackage = "xml_package",
    }
}

string_enum! {
    /// Estado do período fiscal: só documenta os valores, o fio é texto.
    pub enum PayFiscalPeriodStatus {
        Open = "open",
        Closed = "closed",
    }
}

string_enum! {
    /// Estado do bem do imobilizado: só documenta os valores, o fio é texto.
    pub enum PayFixedAssetStatus {
        Active = "active",
        Disposed = "disposed",
    }
}

string_enum! {
    /// Situação da conta no adquirente: só documenta os valores, o fio é texto.
    pub enum PayHolderAccountStatus {
        PendingKyc = "pending_kyc",
        Active = "active",
        Blocked = "blocked",
        Closed = "closed",
    }
}

string_enum! {
    /// Análise do cadastro (KYC) no adquirente: só documenta os valores, o fio é texto.
    pub enum PayHolderKycStatus {
        Pending = "pending",
        UnderReview = "under_review",
        Approved = "approved",
        Rejected = "rejected",
    }
}

string_enum! {
    /// Intervalo entre parcelas de um parcelamento: só documenta os valores, o fio é texto.
    pub enum PayInstallmentInterval {
        Monthly = "monthly",
        Biweekly = "biweekly",
        Weekly = "weekly",
    }
}

string_enum! {
    /// Nível que limitou o teto de parcelas: só documenta os valores, o fio é texto.
    pub enum PayInstallmentLimit {
        Acquirer = "acquirer",
        MerchantDisabled = "merchant_disabled",
        Merchant = "merchant",
        Sale = "sale",
        MinInstallmentAmount = "min_installment_amount",
    }
}

string_enum! {
    /// Como a taxa de juros do título é interpretada: só documenta os valores, o fio é texto.
    pub enum PayInterestType {
        PercentDaily = "percent_daily",
        PercentMonthly = "percent_monthly",
        FixedDaily = "fixed_daily",
    }
}

string_enum! {
    /// O que fazer quando o pagamento não cobre principal e encargo: só documenta os valores, o fio é texto.
    pub enum PayLateChargePolicy {
        RequireFull = "require_full",
        FreezeAtPayment = "freeze_at_payment",
    }
}

string_enum! {
    /// Critério que casou numa sugestão de conciliação: só documenta os valores, o fio é texto.
    pub enum PayMatchReason {
        ExternalId = "external_id",
        Amount = "amount",
        Document = "document",
        SameDate = "same_date",
        CloseDate = "close_date",
        Description = "description",
    }
}

string_enum! {
    /// Estado da medição do contrato: só documenta os valores, o fio é texto.
    pub enum PayMeasurementStatus {
        Draft = "draft",
        Approved = "approved",
    }
}

string_enum! {
    /// Último aviso dado sobre a obrigação: só documenta os valores, o fio é texto.
    pub enum PayObligationAlertStage {
        None = "none",
        DueSoon = "due_soon",
        Overdue = "overdue",
    }
}

string_enum! {
    /// Como o vencimento da obrigação é calculado: só documenta os valores, o fio é texto.
    pub enum PayObligationDueKind {
        DayOfMonth = "day_of_month",
        NthBusinessDay = "nth_business_day",
        LastBusinessDay = "last_business_day",
    }
}

string_enum! {
    /// Periodicidade da obrigação tributária: só documenta os valores, o fio é texto.
    pub enum PayObligationPeriodicity {
        Monthly = "monthly",
        Quarterly = "quarterly",
        Annual = "annual",
    }
}

string_enum! {
    /// Origem da regra de obrigação: só documenta os valores, o fio é texto.
    pub enum PayObligationRuleSource {
        Catalog = "catalog",
        Custom = "custom",
    }
}

string_enum! {
    /// Estado da obrigação tributária: só documenta os valores, o fio é texto.
    pub enum PayObligationStatus {
        Open = "open",
        Paid = "paid",
        Dismissed = "dismissed",
    }
}

string_enum! {
    /// Estado da operação financeira: só documenta os valores, o fio é texto.
    pub enum PayOperationStatus {
        Pending = "pending",
        Processing = "processing",
        Success = "success",
        Failed = "failed",
        Reversed = "reversed",
    }
}

string_enum! {
    /// Tipo da operação financeira do razão: só documenta os valores, o fio é texto.
    pub enum PayOperationType {
        Deposit = "deposit",
        PaymentReceived = "payment_received",
        BankCredit = "bank_credit",
        Payout = "payout",
        BankDebit = "bank_debit",
        TransferInternal = "transfer_internal",
        FeeCharged = "fee_charged",
        Reversal = "reversal",
        ReceivableAdjustment = "receivable_adjustment",
        PayableAdjustment = "payable_adjustment",
        ManualEntry = "manual_entry",
    }
}

string_enum! {
    /// Alcance organizacional da consulta ou da execução: só documenta os valores, o fio é texto.
    pub enum PayOrgScope {
        Own = "own",
        Subtree = "subtree",
    }
}

string_enum! {
    /// Forma de pagamento da baixa de um título a pagar: só documenta os valores, o fio é texto.
    pub enum PayPayableMethod {
        Pix = "pix",
        Ted = "ted",
        Boleto = "boleto",
        Cash = "cash",
        Other = "other",
    }
}

string_enum! {
    /// Prioridade do título a pagar: só documenta os valores, o fio é texto.
    pub enum PayPayablePriority {
        Normal = "normal",
        High = "high",
        Critical = "critical",
    }
}

string_enum! {
    /// Estado do link visto pelo **lojista**: só documenta os
    /// valores, o fio é texto.
    ///
    /// - `active`: no ar e o título em aberto.
    /// - `paid`: o título foi quitado.
    /// - `expired`: passou o prazo do link ou do título, com o título em aberto.
    /// - `revoked`: o lojista tirou o link do ar.
    /// - `closed`: o título foi cancelado ou estornado.
    pub enum PayPaymentLinkStatus {
        Active = "active",
        Paid = "paid",
        Expired = "expired",
        Revoked = "revoked",
        Closed = "closed",
    }
}

string_enum! {
    /// Por que uma carteira não saca: só documenta os valores, o fio é texto.
    pub enum PayPayoutBlockedCode {
        AcquirerUnavailable = "acquirer_unavailable",
        AcquirerNoPlatformPayout = "acquirer_no_platform_payout",
        SubAccountInactive = "sub_account_inactive",
        SubAccountMissing = "sub_account_missing",
        HolderDocumentMissing = "holder_document_missing",
    }
}

string_enum! {
    /// Estado de uma perna do saque: só documenta os valores, o fio é texto.
    pub enum PayPayoutLegStatus {
        Reserved = "reserved",
        Submitted = "submitted",
        AwaitingTransfer = "awaiting_transfer",
        Paid = "paid",
        Failed = "failed",
        Stuck = "stuck",
        Canceled = "canceled",
    }
}

string_enum! {
    /// Por que a cotação do saque não cabe: só documenta os valores, o fio é texto.
    pub enum PayPayoutRefusal {
        InvalidAmount = "invalid_amount",
        Insufficient = "insufficient",
        PinnedUnavailable = "pinned_unavailable",
        FeeExceedsAmount = "fee_exceeds_amount",
    }
}

string_enum! {
    /// Rota do saque: só documenta os valores, o fio é texto.
    pub enum PayPayoutRoute {
        ConnectedAccount = "connected_account",
        PlatformAccount = "platform_account",
        Pooled = "pooled",
        OperatorPix = "operator_pix",
    }
}

string_enum! {
    /// Estado do saque: só documenta os valores, o fio é texto.
    pub enum PayPayoutStatus {
        Processing = "processing",
        Completed = "completed",
        PartiallyFailed = "partially_failed",
        Failed = "failed",
    }
}

string_enum! {
    /// Meio de pagamento de um adquirente fixado: só documenta os valores, o fio é texto.
    pub enum PayPinMethod {
        Pix = "pix",
        Boleto = "boleto",
        Card = "card",
    }
}

string_enum! {
    /// Periodicidade da autorização: só documenta os valores, o fio é texto.
    pub enum PayPixMandatePeriodicity {
        Weekly = "weekly",
        Monthly = "monthly",
        Quarterly = "quarterly",
        Semiannual = "semiannual",
        Annual = "annual",
    }
}

string_enum! {
    /// Retentativa depois do vencimento: só documenta os valores, o fio é texto.
    pub enum PayPixMandateRetry {
        None = "none",
        ThreeInSevenDays = "three_in_seven_days",
    }
}

string_enum! {
    /// Estado da autorização: só documenta os valores, o fio é texto.
    pub enum PayPixMandateStatus {
        Created = "created",
        Approved = "approved",
        Rejected = "rejected",
        Expired = "expired",
        Canceled = "canceled",
    }
}

string_enum! {
    /// Estado do plano de recorrência: só documenta os valores, o fio é texto.
    pub enum PayPlanStatus {
        Active = "active",
        Archived = "archived",
    }
}

/// Corpo de `POST /v1/pay/public/links/{token}/pay`.
///
/// Só a forma de pagar, e é o contrato da
/// carteira, tenant e pagador saem todos do link no servidor. Acrescentar um
/// campo aqui é dar ao caller anônimo poder de escolher algo sobre dinheiro
/// alheio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PayPublicLinkBody {
    /// Só no método `card`: o `provider_code` da chave com que o cartão foi
    /// tokenizado. A cobrança fica presa a esse adquirente.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub card_provider_code: Nullable<String>,
    /// Só no método `card`: token de uso único do adquirente, gerado no
    /// navegador com a chave de `GET.../card-key`. Nunca o número do cartão.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub card_token: Nullable<Secret>,
    /// Criptomoeda, só no método `crypto` e entre as `crypto_assets` da vista
    /// (ex.: `XMR`). O valor no ativo sai da cotação no servidor.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub crypto_asset: Nullable<String>,
    /// Só no método `card`: parcelas entre as de `GET.../installments`
    /// (ausente = à vista). O total com a taxa sai do servidor.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub installments: Nullable<i32>,
    /// Método escolhido, entre os que o link declara: `pix`, `boleto`, `card`
    /// ou `crypto`.
    pub method: PayAcquiringMethod,
}

impl PayPublicLinkBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(method: PayAcquiringMethod) -> Self {
        Self {
            method,
            card_provider_code: Nullable::Absent,
            card_token: Nullable::Absent,
            crypto_asset: Nullable::Absent,
            installments: Nullable::Absent,
        }
    }

    /// Preenche `card_provider_code`.
    #[must_use]
    #[inline]
    pub fn card_provider_code(mut self, card_provider_code: impl Into<Nullable<String>>) -> Self {
        self.card_provider_code = card_provider_code.into();
        self
    }

    /// Preenche `card_token`.
    #[must_use]
    #[inline]
    pub fn card_token(mut self, card_token: impl Into<Nullable<Secret>>) -> Self {
        self.card_token = card_token.into();
        self
    }

    /// Preenche `crypto_asset`.
    #[must_use]
    #[inline]
    pub fn crypto_asset(mut self, crypto_asset: impl Into<Nullable<String>>) -> Self {
        self.crypto_asset = crypto_asset.into();
        self
    }

    /// Preenche `installments`.
    #[must_use]
    #[inline]
    pub fn installments(mut self, installments: impl Into<Nullable<i32>>) -> Self {
        self.installments = installments.into();
        self
    }
}

string_enum! {
    /// Estado do link de pagamento visto pelo pagador: só documenta os valores, o fio é texto.
    pub enum PayPublicLinkStatus {
        Open = "open",
        Paid = "paid",
    }
}

string_enum! {
    /// Canal em que o recibo ao pagador sai: só documenta os valores, o fio é texto.
    pub enum PayReceiptChannel {
        Email = "email",
        Whatsapp = "whatsapp",
    }
}

string_enum! {
    /// Estado do título a receber: só documenta os valores, o fio é texto.
    pub enum PayReceivableStatus {
        Open = "open",
        Partial = "partial",
        Paid = "paid",
        Overdue = "overdue",
        Canceled = "canceled",
        Refunded = "refunded",
    }
}

string_enum! {
    /// UF do endereço do cadastro de KYC: só documenta os valores, o fio é texto.
    pub enum PayRecipientAddressState {
        Ac = "AC",
        Al = "AL",
        Ap = "AP",
        Am = "AM",
        Ba = "BA",
        Ce = "CE",
        Df = "DF",
        Es = "ES",
        Go = "GO",
        Ma = "MA",
        Mt = "MT",
        Ms = "MS",
        Mg = "MG",
        Pa = "PA",
        Pb = "PB",
        Pr = "PR",
        Pe = "PE",
        Pi = "PI",
        Rj = "RJ",
        Rn = "RN",
        Rs = "RS",
        Ro = "RO",
        Rr = "RR",
        Sc = "SC",
        Sp = "SP",
        Se = "SE",
        To = "TO",
    }
}

string_enum! {
    /// Tipo da conta bancária de liquidação do recipient: só documenta os valores, o fio é texto.
    pub enum PayRecipientBankAccountType {
        Checking = "checking",
        Savings = "savings",
    }
}

string_enum! {
    /// Gatilho da migração de sub-conta: só documenta os valores, o fio é texto.
    pub enum PayRecipientMigrationReason {
        LossesCollectorChange = "losses_collector_change",
        FeesCollectorChange = "fees_collector_change",
        LegalEntityChange = "legal_entity_change",
        ReonboardingAfterRefusal = "reonboarding_after_refusal",
    }
}

string_enum! {
    /// Estado normalizado da sub-conta e de cada meio dela: só documenta os valores, o fio é texto.
    pub enum PayRecipientStatus {
        Pending = "pending",
        Active = "active",
        Refused = "refused",
        Suspended = "suspended",
        Inactive = "inactive",
    }
}

string_enum! {
    /// Resultado da conciliação bancária: só documenta os valores, o fio é texto.
    pub enum PayReconciliationStatus {
        Matched = "matched",
        Divergent = "divergent",
        Unmatched = "unmatched",
    }
}

string_enum! {
    /// Se e como o adquirente estorna o meio consultado: só documenta os valores, o fio é texto.
    pub enum PayRefundCapability {
        Unsupported = "unsupported",
        FullOnly = "full_only",
        FullOrPartial = "full_or_partial",
    }
}

string_enum! {
    /// Parcela que acumula o resto do arredondamento: só documenta os valores, o fio é texto.
    pub enum PayRemainderTarget {
        Last = "last",
        First = "first",
    }
}

string_enum! {
    /// Estado do cartão salvo: só documenta os valores, o fio é texto.
    pub enum PaySavedCardStatus {
        Active = "active",
        PendingAuthentication = "pending_authentication",
        Revoked = "revoked",
    }
}

/// Resultado do cancelamento em lote de uma série de parcelas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PaySeriesCanceledDto {
    /// Quantas parcelas `open`/`overdue` foram efetivamente canceladas.
    #[serde(with = "crate::wire::exact")]
    pub canceled_count: i64,
    /// Ids (snowflake decimal) das parcelas canceladas.
    pub canceled_ids: Vec<String>,
}

string_enum! {
    /// Frequência de uma série de títulos ou de um plano de recorrência: só documenta os valores, o fio é texto.
    pub enum PaySeriesFrequency {
        Monthly = "monthly",
        Quarterly = "quarterly",
        Semiannual = "semiannual",
        Annual = "annual",
    }
}

string_enum! {
    /// Alcance da edição de uma série de títulos: só documenta os valores, o fio é texto.
    pub enum PaySeriesUpdateScope {
        FromCurrent = "from_current",
        AllOpen = "all_open",
    }
}

/// Resultado da atualização em lote de uma série de parcelas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PaySeriesUpdatedDto {
    /// Quantas parcelas `open`/`overdue` foram efetivamente atualizadas.
    #[serde(with = "crate::wire::exact")]
    pub updated_count: i64,
}

string_enum! {
    /// Anexo do Simples Nacional: só documenta os valores, o fio é texto.
    pub enum PaySimplesAnexo {
        I = "i",
        Ii = "ii",
        Iii = "iii",
        Iv = "iv",
        V = "v",
    }
}

string_enum! {
    /// Situação da receita contra o sublimite e o teto do Simples: só documenta os valores, o fio é texto.
    pub enum PaySimplesLevel {
        Ok = "ok",
        ApproachingSublimit = "approaching_sublimit",
        SublimitExceeded = "sublimit_exceeded",
        SublimitExceededOver20 = "sublimit_exceeded_over_20",
        ApproachingCeiling = "approaching_ceiling",
        CeilingExceeded = "ceiling_exceeded",
        CeilingExceededOver20 = "ceiling_exceeded_over_20",
    }
}

string_enum! {
    /// Limite do Simples: só documenta os valores, o fio é texto.
    pub enum PaySimplesLimit {
        Sublimit = "sublimit",
        Ceiling = "ceiling",
    }
}

string_enum! {
    /// Tipo de um ciclo simulado do plano: só documenta os valores, o fio é texto.
    pub enum PaySimulatedCycleKind {
        Full = "full",
        Prorated = "prorated",
        Fixed = "fixed",
        SetupFeeOnly = "setup_fee_only",
        Regular = "regular",
    }
}

string_enum! {
    /// Desfecho não pago simulado de uma cobrança: só documenta os valores, o fio é texto.
    pub enum PaySimulatedOutcome {
        Failed = "failed",
        Expired = "expired",
    }
}

string_enum! {
    /// Natureza do sócio que recebe: só documenta os valores, o fio é texto.
    pub enum PaySocioPartnerKind {
        Individual = "individual",
        Holding = "holding",
        LegalEntity = "legal_entity",
        Other = "other",
    }
}

string_enum! {
    /// Natureza fiscal do pagamento ao sócio: só documenta os valores, o fio é texto.
    pub enum PaySocioPaymentKind {
        ProLabore = "pro_labore",
        ProfitDistribution = "profit_distribution",
        Remessa = "remessa",
        Other = "other",
    }
}

string_enum! {
    /// Categoria da regra de split: só documenta os valores, o fio é texto.
    pub enum PaySplitCategory {
        GatewayFee = "GATEWAY_FEE",
        PlatformFee = "PLATFORM_FEE",
        Commission = "COMMISSION",
        Tax = "TAX",
        Reserve = "RESERVE",
        Royalty = "ROYALTY",
        Partner = "PARTNER",
    }
}

string_enum! {
    /// Estratégia do recebedor primário do split: só documenta os valores, o fio é texto.
    pub enum PaySplitPrimaryStrategy {
        ChargeBeneficiary = "charge_beneficiary",
        ExplicitWallet = "explicit_wallet",
    }
}

string_enum! {
    /// Método do perfil de split: o do adquirente, ou vazio quando o
    /// perfil vale para qualquer um. Só documenta os valores, o fio é texto.
    pub enum PaySplitProfileMethod {
        Pix = "pix",
        Boleto = "boleto",
        Card = "card",
        Crypto = "crypto",
        Empty = "",
    }
}

string_enum! {
    /// Tipo da regra de split: só documenta os valores, o fio é texto.
    pub enum PaySplitRuleType {
        Fixed = "FIXED",
        Percentage = "PERCENTAGE",
    }
}

string_enum! {
    /// Conferência da conta do arquivo com a conta bancária escolhida: só documenta os valores, o fio é texto.
    pub enum PayStatementAccountCheck {
        Match = "match",
        Mismatch = "mismatch",
        Unknown = "unknown",
    }
}

string_enum! {
    /// Formato do arquivo de extrato: só documenta os valores, o fio é texto.
    pub enum PayStatementFileFormat {
        Ofx = "ofx",
        Cnab240 = "cnab240",
    }
}

string_enum! {
    /// Origem da linha de extrato bancário: só documenta os valores, o fio é texto.
    pub enum PayStatementSource {
        Ofx = "ofx",
        Manual = "manual",
        Api = "api",
        Cnab = "cnab",
    }
}

string_enum! {
    /// Aviso de leitura do arquivo de extrato: só documenta os valores, o fio é texto.
    pub enum PayStatementWarningCode {
        ZeroAmountSkipped = "zero_amount_skipped",
        BalanceLineSkipped = "balance_line_skipped",
        FitidReused = "fitid_reused",
        FitidMissing = "fitid_missing",
        DebitSignFixed = "debit_sign_fixed",
        TotalsMismatch = "totals_mismatch",
        SegmentIgnored = "segment_ignored",
        CurrencyMismatch = "currency_mismatch",
    }
}

string_enum! {
    /// Estado da assinatura: só documenta os valores, o fio é texto.
    pub enum PaySubscriptionStatus {
        Active = "active",
        Paused = "paused",
        Canceled = "canceled",
        PastDue = "past_due",
    }
}

string_enum! {
    /// Estado que o operador pode dar à assinatura: só documenta os valores, o fio é texto.
    pub enum PaySubscriptionStatusChange {
        Active = "active",
        Paused = "paused",
        Canceled = "canceled",
    }
}

string_enum! {
    /// Confiança de uma sugestão do assistente: só documenta os valores, o fio é texto.
    pub enum PaySuggestionConfidence {
        High = "high",
        Medium = "medium",
        Low = "low",
    }
}

string_enum! {
    /// Imposto da alíquota: só documenta os valores, o fio é texto.
    pub enum PayTaxKind {
        Iss = "iss",
        Icms = "icms",
        Ipi = "ipi",
        Pis = "pis",
        Cofins = "cofins",
        Irpj = "irpj",
        Csll = "csll",
        Inss = "inss",
        Simples = "simples",
        Other = "other",
    }
}

string_enum! {
    /// Modalidade empresarial da alíquota: só documenta os valores, o fio é texto.
    pub enum PayTaxModality {
        Mei = "mei",
        Ei = "ei",
        Eireli = "eireli",
        Slu = "slu",
        Ltda = "ltda",
        Sa = "sa",
        Other = "other",
    }
}

string_enum! {
    /// Regime tributário do plano fiscal: só documenta os valores, o fio é texto.
    pub enum PayTaxRegime {
        Mei = "mei",
        SimplesNacional = "simples_nacional",
        LucroPresumido = "lucro_presumido",
        LucroReal = "lucro_real",
        Ltda = "ltda",
    }
}

string_enum! {
    /// Como a multa da condição é interpretada, na resposta: só documenta os valores, o fio é texto.
    pub enum PayTermsFineType {
        PercentOnce = "percent_once",
        FixedOnce = "fixed_once",
        Empty = "",
    }
}

string_enum! {
    /// Como a taxa de juros da condição é interpretada, na resposta: só documenta os valores, o fio é texto.
    pub enum PayTermsInterestType {
        PercentDaily = "percent_daily",
        PercentMonthly = "percent_monthly",
        FixedDaily = "fixed_daily",
        Empty = "",
    }
}

string_enum! {
    /// Status contado no resumo de títulos: os de receber e os de pagar (o fio é texto).
    pub enum PayTitleSummaryStatus {
        Open = "open",
        Partial = "partial",
        Paid = "paid",
        Overdue = "overdue",
        Canceled = "canceled",
        Refunded = "refunded",
        PendingApproval = "pending_approval",
        Rejected = "rejected",
    }
}

string_enum! {
    /// Como os dias grátis do cupom somam ao teste do plano: só documenta os valores, o fio é texto.
    pub enum PayTrialStacking {
        Add = "add",
        Max = "max",
    }
}

string_enum! {
    /// Estado da carteira: só documenta os valores, o fio é texto.
    pub enum PayWalletStatus {
        Active = "active",
        Frozen = "frozen",
        Closed = "closed",
    }
}

/// Lista de títulos a pagar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PayablesListDto {
    /// Títulos.
    pub items: Vec<AccountsPayableDto>,
    /// Cursor opaco da próxima página (vazio = última página).
    pub next_page_token: String,
}

impl crate::Page for PayablesListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for PayablesListDto {
    type Item = AccountsPayableDto;
    fn into_items(self) -> Vec<AccountsPayableDto> {
        self.items
    }
}

/// Condição de pagamento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PaymentConditionDto {
    /// `true` se a condição está ativa.
    pub active: bool,
    /// Criação (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Snowflake.
    pub id: String,
    /// Parcelas (`d+N` × % do total).
    pub installments: Vec<PaymentConditionInstallmentDto>,
    /// Nome da condição (ex.: `"30/60/90"`).
    pub name: String,
    /// Observação (vazio = sem).
    pub note: String,
    /// Organização dona (vazio = escopo tenant).
    pub organization_id: String,
    /// Última atualização (`null` = nunca).
    pub updated_at: Option<DateTime<Utc>>,
}

/// Parcela de uma Condição de pagamento (item do corpo de criação).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PaymentConditionInstallmentBody {
    /// Offset em dias a partir da emissão (`d+N`).
    pub day_offset: i32,
    /// Percentual do total (decimal string, ex.: `"33.33"`).
    #[serde(with = "crate::wire::exact")]
    pub percent: Decimal,
}

impl PaymentConditionInstallmentBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(day_offset: i32, percent: Decimal) -> Self {
        Self {
            day_offset,
            percent,
        }
    }
}

/// Parcela de uma Condição de pagamento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PaymentConditionInstallmentDto {
    /// Offset em dias a partir da emissão (`d+N`).
    pub day_offset: i32,
    /// Percentual do total (decimal string); a soma das parcelas é 100.
    #[serde(with = "crate::wire::exact")]
    pub percent: Decimal,
}

/// Lista paginada de Condições de pagamento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PaymentConditionsListDto {
    /// Condições de pagamento da página atual.
    pub items: Vec<PaymentConditionDto>,
    /// Cursor opaco da próxima página (vazio = última página).
    pub next_page_token: String,
}

impl crate::Page for PaymentConditionsListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for PaymentConditionsListDto {
    type Item = PaymentConditionDto;
    fn into_items(self) -> Vec<PaymentConditionDto> {
        self.items
    }
}

/// O link como o **lojista** o vê.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PaymentLinkDto {
    /// Título que este link cobra.
    pub accounts_receivable_id: String,
    /// Métodos oferecidos ao pagador.
    pub allowed_methods: Vec<PayAcquiringMethod>,
    /// Criação (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Prazo próprio do link (RFC3339; `null` = sem prazo próprio).
    pub expires_at: Option<DateTime<Utc>>,
    /// Snowflake do link.
    pub id: String,
    /// Teto de parcelas do cartão neste link (ausente = só a política do
    /// lojista manda).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_installments: Option<i32>,
    /// Organização dona (vazio = escopo tenant).
    pub organization_id: String,
    /// Nome de quem cobra, congelado na criação (vazio = não resolvido).
    pub payee_display_name: String,
    /// Instante da revogação (RFC3339; `null` = no ar).
    pub revoked_at: Option<DateTime<Utc>>,
    /// Token opaco publicado ao pagador.
    ///
    /// Sai aqui porque quem cria o link precisa da URL para enviar. Além da
    /// criação, só a listagem do lojista o repete, e com a mesma permissão de
    /// criar (`pay.payment-link.create`): quem pode publicar o link pode
    /// reenviá-lo (emenda ).
    pub token: Secret,
    /// URL pública pronta para enviar ao pagador: host do tenant que serve o
    /// App ou, sem ele, o hub, no caminho `/link/<token>`. Vazio quando não há
    /// origem configurada. O cliente usa esta URL e não monta a sua.
    pub url: String,
}

/// Um link na listagem do lojista.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PaymentLinkListItemDto {
    /// Tentativas de cartão na janela corrente do teto.
    pub card_attempts: i32,
    /// O link, com a URL pronta para reenviar.
    pub link: PaymentLinkDto,
    /// Quitação do título (RFC3339; `null` = não quitado).
    pub paid_at: Option<DateTime<Utc>>,
    /// Emissões de instrumento (Pix, boleto, cripto) na janela corrente do
    /// teto anti-abuso. Zera quando a janela vira.
    pub pay_attempts: i32,
    /// Estado do título que o link cobra (`open`, `paid`, `canceled`,
    /// `refunded`...).
    pub receivable_status: PayReceivableStatus,
    /// Estado do link para o lojista.
    pub status: PayPaymentLinkStatus,
}

/// Página de links de pagamento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PaymentLinksListDto {
    /// Links da página, do mais novo para o mais antigo.
    pub items: Vec<PaymentLinkListItemDto>,
    /// Cursor da próxima página (vazio = fim).
    pub next_page_token: String,
}

impl crate::Page for PaymentLinksListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for PaymentLinksListDto {
    type Item = PaymentLinkListItemDto;
    fn into_items(self) -> Vec<PaymentLinkListItemDto> {
        self.items
    }
}

/// Saque consolidado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PayoutDto {
    /// Valor pedido (decimal string).
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// RFC3339.
    pub created_at: DateTime<Utc>,
    /// Moeda ISO-4217.
    pub currency: String,
    /// Conta (Snowflake decimal).
    pub financial_account_id: String,
    /// Saque (Snowflake decimal).
    pub id: String,
    /// Chave de idempotência do pedido.
    pub idempotency_key: String,
    /// Uma perna por adquirente.
    pub legs: Vec<PayoutLegDto>,
    /// Adquirente fixado.
    pub pinned_provider_id: Option<String>,
    /// Quem pediu (user id).
    pub requested_by: Option<String>,
    /// `processing`, `completed`, `partially_failed` ou `failed`.
    pub status: PayPayoutStatus,
}

/// Uma perna do saque.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PayoutLegDto {
    /// Valor (decimal string).
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Id no adquirente.
    pub external_id: Option<String>,
    /// Estado cru no adquirente.
    pub external_status: Option<String>,
    /// Tarifa informada pelo adquirente (decimal string).
    #[serde(default, with = "crate::wire::exact")]
    pub fee: Option<Decimal>,
    /// Tarifa de saque prevista, fixada quando o saque nasceu (decimal
    /// string); ausente = sem tarifa cadastrada.
    #[serde(default, with = "crate::wire::exact")]
    pub fee_expected: Option<Decimal>,
    /// Perna (Snowflake decimal).
    pub id: String,
    /// Quanto o cliente recebe, valor menos tarifa prevista (decimal string);
    /// ausente sem tarifa cadastrada.
    #[serde(default, with = "crate::wire::exact")]
    pub net_amount: Option<Decimal>,
    /// Código do adquirente.
    pub provider_code: String,
    /// Adquirente (Snowflake decimal).
    pub provider_id: String,
    /// Nome do adquirente.
    pub provider_name: String,
    /// `connected_account`, `platform_account`, `pooled` ou `operator_pix`.
    pub route: PayPayoutRoute,
    /// `reserved`, `submitted`, `awaiting_transfer`, `paid`, `failed`,
    /// `stuck` ou `canceled`.
    pub status: PayPayoutLegStatus,
    /// Referência do repasse do bolsão.
    pub transfer_reference: Option<String>,
    /// RFC3339.
    pub updated_at: DateTime<Utc>,
    /// Carteira (Snowflake decimal).
    pub wallet_id: String,
}

/// Página de saques.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PayoutPageDto {
    /// Mais novos primeiro.
    pub items: Vec<PayoutDto>,
    /// Token da próxima página (vazio = fim).
    pub next_page_token: String,
}

impl crate::Page for PayoutPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for PayoutPageDto {
    type Item = PayoutDto;
    fn into_items(self) -> Vec<PayoutDto> {
        self.items
    }
}

/// Cotação do saque.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PayoutQuoteDto {
    /// Soma do que pode sair agora (decimal string).
    #[serde(with = "crate::wire::exact")]
    pub available: Decimal,
    /// Soma das tarifas previstas (decimal string); ausente sem plano ou se
    /// alguma perna não tem tarifa cadastrada.
    #[serde(default, with = "crate::wire::exact")]
    pub fee_total: Option<Decimal>,
    /// O plano para o valor pedido (vazio quando não cabe ou sem valor).
    pub legs: Vec<PlannedPayoutLegDto>,
    /// Quanto o cliente recebe no total (decimal string); ausente sem plano ou
    /// se alguma perna não tem tarifa cadastrada.
    #[serde(default, with = "crate::wire::exact")]
    pub net_total: Option<Decimal>,
    /// `invalid_amount`, `insufficient`, `pinned_unavailable` ou
    /// `fee_exceeds_amount`; ausente = cabe.
    pub refusal: Option<PayPayoutRefusal>,
    /// As carteiras da conta na moeda.
    pub sources: Vec<PayoutSourceDto>,
}

/// Uma carteira da conta, sacável ou com o motivo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PayoutSourceDto {
    /// Saldo da carteira (decimal string).
    #[serde(with = "crate::wire::exact")]
    pub balance: Decimal,
    /// Código estável do motivo: `acquirer_unavailable`,
    /// `acquirer_no_platform_payout`, `sub_account_inactive`,
    /// `sub_account_missing` ou `holder_document_missing`; ausente = saca.
    pub blocked_code: Option<PayPayoutBlockedCode>,
    /// Por que não saca, quando não saca (texto em inglês, para log e
    /// suporte; a tela traduz pelo `blocked_code`).
    pub blocked_reason: Option<String>,
    /// Parte fixa da tarifa de saque do adquirente (decimal string);
    /// ausente = não cadastrada, nunca zero.
    #[serde(default, with = "crate::wire::exact")]
    pub payout_fee_fixed: Option<Decimal>,
    /// Parte percentual (0 a 100) da tarifa de saque (decimal string);
    /// ausente = não cadastrada, nunca zero.
    #[serde(default, with = "crate::wire::exact")]
    pub payout_fee_percent: Option<Decimal>,
    /// Código do adquirente.
    pub provider_code: String,
    /// Adquirente (Snowflake decimal).
    pub provider_id: String,
    /// Nome do adquirente.
    pub provider_name: String,
    /// `connected_account`, `platform_account`, `pooled` ou `operator_pix`;
    /// ausente = não saca.
    pub route: Option<PayPayoutRoute>,
    /// Carteira (Snowflake decimal).
    pub wallet_id: String,
}

/// Oferta do Pix Automático no tenant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PixAutomaticOfferDto {
    /// O tenant pode oferecer o meio.
    pub offered: bool,
    /// Código do adquirente.
    pub provider_code: Option<String>,
    /// Adquirente que oferece (Snowflake decimal).
    pub provider_id: Option<String>,
}

/// Autorização de Pix Automático.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PixMandateDto {
    /// Valor fixo de cada parcela (decimal string).
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Copia e cola para o pagador autorizar.
    pub copy_paste: Option<String>,
    /// RFC3339.
    pub created_at: DateTime<Utc>,
    /// Titular.
    pub debtor_name: String,
    /// Último vencimento coberto.
    pub end: Option<NaiveDate>,
    /// Id da autorização no adquirente.
    pub external_id: String,
    /// Autorização (Snowflake decimal).
    pub id: String,
    /// Descrição que o pagador vê.
    pub object: String,
    /// Periodicidade.
    pub periodicity: PayPixMandatePeriodicity,
    /// Código do adquirente.
    pub provider_code: String,
    /// Adquirente (Snowflake decimal).
    pub provider_id: String,
    /// Retentativa.
    pub retry: PayPixMandateRetry,
    /// Primeiro vencimento coberto.
    pub start: NaiveDate,
    /// Estado.
    pub status: PayPixMandateStatus,
    /// Assinatura coberta.
    pub subscription_id: Option<String>,
}

/// Agenda simulada de uma adesão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PlanScheduleSimulationDto {
    /// Moeda ISO 4217.
    pub currency: String,
    /// Os ciclos, na ordem em que seriam emitidos.
    pub cycles: Vec<SimulatedCycleDto>,
    /// O que a adesão cobra no ato.
    pub first_charge: FirstChargeDto,
    /// `monthly` | `quarterly` | `semiannual` | `annual`.
    pub frequency: PaySeriesFrequency,
    /// Valor cheio de cada ciclo comum.
    #[serde(with = "crate::wire::exact")]
    pub recurring_amount: Decimal,
    /// Dia da adesão simulada (`YYYY-MM-DD`).
    pub started_on: NaiveDate,
    /// Efeito do cupom de dias. `null` = simulação sem cupom.
    pub trial_coupon: Option<SimulatedTrialCouponDto>,
    /// Último dia grátis (`YYYY-MM-DD`, inclusivo), com o cupom de dias aplicado. `null` =
    /// sem teste. ⚠️ Na assinatura o `trial_ends_on` é o primeiro dia cobrável
    /// (exclusivo): aqui é o dia anterior, que é o que a tela mostra.
    pub trial_ends_on: Option<NaiveDate>,
}

/// Uma parte do plano: quanto sai de qual adquirente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PlannedPayoutLegDto {
    /// Valor (decimal string).
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Tarifa de saque prevista (decimal string); ausente = adquirente sem
    /// tarifa cadastrada.
    #[serde(default, with = "crate::wire::exact")]
    pub fee_expected: Option<Decimal>,
    /// Quanto o cliente recebe, valor menos tarifa (decimal string); ausente
    /// sem tarifa cadastrada.
    #[serde(default, with = "crate::wire::exact")]
    pub net_amount: Option<Decimal>,
    /// Código do adquirente.
    pub provider_code: String,
    /// Adquirente (Snowflake decimal).
    pub provider_id: String,
    /// Nome do adquirente.
    pub provider_name: String,
    /// Rota da perna.
    pub route: PayPayoutRoute,
    /// Carteira (Snowflake decimal).
    pub wallet_id: String,
}

/// O pedido de entrada por posse.
///
/// 🚨 **Não há `x-portal-session` aqui**: esta é a porta, e quem bate nela ainda
/// não tem sessão nenhuma. O que identifica o lojista é a chave **pública** da
/// página dele.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PortalAccessBody {
    /// O e-mail digitado.
    ///
    /// ⚠️ **Não é para onde o código vai**: ele serve para achar a pessoa no
    /// cadastro e morre ali. O código sai para o e-mail que **está** no
    /// cadastro.
    pub email: String,
    /// A prova de trabalho desta tentativa de entrada.
    ///
    /// 🚨 Sai de `POST /v1/pay/public/portal/challenge`, e **um desafio do
    /// escopo do checkout não serve aqui**: se servisse, quem quisesse varrer a
    /// entrada do portal resolveria provas na rota mais barata que houvesse e
    /// as gastaria nesta.
    /// ⚠️ **Opcional no schema, e não na prática**: corpo sem `pow` precisa
    /// chegar ao serviço e voltar com a MESMA recusa da prova errada, senão
    /// "faltou o campo" teria envelope próprio.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub pow: Nullable<PowSolutionBody>,
    /// A chave pública da página de entrada, 32 caracteres hexadecimais.
    pub public_key: String,
}

impl PortalAccessBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(email: impl Into<String>, public_key: impl Into<String>) -> Self {
        Self {
            email: email.into(),
            public_key: public_key.into(),
            pow: Nullable::Absent,
        }
    }

    /// Preenche `pow`.
    #[must_use]
    #[inline]
    pub fn pow(mut self, pow: impl Into<Nullable<PowSolutionBody>>) -> Self {
        self.pow = pow.into();
        self
    }
}

/// O desafio de entrada emitido, do jeito que a tela precisa saber dele.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PortalAccessChallengeDto {
    /// Em quantos minutos o código vence.
    ///
    /// 🚨 **É a resposta inteira, e ela é a mesma com e sem pessoa por trás do
    /// e-mail.** Um campo a mais aqui - "enviado", "não encontrado", o endereço
    /// mascarado - transformaria a rota num verificador de clientes de qualquer
    /// loja da plataforma.
    #[serde(with = "crate::wire::exact")]
    pub expires_in_minutes: i64,
}

/// A conta inteira, como a primeira tela do portal a mostra.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PortalAccountDto {
    /// Cartões salvos dela.
    pub cards: Vec<PortalCardDto>,
    /// Cadastro da pessoa dona da sessão.
    pub person: PortalPersonDto,
    /// O que esta sessão pode fazer: `manage` ou `read_only`.
    pub scope: String,
    /// Assinaturas dela.
    pub subscriptions: Vec<PortalSubscriptionDto>,
}

/// O endereço que o assinante corrige.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PortalAddressBody {
    /// Cidade.
    pub city: String,
    /// Complemento, opcional.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub complement: Nullable<String>,
    /// País ISO 3166-1 alpha-2. Ausente ou vazio = `BR`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub country: Nullable<String>,
    /// Bairro.
    pub neighborhood: String,
    /// Número.
    pub number: String,
    /// CEP. Pontuação é aceita: o servidor guarda só os oito dígitos.
    pub postal_code: String,
    /// UF, duas letras.
    pub state: String,
    /// Logradouro.
    pub street: String,
}

impl PortalAddressBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(required: PortalAddressBodyRequired) -> Self {
        Self {
            city: required.city,
            neighborhood: required.neighborhood,
            number: required.number,
            postal_code: required.postal_code,
            state: required.state,
            street: required.street,
            complement: Nullable::Absent,
            country: Nullable::Absent,
        }
    }

    /// Preenche `complement`.
    #[must_use]
    #[inline]
    pub fn complement(mut self, complement: impl Into<Nullable<String>>) -> Self {
        self.complement = complement.into();
        self
    }

    /// Preenche `country`.
    #[must_use]
    #[inline]
    pub fn country(mut self, country: impl Into<Nullable<String>>) -> Self {
        self.country = country.into();
        self
    }
}

/// Campos obrigatórios de [`PortalAddressBody`].
#[derive(Debug, Clone, PartialEq)]
pub struct PortalAddressBodyRequired {
    /// Cidade.
    pub city: String,
    /// Bairro.
    pub neighborhood: String,
    /// Número.
    pub number: String,
    /// CEP. Pontuação é aceita: o servidor guarda só os oito dígitos.
    pub postal_code: String,
    /// UF, duas letras.
    pub state: String,
    /// Logradouro.
    pub street: String,
}

/// O endereço do cadastro, como o portal o mostra e como ele volta na correção.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PortalAddressDto {
    /// Cidade.
    pub city: String,
    /// Complemento.
    pub complement: String,
    /// País ISO 3166-1 alpha-2.
    pub country: String,
    /// Bairro.
    pub neighborhood: String,
    /// Número.
    pub number: String,
    /// CEP, só dígitos.
    pub postal_code: String,
    /// UF (duas letras).
    pub state: String,
    /// Logradouro.
    pub street: String,
}

/// O motivo declarado por quem pede para sair.
///
/// ⚠️ Corpo **opcional inteiro**: quem cancela sem dizer nada cancela do mesmo
/// jeito. Exigir motivo transformaria a saída num pedágio, e o dado que ele
/// alimenta (relatório de evasão) não vale isso.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct PortalCancellationBody {
    /// Motivo livre, no máximo 500 caracteres.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub reason: Nullable<String>,
}

impl PortalCancellationBody {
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

/// Um cartão salvo, como o portal o mostra.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PortalCardDto {
    /// Bandeira (nula quando o adquirente não reportou).
    pub brand: Option<String>,
    /// Snowflake do cartão salvo.
    pub card_id: String,
    /// Mês de validade (1..12), nulo quando não reportado.
    pub exp_month: Option<i32>,
    /// Ano de validade com quatro dígitos, nulo quando não reportado.
    pub exp_year: Option<i32>,
    /// Últimos quatro dígitos.
    pub last_four: String,
    /// `active` | `pending_authentication` | `revoked`.
    pub status: PaySavedCardStatus,
}

/// O desafio emitido, do jeito que a tela precisa saber dele.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PortalContactChallengeDto {
    /// Em quantos minutos o código vence.
    ///
    /// ⚠️ **Não diz para onde o código foi**: o endereço já aparece na conta para
    /// quem tem a sessão, e repeti-lo aqui daria um jeito curto de confirmar o
    /// canal de alguém sem abrir a conta inteira.
    #[serde(with = "crate::wire::exact")]
    pub expires_in_minutes: i64,
}

/// O pedido de troca de canal de recuperação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PortalContactChangeBody {
    /// Qual canal muda: `email` ou `phone`.
    pub channel: PortalContactChannel,
    /// O valor **novo**.
    ///
    /// 🚨 **Não é para onde o código vai.** O código vai ao canal que já está no
    /// cadastro; este valor viaja para o corpo da mensagem poder dizer o que ele
    /// autoriza (mascarado) e para ficar amarrado ao hash do código.
    pub new_value: String,
}

impl PortalContactChangeBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(channel: PortalContactChannel, new_value: impl Into<String>) -> Self {
        Self {
            channel,
            new_value: new_value.into(),
        }
    }
}

string_enum! {
    /// Canal de recuperação que a troca de contato altera: só documenta os valores, o fio é texto.
    pub enum PortalContactChannel {
        Email = "email",
        Phone = "phone",
    }
}

/// O cartão **novo** que o assinante acabou de digitar.
///
/// 🚨 **Não existe campo de número de cartão**, e é essa ausência que mantém a
/// plataforma fora do escopo caro da norma: o navegador tokeniza direto no
/// adquirente com a chave de `GET.../card-key`, e o que chega aqui é um token
/// de uso único. Um campo que o servidor "ignorasse" ainda chegaria ao servidor
/// e ainda passaria por log de acesso.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PortalNewCardBody {
    /// Token de uso único devolvido pelo SDK do adquirente.
    pub card_token: Secret,
}

impl PortalNewCardBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(card_token: impl Into<Secret>) -> Self {
        Self {
            card_token: card_token.into(),
        }
    }
}

/// O que a página recebe depois de mandar o cartão novo.
///
/// ⚠️ **`card_authentication` e `subscription` são excludentes**: ou veio
/// desafio e a assinatura **não** mudou, ou não veio e ela já aponta para o
/// cartão novo. Amarrar um cartão pendente faria a próxima mensalidade nascer
/// contra uma credencial que o emissor ainda não autorizou.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PortalNewCardDto {
    /// Desafio 3-D Secure, quando o emissor o exigiu. Uso único: sai desta
    /// resposta e de nenhuma leitura posterior.
    pub card_authentication: Option<CardChallengeDto>,
    /// Ponteiro do cartão no cofre. É com ele que a página chama
    /// `PUT.../card` depois de o portador completar o desafio.
    pub saved_card_id: String,
    /// A assinatura já reapontada, quando não houve desafio.
    pub subscription: Option<PortalSubscriptionDto>,
}

/// O cadastro da pessoa, como o portal o mostra.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PortalPersonDto {
    /// Endereço do cadastro, nulo quando a pessoa não tem endereço gravado.
    ///
    /// ⚠️ Vem **inteiro**, ao contrário do documento: é o campo que o assinante
    /// corrige pelo portal, e um formulário que não sabe o que está
    /// gravado hoje faria a pessoa redigitar o endereço todo para trocar o
    /// número da casa.
    pub address: Option<PortalAddressDto>,
    /// Documento **mascarado** (ex.: `***456789**`).
    ///
    /// 🚨 Mascarado do lado do servidor: a página do portal roda hoje num
    /// domínio de terceiro, e mandar o CPF inteiro para lá o entrega a qualquer
    /// script que o lojista tenha ali.
    pub document: String,
    /// E-mail de cobrança.
    pub email: String,
    /// Nome.
    pub name: String,
    /// Snowflake da pessoa no `iam`.
    pub person_id: String,
    /// Telefone.
    pub phone: String,
}

/// A correção de cadastro pelo portal.
///
/// 🚨 **Não há campo de documento, e não há campo de e-mail ou telefone.** A
/// ausência é o controle: um campo que o servidor ignorasse ainda chegaria à
/// tela como se pudesse ser editado. Documento identifica a pessoa perante o
/// fisco; e-mail e telefone são o canal de recuperação e têm caminho próprio,
/// com prova de posse.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PortalProfileBody {
    /// Endereço **inteiro**. Ausente ou nulo = não mexe no que está gravado.
    ///
    /// ⚠️ É tudo ou nada de propósito: endereço pela metade deixaria no cadastro
    /// uma rua de uma cidade com o CEP de outra, e é para esse endereço que a
    /// mercadoria vai.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub address: Nullable<PortalAddressBody>,
    /// Nome, obrigatório.
    pub name: String,
}

impl PortalProfileBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            address: Nullable::Absent,
        }
    }

    /// Preenche `address`.
    #[must_use]
    #[inline]
    pub fn address(mut self, address: impl Into<Nullable<PortalAddressBody>>) -> Self {
        self.address = address.into();
        self
    }
}

/// A sessão do portal recém-aberta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PortalSessionDto {
    /// Quando ela morre (RFC3339).
    pub expires_at: DateTime<Utc>,
    /// Minutos de vida.
    #[serde(with = "crate::wire::exact")]
    pub expires_in_minutes: i64,
    /// Para onde devolver a pessoa ao terminar.
    pub return_url: Option<String>,
    /// O que ela pode fazer: `manage` ou `read_only`.
    pub scope: String,
    /// Token da sessão (opaco). É ele que abre as telas do portal.
    pub session_token: Secret,
}

/// O opt-in do tenant, como o operador o manda.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PortalSettingsBody {
    /// Ligar ou desligar o portal deste tenant.
    ///
    /// ⚠️ **Desligar não expulsa quem já está dentro**: a sessão vive quinze
    /// minutos e quem está no meio de um cancelamento não é interrompido porque
    /// o operador mexeu numa chave. O que desligar impede é a emissão do
    /// **próximo** bilhete.
    pub is_enabled: bool,
}

impl PortalSettingsBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(is_enabled: bool) -> Self {
        Self { is_enabled }
    }
}

/// O opt-in do tenant, como o operador o lê.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PortalSettingsDto {
    /// Quando ele foi ligado pela primeira vez (RFC3339).
    ///
    /// ⚠️ Sobrevive ao desligamento: é o registro de que esta superfície já
    /// existiu neste tenant, e a auditoria precisa dele para explicar sessões
    /// antigas.
    pub enabled_at: Option<DateTime<Utc>>,
    /// O portal está ligado neste tenant?
    pub is_enabled: bool,
    /// O identificador **público** da página de entrada por posse.
    ///
    /// ⚠️ **Não é segredo**: ele fica colado na página do lojista e só diz de
    /// qual tenant é aquela entrada. Nulo enquanto o portal nunca foi ligado.
    pub public_key: Option<String>,
}

/// Uma assinatura, como o portal a mostra.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PortalSubscriptionDto {
    /// Valor do ciclo (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Quando o cancelamento pedido passa a valer (`YYYY-MM-DD`), nulo quando
    /// ninguém pediu.
    pub cancellation_effective_on: Option<NaiveDate>,
    /// Moeda ISO 4217.
    pub currency: String,
    /// Periodicidade (`monthly`, `quarterly`, `semiannual`, `annual`).
    pub interval: String,
    /// Meio que paga os próximos ciclos: `pix` | `boleto` | `card`.
    pub method: PortalSubscriptionMethod,
    /// Meios que o plano oferece, na ordem `pix`, `boleto`, `card`: as opções
    /// da troca de meio.
    pub methods: Vec<String>,
    /// Próxima emissão (`YYYY-MM-DD`), nula quando não há próxima.
    pub next_emission_on: Option<NaiveDate>,
    /// Plano assinado.
    pub plan_id: String,
    /// Nome do plano.
    pub plan_name: String,
    /// O assinante aceita lembrete de pagamento por e-mail.
    pub remind_email: bool,
    /// O assinante aceita lembrete de pagamento por WhatsApp.
    pub remind_whatsapp: bool,
    /// Início da vigência (`YYYY-MM-DD`).
    pub started_on: NaiveDate,
    /// `active` | `paused` | `canceled` | `past_due`.
    pub status: PaySubscriptionStatus,
    /// Snowflake da assinatura.
    pub subscription_id: String,
}

string_enum! {
    /// Meio que paga os ciclos da assinatura: só documenta os valores, o fio é texto.
    pub enum PortalSubscriptionMethod {
        Pix = "pix",
        Boleto = "boleto",
        Card = "card",
    }
}

/// O meio que passa a pagar os próximos ciclos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PortalSubscriptionPaymentMethodBody {
    /// `pix` | `boleto` | `card`, entre os que a assinatura lista em
    /// `methods`.
    pub method: PortalSubscriptionMethod,
    /// Só em `card`: Snowflake de um cartão salvo **da própria pessoa**,
    /// `active`. Ausente mantém o cartão atual.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub saved_card_id: Nullable<String>,
}

impl PortalSubscriptionPaymentMethodBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(method: PortalSubscriptionMethod) -> Self {
        Self {
            method,
            saved_card_id: Nullable::Absent,
        }
    }

    /// Preenche `saved_card_id`.
    #[must_use]
    #[inline]
    pub fn saved_card_id(mut self, saved_card_id: impl Into<Nullable<String>>) -> Self {
        self.saved_card_id = saved_card_id.into();
        self
    }
}

/// Os canais em que o assinante aceita lembrete de pagamento.
///
/// ⚠️ **Campo ausente mantém o canal como está**: ligar o WhatsApp não desliga
/// o e-mail sem que a pessoa tenha pedido.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct PortalSubscriptionRemindersBody {
    /// Aceita lembrete por e-mail. Ausente mantém o atual.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub remind_email: Nullable<bool>,
    /// Aceita lembrete por WhatsApp. Ausente mantém o atual.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub remind_whatsapp: Nullable<bool>,
}

impl PortalSubscriptionRemindersBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            remind_email: Nullable::Absent,
            remind_whatsapp: Nullable::Absent,
        }
    }

    /// Preenche `remind_email`.
    #[must_use]
    #[inline]
    pub fn remind_email(mut self, remind_email: impl Into<Nullable<bool>>) -> Self {
        self.remind_email = remind_email.into();
        self
    }

    /// Preenche `remind_whatsapp`.
    #[must_use]
    #[inline]
    pub fn remind_whatsapp(mut self, remind_whatsapp: impl Into<Nullable<bool>>) -> Self {
        self.remind_whatsapp = remind_whatsapp.into();
        self
    }
}

/// O pedido de bilhete, como o servidor do lojista o manda.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PortalTicketBody {
    /// A pessoa cujo portal se quer abrir (Snowflake do `iam`).
    pub person_id: String,
    /// Para onde o portal devolve a pessoa ao terminar.
    ///
    /// ⚠️ Validada na **entrada**, com o integrador ainda na chamada: recusar só
    /// na saída esconderia o erro de quem tem conserto e o mostraria ao
    /// assinante, num botão que não leva a lugar nenhum.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub return_url: Nullable<String>,
    /// O que a sessão poderá fazer: `manage` ou `read_only`.
    ///
    /// ⚠️ Ausente assume `manage`? **Não**: o padrão é o escopo **menor**
    /// (`read_only`) só quando o campo vem vazio na forma explícita; o contrato
    /// exige a palavra, e um escopo adivinhado é o mais poderoso adivinhado
    /// errado. Aqui a ausência é recusa de forma.
    pub scope: String,
}

impl PortalTicketBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(person_id: impl Into<String>, scope: impl Into<String>) -> Self {
        Self {
            person_id: person_id.into(),
            scope: scope.into(),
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

/// O bilhete recém-emitido, como a API do lojista o recebe.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PortalTicketDto {
    /// Quando ele deixa de valer (RFC3339).
    pub expires_at: DateTime<Utc>,
    /// Segundos de vida, para quem monta a URL não precisar calcular.
    #[serde(with = "crate::wire::exact")]
    pub expires_in_seconds: i64,
    /// O bilhete opaco. Existe **uma vez**: guardamos só o hash.
    pub ticket: String,
}

/// Corpo de criação de operação financeira (lançamento no ledger).
///
/// Cada operação contém ≥ 1 transação, cada transação ≥ 2 entradas (lançamentos
/// de dupla entrada) que somam zero na moeda.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PostOperationBody {
    /// Competência contábil (`YYYY-MM-DD`). Ausente = data corrente.
    /// Se o mês estiver fechado para a organização, a operação é rejeitada.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub competence_date: Nullable<String>,
    /// Descrição livre para auditoria e UI.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
    /// Chave de idempotência única por tenant, até 248 caracteres (o serviço
    /// a guarda com o prefixo `client:`, longe das chaves do sistema). Chamadas repetidas com a mesma chave devolvem a
    /// operação existente em vez de criar nova.
    pub idempotency_key: String,
    /// Tipo da operação. Valores válidos: `deposit`, `payment_received`,
    /// `bank_credit`, `payout`, `bank_debit`, `transfer_internal`,
    /// `fee_charged`, `reversal`, `receivable_adjustment`,
    /// `payable_adjustment`, `manual_entry`.
    pub operation_type: PayOperationType,
    /// Organização (Snowflake decimal). Quando ausente, pertence ao escopo
    /// do tenant.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// ID da entidade de origem, Snowflake decimal em texto.
    /// `"0"` ou ausente = sem origem específica.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub reference_id: Nullable<String>,
    /// Tipo da entidade de origem, texto livre do cliente (ex.:
    /// `"stock_movement"`). Permite rastrear a operação até a origem. As
    /// origens que só o sistema grava (`accounts_receivable`,
    /// `accounts_payable`, `payout`, `psp_charge`, `fixed_asset`...) são
    /// recusadas.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub reference_kind: Nullable<String>,
    /// Transações: ≥ 1, cada uma por moeda, cada uma com ≥ 2 entradas
    /// somando zero. O `dive` delega a validação para `NewTransactionBody`.
    pub transactions: Vec<NewTransactionBody>,
}

impl PostOperationBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        idempotency_key: impl Into<String>,
        operation_type: PayOperationType,
        transactions: impl IntoIterator<Item = impl Into<NewTransactionBody>>,
    ) -> Self {
        Self {
            idempotency_key: idempotency_key.into(),
            operation_type,
            transactions: transactions.into_iter().map(Into::into).collect(),
            competence_date: Nullable::Absent,
            description: Nullable::Absent,
            organization_id: Nullable::Absent,
            reference_id: Nullable::Absent,
            reference_kind: Nullable::Absent,
        }
    }

    /// Preenche `competence_date`.
    #[must_use]
    #[inline]
    pub fn competence_date(mut self, competence_date: impl Into<Nullable<String>>) -> Self {
        self.competence_date = competence_date.into();
        self
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<Nullable<String>>) -> Self {
        self.description = description.into();
        self
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }

    /// Preenche `reference_id`.
    #[must_use]
    #[inline]
    pub fn reference_id(mut self, reference_id: impl Into<Nullable<String>>) -> Self {
        self.reference_id = reference_id.into();
        self
    }

    /// Preenche `reference_kind`.
    #[must_use]
    #[inline]
    pub fn reference_kind(mut self, reference_kind: impl Into<Nullable<String>>) -> Self {
        self.reference_kind = reference_kind.into();
        self
    }
}

/// Corpo do preview de parcelamento (sem efeito colateral).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PreviewInstallmentBody {
    /// Configuração do parcelamento.
    pub config: InstallmentConfigBody,
    /// Moeda ISO 4217.
    pub currency: String,
    /// Valor total a parcelar (decimal string).
    #[serde(with = "crate::wire::exact")]
    pub total_amount: Decimal,
}

impl PreviewInstallmentBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        config: InstallmentConfigBody,
        currency: impl Into<String>,
        total_amount: Decimal,
    ) -> Self {
        Self {
            config,
            currency: currency.into(),
            total_amount,
        }
    }
}

/// Resposta do preview de parcelamento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PreviewInstallmentResponseDto {
    /// Parcelas propostas.
    pub installments: Vec<ProposedInstallmentDto>,
}

/// Um degrau da fase de preço.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PriceStepBody {
    /// Valor de cada ciclo a partir de `from_cycle` (decimal > 0).
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Ciclo a partir do qual o valor vale (2 a 120; o ciclo 1 custa o
    /// `amount` do plano).
    pub from_cycle: i32,
}

impl PriceStepBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(amount: Decimal, from_cycle: i32) -> Self {
        Self { amount, from_cycle }
    }
}

/// Receita, despesa (valor absoluto) e resultado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProfitCenterAmountsDto {
    /// Despesa, em valor absoluto (string decimal).
    pub expense: String,
    /// Receita menos despesa (string decimal).
    pub result: String,
    /// Receita (string decimal).
    pub revenue: String,
}

/// Vínculo de um centro de custo ou de um título a um centro de lucro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct ProfitCenterAssignBody {
    /// Centro de lucro (ausente ou `null` = tira o vínculo).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub profit_center_id: Nullable<String>,
}

impl ProfitCenterAssignBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            profit_center_id: Nullable::Absent,
        }
    }

    /// Preenche `profit_center_id`.
    #[must_use]
    #[inline]
    pub fn profit_center_id(mut self, profit_center_id: impl Into<Nullable<String>>) -> Self {
        self.profit_center_id = profit_center_id.into();
        self
    }
}

/// Vínculo atual (`profit_center` ausente = sem vínculo).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct ProfitCenterAssignmentDto {
    /// O centro de lucro ligado; ausente sem vínculo.
    pub profit_center: Option<ProfitCenterDto>,
}

/// Novo centro de lucro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProfitCenterCreateBody {
    /// Código (até 40: letras, dígitos, `.`, `-` e `_`), único por organização.
    pub code: String,
    /// ID personalizado (até 64).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub external_code: Nullable<String>,
    /// Nome (até 255).
    pub name: String,
    /// Organização dona (ausente = a da sessão; numa sessão do tenant inteiro,
    /// ausente = compartilhado por todas as organizações).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// Pai na árvore.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub parent_id: Nullable<String>,
}

impl ProfitCenterCreateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(code: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            name: name.into(),
            external_code: Nullable::Absent,
            organization_id: Nullable::Absent,
            parent_id: Nullable::Absent,
        }
    }

    /// Preenche `external_code`.
    #[must_use]
    #[inline]
    pub fn external_code(mut self, external_code: impl Into<Nullable<String>>) -> Self {
        self.external_code = external_code.into();
        self
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }

    /// Preenche `parent_id`.
    #[must_use]
    #[inline]
    pub fn parent_id(mut self, parent_id: impl Into<Nullable<String>>) -> Self {
        self.parent_id = parent_id.into();
        self
    }
}

/// Centro apagado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProfitCenterDeletedDto {
    /// Id do centro apagado.
    pub id: String,
}

/// Um centro de lucro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProfitCenterDto {
    /// Código, único por organização e imutável.
    pub code: String,
    /// Momento da criação (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Momento em que foi apagado (RFC 3339); ausente enquanto ativo.
    pub deleted_at: Option<DateTime<Utc>>,
    /// ID personalizado, quando informado.
    pub external_code: Option<String>,
    /// Id do centro.
    pub id: String,
    /// Nome.
    pub name: String,
    /// Ausente = compartilhado no tenant.
    pub organization_id: Option<String>,
    /// Pai na árvore; ausente na raiz.
    pub parent_id: Option<String>,
    /// Momento da última alteração (RFC 3339).
    pub updated_at: Option<DateTime<Utc>>,
}

/// O que um centro junta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProfitCenterLinksDto {
    /// Centros de custo com este centro de origem (até 1000).
    pub cost_center_ids: Vec<String>,
    /// Títulos a receber ligados a ele.
    #[serde(with = "crate::wire::exact")]
    pub receivable_count: i64,
}

/// Página de centros.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProfitCenterPageDto {
    /// Centros desta página, em ordem de código.
    pub items: Vec<ProfitCenterDto>,
    /// Cursor da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for ProfitCenterPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for ProfitCenterPageDto {
    type Item = ProfitCenterDto;
    fn into_items(self) -> Vec<ProfitCenterDto> {
        self.items
    }
}

/// DRE por centro de lucro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProfitCenterResultDto {
    /// Fecha com a DRE do período.
    pub grand_total: ProfitCenterAmountsDto,
    /// Só centros com movimento próprio ou de descendente, em ordem de código.
    pub rows: Vec<ProfitCenterResultRowDto>,
    /// Sem vínculo nenhum.
    pub unassigned: ProfitCenterAmountsDto,
}

/// Uma linha do resultado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProfitCenterResultRowDto {
    /// Atribuído direto ao centro.
    pub own: ProfitCenterAmountsDto,
    /// O centro desta linha.
    pub profit_center: ProfitCenterDto,
    /// O centro mais os descendentes.
    pub total: ProfitCenterAmountsDto,
}

/// A árvore do escopo em ordem de código.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProfitCenterTreeDto {
    /// Todos os centros do escopo; a árvore se monta por `parent_id`.
    pub items: Vec<ProfitCenterDto>,
}

/// Alteração de um centro: ausente mantém; `external_code` vazio limpa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct ProfitCenterUpdateBody {
    /// ID personalizado novo (vazio = limpa).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub external_code: Nullable<String>,
    /// Nome novo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub name: Nullable<String>,
}

impl ProfitCenterUpdateBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            external_code: Nullable::Absent,
            name: Nullable::Absent,
        }
    }

    /// Preenche `external_code`.
    #[must_use]
    #[inline]
    pub fn external_code(mut self, external_code: impl Into<Nullable<String>>) -> Self {
        self.external_code = external_code.into();
        self
    }

    /// Preenche `name`.
    #[must_use]
    #[inline]
    pub fn name(mut self, name: impl Into<Nullable<String>>) -> Self {
        self.name = name.into();
        self
    }
}

/// Parcela proposta no preview.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProposedInstallmentDto {
    /// Valor (decimal string).
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Vencimento (`YYYY-MM-DD`).
    pub due_date: NaiveDate,
    /// Número (1-based).
    pub number: i32,
}

/// Lista paginada de moedas operáveis (envelope keyset).
///
/// Contrato canônico de coleção `{ items, next_page_token }`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProviderCurrenciesListDto {
    /// Moedas habilitadas na página.
    pub items: Vec<ProviderCurrencyDto>,
    /// Cursor opaco da próxima página (vazio = última página).
    pub next_page_token: String,
}

impl crate::Page for ProviderCurrenciesListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for ProviderCurrenciesListDto {
    type Item = ProviderCurrencyDto;
    fn into_items(self) -> Vec<ProviderCurrencyDto> {
        self.items
    }
}

/// Par `(adquirente, moeda)` habilitado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProviderCurrencyDto {
    /// Moeda ISO 4217.
    pub currency: String,
    /// Snowflake.
    pub id: String,
    /// Ativo.
    pub is_active: bool,
    /// Adquirente.
    pub provider_id: String,
}

/// Adquirente/PSP (catálogo global).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProviderDto {
    /// Código único (`pluggo`, `pagarme`, `internal`).
    pub code: String,
    /// Criação (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Snowflake (decimal).
    pub id: String,
    /// Ativo para uso.
    pub is_active: bool,
    /// Nome de exibição.
    pub name: String,
}

/// Lista paginada de adquirentes (envelope keyset).
///
/// Contrato canônico de coleção `{ items, next_page_token }`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProvidersListDto {
    /// Adquirentes da página.
    pub items: Vec<ProviderDto>,
    /// Cursor opaco da próxima página (vazio = última página).
    pub next_page_token: String,
}

impl crate::Page for ProvidersListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for ProvidersListDto {
    type Item = ProviderDto;
    fn into_items(self) -> Vec<ProviderDto> {
        self.items
    }
}

/// Marca do tenant dono do título, para a página pública se vestir com ela.
///
/// É o mesmo que a tela de entrada do App mostra a qualquer visitante: nome,
/// logos e tokens do tema. Nada de id.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PublicBrandDto {
    /// Logo para fundo escuro (`null` = usar o claro).
    pub logo_dark: Option<String>,
    /// Logo para fundo claro (URL ou caminho no host do App; `null` = sem logo).
    pub logo_light: Option<String>,
    /// Nome de exibição do tenant.
    pub name: String,
    /// Tokens do tema do tenant (objeto; vazio = tema neutro).
    pub tokens: Map<String, Value>,
}

/// Desafio do portador como a página anônima o recebe.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PublicCardAuthenticationDto {
    /// Segredo de uso único do intent, consumido pelo SDK do adquirente.
    pub client_secret: Secret,
    /// Conta conectada em que a cobrança nasceu (vazio = plataforma).
    pub connected_account: String,
}

/// O que a página hospedada mostra.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PublicCardIntentDto {
    /// Valor da compra (decimal em texto). Nulo para cofre e meio de pagamento.
    pub amount: Option<String>,
    /// Moeda ISO 4217 do valor. Nula quando não há valor.
    pub currency: Option<String>,
    /// Texto que a página mostra ao pagador.
    pub description: String,
    /// Fim da validade do token (RFC 3339).
    pub expires_at: String,
    /// Para que serve o cartão, para a página escolher o texto.
    pub purpose: PayCardIntentPurpose,
    /// Estado do intent.
    pub status: PayCardIntentStatus,
}

/// A cobrança em criptomoeda como o **pagador anônimo** a vê.
///
/// O pagador paga `crypto_amount` em `asset` no `address` (ou lê o
/// `payment_uri` como QR code). Depois de `expires_at` a cotação venceu, mas o
/// valor travado ainda é honrado se chegar até `grace_until`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PublicCryptoInstrumentDto {
    /// Endereço exclusivo desta cobrança.
    pub address: String,
    /// Criptomoeda: `XMR`, `BTC`, `LTC` ou `DOGE`.
    pub asset: String,
    /// Menor número de confirmações entre as transações vistas.
    pub confirmations: i32,
    /// Valor travado no ativo (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub crypto_amount: Decimal,
    /// Fim da cotação travada (RFC3339).
    pub expires_at: DateTime<Utc>,
    /// Pedido em moeda fiduciária (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub fiat_amount: Decimal,
    /// Moeda do pedido (ISO 4217).
    pub fiat_currency: String,
    /// Até quando o valor travado ainda é honrado (RFC3339).
    pub grace_until: DateTime<Utc>,
    /// Link que as carteiras entendem (conteúdo do QR code).
    pub payment_uri: String,
    /// `awaiting`, `detected`, `partial`, `paid`, `expired` ou `closed`.
    pub progress: PayCryptoProgress,
    /// Preço de 1 unidade do ativo na emissão (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub quote: Decimal,
    /// Visto na rede, confirmado ou não (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub received_amount: Decimal,
    /// Quanto ainda falta chegar (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub remaining_amount: Decimal,
    /// Confirmações que a rede exige para creditar.
    pub required_confirmations: i32,
}

/// Instrumento de pagamento, como o **pagador anônimo** o vê.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PublicInstrumentDto {
    /// Linha digitável do boleto (vazio fora do boleto).
    pub boleto_barcode: String,
    /// Endereço do boleto imprimível (vazio fora do boleto).
    pub boleto_url: String,
    /// Endereço, valor travado e progresso na rede (só no método `crypto`).
    pub crypto: Option<PublicCryptoInstrumentDto>,
    /// Vencimento do instrumento (`YYYY-MM-DD`; `null` = método sem vencimento).
    pub due_date: Option<NaiveDate>,
    /// Fim da validade que o adquirente deu ao instrumento, como o QR do PIX
    /// (RFC3339; `null` quando ele não informa). Passado o prazo, a página
    /// diz "expirou, gere outro" e oferece emitir de novo.
    pub expires_at: Option<DateTime<Utc>>,
    /// Método emitido: `pix`, `boleto` ou `crypto`.
    pub method: PayAcquiringMethod,
    /// Copia e cola do PIX (vazio fora do PIX).
    pub qr_code: String,
}

/// A vista pública do link: a resposta das **duas** rotas anônimas.
///
/// Não há id de link, de título, de tenant, de carteira nem de cobrança.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PublicPaymentLinkDto {
    /// Métodos que o pagador pode escolher (vazio quando já está pago).
    pub allowed_methods: Vec<PayAcquiringMethod>,
    /// Quanto falta pagar (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Marca do tenant que cobra. Só na leitura do link; `null` no retorno do
    /// pagamento e quando a marca não está disponível (use a marca neutra).
    pub brand: Option<PublicBrandDto>,
    /// Desafio do portador (3-D Secure) desta tentativa, que o navegador
    /// conduz no SDK do adquirente. Uso único: só na resposta do pagamento.
    pub card_authentication: Option<PublicCardAuthenticationDto>,
    /// O cartão desta tentativa foi recusado. Só na resposta do pagamento; o
    /// link segue aberto para outra tentativa.
    pub card_declined: bool,
    /// Criptomoedas que o pagador escolhe no método `crypto` (vazio quando o
    /// link não oferece `crypto` ou já está pago).
    pub crypto_assets: Vec<String>,
    /// Moeda ISO 4217.
    pub currency: String,
    /// Descrição do título, para o pagador reconhecer o que está pagando.
    pub description: String,
    /// Vencimento do título (`YYYY-MM-DD`).
    pub due_date: NaiveDate,
    /// Instrumento já emitido. Ausente = escolha um método; nunca significa erro.
    pub instrument: Option<PublicInstrumentDto>,
    /// Nome de quem está cobrando.
    pub payee_display_name: String,
    /// Canais em que o recibo ao pagador sai. Só na leitura do link pago;
    /// vazio quando nenhum recibo sai ou quando não deu para saber (a página
    /// não promete recibo). Nunca traz o endereço.
    pub receipt_channels: Vec<PayReceiptChannel>,
    /// `open` (dá para pagar) ou `paid` (acabou de ser quitado).
    ///
    /// Revogado, expirado e título cancelado não aparecem aqui: viram o mesmo
    /// `404` de token inexistente.
    pub status: PayPublicLinkStatus,
}

/// Um dia agregado no fluxo realizado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RealizedDayDto {
    /// Data do lançamento (`YYYY-MM-DD`).
    pub date: NaiveDate,
    /// Σ entradas (amount > 0).
    #[serde(with = "crate::wire::exact")]
    pub inflow: Decimal,
    /// `inflow − outflow`.
    #[serde(with = "crate::wire::exact")]
    pub net: Decimal,
    /// Σ saídas (|amount < 0|).
    #[serde(with = "crate::wire::exact")]
    pub outflow: Decimal,
}

/// Lista de títulos a receber.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReceivablesListDto {
    /// Títulos.
    pub items: Vec<AccountsReceivableDto>,
    /// Cursor opaco da próxima página (vazio = última página).
    pub next_page_token: String,
}

impl crate::Page for ReceivablesListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for ReceivablesListDto {
    type Item = AccountsReceivableDto;
    fn into_items(self) -> Vec<AccountsReceivableDto> {
        self.items
    }
}

/// Resultado da simulação de release de recebíveis.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReceivablesReleaseDto {
    /// Parcelas liberadas nesta chamada.
    pub released: i32,
}

/// Endereço do cadastro de KYC (pessoa, empresa ou sócio). Complemento e
/// ponto de referência são opcionais; os outros seis, obrigatórios.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RecipientAddressBody {
    /// Cidade.
    pub city: String,
    /// Complemento. Opcional: ausente ou vazio quando não houver, sem `N/A`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub complementary: Nullable<String>,
    /// Bairro.
    pub neighborhood: String,
    /// Ponto de referência. Opcional: ausente ou vazio quando não houver, sem `N/A`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub reference_point: Nullable<String>,
    /// UF (duas letras, maiúsculas).
    pub state: PayRecipientAddressState,
    /// Logradouro.
    pub street: String,
    /// Número.
    pub street_number: String,
    /// CEP, só dígitos.
    pub zip_code: String,
}

impl RecipientAddressBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(required: RecipientAddressBodyRequired) -> Self {
        Self {
            city: required.city,
            neighborhood: required.neighborhood,
            state: required.state,
            street: required.street,
            street_number: required.street_number,
            zip_code: required.zip_code,
            complementary: Nullable::Absent,
            reference_point: Nullable::Absent,
        }
    }

    /// Preenche `complementary`.
    #[must_use]
    #[inline]
    pub fn complementary(mut self, complementary: impl Into<Nullable<String>>) -> Self {
        self.complementary = complementary.into();
        self
    }

    /// Preenche `reference_point`.
    #[must_use]
    #[inline]
    pub fn reference_point(mut self, reference_point: impl Into<Nullable<String>>) -> Self {
        self.reference_point = reference_point.into();
        self
    }
}

/// Campos obrigatórios de [`RecipientAddressBody`].
#[derive(Debug, Clone, PartialEq)]
pub struct RecipientAddressBodyRequired {
    /// Cidade.
    pub city: String,
    /// Bairro.
    pub neighborhood: String,
    /// UF (duas letras, maiúsculas).
    pub state: PayRecipientAddressState,
    /// Logradouro.
    pub street: String,
    /// Número.
    pub street_number: String,
    /// CEP, só dígitos.
    pub zip_code: String,
}

/// Conta bancária de liquidação do recipient - deve ser do MESMO CPF/CNPJ do
/// beneficiário (trava anti-fraude do PSP; a API rejeita divergência).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RecipientBankAccountBody {
    /// Dígito da conta.
    pub account_check_digit: String,
    /// Número da conta (sem dígito).
    pub account_number: String,
    /// Código COMPE do banco (3 dígitos, ex.: `341`).
    pub bank_code: String,
    /// Dígito da agência (vazio = sem dígito).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub branch_check_digit: Option<String>,
    /// Agência (sem dígito).
    pub branch_number: String,
    /// CPF/CNPJ do titular (só dígitos).
    pub holder_document: String,
    /// Titular como consta no banco.
    pub holder_name: String,
    /// Tipo: `checking` (corrente) | `savings` (poupança).
    pub r#type: PayRecipientBankAccountType,
}

impl RecipientBankAccountBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(required: RecipientBankAccountBodyRequired) -> Self {
        Self {
            account_check_digit: required.account_check_digit,
            account_number: required.account_number,
            bank_code: required.bank_code,
            branch_number: required.branch_number,
            holder_document: required.holder_document,
            holder_name: required.holder_name,
            r#type: required.r#type,
            branch_check_digit: None,
        }
    }

    /// Preenche `branch_check_digit`.
    #[must_use]
    #[inline]
    pub fn branch_check_digit(mut self, branch_check_digit: impl Into<String>) -> Self {
        self.branch_check_digit = Some(branch_check_digit.into());
        self
    }
}

/// Campos obrigatórios de [`RecipientBankAccountBody`].
#[derive(Debug, Clone, PartialEq)]
pub struct RecipientBankAccountBodyRequired {
    /// Dígito da conta.
    pub account_check_digit: String,
    /// Número da conta (sem dígito).
    pub account_number: String,
    /// Código COMPE do banco (3 dígitos, ex.: `341`).
    pub bank_code: String,
    /// Agência (sem dígito).
    pub branch_number: String,
    /// CPF/CNPJ do titular (só dígitos).
    pub holder_document: String,
    /// Titular como consta no banco.
    pub holder_name: String,
    /// Tipo: `checking` (corrente) | `savings` (poupança).
    pub r#type: PayRecipientBankAccountType,
}

/// KYC de uma empresa (recipient CNPJ).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RecipientCompanyRegisterBody {
    /// Faturamento anual declarado, decimal em texto (reais).
    pub annual_revenue: String,
    /// Razão social.
    pub company_name: String,
    /// Endereço da sede.
    pub main_address: RecipientAddressBody,
    /// Sócios administradores (pelo menos um).
    pub managing_partners: Vec<RecipientManagingPartnerBody>,
    /// Telefone da empresa.
    pub phone: RecipientPhoneBody,
    /// Nome fantasia.
    pub trading_name: String,
}

impl RecipientCompanyRegisterBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(required: RecipientCompanyRegisterBodyRequired) -> Self {
        Self {
            annual_revenue: required.annual_revenue,
            company_name: required.company_name,
            main_address: required.main_address,
            managing_partners: required.managing_partners,
            phone: required.phone,
            trading_name: required.trading_name,
        }
    }
}

/// Campos obrigatórios de [`RecipientCompanyRegisterBody`].
#[derive(Debug, Clone, PartialEq)]
pub struct RecipientCompanyRegisterBodyRequired {
    /// Faturamento anual declarado, decimal em texto (reais).
    pub annual_revenue: String,
    /// Razão social.
    pub company_name: String,
    /// Endereço da sede.
    pub main_address: RecipientAddressBody,
    /// Sócios administradores (pelo menos um).
    pub managing_partners: Vec<RecipientManagingPartnerBody>,
    /// Telefone da empresa.
    pub phone: RecipientPhoneBody,
    /// Nome fantasia.
    pub trading_name: String,
}

/// Recipient (resposta). Campos vazios = ausente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RecipientDto {
    /// Quando a sub-conta foi criada (RFC3339).
    pub created_at: DateTime<Utc>,
    /// ID do recipient no PSP (`rp_…`).
    pub external_recipient_id: String,
    /// Conta financeira do beneficiário a que esta sub-conta pertence.
    pub financial_account_id: String,
    /// Identificador da sub-conta no Ferrazio.
    pub id: String,
    /// Habilitação **por método**.
    ///
    /// ⚠️ `status: "active"` na sub-conta **não** quer dizer "pode cobrar
    /// cartão": o gate de emissão usa o mais restritivo entre o status da conta
    /// e o do método. Uma tela que leia só o status da conta anuncia como
    /// pronto um lojista que vai tomar recusa na primeira cobrança.
    ///
    /// Lista **vazia** é estado legítimo, e não "nada habilitado": quer dizer
    /// que o adquirente aprova a CONTA e não o método (modelo Pagar.me), e aí
    /// quem responde é o `status` acima.
    pub methods: Vec<RecipientMethodDto>,
    /// Adquirente em que a sub-conta existe.
    pub provider_id: String,
    /// Status cru reportado pelo PSP (funil de onboarding).
    pub provider_status: String,
    /// Gatilho da aposentadoria (G1..G4). Auditoria, nunca decisão.
    pub retire_reason: String,
    /// Quando deixou de receber cobrança nova (RFC3339). **`null` = sub-conta
    /// gravável** - a que recebe as próximas cobranças.
    ///
    /// ⚠️ Preenchido não quer dizer inválida: a aposentada segue sendo
    /// consultada e estornada para sempre, porque é onde o histórico dela
    /// nasceu.
    pub retired_at: Option<DateTime<Utc>>,
    /// Status normalizado: `pending` | `active` | `refused` | `suspended` | `inactive`.
    /// A emissão em provedores sub-conta exige `active`.
    pub status: PayRecipientStatus,
    /// Sub-conta que a substituiu (cadeia de sucessão). Vazio = nenhuma.
    pub superseded_by: String,
    /// Última alteração da sub-conta (RFC3339; `null` = nunca alterada).
    pub updated_at: Option<DateTime<Utc>>,
}

/// Sessão de componentes embarcados do adquirente.
///
/// Link da prova de vida do recebedor no adquirente.
///
/// ⚠️ Vale como credencial enquanto não expira: quem o abre faz a prova no lugar
/// do recebedor. Não logue e não guarde.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RecipientKycLinkDto {
    /// Quando o link deixa de valer (RFC3339), quando o adquirente diz.
    pub expires_at: Option<DateTime<Utc>>,
    /// QR do mesmo link em base64, quando o adquirente manda.
    pub qr_code_base64: Option<String>,
    /// Página da prova de vida, no adquirente.
    pub url: String,
}

/// Sócio administrador de um recipient CNPJ.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RecipientManagingPartnerBody {
    /// CPF, só dígitos.
    pub document: String,
    /// E-mail de contato.
    pub email: String,
    /// Se ele se declara representante legal da empresa.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub legal_representative: Option<bool>,
    /// Nome completo.
    pub name: String,
    /// Os dados de pessoa do sócio.
    pub person: RecipientPersonRegisterBody,
}

impl RecipientManagingPartnerBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        document: impl Into<String>,
        email: impl Into<String>,
        name: impl Into<String>,
        person: RecipientPersonRegisterBody,
    ) -> Self {
        Self {
            document: document.into(),
            email: email.into(),
            name: name.into(),
            person,
            legal_representative: None,
        }
    }

    /// Preenche `legal_representative`.
    #[must_use]
    #[inline]
    pub fn legal_representative(mut self, legal_representative: bool) -> Self {
        self.legal_representative = Some(legal_representative);
        self
    }
}

/// Habilitação de **um** meio de pagamento na sub-conta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RecipientMethodDto {
    /// `card` | `boleto` | `pix`.
    pub method: PayAcquiringMethod,
    /// Texto cru do adquirente (ex.: `requirements.past_due`). Vazio =
    /// desconhecido.
    pub provider_status: String,
    /// Mesmo vocabulário do status da conta: `pending` | `active` | `refused`
    /// | `suspended` | `inactive`. O que muda é o escopo, não a semântica.
    pub status: PayRecipientStatus,
}

/// As duas pontas de uma migração - as duas continuam existindo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RecipientMigrationDto {
    /// A nova. Nasce `pending`: **nada emite** até o adquirente confirmar.
    pub created: RecipientDto,
    /// A anterior, agora somente leitura.
    pub retired: RecipientDto,
}

/// KYC de uma pessoa: o recipient CPF ou um sócio do recipient CNPJ.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RecipientPersonRegisterBody {
    /// Endereço residencial.
    pub address: RecipientAddressBody,
    /// Data de nascimento, `AAAA-MM-DD`.
    pub birthdate: String,
    /// Renda mensal declarada, decimal em texto (reais).
    pub monthly_income: String,
    /// Nome da mãe (opcional).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mother_name: Option<String>,
    /// Telefone de contato.
    pub phone: RecipientPhoneBody,
    /// Ocupação profissional declarada.
    pub professional_occupation: String,
}

impl RecipientPersonRegisterBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        address: RecipientAddressBody,
        birthdate: impl Into<String>,
        monthly_income: impl Into<String>,
        phone: RecipientPhoneBody,
        professional_occupation: impl Into<String>,
    ) -> Self {
        Self {
            address,
            birthdate: birthdate.into(),
            monthly_income: monthly_income.into(),
            phone,
            professional_occupation: professional_occupation.into(),
            mother_name: None,
        }
    }

    /// Preenche `mother_name`.
    #[must_use]
    #[inline]
    pub fn mother_name(mut self, mother_name: impl Into<String>) -> Self {
        self.mother_name = Some(mother_name.into());
        self
    }
}

/// Telefone do cadastro de KYC.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RecipientPhoneBody {
    /// DDD (dois dígitos).
    pub ddd: String,
    /// Número sem o DDD.
    pub number: String,
}

impl RecipientPhoneBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(ddd: impl Into<String>, number: impl Into<String>) -> Self {
        Self {
            ddd: ddd.into(),
            number: number.into(),
        }
    }
}

/// Cadastro de KYC do titular: `{"person": {...}}` para CPF ou
/// `{"company": {...}}` para CNPJ. Só no modelo "a plataforma submete o KYC".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(clippy::large_enum_variant)]
pub enum RecipientRegisterInformationBody {
    /// Recipient pessoa física.
    #[serde(rename = "person")]
    Person(RecipientPersonRegisterBody),
    /// Recipient pessoa jurídica.
    #[serde(rename = "company")]
    Company(RecipientCompanyRegisterBody),
}

/// Página de recipients.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RecipientsListDto {
    /// As sub-contas desta página, incluindo as aposentadas: a contestação em aberto
    /// vive na conta de ontem, e escondê-la deixaria o lojista sem como se defender.
    pub items: Vec<RecipientDto>,
    /// Cursor da próxima página (vazio = fim).
    pub next_page_token: String,
}

impl crate::Page for RecipientsListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for RecipientsListDto {
    type Item = RecipientDto;
    fn into_items(self) -> Vec<RecipientDto> {
        self.items
    }
}

/// Sumário do dashboard.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReconciliationDashboardDto {
    /// Linhas com `divergent`.
    #[serde(with = "crate::wire::exact")]
    pub divergent: i64,
    /// Linhas com `matched`.
    #[serde(with = "crate::wire::exact")]
    pub reconciled: i64,
    /// Linhas sem conciliação.
    #[serde(with = "crate::wire::exact")]
    pub unreconciled: i64,
}

/// Lançamento do razão sugerido como par da linha.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReconciliationSuggestionDto {
    /// Conta financeira dona da carteira.
    pub account_name: String,
    /// Valor com sinal, string decimal.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// `high`, `medium` ou `low`.
    pub confidence: PaySuggestionConfidence,
    /// Moeda ISO 4217.
    pub currency: String,
    /// Descrição do lançamento ou da operação.
    pub description: Option<String>,
    /// Documento do título que originou a operação.
    pub document_number: Option<String>,
    /// Data do lançamento, `YYYY-MM-DD`.
    pub entry_date: NaiveDate,
    /// Lançamento (o `ledger_entry_id` da conciliação).
    pub ledger_entry_id: String,
    /// Critérios que casaram: `external_id`, `amount`, `document`,
    /// `same_date`, `close_date`, `description`.
    pub reasons: Vec<PayMatchReason>,
    /// Pontuação (id externo 100, valor 50, documento 40, mesma data 20,
    /// data próxima 10, descrição 10).
    pub score: i32,
    /// Carteira do lançamento.
    pub wallet_id: String,
}

/// Sugestões de conciliação de uma linha.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReconciliationSuggestionsDto {
    /// Até 5, a melhor primeiro.
    pub items: Vec<ReconciliationSuggestionDto>,
    /// A linha já está conciliada: a lista vem vazia.
    pub line_reconciled: bool,
}

/// Lista paginada de conciliações.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReconciliationsListDto {
    /// Conciliações.
    pub items: Vec<BankReconciliationDto>,
    /// Cursor opaco da próxima página (vazio = última página).
    pub next_page_token: String,
}

impl crate::Page for ReconciliationsListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for ReconciliationsListDto {
    type Item = BankReconciliationDto;
    fn into_items(self) -> Vec<BankReconciliationDto> {
        self.items
    }
}

/// Plano de recorrência (resposta). Campos vazios = ausente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RecurrencePlanDto {
    /// Valor fixo de cada ciclo (decimal string).
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Onde o ciclo ancora: `plan_day` | `subscription_day`.
    pub anchor: PayBillingAnchor,
    /// Criação, instante RFC 3339 UTC.
    pub created_at: DateTime<Utc>,
    /// Moeda ISO 4217.
    pub currency: String,
    /// Descrição livre (vazio = sem descrição).
    pub description: String,
    /// Dia nominal de vencimento (1..=31).
    pub due_day: i32,
    /// Folga emissão -> vencimento no mês fluido, em dias.
    pub due_lag_days: i32,
    /// Política de dia não útil (`advance` | `postpone` | `keep_date`).
    pub due_policy: PayDuePolicy,
    /// Dia nominal de emissão (1..=28).
    pub emission_day: i32,
    /// Valor de entrada (decimal string). `null` fora da política `fixed`.
    #[serde(default, with = "crate::wire::exact")]
    pub first_cycle_amount: Option<Decimal>,
    /// Piso de dias da política `skip_if_short` (0 fora dela).
    pub first_cycle_min_days: i32,
    /// Política da adesão no meio do período: `full` | `prorated` | `fixed` |
    /// `skip_if_short`.
    pub first_cycle_policy: PayFirstCyclePolicy,
    /// Frequência (`monthly` | `quarterly` | `semiannual` | `annual`).
    pub frequency: PaySeriesFrequency,
    /// Snowflake do plano.
    pub id: String,
    /// Métodos oferecidos, na ordem `pix`, `boleto`, `card`.
    pub methods: Vec<PayAcquiringMethod>,
    /// Fidelidade em ciclos. `0` = sem fidelidade.
    pub min_cycles: i32,
    /// Nome de exibição.
    pub name: String,
    /// E-mail 1 dia antes do vencimento.
    pub notify_due_soon: bool,
    /// E-mail no dia do vencimento.
    pub notify_due_today: bool,
    /// E-mail na emissão do ciclo.
    pub notify_on_emission: bool,
    /// E-mail 1 dia após o vencimento, se não pago.
    pub notify_overdue: bool,
    /// Organização dona (vazio = escopo tenant).
    pub organization_id: String,
    /// Fase de preço, em ordem crescente. Vazia = preço único.
    pub price_steps: Vec<PriceStepBody>,
    /// Dias depois do vencimento em que sai o aviso de atraso.
    pub remind_days_after: Vec<i32>,
    /// Dias antes do vencimento em que sai o aviso "vence em breve", do mais distante para o mais próximo.
    pub remind_days_before: Vec<i32>,
    /// Taxa de adesão (decimal string, `"0"` = sem taxa).
    #[serde(with = "crate::wire::exact")]
    pub setup_fee: Decimal,
    /// Perfil de split por ciclo (vazio = sem split).
    pub split_profile_id: String,
    /// Estado (`active` | `archived`).
    pub status: PayPlanStatus,
    /// Dias de teste grátis (0 = sem teste).
    pub trial_days: i32,
}

/// Página de planos de recorrência.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RecurrencePlansListDto {
    /// Planos da página.
    pub items: Vec<RecurrencePlanDto>,
    /// Cursor da próxima página (vazio = fim).
    pub next_page_token: String,
}

impl crate::Page for RecurrencePlansListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for RecurrencePlansListDto {
    type Item = RecurrencePlanDto;
    fn into_items(self) -> Vec<RecurrencePlanDto> {
        self.items
    }
}

/// Corpo do estorno de cartão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct RefundChargeBody {
    /// Valor a estornar (decimal). Ausente = valor cheio.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub amount: Nullable<Decimal>,
}

impl RefundChargeBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            amount: Nullable::Absent,
        }
    }

    /// Preenche `amount`.
    #[must_use]
    #[inline]
    pub fn amount(mut self, amount: impl Into<Nullable<Decimal>>) -> Self {
        self.amount = amount.into();
        self
    }
}

/// Corpo de estorno (devolução) de Conta a Receber.
///
/// Só permitido quando o título está em status `paid`. Sem `amount` a API
/// cria uma `FinancialOperation` de estorno invertendo os lançamentos da baixa
/// e o título transita para `refunded`. Com `amount` menor que o saldo ainda
/// estornável, posta um estorno proporcional e o título segue em `paid`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RefundReceivableBody {
    /// Valor a devolver (decimal > 0). Ausente estorna o título inteiro.
    ///
    /// : um valor menor que o saldo ainda estornável posta um estorno
    /// proporcional e o título segue em `paid`; o título só vai a `refunded`
    /// quando o devolvido alcança o pago.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub amount: Nullable<Decimal>,
    /// Justificativa do estorno para auditoria.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
    /// Chave de idempotência do estorno. Permite retentar com segurança.
    pub idempotency_key: String,
}

impl RefundReceivableBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(idempotency_key: impl Into<String>) -> Self {
        Self {
            idempotency_key: idempotency_key.into(),
            amount: Nullable::Absent,
            description: Nullable::Absent,
        }
    }

    /// Preenche `amount`.
    #[must_use]
    #[inline]
    pub fn amount(mut self, amount: impl Into<Nullable<Decimal>>) -> Self {
        self.amount = amount.into();
        self
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<Nullable<String>>) -> Self {
        self.description = description.into();
        self
    }
}

/// Corpo de `POST /v1/pay/recipients/pix-key`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RegisterPixKeyRecipientBody {
    /// Conta financeira do recebedor (Snowflake decimal).
    pub financial_account_id: String,
    /// Chave Pix: CPF, CNPJ, e-mail, telefone ou aleatória.
    pub pix_key: String,
    /// Adquirente que paga o split por chave Pix (Snowflake decimal).
    pub provider_id: String,
}

impl RegisterPixKeyRecipientBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        financial_account_id: impl Into<String>,
        pix_key: impl Into<String>,
        provider_id: impl Into<String>,
    ) -> Self {
        Self {
            financial_account_id: financial_account_id.into(),
            pix_key: pix_key.into(),
            provider_id: provider_id.into(),
        }
    }
}

/// Corpo de cadastro de recipient (onboarding no PSP).
///
/// | Modelo | Quem tem | O que mandar |
/// |---|---|---|
/// | a plataforma submete | Pagar.me | `document` + `bank_account` + `register_information` |
/// | o adquirente coleta | Stripe | `requested_methods` |
///
/// ⚠️ Os campos são opcionais **no formato**, não na regra: mandar
/// `document`/`bank_account` para um adquirente que coleta o próprio KYC é
/// recusado com `422` - é PII saindo para um terceiro que não a pediu. Omitir o
/// que o adquirente exige também é `422`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RegisterRecipientBody {
    /// Conta bancária de liquidação.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub bank_account: Nullable<RecipientBankAccountBody>,
    /// CPF/CNPJ do beneficiário (só dígitos) - **só** no modelo "a plataforma
    /// submete o KYC".
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub document: Nullable<String>,
    /// Email de contato (KYC).
    pub email: String,
    /// Conta financeira do beneficiário (Snowflake decimal).
    pub financial_account_id: String,
    /// Nome/razão social do beneficiário.
    pub name: String,
    /// Adquirente onde criar o recipient (Snowflake decimal).
    pub provider_id: String,
    /// Cadastro de KYC do titular (pessoa ou empresa com sócios).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub register_information: Nullable<RecipientRegisterInformationBody>,
    /// Métodos cujas capabilities pedir ao adquirente (`pix` | `boleto` |
    /// `card`) - **só** no modelo "o adquirente coleta o KYC".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requested_methods: Option<Vec<PayAcquiringMethod>>,
}

impl RegisterRecipientBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        email: impl Into<String>,
        financial_account_id: impl Into<String>,
        name: impl Into<String>,
        provider_id: impl Into<String>,
    ) -> Self {
        Self {
            email: email.into(),
            financial_account_id: financial_account_id.into(),
            name: name.into(),
            provider_id: provider_id.into(),
            bank_account: Nullable::Absent,
            document: Nullable::Absent,
            register_information: Nullable::Absent,
            requested_methods: None,
        }
    }

    /// Preenche `bank_account`.
    #[must_use]
    #[inline]
    pub fn bank_account(
        mut self,
        bank_account: impl Into<Nullable<RecipientBankAccountBody>>,
    ) -> Self {
        self.bank_account = bank_account.into();
        self
    }

    /// Preenche `document`.
    #[must_use]
    #[inline]
    pub fn document(mut self, document: impl Into<Nullable<String>>) -> Self {
        self.document = document.into();
        self
    }

    /// Preenche `register_information`.
    #[must_use]
    #[inline]
    pub fn register_information(
        mut self,
        register_information: impl Into<Nullable<RecipientRegisterInformationBody>>,
    ) -> Self {
        self.register_information = register_information.into();
        self
    }

    /// Preenche `requested_methods`.
    #[must_use]
    #[inline]
    pub fn requested_methods(
        mut self,
        requested_methods: impl IntoIterator<Item = impl Into<PayAcquiringMethod>>,
    ) -> Self {
        self.requested_methods = Some(requested_methods.into_iter().map(Into::into).collect());
        self
    }
}

/// Um dia da agenda de liberação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReleaseDayDto {
    /// Moeda ISO-4217.
    pub currency: String,
    /// Líquido previsto no dia (decimal string).
    #[serde(with = "crate::wire::exact")]
    pub net: Decimal,
    /// `YYYY-MM-DD`.
    pub on: NaiveDate,
    /// Adquirente (Snowflake decimal).
    pub provider_id: String,
}

/// Corpo de reabertura de período fiscal.
///
/// Duas identidades, porque existem dois tipos de período:
/// - **mensal**: `year` e `month`, que é como ele foi fechado;
/// - **por intervalo**: `start_date` e `end_date`, o mesmo par que o fechou.
///
/// Quando o intervalo vem, `year`/`month` são ignorados e podem ficar ausentes:
/// a quinzena não responde por competência. Mandar só uma das duas datas é
/// recusado, porque reabriria a competência do mês no lugar da quinzena pedida.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct ReopenFiscalPeriodBody {
    /// Término do intervalo a reabrir (`YYYY-MM-DD`, inclusive).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub end_date: Nullable<NaiveDate>,
    /// Mês da competência (1-12). Ausente quando a reabertura é por intervalo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub month: Option<i32>,
    /// Organização dona (Snowflake decimal). Ausente = organização ativa da
    /// requisição (`X-Organization-Id`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// Início do intervalo a reabrir (`YYYY-MM-DD`, inclusive).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub start_date: Nullable<NaiveDate>,
    /// Ano da competência (ex.: 2026). Ausente quando a reabertura é por
    /// intervalo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub year: Option<i32>,
}

impl ReopenFiscalPeriodBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            end_date: Nullable::Absent,
            month: None,
            organization_id: Nullable::Absent,
            start_date: Nullable::Absent,
            year: None,
        }
    }

    /// Preenche `end_date`.
    #[must_use]
    #[inline]
    pub fn end_date(mut self, end_date: impl Into<Nullable<NaiveDate>>) -> Self {
        self.end_date = end_date.into();
        self
    }

    /// Preenche `month`.
    #[must_use]
    #[inline]
    pub fn month(mut self, month: i32) -> Self {
        self.month = Some(month);
        self
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }

    /// Preenche `start_date`.
    #[must_use]
    #[inline]
    pub fn start_date(mut self, start_date: impl Into<Nullable<NaiveDate>>) -> Self {
        self.start_date = start_date.into();
        self
    }

    /// Preenche `year`.
    #[must_use]
    #[inline]
    pub fn year(mut self, year: i32) -> Self {
        self.year = Some(year);
        self
    }
}

/// Corpo de `POST /v1/pay/recurrence/subscriptions/{id}/cancellation`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct RequestCancellationBody {
    /// Organização dona (vazio = escopo tenant).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// Motivo declarado pelo cliente. Opcional: alimenta o relatório de evasão
    /// e não decide nada no motor.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub reason: Nullable<String>,
}

impl RequestCancellationBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            organization_id: Nullable::Absent,
            reason: Nullable::Absent,
        }
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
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

/// Pedido de saque.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RequestPayoutBody {
    /// Valor (decimal string, até 2 casas).
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Moeda ISO-4217 (padrão BRL).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub currency: Nullable<String>,
    /// Conta de onde sai o dinheiro (Snowflake decimal).
    pub financial_account_id: String,
    /// Chave de idempotência (até 200 chars). A mesma chave devolve o saque
    /// que já existe; com outro pedido é `409`.
    pub idempotency_key: String,
    /// Adquirente fixado (ausente = a plataforma reparte pelo maior saldo).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub pinned_provider_id: Nullable<String>,
}

impl RequestPayoutBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        amount: Decimal,
        financial_account_id: impl Into<String>,
        idempotency_key: impl Into<String>,
    ) -> Self {
        Self {
            amount,
            financial_account_id: financial_account_id.into(),
            idempotency_key: idempotency_key.into(),
            currency: Nullable::Absent,
            pinned_provider_id: Nullable::Absent,
        }
    }

    /// Preenche `currency`.
    #[must_use]
    #[inline]
    pub fn currency(mut self, currency: impl Into<Nullable<String>>) -> Self {
        self.currency = currency.into();
        self
    }

    /// Preenche `pinned_provider_id`.
    #[must_use]
    #[inline]
    pub fn pinned_provider_id(mut self, pinned_provider_id: impl Into<Nullable<String>>) -> Self {
        self.pinned_provider_id = pinned_provider_id.into();
        self
    }
}

/// Corpo de resolução de Fluxo de Aprovação aplicável.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ResolveApprovalFlowBody {
    /// Valor do título (decimal string; aplica o piso `min_amount`).
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Centro de custo do título (Snowflake decimal). Ausente = só BU.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cost_center_id: Nullable<String>,
    /// Organização dona (Snowflake decimal). Ausente = escopo tenant.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// Alvo: `payable` | `receivable` | `both` | `purchase_order`.
    pub target: PayApprovalTarget,
}

impl ResolveApprovalFlowBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(amount: Decimal, target: PayApprovalTarget) -> Self {
        Self {
            amount,
            target,
            cost_center_id: Nullable::Absent,
            organization_id: Nullable::Absent,
        }
    }

    /// Preenche `cost_center_id`.
    #[must_use]
    #[inline]
    pub fn cost_center_id(mut self, cost_center_id: impl Into<Nullable<String>>) -> Self {
        self.cost_center_id = cost_center_id.into();
        self
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }
}

/// Resultado da resolução de fluxo aplicável.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ResolveApprovalFlowResultDto {
    /// Fluxo aplicável (presente apenas quando `resolved == true`).
    pub flow: Option<ApprovalFlowDto>,
    /// `true` se um fluxo se aplica ao contexto informado.
    pub resolved: bool,
}

/// Aprovadores resolvidos de um fluxo de aprovação (uma entrada por etapa).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ResolveFlowApproversResultDto {
    /// Fluxo resolvido (Snowflake).
    pub flow_id: String,
    /// Aprovadores por etapa (ordenados).
    pub steps: Vec<ResolvedStepApproversDto>,
}

/// Aprovadores resolvidos de uma etapa de um fluxo (cargo expandido em pessoas,
/// ou a pessoa direta - ).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ResolvedStepApproversDto {
    /// Membro aprovador direto (vazio = a etapa usa `approver_role_name`).
    pub approver_member_id: String,
    /// Papel RBAC aprovador (vazio = a etapa usa `approver_member_id`).
    pub approver_role_name: String,
    /// Pessoas que podem aprovar a etapa (cargo expandido, ou a pessoa direta).
    /// Vazio quando o cargo não tem titulares resolvidos (resolução adiada).
    pub member_ids: Vec<String>,
    /// `true` se o aprovador é um cargo cuja expansão (`iam`) ainda não foi
    /// integrada (resolução adiada - bloco standalone).
    pub role_unresolved: bool,
    /// Ordem da etapa (`1..=n`).
    pub step_order: i32,
}

/// Corpo do estorno de operação financeira.
///
/// O estorno cria uma nova `FinancialOperation` com entradas invertidas em
/// relação à operação original.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReverseOperationBody {
    /// Justificativa ou descrição do estorno para auditoria.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
    /// Chave de idempotência do estorno (única por tenant). Permite retentar
    /// com segurança sem criar estorno duplo.
    pub idempotency_key: String,
}

impl ReverseOperationBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(idempotency_key: impl Into<String>) -> Self {
        Self {
            idempotency_key: idempotency_key.into(),
            description: Nullable::Absent,
        }
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<Nullable<String>>) -> Self {
        self.description = description.into();
        self
    }
}

/// Corpo de `POST /v1/pay/payment-links/{id}/revoke`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct RevokePaymentLinkBody {
    /// Organização dona (vazio = escopo tenant).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
}

impl RevokePaymentLinkBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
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

/// Alçada de pagamento de um cargo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RolePaymentLimitDto {
    /// Teto de valor que o cargo pode pagar (decimal string).
    /// `null` = alçada ilimitada (ex.: diretor).
    #[serde(default, with = "crate::wire::exact")]
    pub max_amount: Option<Decimal>,
    /// Organização dona da alçada (Snowflake decimal); vazio = empresa toda.
    pub organization_id: String,
    /// Cargo no `iam` (Snowflake decimal).
    pub role_id: String,
    /// Nome do cargo (denormalizado).
    pub role_name: String,
}

/// Lista paginada de alçadas de pagamento por cargo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RolePaymentLimitsListDto {
    /// Alçadas configuradas no escopo (página atual).
    pub items: Vec<RolePaymentLimitDto>,
    /// Cursor opaco da próxima página. Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for RolePaymentLimitsListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for RolePaymentLimitsListDto {
    type Item = RolePaymentLimitDto;
    fn into_items(self) -> Vec<RolePaymentLimitDto> {
        self.items
    }
}

/// Uma linha da tabela `centavos → desfecho`, para boleto e PIX.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SandboxAmountDto {
    /// O desfecho é aprovação? Aqui aprovar significa que o documento NASCE
    /// (boleto registrado, QR emitido) e fica aguardando pagamento; o que
    /// acontece depois é escolhido pelas rotas `simulate-paid` e
    /// `simulate-outcome`.
    pub approves: bool,
    /// Centavos do valor que pedem este desfecho (`10.01` → `1`).
    pub cents: i32,
    /// Explicação em português.
    pub description: String,
    /// Discriminante canônico. Mesmo vocabulário do cartão.
    pub scenario: PaySandboxScenario,
    /// A falha é transitória?
    pub transient: bool,
}

/// Tabela de valores do sandbox.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SandboxAmountsDto {
    /// Linhas publicadas.
    pub rows: Vec<SandboxAmountDto>,
}

/// Cartão de teste canônico.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SandboxCardDto {
    /// Bandeira.
    pub brand: String,
    /// Mês de validade (1-12).
    pub expiry_month: i32,
    /// Ano de validade com quatro dígitos.
    pub expiry_year: i32,
    /// Para que serve este cartão.
    pub note: String,
    /// PAN sem separadores.
    pub pan: String,
}

/// Catálogo do sandbox.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SandboxCatalogDto {
    /// Cartões aceitos pelo tokenizador.
    pub cards: Vec<SandboxCardDto>,
    /// Tabela `CVV → desfecho`.
    pub scenarios: Vec<SandboxScenarioDto>,
}

/// Uma linha da tabela `CVV → desfecho`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SandboxScenarioDto {
    /// O desfecho é aprovação?
    pub approves: bool,
    /// Código de segurança que pede este desfecho.
    pub cvv: Secret,
    /// Explicação em português.
    pub description: String,
    /// Discriminante canônico (`insufficient_funds`, `card_blocked`, …).
    ///
    /// É o vocabulário do NEGÓCIO, e é o que não muda quando trocamos de
    /// adquirente: cada adapter traduz para o dialeto do provedor dele.
    pub scenario: PaySandboxScenario,
    /// A falha é transitória? Recusa de emissor não se repete;
    /// indisponibilidade sim.
    pub transient: bool,
}

/// Corpo de `POST /v1/pay/saved-cards`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SaveCardBody {
    /// Carteira do lojista que este cartão vai pagar (Snowflake decimal).
    ///
    /// Define o adquirente roteado e a subconta em que a credencial nasce: em
    /// `direct charge` o cofre é da conta conectada, então "salvar um cartão"
    /// só faz sentido dentro da conta de um lojista.
    pub beneficiary_wallet_id: String,
    /// Token de uso único gerado no navegador. **Nunca o PAN, nunca o CVV.**
    pub card_token: Secret,
    /// Pagador dono do cartão - pessoa do `iam` (Snowflake decimal).
    pub iam_person_id: String,
    /// Organização dona (vazio = escopo tenant).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// Dados do portador - o adquirente cria ou reusa o cliente com eles.
    pub payer: ChargePayerBody,
}

impl SaveCardBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        beneficiary_wallet_id: impl Into<String>,
        card_token: impl Into<Secret>,
        iam_person_id: impl Into<String>,
        payer: ChargePayerBody,
    ) -> Self {
        Self {
            beneficiary_wallet_id: beneficiary_wallet_id.into(),
            card_token: card_token.into(),
            iam_person_id: iam_person_id.into(),
            payer,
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

/// Resposta de `POST /v1/pay/saved-cards`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SaveCardResponseDto {
    /// O cartão como ficou gravado.
    pub card: SavedCardDto,
    /// Desafio do portador, quando o emissor o exigiu.
    ///
    /// Credencial de uso único: sai nesta resposta e em nenhuma leitura
    /// posterior, exatamente como o desafio da emissão de cobrança.
    pub card_authentication: Option<CardAuthenticationDto>,
}

/// Corpo de `POST /v1/pay/saved-cards/{id}/confirm` e `.../revoke`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct SavedCardActionBody {
    /// Organização dona (vazio = escopo tenant).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
}

impl SavedCardActionBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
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

/// Cartão salvo, como o cliente o vê.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SavedCardDto {
    /// Bandeira (vazio = não reportada pelo adquirente).
    pub brand: String,
    /// Criação, instante RFC 3339 UTC.
    pub created_at: DateTime<Utc>,
    /// Mês de validade (1..12; `0` = não reportado).
    pub exp_month: i32,
    /// Ano de validade com 4 dígitos (`0` = não reportado).
    pub exp_year: i32,
    /// Nome impresso no cartão.
    pub holder_name: String,
    /// Pagador dono do cartão (pessoa do `iam`).
    pub iam_person_id: String,
    /// Snowflake do cartão salvo.
    pub id: String,
    /// Quatro últimos dígitos - os únicos dígitos do cartão que existem aqui.
    pub last_four: String,
    /// Organização dona (vazio = escopo tenant).
    pub organization_id: String,
    /// Código do adquirente (`stripe`, …).
    ///
    /// O front escolhe o SDK de tokenização por ele: a Stripe exige Elements,
    /// com o PAN dentro do iframe dela, e a Pagar.me tokeniza com chave pública.
    pub provider_code: String,
    /// Adquirente em que o cartão está guardado.
    pub provider_id: String,
    /// `active` | `pending_authentication` | `revoked`. Só `active` cobra.
    pub status: PaySavedCardStatus,
}

/// Página de cartões salvos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SavedCardsListDto {
    /// Cartões, do mais recente para o mais antigo.
    pub items: Vec<SavedCardDto>,
    /// Cursor da próxima página (vazio = última).
    pub next_page_token: String,
}

impl crate::Page for SavedCardsListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for SavedCardsListDto {
    type Item = SavedCardDto;
    fn into_items(self) -> Vec<SavedCardDto> {
        self.items
    }
}

/// Corpo do provisionamento do Plano de Contas padrão.
///
/// Operação idempotente - pode ser chamada múltiplas vezes sem duplicar
/// contas. Retorna `0` em chamadas subsequentes se o plano já existe.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct SeedDefaultChartBody {
    /// Organização alvo (Snowflake decimal). Quando ausente, provisiona para
    /// o escopo do tenant.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
}

impl SeedDefaultChartBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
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

/// Resultado de `SeedDefaultChart`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SeedDefaultChartResultDto {
    /// Quantidade de contas inseridas (0 em chamadas repetidas - idempotente).
    pub inserted: i32,
}

/// Corpo do `PUT /v1/pay/financial-settings/acquirer-pins`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SetAcquirerPinBody {
    /// `pix` | `boleto` | `card`.
    pub method: PayPinMethod,
    /// `single` | `installments` (parcelado só no cartão).
    pub modality: PayChargeModality,
    /// Escopo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// Adquirente (Snowflake decimal).
    pub provider_id: String,
}

impl SetAcquirerPinBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        method: PayPinMethod,
        modality: PayChargeModality,
        provider_id: impl Into<String>,
    ) -> Self {
        Self {
            method,
            modality,
            provider_id: provider_id.into(),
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

/// Corpo de `Set…Allocations` - substitui o plano inteiro (replace-whole-set).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SetAllocationsBody {
    /// Base do rateio: `"percent"` (Σ=100) ou `"amount"` (Σ=valor do título).
    pub basis: PayAllocationBasis,
    /// Linhas do rateio, no máximo 500. Vazio limpa o plano (volta ao single-CC).
    pub lines: Vec<AllocationLineBody>,
}

impl SetAllocationsBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        basis: PayAllocationBasis,
        lines: impl IntoIterator<Item = impl Into<AllocationLineBody>>,
    ) -> Self {
        Self {
            basis,
            lines: lines.into_iter().map(Into::into).collect(),
        }
    }
}

/// Corpo de upsert de Instrução de cobrança (uma por forma de pagamento).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SetChargeInstructionBody {
    /// Texto de instrução exibido na cobrança.
    pub instructions: String,
    /// Forma de cobrança: `pix` | `boleto` | `bank_transfer` | `card` | `other`.
    pub method: PayChargeInstructionMethod,
    /// Organização dona (Snowflake decimal). Ausente = escopo tenant.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
}

impl SetChargeInstructionBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(instructions: impl Into<String>, method: PayChargeInstructionMethod) -> Self {
        Self {
            instructions: instructions.into(),
            method,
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

/// Corpo de definição (upsert) da Política de crédito do escopo.
/// Limiar ausente = regra desligada; `amount_for_days_*` andam juntos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct SetCreditPolicyBody {
    /// Piso de valor da regra combinada (decimal string).
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub amount_for_days_floor: Nullable<Decimal>,
    /// Dias da regra combinada.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub amount_for_days_over_days: Nullable<i32>,
    /// Teto de valor em aberto (decimal string, ex.: `"10000.00"`).
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub max_open_amount: Nullable<Decimal>,
    /// Atraso máximo tolerado (dias).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub max_overdue_days: Nullable<i32>,
    /// Organização dona (Snowflake decimal). Ausente = escopo tenant.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
}

impl SetCreditPolicyBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            amount_for_days_floor: Nullable::Absent,
            amount_for_days_over_days: Nullable::Absent,
            max_open_amount: Nullable::Absent,
            max_overdue_days: Nullable::Absent,
            organization_id: Nullable::Absent,
        }
    }

    /// Preenche `amount_for_days_floor`.
    #[must_use]
    #[inline]
    pub fn amount_for_days_floor(
        mut self,
        amount_for_days_floor: impl Into<Nullable<Decimal>>,
    ) -> Self {
        self.amount_for_days_floor = amount_for_days_floor.into();
        self
    }

    /// Preenche `amount_for_days_over_days`.
    #[must_use]
    #[inline]
    pub fn amount_for_days_over_days(
        mut self,
        amount_for_days_over_days: impl Into<Nullable<i32>>,
    ) -> Self {
        self.amount_for_days_over_days = amount_for_days_over_days.into();
        self
    }

    /// Preenche `max_open_amount`.
    #[must_use]
    #[inline]
    pub fn max_open_amount(mut self, max_open_amount: impl Into<Nullable<Decimal>>) -> Self {
        self.max_open_amount = max_open_amount.into();
        self
    }

    /// Preenche `max_overdue_days`.
    #[must_use]
    #[inline]
    pub fn max_overdue_days(mut self, max_overdue_days: impl Into<Nullable<i32>>) -> Self {
        self.max_overdue_days = max_overdue_days.into();
        self
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }
}

/// Corpo de upsert de Configuração financeira de atraso.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SetFinancialSettingsBody {
    /// - adquirente escolhido. **Ausente preserva** a escolha atual
    /// (salvar multa/juros não apaga o adquirente); `""` limpa; id define.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub acquiring_provider_id: Nullable<String>,
    /// Contas contábeis onde juros e desconto da BAIXA são classificados
    /// (C12b). Ausente = **não mexe** nas contas gravadas - salvar
    /// as taxas de atraso não pode desconfigurar as contas de outra tela.
    /// Presente com os quatro campos vazios = limpa.
    ///
    /// Presente, os quatro campos são obrigatórios: o objeto troca as quatro
    /// contas, e um lado ausente apagava as contas do outro sem ninguém pedir. Vazio (`""`) é o jeito explícito de limpar.
    ///
    /// Cada lado exige as DUAS contas: metade configurada classifica só um dos
    /// encargos e ainda parece configurada.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub charge_accounts: Nullable<ChargeAccountsBody>,
    /// Campo `commission_on_return`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub commission_on_return: Nullable<String>,
    /// Dias de carência antes de aplicar multa/juros.
    pub grace_days: i32,
    /// - `require_full` | `freeze_at_payment`. **Ausente preserva** a
    /// política atual, pela mesma razão do adquirente: salvar as taxas pela tela
    /// não pode reverter a regra de quitação por omissão.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub late_charge_policy: Nullable<PayLateChargePolicy>,
    /// Multa única em % (decimal string, ex.: `"2"`).
    #[serde(with = "crate::wire::exact")]
    pub late_fine_percent: Decimal,
    /// Juros de mora em %/mês (decimal string, ex.: `"1"`).
    #[serde(with = "crate::wire::exact")]
    pub late_interest_monthly_percent: Decimal,
    /// Organização dona (Snowflake decimal). Ausente = escopo tenant.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
}

impl SetFinancialSettingsBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        grace_days: i32,
        late_fine_percent: Decimal,
        late_interest_monthly_percent: Decimal,
    ) -> Self {
        Self {
            grace_days,
            late_fine_percent,
            late_interest_monthly_percent,
            acquiring_provider_id: Nullable::Absent,
            charge_accounts: Nullable::Absent,
            commission_on_return: Nullable::Absent,
            late_charge_policy: Nullable::Absent,
            organization_id: Nullable::Absent,
        }
    }

    /// Preenche `acquiring_provider_id`.
    #[must_use]
    #[inline]
    pub fn acquiring_provider_id(
        mut self,
        acquiring_provider_id: impl Into<Nullable<String>>,
    ) -> Self {
        self.acquiring_provider_id = acquiring_provider_id.into();
        self
    }

    /// Preenche `charge_accounts`.
    #[must_use]
    #[inline]
    pub fn charge_accounts(
        mut self,
        charge_accounts: impl Into<Nullable<ChargeAccountsBody>>,
    ) -> Self {
        self.charge_accounts = charge_accounts.into();
        self
    }

    /// Preenche `commission_on_return`.
    #[must_use]
    #[inline]
    pub fn commission_on_return(
        mut self,
        commission_on_return: impl Into<Nullable<String>>,
    ) -> Self {
        self.commission_on_return = commission_on_return.into();
        self
    }

    /// Preenche `late_charge_policy`.
    #[must_use]
    #[inline]
    pub fn late_charge_policy(
        mut self,
        late_charge_policy: impl Into<Nullable<PayLateChargePolicy>>,
    ) -> Self {
        self.late_charge_policy = late_charge_policy.into();
        self
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }
}

/// Corpo do `PUT /v1/pay/financial-settings/installments`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SetInstallmentPolicyBody {
    /// Escopo (Snowflake decimal). Ausente = organização da sessão, ou tenant.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// A política.
    pub policy: InstallmentPolicyDto,
}

impl SetInstallmentPolicyBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(policy: InstallmentPolicyDto) -> Self {
        Self {
            policy,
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

/// Corpo do `PUT /v1/pay/financial-settings/method-discounts`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SetMethodDiscountBody {
    /// Escopo (Snowflake decimal). Ausente = organização da sessão, ou tenant.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// A regra.
    pub policy: MethodDiscountDto,
}

impl SetMethodDiscountBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(policy: MethodDiscountDto) -> Self {
        Self {
            policy,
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

/// Corpo de `PATCH /v1/pay/recurrence/plans/{id}/reminders`: a régua de
/// aviso do plano. Campo ausente mantém o valor; lista vazia
/// mantém a lista.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct SetPlanRemindersBody {
    /// Avisos antes do vencimento (nos dias de `remind_days_before`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub notify_due_soon: Nullable<bool>,
    /// Aviso no dia do vencimento.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub notify_due_today: Nullable<bool>,
    /// Aviso na emissão do ciclo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub notify_on_emission: Nullable<bool>,
    /// Avisos depois do vencimento, se não pago (nos dias de
    /// `remind_days_after`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub notify_overdue: Nullable<bool>,
    /// Organização dona (vazio = escopo tenant).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// Dias depois do vencimento: de 1 a 5 dias, cada um entre 1 e 30.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remind_days_after: Option<Vec<i32>>,
    /// Dias antes do vencimento: de 1 a 5 dias, cada um entre 1 e 30.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remind_days_before: Option<Vec<i32>>,
}

impl SetPlanRemindersBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            notify_due_soon: Nullable::Absent,
            notify_due_today: Nullable::Absent,
            notify_on_emission: Nullable::Absent,
            notify_overdue: Nullable::Absent,
            organization_id: Nullable::Absent,
            remind_days_after: None,
            remind_days_before: None,
        }
    }

    /// Preenche `notify_due_soon`.
    #[must_use]
    #[inline]
    pub fn notify_due_soon(mut self, notify_due_soon: impl Into<Nullable<bool>>) -> Self {
        self.notify_due_soon = notify_due_soon.into();
        self
    }

    /// Preenche `notify_due_today`.
    #[must_use]
    #[inline]
    pub fn notify_due_today(mut self, notify_due_today: impl Into<Nullable<bool>>) -> Self {
        self.notify_due_today = notify_due_today.into();
        self
    }

    /// Preenche `notify_on_emission`.
    #[must_use]
    #[inline]
    pub fn notify_on_emission(mut self, notify_on_emission: impl Into<Nullable<bool>>) -> Self {
        self.notify_on_emission = notify_on_emission.into();
        self
    }

    /// Preenche `notify_overdue`.
    #[must_use]
    #[inline]
    pub fn notify_overdue(mut self, notify_overdue: impl Into<Nullable<bool>>) -> Self {
        self.notify_overdue = notify_overdue.into();
        self
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }

    /// Preenche `remind_days_after`.
    #[must_use]
    #[inline]
    pub fn remind_days_after(
        mut self,
        remind_days_after: impl IntoIterator<Item = impl Into<i32>>,
    ) -> Self {
        self.remind_days_after = Some(remind_days_after.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `remind_days_before`.
    #[must_use]
    #[inline]
    pub fn remind_days_before(
        mut self,
        remind_days_before: impl IntoIterator<Item = impl Into<i32>>,
    ) -> Self {
        self.remind_days_before = Some(remind_days_before.into_iter().map(Into::into).collect());
        self
    }
}

/// Corpo de definição (upsert) de alçada de pagamento de um cargo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SetRolePaymentLimitBody {
    /// Teto de valor (decimal string, ex.: `"5000.00"`). Obrigatório no corpo:
    /// `null` explícito = ilimitado; ausente é 422, para que um corpo parcial
    /// não troque o teto por "ilimitado" sem ninguém pedir.
    #[serde(default, with = "crate::wire::exact")]
    pub max_amount: Option<Decimal>,
    /// Organização dona (Snowflake decimal). Ausente = escopo tenant.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// Cargo no `iam` (Snowflake decimal). Chave do upsert no escopo.
    pub role_id: String,
    /// Nome do cargo (denormalizado para exibição).
    pub role_name: String,
}

impl SetRolePaymentLimitBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(role_id: impl Into<String>, role_name: impl Into<String>) -> Self {
        Self {
            role_id: role_id.into(),
            role_name: role_name.into(),
            max_amount: None,
            organization_id: Nullable::Absent,
        }
    }

    /// Preenche `max_amount`.
    #[must_use]
    #[inline]
    pub fn max_amount(mut self, max_amount: Decimal) -> Self {
        self.max_amount = Some(max_amount);
        self
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }
}

/// Corpo de `POST /v1/pay/split-profiles/{id}/active` - alterna o estado de uma
/// versão específica.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SetSplitProfileActiveBody {
    /// Novo estado: `true` ativa, `false` desativa.
    pub is_active: bool,
    /// Versão alvo (≥ 1).
    pub version: i32,
}

impl SetSplitProfileActiveBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(is_active: bool, version: i32) -> Self {
        Self { is_active, version }
    }
}

/// Corpo de `PATCH /v1/pay/recurrence/subscriptions/{id}/payment-method`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SetSubscriptionPaymentMethodBody {
    /// Método novo: `pix` | `boleto` | `card`, entre os do plano.
    pub method: PayAcquiringMethod,
    /// Organização dona (vazio = escopo tenant).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// Cartão salvo que passa a pagar (Snowflake decimal), só em `card`.
    ///
    /// Ausente mantém o cartão que a assinatura já tem. Tem de estar `active`
    /// e ser do mesmo pagador; em `pix` ou `boleto` informá-lo é recusa.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub saved_card_id: Nullable<String>,
}

impl SetSubscriptionPaymentMethodBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(method: PayAcquiringMethod) -> Self {
        Self {
            method,
            organization_id: Nullable::Absent,
            saved_card_id: Nullable::Absent,
        }
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }

    /// Preenche `saved_card_id`.
    #[must_use]
    #[inline]
    pub fn saved_card_id(mut self, saved_card_id: impl Into<Nullable<String>>) -> Self {
        self.saved_card_id = saved_card_id.into();
        self
    }
}

/// Corpo de `PATCH /v1/pay/recurrence/subscriptions/{id}/reminders`: os
/// canais em que o assinante aceita lembrete. Ausente mantém.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct SetSubscriptionRemindersBody {
    /// Organização dona (vazio = escopo tenant).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// Aceita lembrete por e-mail.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub remind_email: Nullable<bool>,
    /// Aceita lembrete por WhatsApp.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub remind_whatsapp: Nullable<bool>,
}

impl SetSubscriptionRemindersBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            organization_id: Nullable::Absent,
            remind_email: Nullable::Absent,
            remind_whatsapp: Nullable::Absent,
        }
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }

    /// Preenche `remind_email`.
    #[must_use]
    #[inline]
    pub fn remind_email(mut self, remind_email: impl Into<Nullable<bool>>) -> Self {
        self.remind_email = remind_email.into();
        self
    }

    /// Preenche `remind_whatsapp`.
    #[must_use]
    #[inline]
    pub fn remind_whatsapp(mut self, remind_whatsapp: impl Into<Nullable<bool>>) -> Self {
        self.remind_whatsapp = remind_whatsapp.into();
        self
    }
}

/// Corpo de `PATCH /v1/pay/recurrence/subscriptions/{id}/status`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SetSubscriptionStatusBody {
    /// Organização dona (vazio = escopo tenant).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// Novo status: `active` (retomar), `paused` ou `canceled`.
    ///
    /// `past_due` **não** é aceito - quem o define é o motor de cobrança, ao
    /// constatar inadimplência. O serviço recusa com 422.
    pub status: PaySubscriptionStatusChange,
}

impl SetSubscriptionStatusBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(status: PaySubscriptionStatusChange) -> Self {
        Self {
            status,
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

/// Corpo de baixa (pagamento) de Conta a Pagar.
///
/// A baixa cria uma `FinancialOperation` no ledger: débito na `source_wallet`
/// (definida na criação do AP) e crédito na `destination_wallet`.
/// Pagamentos parciais são suportados - o título transita para `partial`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SettlePayableBody {
    /// Valor pago na baixa como string decimal.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Descrição para auditoria.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
    /// Wallet que recebe o crédito na saída - geralmente uma wallet com papel
    /// `external` (representando o banco/PSP do credor).
    pub destination_wallet_id: String,
    /// Desconto obtido nesta baixa (decimal; vazio/`"0"` = nenhum). Reduz a
    /// despesa reconhecida, na conta de desconto configurada.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub discount_amount: Nullable<Decimal>,
    /// Chave de idempotência da operação financeira gerada na baixa.
    /// Permite retentar com segurança sem criar lançamento duplo.
    pub idempotency_key: String,
    /// Juros pagos nesta baixa (decimal; vazio/`"0"` = nenhum).
    ///
    /// Vai para a conta contábil de juros configurada em vez de somar na conta
    /// de despesa: é dinheiro ALÉM da dívida, então não amortiza o título. A
    /// perna contábil sempre existiu no `pay`, e só este corpo não a
    /// oferecia, enquanto a baixa de Contas a Receber já oferecia as duas.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub interest_amount: Nullable<Decimal>,
    /// Forma de pagamento: `"pix"` | `"ted"` | `"boleto"` | `"cash"` | `"other"`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub payment_method: Nullable<PayPayableMethod>,
}

impl SettlePayableBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        amount: Decimal,
        destination_wallet_id: impl Into<String>,
        idempotency_key: impl Into<String>,
    ) -> Self {
        Self {
            amount,
            destination_wallet_id: destination_wallet_id.into(),
            idempotency_key: idempotency_key.into(),
            description: Nullable::Absent,
            discount_amount: Nullable::Absent,
            interest_amount: Nullable::Absent,
            payment_method: Nullable::Absent,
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

    /// Preenche `interest_amount`.
    #[must_use]
    #[inline]
    pub fn interest_amount(mut self, interest_amount: impl Into<Nullable<Decimal>>) -> Self {
        self.interest_amount = interest_amount.into();
        self
    }

    /// Preenche `payment_method`.
    #[must_use]
    #[inline]
    pub fn payment_method(mut self, payment_method: impl Into<Nullable<PayPayableMethod>>) -> Self {
        self.payment_method = payment_method.into();
        self
    }
}

/// Corpo de baixa (pagamento) de Conta a Receber.
///
/// A baixa cria uma `FinancialOperation` no ledger: crédito na
/// `destination_wallet` e débito na `source_wallet`. Pagamentos parciais são
/// suportados - o título transita para `partial` até quitar o `amount` total.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SettleReceivableBody {
    /// Valor pago na baixa como string decimal.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Descrição para auditoria.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
    /// Banco/carteira onde o dinheiro entrou nesta baixa (sobrepõe o do
    /// título). Vazio = usa o do título.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub destination_wallet_id: Nullable<String>,
    /// Desconto concedido nesta baixa (decimal; vazio/"0" = nenhum). Reduz a
    /// receita reconhecida, na conta de desconto configurada (C12b).
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub discount_amount: Nullable<Decimal>,
    /// Chave de idempotência da operação financeira gerada na baixa.
    /// Permite retentar com segurança sem criar lançamento duplo.
    pub idempotency_key: String,
    /// Juros cobrados nesta baixa (decimal; vazio/"0" = nenhum).
    ///
    /// Vai para a conta contábil de juros configurada (C12b) em vez de somar na
    /// conta de venda; sem configuração, entra no principal como antes. É
    /// dinheiro ALÉM da dívida, então não amortiza o título.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub interest_amount: Nullable<Decimal>,
    /// Wallet de onde sai o dinheiro - geralmente uma wallet com papel
    /// `external` (representando o banco/PSP de entrada).
    pub source_wallet_id: String,
}

impl SettleReceivableBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        amount: Decimal,
        idempotency_key: impl Into<String>,
        source_wallet_id: impl Into<String>,
    ) -> Self {
        Self {
            amount,
            idempotency_key: idempotency_key.into(),
            source_wallet_id: source_wallet_id.into(),
            description: Nullable::Absent,
            destination_wallet_id: Nullable::Absent,
            discount_amount: Nullable::Absent,
            interest_amount: Nullable::Absent,
        }
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<Nullable<String>>) -> Self {
        self.description = description.into();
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

    /// Preenche `discount_amount`.
    #[must_use]
    #[inline]
    pub fn discount_amount(mut self, discount_amount: impl Into<Nullable<Decimal>>) -> Self {
        self.discount_amount = discount_amount.into();
        self
    }

    /// Preenche `interest_amount`.
    #[must_use]
    #[inline]
    pub fn interest_amount(mut self, interest_amount: impl Into<Nullable<Decimal>>) -> Self {
        self.interest_amount = interest_amount.into();
        self
    }
}

/// Simulação do mês: Simples puro contra Simples com CBS pelo regime regular.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SimplesHybridSimulationDto {
    /// Anexo usado.
    pub anexo: PaySimplesAnexo,
    /// Alíquota efetiva do DAS, em %.
    #[serde(with = "crate::wire::exact")]
    pub das_rate: Decimal,
    /// `true` acima do teto do Simples.
    pub exceeds_limit: bool,
    /// Crédito a mais que o cliente empresa toma no híbrido.
    #[serde(with = "crate::wire::exact")]
    pub extra_b2b_credit: Decimal,
    /// Imposto a mais no híbrido (negativo quando sai mais barato).
    #[serde(with = "crate::wire::exact")]
    pub extra_tax: Decimal,
    /// Faixa.
    pub faixa: i32,
    /// Simples com CBS por fora.
    pub hybrid: SimplesRegimeOutcomeDto,
    /// Crédito de compras que sobra para o mês seguinte no híbrido.
    #[serde(with = "crate::wire::exact")]
    pub hybrid_credit_carry: Decimal,
    /// Parte de PIS e Cofins dentro do DAS, em % (tabela estimada).
    #[serde(with = "crate::wire::exact")]
    pub pis_cofins_share: Decimal,
    /// Simples puro.
    pub pure: SimplesRegimeOutcomeDto,
    /// RBT12 usado.
    #[serde(with = "crate::wire::exact")]
    pub rbt12: Decimal,
}

/// Receita de um mês da janela.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SimplesMonthRevenueDto {
    /// Receita do mês (decimal).
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Primeiro dia do mês (`YYYY-MM-DD`).
    pub month: NaiveDate,
}

/// Faixa + alíquota efetiva do Simples Nacional.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SimplesRateDto {
    /// Anexo usado (`i`..`v`).
    pub anexo: PaySimplesAnexo,
    /// Parcela a deduzir (R$).
    #[serde(with = "crate::wire::exact")]
    pub deduction: Decimal,
    /// Alíquota efetiva calculada (%).
    #[serde(with = "crate::wire::exact")]
    pub effective_rate: Decimal,
    /// `true` se RBT12 excede o sublimite do Simples (R$ 4.800.000).
    pub exceeds_limit: bool,
    /// Faixa (1..=6).
    pub faixa: i32,
    /// Alíquota nominal da faixa (%).
    #[serde(with = "crate::wire::exact")]
    pub nominal_rate: Decimal,
    /// RBT12 informado.
    #[serde(with = "crate::wire::exact")]
    pub rbt12: Decimal,
}

/// Resultado de um modo do simulador.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SimplesRegimeOutcomeDto {
    /// Crédito de CBS que o cliente empresa toma.
    #[serde(with = "crate::wire::exact")]
    pub b2b_credit: Decimal,
    /// CBS a recolher por fora (só no híbrido).
    #[serde(with = "crate::wire::exact")]
    pub cbs_due: Decimal,
    /// DAS do mês.
    #[serde(with = "crate::wire::exact")]
    pub das: Decimal,
    /// Total sobre a receita, em %.
    #[serde(with = "crate::wire::exact")]
    pub effective_rate: Decimal,
    /// Total de impostos do mês.
    #[serde(with = "crate::wire::exact")]
    pub total: Decimal,
}

/// Vigia do Simples de uma organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SimplesWatchDto {
    /// Faixa já avisada.
    pub alerted_faixa: Option<i32>,
    /// Nível já avisado no ano.
    pub alerted_level: Option<PaySimplesLevel>,
    /// Dia da avaliação (`YYYY-MM-DD`).
    pub as_of: NaiveDate,
    /// Teto do Simples (R$ 4.800.000).
    #[serde(with = "crate::wire::exact")]
    pub ceiling: Decimal,
    /// Mês previsto do cruzamento do próximo limite (`YYYY-MM-DD`).
    pub crossing_month: Option<NaiveDate>,
    /// Faixa (1..=6; 7 acima do teto).
    pub faixa: i32,
    /// `ok`, `approaching_sublimit`, `sublimit_exceeded`, `sublimit_exceeded_over_20`,
    /// `approaching_ceiling`, `ceiling_exceeded` ou `ceiling_exceeded_over_20`.
    pub level: PaySimplesLevel,
    /// Média dos 3 últimos meses fechados.
    #[serde(with = "crate::wire::exact")]
    pub monthly_average: Decimal,
    /// Os 13 meses da janela.
    pub months: Vec<SimplesMonthRevenueDto>,
    /// Próximo limite (`sublimit` ou `ceiling`); ausente acima do teto.
    pub next_limit: Option<PaySimplesLimit>,
    /// Valor do próximo limite.
    #[serde(default, with = "crate::wire::exact")]
    pub next_limit_amount: Option<Decimal>,
    /// Organização vigiada.
    pub organization_id: String,
    /// Projeção da receita do ano.
    #[serde(with = "crate::wire::exact")]
    pub projected_year_revenue: Decimal,
    /// Alíquota efetiva do RBT12 (só com `anexo` e RBT12 > 0).
    pub rate: Option<SimplesRateDto>,
    /// Receita bruta dos 12 meses anteriores ao corrente.
    #[serde(with = "crate::wire::exact")]
    pub rbt12: Decimal,
    /// Dia da última conferência gravada pela varredura diária (`YYYY-MM-DD`).
    pub refreshed_on: Option<NaiveDate>,
    /// Regime vigente hoje (`simples_nacional`, `mei`...); ausente sem plano fiscal.
    pub regime: Option<PayTaxRegime>,
    /// Sublimite estadual (R$ 3.600.000).
    #[serde(with = "crate::wire::exact")]
    pub sublimit: Decimal,
    /// `true` só no Simples: é o único regime avisado.
    pub watched: bool,
    /// Receita de janeiro até hoje.
    #[serde(with = "crate::wire::exact")]
    pub year_revenue: Decimal,
}

/// `[DEV-ONLY]` Corpo de `POST /v1/pay/charges/{id}/simulate-outcome`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SimulateOutcomeRequest {
    /// Desfecho pretendido: `failed` (recusada) ou `expired` (venceu sem
    /// pagamento). Validado na API - conjunto fechado.
    pub outcome: PaySimulatedOutcome,
}

impl SimulateOutcomeRequest {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(outcome: PaySimulatedOutcome) -> Self {
        Self { outcome }
    }
}

/// `[DEV-ONLY]` Corpo opcional de `POST /v1/pay/charges/{id}/simulate-paid`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct SimulatePaidBody {
    /// Valor que o adquirente teria reportado como pago (decimal), para
    /// provar o boleto pago com encargo. Ausente = o emitido.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub amount: Nullable<Decimal>,
}

impl SimulatePaidBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            amount: Nullable::Absent,
        }
    }

    /// Preenche `amount`.
    #[must_use]
    #[inline]
    pub fn amount(mut self, amount: impl Into<Nullable<Decimal>>) -> Self {
        self.amount = amount.into();
        self
    }
}

/// Corpo de `POST /v1/pay/recurrence/plans/simulate`: a agenda de cobrança de
/// uma adesão, para um plano existente ou para um rascunho.
///
/// Exatamente um de `plan_id` e `plan`. Os dois juntos seria perguntar sobre
/// dois planos e responder sobre um só, calado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct SimulatePlanScheduleBody {
    /// Quantos ciclos devolver (1..=121; ausente = 6). O teto cobre a
    /// fidelidade máxima (120 ciclos) e o primeiro ciclo livre depois dela.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cycles: Nullable<i32>,
    /// Pagador contra quem o teto por documento do cupom é conferido. Ausente:
    /// o teto não é conferido e a resposta diz `document_cap_checked: false`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub iam_person_id: Nullable<String>,
    /// Organização (vazio = a da sessão).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// Rascunho: o mesmo corpo da criação, validado como na criação.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub plan: Nullable<CreateRecurrencePlanBody>,
    /// Plano existente (Snowflake decimal).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub plan_id: Nullable<String>,
    /// Dia da adesão simulada (`YYYY-MM-DD`; ausente = hoje).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub started_on: Nullable<NaiveDate>,
    /// Cupom de dias grátis a simular. Nada é consumido, e
    /// as recusas são as mesmas da adesão.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub trial_coupon_code: Nullable<String>,
}

impl SimulatePlanScheduleBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            cycles: Nullable::Absent,
            iam_person_id: Nullable::Absent,
            organization_id: Nullable::Absent,
            plan: Nullable::Absent,
            plan_id: Nullable::Absent,
            started_on: Nullable::Absent,
            trial_coupon_code: Nullable::Absent,
        }
    }

    /// Preenche `cycles`.
    #[must_use]
    #[inline]
    pub fn cycles(mut self, cycles: impl Into<Nullable<i32>>) -> Self {
        self.cycles = cycles.into();
        self
    }

    /// Preenche `iam_person_id`.
    #[must_use]
    #[inline]
    pub fn iam_person_id(mut self, iam_person_id: impl Into<Nullable<String>>) -> Self {
        self.iam_person_id = iam_person_id.into();
        self
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }

    /// Preenche `plan`.
    #[must_use]
    #[inline]
    pub fn plan(mut self, plan: impl Into<Nullable<CreateRecurrencePlanBody>>) -> Self {
        self.plan = plan.into();
        self
    }

    /// Preenche `plan_id`.
    #[must_use]
    #[inline]
    pub fn plan_id(mut self, plan_id: impl Into<Nullable<String>>) -> Self {
        self.plan_id = plan_id.into();
        self
    }

    /// Preenche `started_on`.
    #[must_use]
    #[inline]
    pub fn started_on(mut self, started_on: impl Into<Nullable<NaiveDate>>) -> Self {
        self.started_on = started_on.into();
        self
    }

    /// Preenche `trial_coupon_code`.
    #[must_use]
    #[inline]
    pub fn trial_coupon_code(mut self, trial_coupon_code: impl Into<Nullable<String>>) -> Self {
        self.trial_coupon_code = trial_coupon_code.into();
        self
    }
}

/// Entrada do simulador do regime híbrido.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SimulateSimplesHybridBody {
    /// Anexo (`i`..`v`).
    pub anexo: PaySimplesAnexo,
    /// Parcela da receita vendida a empresas, em % (0-100).
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub b2b_share: Nullable<Decimal>,
    /// Alíquota da CBS, em % (0-100).
    #[serde(with = "crate::wire::exact")]
    pub cbs_rate: Decimal,
    /// Compras do mês que dão crédito de CBS (decimal).
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub monthly_purchases_with_credit: Nullable<Decimal>,
    /// Receita do mês (decimal).
    #[serde(with = "crate::wire::exact")]
    pub monthly_revenue: Decimal,
    /// Organização; vazio usa a da sessão.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// RBT12 (decimal); vazio ou `0` usa o do razão.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub rbt12: Nullable<Decimal>,
}

impl SimulateSimplesHybridBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(anexo: PaySimplesAnexo, cbs_rate: Decimal, monthly_revenue: Decimal) -> Self {
        Self {
            anexo,
            cbs_rate,
            monthly_revenue,
            b2b_share: Nullable::Absent,
            monthly_purchases_with_credit: Nullable::Absent,
            organization_id: Nullable::Absent,
            rbt12: Nullable::Absent,
        }
    }

    /// Preenche `b2b_share`.
    #[must_use]
    #[inline]
    pub fn b2b_share(mut self, b2b_share: impl Into<Nullable<Decimal>>) -> Self {
        self.b2b_share = b2b_share.into();
        self
    }

    /// Preenche `monthly_purchases_with_credit`.
    #[must_use]
    #[inline]
    pub fn monthly_purchases_with_credit(
        mut self,
        monthly_purchases_with_credit: impl Into<Nullable<Decimal>>,
    ) -> Self {
        self.monthly_purchases_with_credit = monthly_purchases_with_credit.into();
        self
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }

    /// Preenche `rbt12`.
    #[must_use]
    #[inline]
    pub fn rbt12(mut self, rbt12: impl Into<Nullable<Decimal>>) -> Self {
        self.rbt12 = rbt12.into();
        self
    }
}

/// Um ciclo da agenda simulada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SimulatedCycleDto {
    /// Total do título (mensalidade + taxa).
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Início do período coberto (`YYYY-MM-DD`). `null` quando a cobrança é só a taxa.
    pub covers_from: Option<NaiveDate>,
    /// Fim do período coberto, inclusivo (`YYYY-MM-DD`). `null` quando a cobrança é só a taxa.
    pub covers_until: Option<NaiveDate>,
    /// Só a mensalidade.
    #[serde(with = "crate::wire::exact")]
    pub cycle_amount: Decimal,
    /// Vencimento efetivo (`YYYY-MM-DD`), com a política de dia útil aplicada.
    pub due_on: NaiveDate,
    /// `full` | `prorated` | `fixed` | `setup_fee_only` | `regular`.
    pub kind: PaySimulatedCycleKind,
    /// Posição, a partir de 1.
    pub number: i32,
    /// Faturamento: dia em que o título nasce (`YYYY-MM-DD`).
    pub period: NaiveDate,
    /// Taxa de adesão (`"0"` fora da primeira cobrança).
    #[serde(with = "crate::wire::exact")]
    pub setup_fee: Decimal,
}

/// Efeito do cupom de dias na simulação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SimulatedTrialCouponDto {
    /// Código normalizado.
    pub code: String,
    /// Falso quando não havia pagador para conferir o teto por documento: ele
    /// será conferido na adesão.
    pub document_cap_checked: bool,
    /// Dias que o cupom concede.
    pub free_days: i32,
    /// `add` (soma ao teste do plano) | `max` (vale o maior).
    pub trial_stacking: PayTrialStacking,
}

/// Pagamento a sócio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocioPaymentDto {
    /// Valor (decimal string).
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Competência (`YYYY-MM-DD`).
    pub competence_date: NaiveDate,
    /// Criação (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Snowflake.
    pub id: String,
    /// Incide INSS (derivado, read-only).
    pub incurs_inss: bool,
    /// Incide IRRF (derivado, read-only).
    pub incurs_irrf: bool,
    /// É pró-labore (derivado, read-only).
    pub is_pro_labore: bool,
    /// Observação (vazio = sem).
    pub note: String,
    /// Organização dona (vazio = escopo tenant).
    pub organization_id: String,
    /// Natureza do parceiro: `individual` | `holding` | `legal_entity` | `other`.
    pub partner_kind: PaySocioPartnerKind,
    /// Nome do sócio/holding que recebe.
    pub partner_name: String,
    /// Natureza fiscal: `pro_labore` | `profit_distribution` | `remessa` | `other`.
    pub payment_kind: PaySocioPaymentKind,
    /// Última atualização (`null` = nunca).
    pub updated_at: Option<DateTime<Utc>>,
}

/// Lista paginada de pagamentos a sócio (envelope keyset).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SocioPaymentsListDto {
    /// Pagamentos a sócio da página atual.
    pub items: Vec<SocioPaymentDto>,
    /// Cursor opaco da próxima página (`next_page_token`). Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for SocioPaymentsListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for SocioPaymentsListDto {
    type Item = SocioPaymentDto;
    fn into_items(self) -> Vec<SocioPaymentDto> {
        self.items
    }
}

/// Perfil de split versionado (resposta). Campos vazios = ausente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SplitProfileDto {
    /// Criação (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Moeda ISO 4217.
    pub currency: String,
    /// Casas decimais da moeda.
    pub currency_scale: i32,
    /// Snowflake do perfil (estável entre versões).
    pub id: String,
    /// Se esta versão está ativa para novas emissões.
    pub is_active: bool,
    /// Método de acquiring do perfil (`pix`|`boleto`|`card`|`crypto`; vazio =
    /// qualquer).
    pub method: PaySplitProfileMethod,
    /// Nome de exibição.
    pub name: String,
    /// Organização dona (vazio = escopo tenant).
    pub organization_id: String,
    /// Estratégia do primário (`charge_beneficiary` | `explicit_wallet`).
    pub primary_strategy: PaySplitPrimaryStrategy,
    /// Wallet primária fixa (vazio se `charge_beneficiary`).
    pub primary_wallet_id: String,
    /// Regras de divisão.
    pub rules: Vec<SplitProfileRuleDto>,
    /// Versão (imutável; cresce a cada `bump`).
    pub version: i32,
}

/// Campos comuns de criação/edição de um perfil (sem id/version - atribuídos
/// pelo serviço).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SplitProfileInputBody {
    /// Moeda ISO 4217.
    pub currency: String,
    /// Casas decimais da moeda (`0..=28`; o serviço valida o teto).
    pub currency_scale: i32,
    /// Método de acquiring ao qual o perfil se aplica:
    /// `pix` | `boleto` | `card`; ausente = qualquer método. A auto-resolução da
    /// emissão prefere o perfil mais específico.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub method: Nullable<PayAcquiringMethod>,
    /// Nome de exibição do template.
    pub name: String,
    /// Organização dona (vazio = escopo tenant).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// Estratégia do primário: `charge_beneficiary` | `explicit_wallet`.
    pub primary_strategy: PaySplitPrimaryStrategy,
    /// Wallet primária fixa - obrigatória sse `primary_strategy = explicit_wallet`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub primary_wallet_id: Nullable<String>,
    /// Regras de divisão (≥ 1).
    pub rules: Vec<SplitProfileRuleBody>,
}

impl SplitProfileInputBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        currency: impl Into<String>,
        currency_scale: i32,
        name: impl Into<String>,
        primary_strategy: PaySplitPrimaryStrategy,
        rules: impl IntoIterator<Item = impl Into<SplitProfileRuleBody>>,
    ) -> Self {
        Self {
            currency: currency.into(),
            currency_scale,
            name: name.into(),
            primary_strategy,
            rules: rules.into_iter().map(Into::into).collect(),
            method: Nullable::Absent,
            organization_id: Nullable::Absent,
            primary_wallet_id: Nullable::Absent,
        }
    }

    /// Preenche `method`.
    #[must_use]
    #[inline]
    pub fn method(mut self, method: impl Into<Nullable<PayAcquiringMethod>>) -> Self {
        self.method = method.into();
        self
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }

    /// Preenche `primary_wallet_id`.
    #[must_use]
    #[inline]
    pub fn primary_wallet_id(mut self, primary_wallet_id: impl Into<Nullable<String>>) -> Self {
        self.primary_wallet_id = primary_wallet_id.into();
        self
    }
}

/// Uma regra de divisão (linha filha de um perfil).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SplitProfileRuleBody {
    /// Categoria: `GATEWAY_FEE` | `PLATFORM_FEE` | `COMMISSION` | `TAX` | `RESERVE` | `ROYALTY`.
    pub category: PaySplitCategory,
    /// Ordem na cadeia (obrigatória/única em `NET_CHAIN`; ausente nas demais fases).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub chain_order: Nullable<i32>,
    /// Fase: `GROSS` | `NET_CHAIN` | `NET_FINAL`.
    pub phase: String,
    /// Wallet a creditar (Snowflake decimal).
    pub recipient_wallet_id: String,
    /// Tipo: `FIXED` | `PERCENTAGE`.
    pub rule_type: PaySplitRuleType,
    /// Valor decimal (`> 0`; `<= 100` se `PERCENTAGE`).
    #[serde(with = "crate::wire::exact")]
    pub value: Decimal,
}

impl SplitProfileRuleBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        category: PaySplitCategory,
        phase: impl Into<String>,
        recipient_wallet_id: impl Into<String>,
        rule_type: PaySplitRuleType,
        value: Decimal,
    ) -> Self {
        Self {
            category,
            phase: phase.into(),
            recipient_wallet_id: recipient_wallet_id.into(),
            rule_type,
            value,
            chain_order: Nullable::Absent,
        }
    }

    /// Preenche `chain_order`.
    #[must_use]
    #[inline]
    pub fn chain_order(mut self, chain_order: impl Into<Nullable<i32>>) -> Self {
        self.chain_order = chain_order.into();
        self
    }
}

/// Regra de divisão (resposta).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SplitProfileRuleDto {
    /// Categoria.
    pub category: PaySplitCategory,
    /// Ordem na cadeia (ausente fora de `NET_CHAIN`).
    pub chain_order: Option<i32>,
    /// Fase (`GROSS` | `NET_CHAIN` | `NET_FINAL`).
    pub phase: String,
    /// Wallet creditada.
    pub recipient_wallet_id: String,
    /// Tipo (`FIXED` | `PERCENTAGE`).
    pub rule_type: PaySplitRuleType,
    /// Valor decimal.
    #[serde(with = "crate::wire::exact")]
    pub value: Decimal,
}

/// Histórico de versões de um perfil (ordem decrescente de versão).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SplitProfileVersionsDto {
    /// Versões, mais nova primeiro.
    pub items: Vec<SplitProfileDto>,
}

/// Lista paginada de perfis (versão ativa de cada um).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SplitProfilesListDto {
    /// Perfis.
    pub items: Vec<SplitProfileDto>,
    /// Cursor opaco da próxima página (vazio = última página).
    pub next_page_token: String,
}

impl crate::Page for SplitProfilesListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for SplitProfilesListDto {
    type Item = SplitProfileDto;
    fn into_items(self) -> Vec<SplitProfileDto> {
        self.items
    }
}

/// Resultado da importação por arquivo (ou só a prévia, com `dry_run`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StatementFileImportDto {
    /// `match` | `mismatch` | `unknown`.
    pub account_check: PayStatementAccountCheck,
    /// Saldo final declarado.
    #[serde(default, with = "crate::wire::exact")]
    pub closing_balance: Option<Decimal>,
    /// Moeda declarada no arquivo.
    pub currency: Option<String>,
    /// Eco do pedido.
    pub dry_run: bool,
    /// Conta segundo o arquivo.
    pub file_account: Option<String>,
    /// Banco segundo o arquivo.
    pub file_bank_code: Option<String>,
    /// Agência segundo o arquivo.
    pub file_branch: Option<String>,
    /// `ofx` | `cnab240`.
    pub format: PayStatementFileFormat,
    /// Linhas inseridas (0 no `dry_run`).
    pub inserted: i32,
    /// Linhas normalizadas (só no `dry_run`).
    pub lines: Vec<StatementFileLineDto>,
    /// Saldo inicial declarado (CNAB).
    #[serde(default, with = "crate::wire::exact")]
    pub opening_balance: Option<Decimal>,
    /// Último dia do extrato (`YYYY-MM-DD`).
    pub period_end: Option<NaiveDate>,
    /// Primeiro dia do extrato (`YYYY-MM-DD`).
    pub period_start: Option<NaiveDate>,
    /// Linhas que já existiam (0 no `dry_run`).
    pub skipped: i32,
    /// Origem gravada nas linhas: `ofx` | `cnab`.
    pub source: PayStatementSource,
    /// Avisos de leitura.
    pub warnings: Vec<StatementFileWarningDto>,
}

/// Linha normalizada da prévia.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StatementFileLineDto {
    /// Valor com sinal (positivo = crédito), string decimal.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Histórico do banco.
    pub description: Option<String>,
    /// Número do documento.
    pub document_number: Option<String>,
    /// Id do lançamento: o FITID do banco ou um id estável gerado do conteúdo.
    pub external_id: String,
    /// `YYYY-MM-DD`.
    pub posted_on: NaiveDate,
}

/// Aviso de leitura: o arquivo foi aceito, mas algo merece o olho do operador.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StatementFileWarningDto {
    /// `zero_amount_skipped` | `balance_line_skipped` | `fitid_reused` |
    /// `fitid_missing` | `debit_sign_fixed` | `totals_mismatch` |
    /// `segment_ignored` | `currency_mismatch`.
    pub code: PayStatementWarningCode,
    /// Detalhe técnico.
    pub detail: String,
    /// Posição da transação no arquivo (1 = primeira).
    pub entry: Option<i32>,
}

/// Linha de extrato com saldo corrente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StatementLineDto {
    /// Valor com sinal (`+` crédito, `−` débito).
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Conta contábil opcional (vazio = sem dimensão).
    pub chart_of_account_id: String,
    /// Centro de custo opcional.
    pub cost_center_id: String,
    /// Criação (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Moeda ISO 4217.
    pub currency: String,
    /// Descrição livre do lançamento.
    pub description: String,
    /// Snowflake do lançamento.
    pub entry_id: String,
    /// Tipo (`debit`/`credit`) - redundante com o sinal de `amount`.
    pub entry_type: PayEntryType,
    /// ID da operação dona.
    pub operation_id: String,
    /// Tipo da operação dona.
    pub operation_type: PayOperationType,
    /// ID da entidade de origem, Snowflake decimal em texto; `null` = sem
    /// origem. Texto porque passa de 2^53 e o `JSON.parse` comum arredondaria.
    pub reference_id: Option<String>,
    /// Origem da operação dona.
    pub reference_kind: String,
    /// Descrição legível do documento de origem (vazio = não resolvido).
    pub reference_label: String,
    /// Saldo acumulado até esta linha (window function).
    #[serde(with = "crate::wire::exact")]
    pub running_balance: Decimal,
    /// Wallet afetada.
    pub wallet_id: String,
}

/// Lista paginada de linhas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StatementLinesListDto {
    /// Linhas.
    pub items: Vec<BankStatementLineDto>,
    /// Cursor opaco da próxima página (vazio = última página).
    pub next_page_token: String,
}

impl crate::Page for StatementLinesListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for StatementLinesListDto {
    type Item = BankStatementLineDto;
    fn into_items(self) -> Vec<BankStatementLineDto> {
        self.items
    }
}

/// Resposta do extrato (envelope cursor).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StatementResponseDto {
    /// Linhas mais recentes primeiro (ORDER BY id DESC).
    pub lines: Vec<StatementLineDto>,
    /// Cursor opaco da próxima página (vazio = última página).
    pub next_page_token: String,
}

impl crate::Page for StatementResponseDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for StatementResponseDto {
    type Item = StatementLineDto;
    fn into_items(self) -> Vec<StatementLineDto> {
        self.lines
    }
}

/// Corpo de submissão de um título a um fluxo de aprovação. Quem submete é o member autenticado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SubmitBody {
    /// Fluxo a executar (Snowflake decimal).
    pub flow_id: String,
    /// Organização dona (Snowflake decimal). Ausente = escopo tenant.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// Id do título a submeter (Snowflake decimal).
    pub target_id: String,
    /// Alvo: `payable` | `receivable` | `both` | `purchase_order`.
    pub target_kind: PayApprovalTarget,
}

impl SubmitBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        flow_id: impl Into<String>,
        target_id: impl Into<String>,
        target_kind: PayApprovalTarget,
    ) -> Self {
        Self {
            flow_id: flow_id.into(),
            target_id: target_id.into(),
            target_kind,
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

/// Corpo de `POST /v1/pay/acquiring/holder-account`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SubmitHolderAccountBody {
    /// Versão dos termos do provedor que o representante aceitou. Sem ela o cadastro é recusado (422).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub accepted_terms_version: Nullable<String>,
    /// Ticket médio em reais, decimal em texto.
    pub average_ticket: String,
    /// CNPJ, só dígitos.
    pub document: String,
    /// `YYYY-MM-DD`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub founded_on: Nullable<String>,
    /// Razão social (3 a 160 caracteres).
    pub legal_name: String,
    /// Faturamento mensal em reais, decimal em texto.
    pub monthly_revenue: String,
    /// Representante legal da empresa.
    pub representative: HolderRepresentativeBody,
    /// Nome fantasia (até 160 caracteres).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub trade_name: Nullable<String>,
}

impl SubmitHolderAccountBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        average_ticket: impl Into<String>,
        document: impl Into<String>,
        legal_name: impl Into<String>,
        monthly_revenue: impl Into<String>,
        representative: HolderRepresentativeBody,
    ) -> Self {
        Self {
            average_ticket: average_ticket.into(),
            document: document.into(),
            legal_name: legal_name.into(),
            monthly_revenue: monthly_revenue.into(),
            representative,
            accepted_terms_version: Nullable::Absent,
            founded_on: Nullable::Absent,
            trade_name: Nullable::Absent,
        }
    }

    /// Preenche `accepted_terms_version`.
    #[must_use]
    #[inline]
    pub fn accepted_terms_version(
        mut self,
        accepted_terms_version: impl Into<Nullable<String>>,
    ) -> Self {
        self.accepted_terms_version = accepted_terms_version.into();
        self
    }

    /// Preenche `founded_on`.
    #[must_use]
    #[inline]
    pub fn founded_on(mut self, founded_on: impl Into<Nullable<String>>) -> Self {
        self.founded_on = founded_on.into();
        self
    }

    /// Preenche `trade_name`.
    #[must_use]
    #[inline]
    pub fn trade_name(mut self, trade_name: impl Into<Nullable<String>>) -> Self {
        self.trade_name = trade_name.into();
        self
    }
}

/// Corpo de `POST /v1/pay/recurrence/subscriptions` - adere um pagador a um
/// plano.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SubscribeBody {
    /// Campanha de desconto que acompanha esta assinatura.
    ///
    /// Vai junto de `coupon_scope`: código sem alcance é recusado, porque o
    /// alcance ausente viraria "para sempre" por omissão - a opção mais cara e
    /// a que ninguém escolheu. A campanha **não** é validada aqui: quem decide
    /// se ela se aplica é o motor, ciclo a ciclo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub coupon_code: Nullable<String>,
    /// Quantidade de ciclos, obrigatória em `n_cycles` (>= 1).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub coupon_cycles: Nullable<i32>,
    /// Por quantos ciclos o desconto vale: `first_cycle` | `n_cycles` |
    /// `until_date` | `forever`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub coupon_scope: Nullable<PayCouponScope>,
    /// Data-limite (`YYYY-MM-DD`), obrigatória em `until_date`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub coupon_until: Nullable<String>,
    /// Carteira creditada nos ciclos pagos (Snowflake decimal).
    pub destination_wallet_id: String,
    /// Identificador do **cliente final** no seu sistema. Desce ao título de
    /// cada ciclo e, dali, à cobrança: é o que faz o assinante aparecer no seu
    /// relatório sem depender do documento do pagador.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub external_client_id: Nullable<String>,
    /// Referência da **assinatura** no seu sistema. Única por
    /// `(tenant, organização)`.
    ///
    /// Não desce aos ciclos: o segundo ciclo colidiria com o primeiro. Cada
    /// ciclo tem a referência determinística dele.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub external_ref: Nullable<String>,
    /// Pagador - pessoa do `iam` (Snowflake decimal).
    pub iam_person_id: String,
    /// Método entre os do plano: `pix` | `boleto` | `card`.
    ///
    /// Ausente só vale em plano de um método; em plano de vários é `422`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub method: Nullable<PayAcquiringMethod>,
    /// Anotação livre sua (texto ou JSON), até 511 caracteres. Copiada para o
    /// título do ciclo na emissão (snapshot).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub observation: Nullable<String>,
    /// Organização dona (vazio = escopo tenant).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// Plano a assinar (Snowflake decimal; deve estar ativo).
    pub plan_id: String,
    /// Cartão salvo a cobrar nos ciclos (Snowflake decimal).
    ///
    /// Obrigatório em plano de cartão e recusado nos demais: pix e boleto
    /// emitem instrumento novo a cada ciclo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub saved_card_id: Nullable<String>,
    /// Início da vigência (`YYYY-MM-DD`; ausente ⇒ hoje).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub started_on: Nullable<String>,
    /// Cupom de dias grátis: resgatado na adesão, uma vez, e
    /// congelado em `trial_ends_on`. Um cupom por adesão: junto com
    /// `coupon_code` é recusa.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub trial_coupon_code: Nullable<String>,
}

impl SubscribeBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        destination_wallet_id: impl Into<String>,
        iam_person_id: impl Into<String>,
        plan_id: impl Into<String>,
    ) -> Self {
        Self {
            destination_wallet_id: destination_wallet_id.into(),
            iam_person_id: iam_person_id.into(),
            plan_id: plan_id.into(),
            coupon_code: Nullable::Absent,
            coupon_cycles: Nullable::Absent,
            coupon_scope: Nullable::Absent,
            coupon_until: Nullable::Absent,
            external_client_id: Nullable::Absent,
            external_ref: Nullable::Absent,
            method: Nullable::Absent,
            observation: Nullable::Absent,
            organization_id: Nullable::Absent,
            saved_card_id: Nullable::Absent,
            started_on: Nullable::Absent,
            trial_coupon_code: Nullable::Absent,
        }
    }

    /// Preenche `coupon_code`.
    #[must_use]
    #[inline]
    pub fn coupon_code(mut self, coupon_code: impl Into<Nullable<String>>) -> Self {
        self.coupon_code = coupon_code.into();
        self
    }

    /// Preenche `coupon_cycles`.
    #[must_use]
    #[inline]
    pub fn coupon_cycles(mut self, coupon_cycles: impl Into<Nullable<i32>>) -> Self {
        self.coupon_cycles = coupon_cycles.into();
        self
    }

    /// Preenche `coupon_scope`.
    #[must_use]
    #[inline]
    pub fn coupon_scope(mut self, coupon_scope: impl Into<Nullable<PayCouponScope>>) -> Self {
        self.coupon_scope = coupon_scope.into();
        self
    }

    /// Preenche `coupon_until`.
    #[must_use]
    #[inline]
    pub fn coupon_until(mut self, coupon_until: impl Into<Nullable<String>>) -> Self {
        self.coupon_until = coupon_until.into();
        self
    }

    /// Preenche `external_client_id`.
    #[must_use]
    #[inline]
    pub fn external_client_id(mut self, external_client_id: impl Into<Nullable<String>>) -> Self {
        self.external_client_id = external_client_id.into();
        self
    }

    /// Preenche `external_ref`.
    #[must_use]
    #[inline]
    pub fn external_ref(mut self, external_ref: impl Into<Nullable<String>>) -> Self {
        self.external_ref = external_ref.into();
        self
    }

    /// Preenche `method`.
    #[must_use]
    #[inline]
    pub fn method(mut self, method: impl Into<Nullable<PayAcquiringMethod>>) -> Self {
        self.method = method.into();
        self
    }

    /// Preenche `observation`.
    #[must_use]
    #[inline]
    pub fn observation(mut self, observation: impl Into<Nullable<String>>) -> Self {
        self.observation = observation.into();
        self
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }

    /// Preenche `saved_card_id`.
    #[must_use]
    #[inline]
    pub fn saved_card_id(mut self, saved_card_id: impl Into<Nullable<String>>) -> Self {
        self.saved_card_id = saved_card_id.into();
        self
    }

    /// Preenche `started_on`.
    #[must_use]
    #[inline]
    pub fn started_on(mut self, started_on: impl Into<Nullable<String>>) -> Self {
        self.started_on = started_on.into();
        self
    }

    /// Preenche `trial_coupon_code`.
    #[must_use]
    #[inline]
    pub fn trial_coupon_code(mut self, trial_coupon_code: impl Into<Nullable<String>>) -> Self {
        self.trial_coupon_code = trial_coupon_code.into();
        self
    }
}

/// Um ciclo emitido da assinatura.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SubscriptionCycleDto {
    /// Título do ciclo (vazio enquanto não emitido).
    pub accounts_receivable_id: String,
    /// Quando a cobrança do ciclo foi adiada pela última vez (o adquirente não
    /// recebeu o pedido); `null` quando não está adiada. A varredura refaz a
    /// cobrança a cada hora por sete dias.
    pub charge_deferred_at: Option<String>,
    /// Última cobrança do ciclo (vazio = ainda sem cobrança no adquirente).
    pub charge_id: String,
    /// Situação da última cobrança do ciclo (`null` sem cobrança).
    pub charge_status: Option<PayChargeStatus>,
    /// Cupom aplicado (vazio = sem desconto).
    pub coupon_code: String,
    /// Moeda ISO 4217 do título do ciclo (`null` sem título).
    pub currency: Option<String>,
    /// O que o cupom abateu neste ciclo (`"0"` sem desconto).
    #[serde(with = "crate::wire::exact")]
    pub discount_amount: Decimal,
    /// Vencimento efetivo (`YYYY-MM-DD`).
    pub due_on: String,
    /// Instante da emissão (RFC 3339).
    pub emitted_at: String,
    /// Valor bruto antes do cupom (`null` nos ciclos sem cupom).
    #[serde(default, with = "crate::wire::exact")]
    pub original_amount: Option<Decimal>,
    /// Período nominal do ciclo (`YYYY-MM-DD`).
    pub period: String,
    /// Situação do título do ciclo; `paid` diz que o ciclo foi pago (`null`
    /// enquanto o título não existe).
    pub receivable_status: Option<PayReceivableStatus>,
    /// Snowflake da assinatura.
    pub subscription_id: String,
}

/// Página de ciclos, do mais recente ao mais antigo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SubscriptionCyclesListDto {
    /// Ciclos da página.
    pub items: Vec<SubscriptionCycleDto>,
    /// Cursor da próxima página (vazio = fim).
    pub next_page_token: String,
}

impl crate::Page for SubscriptionCyclesListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for SubscriptionCyclesListDto {
    type Item = SubscriptionCycleDto;
    fn into_items(self) -> Vec<SubscriptionCycleDto> {
        self.items
    }
}

/// Assinatura (resposta). Campos vazios = ausente; versão `0` = sem split.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SubscriptionDto {
    /// Data a partir da qual a assinatura deixa de ser cobrada (`YYYY-MM-DD`;
    /// `null` quando não há pedido). É **congelada** no pedido.
    pub cancellation_effective_on: Option<NaiveDate>,
    /// Motivo declarado pelo cliente (vazio = não informado).
    pub cancellation_reason: String,
    /// Quando o assinante pediu o cancelamento, instante RFC 3339 UTC; `null`
    /// quando não pediu.
    pub cancellation_requested_at: Option<DateTime<Utc>>,
    /// Fim da fidelidade congelado na adesão (`YYYY-MM-DD`): o
    /// primeiro ciclo que o cliente pode deixar de pagar. Um pedido de
    /// cancelamento antes dele vale nesta data. `null` = sem fidelidade.
    pub commitment_ends_on: Option<NaiveDate>,
    /// Campanha de desconto da assinatura (vazio = sem cupom).
    pub coupon_code: String,
    /// Quantidade de ciclos do alcance `n_cycles` (`0` nos demais).
    pub coupon_cycles: i32,
    /// Alcance do desconto: `first_cycle` | `n_cycles` | `until_date` |
    /// `forever` (vazio = sem cupom).
    pub coupon_scope: String,
    /// Data-limite do alcance `until_date` (`YYYY-MM-DD`; `null` nos demais).
    pub coupon_until: Option<NaiveDate>,
    /// Criação, instante RFC 3339 UTC.
    pub created_at: DateTime<Utc>,
    /// Carteira creditada nos ciclos pagos.
    pub destination_wallet_id: String,
    /// Identificador do cliente final no sistema do cliente (vazio = ausente).
    ///
    /// Desce ao título de cada ciclo e, dali, à cobrança.
    pub external_client_id: String,
    /// Referência da assinatura no sistema do cliente (vazio = ausente).
    ///
    /// Não desce aos ciclos: cada título tem a referência determinística dele.
    pub external_ref: String,
    /// Pagador (pessoa do `iam`).
    pub iam_person_id: String,
    /// Snowflake da assinatura.
    pub id: String,
    /// Método escolhido na adesão (`pix` | `boleto` | `card`):
    /// cada ciclo é emitido por ele.
    pub method: PayAcquiringMethod,
    /// Próxima emissão nominal (`YYYY-MM-DD`).
    pub next_emission_on: NaiveDate,
    /// Anotação livre do cliente (vazio = ausente). Copiada para o título do
    /// ciclo na emissão.
    pub observation: String,
    /// Organização dona (vazio = escopo tenant).
    pub organization_id: String,
    /// Plano assinado.
    pub plan_id: String,
    /// O assinante aceita lembrete de pagamento por e-mail.
    pub remind_email: bool,
    /// O assinante aceita lembrete de pagamento por WhatsApp.
    pub remind_whatsapp: bool,
    /// Cartão salvo que paga os ciclos (vazio = pix/boleto).
    pub saved_card_id: String,
    /// Perfil de split fixado na adesão (vazio = sem split).
    pub split_profile_id: String,
    /// Versão do perfil fixada na adesão (`0` = sem split).
    pub split_profile_version: i32,
    /// Início da vigência (`YYYY-MM-DD`).
    pub started_on: NaiveDate,
    /// Estado (`active` | `paused` | `canceled` | `past_due`).
    pub status: PaySubscriptionStatus,
    /// Cupom de dias grátis que estendeu o teste (vazio = nenhum).
    pub trial_coupon_code: String,
    /// Primeiro dia cobrável depois do teste, congelado na adesão
    /// (`YYYY-MM-DD`; `null` = sem teste).
    pub trial_ends_on: Option<NaiveDate>,
}

/// Página de assinaturas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SubscriptionsListDto {
    /// Assinaturas da página.
    pub items: Vec<SubscriptionDto>,
    /// Cursor da próxima página (vazio = fim).
    pub next_page_token: String,
}

impl crate::Page for SubscriptionsListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for SubscriptionsListDto {
    type Item = SubscriptionDto;
    fn into_items(self) -> Vec<SubscriptionDto> {
        self.items
    }
}

/// Lista de totais por moeda.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SystemTotalsDto {
    /// Totais por moeda no tenant atual.
    pub totals: Vec<CurrencyTotalDto>,
}

/// Uma ocorrência do calendário: a obrigação numa competência.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TaxObligationDto {
    /// Antecedência do aviso, em dias.
    pub alert_days: i32,
    /// Quando o último aviso saiu (RFC 3339).
    pub alerted_at: Option<DateTime<Utc>>,
    /// Último aviso dado: `none`, `due_soon` ou `overdue`.
    pub alerted_stage: PayObligationAlertStage,
    /// Valor informado (decimal string).
    #[serde(default, with = "crate::wire::exact")]
    pub amount: Option<Decimal>,
    /// Código da obrigação.
    pub code: String,
    /// Início da competência (`YYYY-MM-DD`).
    pub competence: NaiveDate,
    /// Competência por extenso curto: `2026-09`, `2026-T3` ou `2026`.
    pub competence_label: String,
    /// `false` = regra do catálogo ainda não conferida com o contador.
    pub confirmed: bool,
    /// Vencimento (`YYYY-MM-DD`).
    pub due_date: NaiveDate,
    /// Id da ocorrência.
    pub id: String,
    /// Nome.
    pub name: String,
    /// Observação.
    pub note: Option<String>,
    /// Organização.
    pub organization_id: String,
    /// Em aberto e com vencimento antes de hoje.
    pub overdue: bool,
    /// Valor pago (decimal string).
    #[serde(default, with = "crate::wire::exact")]
    pub paid_amount: Option<Decimal>,
    /// Dia do pagamento (`YYYY-MM-DD`).
    pub paid_on: Option<NaiveDate>,
    /// `monthly`, `quarterly` ou `annual`.
    pub periodicity: PayObligationPeriodicity,
    /// Regra que gerou a ocorrência (vazio se a regra saiu).
    pub rule_id: String,
    /// `open`, `paid` ou `dismissed`.
    pub status: PayObligationStatus,
    /// Última alteração (RFC 3339).
    pub updated_at: DateTime<Utc>,
}

/// Página do calendário, em ordem de vencimento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TaxObligationPageDto {
    /// Ocorrências da página.
    pub items: Vec<TaxObligationDto>,
    /// Cursor da próxima página (vazio = fim).
    pub next_page_token: String,
}

impl crate::Page for TaxObligationPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for TaxObligationPageDto {
    type Item = TaxObligationDto;
    fn into_items(self) -> Vec<TaxObligationDto> {
        self.items
    }
}

/// Regra de vencimento: nova (POST) ou editada (PUT). O código não muda na
/// edição; editar uma regra do catálogo a marca como conferida.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TaxObligationRuleBody {
    /// Regra ligada.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    /// Dias de antecedência do aviso (0 a 60).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alert_days: Option<i32>,
    /// Código da regra: único na organização. Não muda depois de criada.
    pub code: String,
    /// Dia do mês (1 a 31) com `day_of_month`; o n (1 a 23) com
    /// `nth_business_day`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub due_day: Nullable<i32>,
    /// `day_of_month` (dia fixo), `nth_business_day` (n-ésimo dia útil) ou
    /// `last_business_day` (último dia útil).
    pub due_kind: PayObligationDueKind,
    /// Meses depois do fim da competência (0 a 12).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due_months_after: Option<i32>,
    /// Dia que cai em fim de semana ou feriado nacional: `advance` antecipa
    /// (padrão), `postpone` adia, `keep_date` mantém. Só com `day_of_month`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub due_policy: Nullable<PayDuePolicy>,
    /// Nome que aparece no calendário.
    pub name: String,
    /// Observação.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub note: Nullable<String>,
    /// Organização (ausente = a da sessão).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// `monthly`, `quarterly` ou `annual`.
    pub periodicity: PayObligationPeriodicity,
}

impl TaxObligationRuleBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        code: impl Into<String>,
        due_kind: PayObligationDueKind,
        name: impl Into<String>,
        periodicity: PayObligationPeriodicity,
    ) -> Self {
        Self {
            code: code.into(),
            due_kind,
            name: name.into(),
            periodicity,
            active: None,
            alert_days: None,
            due_day: Nullable::Absent,
            due_months_after: None,
            due_policy: Nullable::Absent,
            note: Nullable::Absent,
            organization_id: Nullable::Absent,
        }
    }

    /// Preenche `active`.
    #[must_use]
    #[inline]
    pub fn active(mut self, active: bool) -> Self {
        self.active = Some(active);
        self
    }

    /// Preenche `alert_days`.
    #[must_use]
    #[inline]
    pub fn alert_days(mut self, alert_days: i32) -> Self {
        self.alert_days = Some(alert_days);
        self
    }

    /// Preenche `due_day`.
    #[must_use]
    #[inline]
    pub fn due_day(mut self, due_day: impl Into<Nullable<i32>>) -> Self {
        self.due_day = due_day.into();
        self
    }

    /// Preenche `due_months_after`.
    #[must_use]
    #[inline]
    pub fn due_months_after(mut self, due_months_after: i32) -> Self {
        self.due_months_after = Some(due_months_after);
        self
    }

    /// Preenche `due_policy`.
    #[must_use]
    #[inline]
    pub fn due_policy(mut self, due_policy: impl Into<Nullable<PayDuePolicy>>) -> Self {
        self.due_policy = due_policy.into();
        self
    }

    /// Preenche `note`.
    #[must_use]
    #[inline]
    pub fn note(mut self, note: impl Into<Nullable<String>>) -> Self {
        self.note = note.into();
        self
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }
}

/// Confirmação da remoção.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TaxObligationRuleDeletedDto {
    /// Regra removida.
    pub id: String,
}

/// Uma regra de vencimento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TaxObligationRuleDto {
    /// Regra ligada.
    pub active: bool,
    /// Antecedência do aviso, em dias.
    pub alert_days: i32,
    /// Código.
    pub code: String,
    /// `false` = regra do catálogo ainda não conferida com o contador.
    pub confirmed: bool,
    /// Dia do mês (`day_of_month`) ou o n (`nth_business_day`).
    pub due_day: Option<i32>,
    /// `day_of_month`, `nth_business_day` ou `last_business_day`.
    pub due_kind: PayObligationDueKind,
    /// Meses depois do fim da competência.
    pub due_months_after: i32,
    /// `advance`, `postpone` ou `keep_date` (só com `day_of_month`).
    pub due_policy: Option<PayDuePolicy>,
    /// Id da regra.
    pub id: String,
    /// Nome.
    pub name: String,
    /// Observação.
    pub note: Option<String>,
    /// `monthly`, `quarterly` ou `annual`.
    pub periodicity: PayObligationPeriodicity,
    /// Regime que trouxe a regra do catálogo (vazio nas próprias).
    pub regime: Option<PayTaxRegime>,
    /// `catalog` (sugerida pelo regime) ou `custom` (da organização).
    pub source: PayObligationRuleSource,
}

/// A regra e o que ela significa hoje para a organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TaxObligationRuleViewDto {
    /// `false` = regra do catálogo de outro regime: guardada, sem gerar.
    pub applies: bool,
    /// Próximo vencimento (`YYYY-MM-DD`), se houver nos próximos 400 dias.
    pub next_due: Option<NaiveDate>,
    /// A regra.
    pub rule: TaxObligationRuleDto,
}

/// As regras da organização e o regime que o plano fiscal diz.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TaxObligationRulesDto {
    /// Regime do plano fiscal (`null` = sem plano).
    pub regime: Option<PayTaxRegime>,
    /// Regras, do catálogo e próprias.
    pub rules: Vec<TaxObligationRuleViewDto>,
    /// Desde quando o calendário acompanha a organização (`YYYY-MM-DD`).
    pub tracked_since: NaiveDate,
}

/// Baixa ou edição de uma ocorrência.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TaxObligationUpdateBody {
    /// Valor da guia (decimal, até 2 casas). Obrigatório no corpo: `null` =
    /// sem valor informado. Ausente é 422: o serviço grava o corpo inteiro, e
    /// mandar só `status` apagava o valor.
    #[serde(default, with = "crate::wire::exact")]
    pub amount: Option<Decimal>,
    /// Observação (até 500 caracteres). Obrigatória no corpo: `null` limpa.
    pub note: Option<String>,
    /// Organização (ausente = a da sessão).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// Valor pago (decimal).
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub paid_amount: Nullable<Decimal>,
    /// Dia do pagamento ou da entrega (`YYYY-MM-DD`). Obrigatório com `paid`
    /// (422 sem ele); ignorado nas outras situações.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub paid_on: Nullable<String>,
    /// `open`, `paid` ou `dismissed`.
    pub status: PayObligationStatus,
}

impl TaxObligationUpdateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(status: PayObligationStatus) -> Self {
        Self {
            status,
            amount: None,
            note: None,
            organization_id: Nullable::Absent,
            paid_amount: Nullable::Absent,
            paid_on: Nullable::Absent,
        }
    }

    /// Preenche `amount`.
    #[must_use]
    #[inline]
    pub fn amount(mut self, amount: Decimal) -> Self {
        self.amount = Some(amount);
        self
    }

    /// Preenche `note`.
    #[must_use]
    #[inline]
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }

    /// Preenche `paid_amount`.
    #[must_use]
    #[inline]
    pub fn paid_amount(mut self, paid_amount: impl Into<Nullable<Decimal>>) -> Self {
        self.paid_amount = paid_amount.into();
        self
    }

    /// Preenche `paid_on`.
    #[must_use]
    #[inline]
    pub fn paid_on(mut self, paid_on: impl Into<Nullable<String>>) -> Self {
        self.paid_on = paid_on.into();
        self
    }
}

/// Alíquota fiscal.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TaxRateDto {
    /// Criação (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Início da vigência (`YYYY-MM-DD`).
    pub effective_from: NaiveDate,
    /// Fim da vigência (`YYYY-MM-DD`; vazio = aberta).
    pub effective_to: String,
    /// Snowflake.
    pub id: String,
    /// Modalidade: `mei` | `ei` | `eireli` | `slu` | `ltda` | `sa` | `other`.
    pub modality: PayTaxModality,
    /// Observação (vazio = sem).
    pub note: String,
    /// Organização dona (vazio = escopo tenant).
    pub organization_id: String,
    /// Alíquota em % (decimal string).
    #[serde(with = "crate::wire::exact")]
    pub rate: Decimal,
    /// Imposto: `iss` | `icms` | `ipi` | `pis` | `cofins` | `irpj` | `csll` | `inss` | `simples` | `other`.
    pub tax_kind: PayTaxKind,
    /// Última atualização (`null` = nunca).
    pub updated_at: Option<DateTime<Utc>>,
}

/// Lista de alíquotas (envelope de paginação ).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TaxRatesListDto {
    /// Alíquotas da página.
    pub items: Vec<TaxRateDto>,
    /// Cursor opaco da próxima página (vazio = última página).
    pub next_page_token: String,
}

impl crate::Page for TaxRatesListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for TaxRatesListDto {
    type Item = TaxRateDto;
    fn into_items(self) -> Vec<TaxRateDto> {
        self.items
    }
}

/// Comentário em título financeiro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TitleCommentDto {
    /// Conteúdo textual.
    pub content: String,
    /// Criação (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Snowflake decimal do comentário.
    pub id: String,
    /// Snowflake decimal do título.
    pub reference_id: String,
    /// `"accounts_payable"` | `"accounts_receivable"`.
    pub reference_kind: PayCommentReferenceKind,
    /// Última edição (RFC 3339); `null` = nunca editado.
    pub updated_at: Option<DateTime<Utc>>,
    /// Snowflake decimal do autor.
    pub user_id: String,
}

/// Saldo em aberto de uma moeda: soma de `amount - paid_amount` dos títulos
/// `open`, `partial` e `overdue`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TitleOpenTotalDto {
    /// Quantidade de títulos em aberto.
    #[serde(with = "crate::wire::exact")]
    pub count: i64,
    /// Moeda ISO 4217.
    pub currency: String,
    /// Valor em aberto como string decimal (nunca float).
    pub open_amount: String,
}

/// Quantidade de títulos num status (status derivado, como na listagem:
/// `overdue` inclui o título aberto já vencido).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TitleStatusCountDto {
    /// Quantidade.
    #[serde(with = "crate::wire::exact")]
    pub count: i64,
    /// Status.
    pub status: PayTitleSummaryStatus,
}

/// Resumo de uma lista de títulos, contado no servidor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TitleSummaryDto {
    /// Contagem por status.
    pub counts: Vec<TitleStatusCountDto>,
    /// Saldo em aberto por moeda.
    pub open: Vec<TitleOpenTotalDto>,
}

/// Corpo de **edição** de Fluxo de Aprovação.
///
/// Todo campo é opcional: ausente = não mexe. Recriar era a única saída para
/// corrigir um fluxo, e o id novo não é o que as instâncias já submetidas
/// referenciam - a governança daquelas ficava órfã.
///
/// **`steps` tem regra própria**: trocar as etapas de um fluxo com aprovação em
/// andamento reescreveria o roteiro embaixo de quem já está no meio dele. O
/// serviço recusa (409) dizendo quantas instâncias estão pendentes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct UpdateApprovalFlowBody {
    /// Ativo/inativo; ausente = mantém.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub is_active: Nullable<bool>,
    /// Novo piso; ausente = mantém, string vazia remove o piso (passa a sempre exigir).
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub min_amount: Nullable<Decimal>,
    /// Novo nome; ausente = mantém.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub name: Nullable<String>,
    /// Novo id de BU/CC; ausente = mantém.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub scope_id: Nullable<String>,
    /// Novo escopo (`business_unit` | `cost_center`); ausente = mantém.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub scope_kind: Nullable<PayApprovalScopeKind>,
    /// Novas etapas; ausente = mantém as atuais.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub steps: Nullable<Vec<ApprovalFlowStepBody>>,
    /// Novo alvo (`payable` | `receivable` | `both` | `purchase_order`); ausente = mantém.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub target_kind: Nullable<PayApprovalTarget>,
}

impl UpdateApprovalFlowBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            is_active: Nullable::Absent,
            min_amount: Nullable::Absent,
            name: Nullable::Absent,
            scope_id: Nullable::Absent,
            scope_kind: Nullable::Absent,
            steps: Nullable::Absent,
            target_kind: Nullable::Absent,
        }
    }

    /// Preenche `is_active`.
    #[must_use]
    #[inline]
    pub fn is_active(mut self, is_active: impl Into<Nullable<bool>>) -> Self {
        self.is_active = is_active.into();
        self
    }

    /// Preenche `min_amount`.
    #[must_use]
    #[inline]
    pub fn min_amount(mut self, min_amount: impl Into<Nullable<Decimal>>) -> Self {
        self.min_amount = min_amount.into();
        self
    }

    /// Preenche `name`.
    #[must_use]
    #[inline]
    pub fn name(mut self, name: impl Into<Nullable<String>>) -> Self {
        self.name = name.into();
        self
    }

    /// Preenche `scope_id`.
    #[must_use]
    #[inline]
    pub fn scope_id(mut self, scope_id: impl Into<Nullable<String>>) -> Self {
        self.scope_id = scope_id.into();
        self
    }

    /// Preenche `scope_kind`.
    #[must_use]
    #[inline]
    pub fn scope_kind(mut self, scope_kind: impl Into<Nullable<PayApprovalScopeKind>>) -> Self {
        self.scope_kind = scope_kind.into();
        self
    }

    /// Preenche `steps`.
    #[must_use]
    #[inline]
    pub fn steps(mut self, steps: impl Into<Nullable<Vec<ApprovalFlowStepBody>>>) -> Self {
        self.steps = steps.into();
        self
    }

    /// Preenche `target_kind`.
    #[must_use]
    #[inline]
    pub fn target_kind(mut self, target_kind: impl Into<Nullable<PayApprovalTarget>>) -> Self {
        self.target_kind = target_kind.into();
        self
    }
}

/// Corpo de atualização de Conta bancária (PATCH semantics).
///
/// Todos os campos opcionais; ausência = preserva o valor atual. O escopo
/// (`organization_id`) não é editável: mover a conta de organização mudaria
/// retroativamente a quem pertence o extrato já importado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct UpdateBankAccountBody {
    /// Novo dígito da conta.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub account_digit: Nullable<String>,
    /// Novo número da conta.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub account_number: Nullable<String>,
    /// Nova natureza: `checking` | `savings` | `payment`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub account_type: Nullable<PayBankAccountType>,
    /// Novo apelido.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub alias: Nullable<String>,
    /// Novo código do banco.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub bank_code: Nullable<String>,
    /// Novo nome do banco.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub bank_name: Nullable<String>,
    /// Nova agência.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub branch: Nullable<String>,
    /// Novo dígito da agência.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub branch_digit: Nullable<String>,
}

impl UpdateBankAccountBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            account_digit: Nullable::Absent,
            account_number: Nullable::Absent,
            account_type: Nullable::Absent,
            alias: Nullable::Absent,
            bank_code: Nullable::Absent,
            bank_name: Nullable::Absent,
            branch: Nullable::Absent,
            branch_digit: Nullable::Absent,
        }
    }

    /// Preenche `account_digit`.
    #[must_use]
    #[inline]
    pub fn account_digit(mut self, account_digit: impl Into<Nullable<String>>) -> Self {
        self.account_digit = account_digit.into();
        self
    }

    /// Preenche `account_number`.
    #[must_use]
    #[inline]
    pub fn account_number(mut self, account_number: impl Into<Nullable<String>>) -> Self {
        self.account_number = account_number.into();
        self
    }

    /// Preenche `account_type`.
    #[must_use]
    #[inline]
    pub fn account_type(mut self, account_type: impl Into<Nullable<PayBankAccountType>>) -> Self {
        self.account_type = account_type.into();
        self
    }

    /// Preenche `alias`.
    #[must_use]
    #[inline]
    pub fn alias(mut self, alias: impl Into<Nullable<String>>) -> Self {
        self.alias = alias.into();
        self
    }

    /// Preenche `bank_code`.
    #[must_use]
    #[inline]
    pub fn bank_code(mut self, bank_code: impl Into<Nullable<String>>) -> Self {
        self.bank_code = bank_code.into();
        self
    }

    /// Preenche `bank_name`.
    #[must_use]
    #[inline]
    pub fn bank_name(mut self, bank_name: impl Into<Nullable<String>>) -> Self {
        self.bank_name = bank_name.into();
        self
    }

    /// Preenche `branch`.
    #[must_use]
    #[inline]
    pub fn branch(mut self, branch: impl Into<Nullable<String>>) -> Self {
        self.branch = branch.into();
        self
    }

    /// Preenche `branch_digit`.
    #[must_use]
    #[inline]
    pub fn branch_digit(mut self, branch_digit: impl Into<Nullable<String>>) -> Self {
        self.branch_digit = branch_digit.into();
        self
    }
}

/// Corpo de atualização de Unidade de Negócio (PATCH semantics).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct UpdateBusinessUnitBody {
    /// Novo nome de exibição.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub name: Nullable<String>,
    /// Novo membro responsável (Snowflake decimal).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub responsible_member_id: Nullable<String>,
}

impl UpdateBusinessUnitBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            name: Nullable::Absent,
            responsible_member_id: Nullable::Absent,
        }
    }

    /// Preenche `name`.
    #[must_use]
    #[inline]
    pub fn name(mut self, name: impl Into<Nullable<String>>) -> Self {
        self.name = name.into();
        self
    }

    /// Preenche `responsible_member_id`.
    #[must_use]
    #[inline]
    pub fn responsible_member_id(
        mut self,
        responsible_member_id: impl Into<Nullable<String>>,
    ) -> Self {
        self.responsible_member_id = responsible_member_id.into();
        self
    }
}

/// Corpo de atualização de Categoria (PATCH semantics).
///
/// Todos os campos opcionais; ausência = preserva o valor atual.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct UpdateCategoryBody {
    /// Novo alvo: `payable` | `receivable` | `both`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub applies_to: Nullable<PayCategoryTarget>,
    /// Nova conta contábil mapeada (Snowflake decimal).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub chart_of_account_id: Nullable<String>,
    /// Novo título.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub name: Nullable<String>,
}

impl UpdateCategoryBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            applies_to: Nullable::Absent,
            chart_of_account_id: Nullable::Absent,
            name: Nullable::Absent,
        }
    }

    /// Preenche `applies_to`.
    #[must_use]
    #[inline]
    pub fn applies_to(mut self, applies_to: impl Into<Nullable<PayCategoryTarget>>) -> Self {
        self.applies_to = applies_to.into();
        self
    }

    /// Preenche `chart_of_account_id`.
    #[must_use]
    #[inline]
    pub fn chart_of_account_id(mut self, chart_of_account_id: impl Into<Nullable<String>>) -> Self {
        self.chart_of_account_id = chart_of_account_id.into();
        self
    }

    /// Preenche `name`.
    #[must_use]
    #[inline]
    pub fn name(mut self, name: impl Into<Nullable<String>>) -> Self {
        self.name = name.into();
        self
    }
}

/// Corpo de alteração parcial de Condição de cobrança.
///
/// Campo **ausente** preserva o valor gravado; string **vazia** nos pares
/// taxa/tipo remove a cobrança. Colapsar os dois apagaria os juros de quem só
/// quis renomear a condição.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct UpdateChargeTermsTemplateBody {
    /// Nova taxa de multa; `""` remove a multa.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub fine_rate: Nullable<Decimal>,
    /// Nova interpretação da multa.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub fine_type: Nullable<PayFineType>,
    /// Nova carência.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub grace_days: Nullable<i32>,
    /// Novo texto de instruções; `""` limpa.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub instructions: Nullable<String>,
    /// Nova taxa de juros; `""` remove os juros.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub interest_rate: Nullable<Decimal>,
    /// Nova interpretação da taxa de juros.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub interest_type: Nullable<PayInterestType>,
    /// Ativa/desativa. Desativar **não** afeta cobrança já emitida.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub is_active: Nullable<bool>,
    /// Passa a ser (ou deixa de ser) o padrão do escopo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub is_default: Nullable<bool>,
    /// Novo nome.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub name: Nullable<String>,
}

impl UpdateChargeTermsTemplateBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            fine_rate: Nullable::Absent,
            fine_type: Nullable::Absent,
            grace_days: Nullable::Absent,
            instructions: Nullable::Absent,
            interest_rate: Nullable::Absent,
            interest_type: Nullable::Absent,
            is_active: Nullable::Absent,
            is_default: Nullable::Absent,
            name: Nullable::Absent,
        }
    }

    /// Preenche `fine_rate`.
    #[must_use]
    #[inline]
    pub fn fine_rate(mut self, fine_rate: impl Into<Nullable<Decimal>>) -> Self {
        self.fine_rate = fine_rate.into();
        self
    }

    /// Preenche `fine_type`.
    #[must_use]
    #[inline]
    pub fn fine_type(mut self, fine_type: impl Into<Nullable<PayFineType>>) -> Self {
        self.fine_type = fine_type.into();
        self
    }

    /// Preenche `grace_days`.
    #[must_use]
    #[inline]
    pub fn grace_days(mut self, grace_days: impl Into<Nullable<i32>>) -> Self {
        self.grace_days = grace_days.into();
        self
    }

    /// Preenche `instructions`.
    #[must_use]
    #[inline]
    pub fn instructions(mut self, instructions: impl Into<Nullable<String>>) -> Self {
        self.instructions = instructions.into();
        self
    }

    /// Preenche `interest_rate`.
    #[must_use]
    #[inline]
    pub fn interest_rate(mut self, interest_rate: impl Into<Nullable<Decimal>>) -> Self {
        self.interest_rate = interest_rate.into();
        self
    }

    /// Preenche `interest_type`.
    #[must_use]
    #[inline]
    pub fn interest_type(mut self, interest_type: impl Into<Nullable<PayInterestType>>) -> Self {
        self.interest_type = interest_type.into();
        self
    }

    /// Preenche `is_active`.
    #[must_use]
    #[inline]
    pub fn is_active(mut self, is_active: impl Into<Nullable<bool>>) -> Self {
        self.is_active = is_active.into();
        self
    }

    /// Preenche `is_default`.
    #[must_use]
    #[inline]
    pub fn is_default(mut self, is_default: impl Into<Nullable<bool>>) -> Self {
        self.is_default = is_default.into();
        self
    }

    /// Preenche `name`.
    #[must_use]
    #[inline]
    pub fn name(mut self, name: impl Into<Nullable<String>>) -> Self {
        self.name = name.into();
        self
    }
}

/// Corpo de atualização do Plano de Contas (PATCH semantics).
///
/// Apenas `name` é mutável após criação - `code`, `nature` e `parent_id`
/// são imutáveis para preservar a integridade da árvore contábil.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct UpdateChartAccountBody {
    /// Novo nome de exibição da conta contábil.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub name: Nullable<String>,
}

impl UpdateChartAccountBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            name: Nullable::Absent,
        }
    }

    /// Preenche `name`.
    #[must_use]
    #[inline]
    pub fn name(mut self, name: impl Into<Nullable<String>>) -> Self {
        self.name = name.into();
        self
    }
}

/// Corpo de edição de comentário.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UpdateCommentBody {
    /// Novo conteúdo do comentário (1..=4096 caracteres).
    pub content: String,
}

impl UpdateCommentBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
        }
    }
}

/// Corpo de atualização de Centro de Custo (PATCH semantics).
///
/// `name` e `external_code` são mutáveis após criação - `code` e `parent_id`
/// são imutáveis para preservar a integridade da hierarquia.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct UpdateCostCenterBody {
    /// Setor. Ausente = mantém; **string vazia = desvincula**; id =
    /// vincula. Os três estados são distintos de propósito: sem o vazio não há
    /// como desfazer um vínculo posto por engano, e vínculo errado desvia a
    /// alçada de aprovação para o fluxo do setor errado sem avisar ninguém.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub business_unit_id: Nullable<String>,
    /// Novo ID personalizado. Ausente = mantém; presente = atualiza.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub external_code: Nullable<String>,
    /// Novo nome de exibição.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub name: Nullable<String>,
}

impl UpdateCostCenterBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            business_unit_id: Nullable::Absent,
            external_code: Nullable::Absent,
            name: Nullable::Absent,
        }
    }

    /// Preenche `business_unit_id`.
    #[must_use]
    #[inline]
    pub fn business_unit_id(mut self, business_unit_id: impl Into<Nullable<String>>) -> Self {
        self.business_unit_id = business_unit_id.into();
        self
    }

    /// Preenche `external_code`.
    #[must_use]
    #[inline]
    pub fn external_code(mut self, external_code: impl Into<Nullable<String>>) -> Self {
        self.external_code = external_code.into();
        self
    }

    /// Preenche `name`.
    #[must_use]
    #[inline]
    pub fn name(mut self, name: impl Into<Nullable<String>>) -> Self {
        self.name = name.into();
        self
    }
}

/// Corpo de atualização parcial de conta gráfica (PATCH semantics).
///
/// Apenas os campos fornecidos são alterados; campos ausentes permanecem
/// inalterados. `account_role` e `iam_person_id` são imutáveis após criação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct UpdateFinancialAccountBody {
    /// Novo valor de `is_default`. A API reatribui a flag de padrão
    /// garantindo unicidade.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub is_default: Nullable<bool>,
    /// Novo valor de `is_internal` - alterna se a conta é interna da organização.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub is_internal: Nullable<bool>,
    /// Novo nome de exibição.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub name: Nullable<String>,
}

impl UpdateFinancialAccountBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            is_default: Nullable::Absent,
            is_internal: Nullable::Absent,
            name: Nullable::Absent,
        }
    }

    /// Preenche `is_default`.
    #[must_use]
    #[inline]
    pub fn is_default(mut self, is_default: impl Into<Nullable<bool>>) -> Self {
        self.is_default = is_default.into();
        self
    }

    /// Preenche `is_internal`.
    #[must_use]
    #[inline]
    pub fn is_internal(mut self, is_internal: impl Into<Nullable<bool>>) -> Self {
        self.is_internal = is_internal.into();
        self
    }

    /// Preenche `name`.
    #[must_use]
    #[inline]
    pub fn name(mut self, name: impl Into<Nullable<String>>) -> Self {
        self.name = name.into();
        self
    }
}

/// Corpo de atualização parcial de Conta a Pagar (PATCH semantics).
///
/// Apenas campos mutáveis enquanto o título está em status `open` ou `partial`.
/// `amount`, `currency` e `iam_person_id` são imutáveis após criação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct UpdatePayableBody {
    /// Nova categoria de lançamento (Snowflake decimal). Reclassifica o título:
    /// a conta contábil é derivada dela e sobrepõe `chart_of_account_id`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub category_id: Nullable<String>,
    /// Nova conta contábil de despesa (Snowflake decimal).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub chart_of_account_id: Nullable<String>,
    /// Novo mês de competência no formato `YYYY-MM`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub competence_date: Nullable<String>,
    /// Novo centro de custo (Snowflake decimal).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cost_center_id: Nullable<String>,
    /// Nova descrição.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
    /// Novo número de documento.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub document_number: Nullable<String>,
    /// Nova data de vencimento no formato `YYYY-MM-DD`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub due_date: Nullable<NaiveDate>,
    /// Nova data de emissão (`YYYY-MM-DD`). O vencimento efetivo (o novo ou o
    /// gravado) não pode ficar antes dela: `400`, como na criação.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub issue_date: Nullable<NaiveDate>,
    /// Novas instruções de pagamento.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub payment_instructions: Nullable<String>,
    /// Nova data de lançamento contábil (`YYYY-MM-DD`). Com o mês desta data
    /// fechado é `412`, salvo para quem tem
    /// `pay.fiscal_period.maintain_closed` dentro da janela, como na criação.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub posting_date: Nullable<NaiveDate>,
    /// Nova prioridade: `"normal"` | `"high"` | `"critical"`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub priority: Nullable<PayPayablePriority>,
}

impl UpdatePayableBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            category_id: Nullable::Absent,
            chart_of_account_id: Nullable::Absent,
            competence_date: Nullable::Absent,
            cost_center_id: Nullable::Absent,
            description: Nullable::Absent,
            document_number: Nullable::Absent,
            due_date: Nullable::Absent,
            issue_date: Nullable::Absent,
            payment_instructions: Nullable::Absent,
            posting_date: Nullable::Absent,
            priority: Nullable::Absent,
        }
    }

    /// Preenche `category_id`.
    #[must_use]
    #[inline]
    pub fn category_id(mut self, category_id: impl Into<Nullable<String>>) -> Self {
        self.category_id = category_id.into();
        self
    }

    /// Preenche `chart_of_account_id`.
    #[must_use]
    #[inline]
    pub fn chart_of_account_id(mut self, chart_of_account_id: impl Into<Nullable<String>>) -> Self {
        self.chart_of_account_id = chart_of_account_id.into();
        self
    }

    /// Preenche `competence_date`.
    #[must_use]
    #[inline]
    pub fn competence_date(mut self, competence_date: impl Into<Nullable<String>>) -> Self {
        self.competence_date = competence_date.into();
        self
    }

    /// Preenche `cost_center_id`.
    #[must_use]
    #[inline]
    pub fn cost_center_id(mut self, cost_center_id: impl Into<Nullable<String>>) -> Self {
        self.cost_center_id = cost_center_id.into();
        self
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<Nullable<String>>) -> Self {
        self.description = description.into();
        self
    }

    /// Preenche `document_number`.
    #[must_use]
    #[inline]
    pub fn document_number(mut self, document_number: impl Into<Nullable<String>>) -> Self {
        self.document_number = document_number.into();
        self
    }

    /// Preenche `due_date`.
    #[must_use]
    #[inline]
    pub fn due_date(mut self, due_date: impl Into<Nullable<NaiveDate>>) -> Self {
        self.due_date = due_date.into();
        self
    }

    /// Preenche `issue_date`.
    #[must_use]
    #[inline]
    pub fn issue_date(mut self, issue_date: impl Into<Nullable<NaiveDate>>) -> Self {
        self.issue_date = issue_date.into();
        self
    }

    /// Preenche `payment_instructions`.
    #[must_use]
    #[inline]
    pub fn payment_instructions(
        mut self,
        payment_instructions: impl Into<Nullable<String>>,
    ) -> Self {
        self.payment_instructions = payment_instructions.into();
        self
    }

    /// Preenche `posting_date`.
    #[must_use]
    #[inline]
    pub fn posting_date(mut self, posting_date: impl Into<Nullable<NaiveDate>>) -> Self {
        self.posting_date = posting_date.into();
        self
    }

    /// Preenche `priority`.
    #[must_use]
    #[inline]
    pub fn priority(mut self, priority: impl Into<Nullable<PayPayablePriority>>) -> Self {
        self.priority = priority.into();
        self
    }
}

/// Corpo de **edição** de Condição de pagamento.
///
/// Todo campo é opcional: ausente = não mexe. `installments` ausente mantém as
/// parcelas atuais - não existe "apagar as parcelas", porque condição sem
/// parcela não existe no domínio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct UpdatePaymentConditionBody {
    /// Ativa/inativa; ausente = mantém.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub active: Nullable<bool>,
    /// Novas parcelas; ausente = mantém. Quando enviadas, a soma deve ser 100.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub installments: Nullable<Vec<PaymentConditionInstallmentBody>>,
    /// Novo nome; ausente = mantém.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub name: Nullable<String>,
    /// Nova observação; ausente = mantém. String vazia limpa a observação.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub note: Nullable<String>,
}

impl UpdatePaymentConditionBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            active: Nullable::Absent,
            installments: Nullable::Absent,
            name: Nullable::Absent,
            note: Nullable::Absent,
        }
    }

    /// Preenche `active`.
    #[must_use]
    #[inline]
    pub fn active(mut self, active: impl Into<Nullable<bool>>) -> Self {
        self.active = active.into();
        self
    }

    /// Preenche `installments`.
    #[must_use]
    #[inline]
    pub fn installments(
        mut self,
        installments: impl Into<Nullable<Vec<PaymentConditionInstallmentBody>>>,
    ) -> Self {
        self.installments = installments.into();
        self
    }

    /// Preenche `name`.
    #[must_use]
    #[inline]
    pub fn name(mut self, name: impl Into<Nullable<String>>) -> Self {
        self.name = name.into();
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

/// Corpo de atualização parcial de Conta a Receber (PATCH semantics).
///
/// Apenas campos mutáveis enquanto o título está em status `open` ou `partial`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct UpdateReceivableBody {
    /// Liga ou desliga a régua do título. Ausente = mantém. Só em
    /// título BRL; desligar exige desligar os lembretes junto (`400` senão).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub auto_collect: Nullable<bool>,
    /// Nova categoria de lançamento (Snowflake decimal). Reclassifica o título:
    /// a conta contábil de receita é derivada dela e sobrepõe
    /// `chart_of_account_id`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub category_id: Nullable<String>,
    /// Nova conta contábil de receita (Snowflake decimal).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub chart_of_account_id: Nullable<String>,
    /// Novo fechamento do título, de 1 a 28 dias antes do
    /// vencimento. Ausente = mantém.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub closing_days_before: Nullable<i32>,
    /// Novo mês de competência no formato `YYYY-MM`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub competence_date: Nullable<String>,
    /// Novo centro de custo (Snowflake decimal).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cost_center_id: Nullable<String>,
    /// Nova descrição.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
    /// Novo número de documento.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub document_number: Nullable<String>,
    /// Nova data de vencimento no formato `YYYY-MM-DD`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub due_date: Nullable<NaiveDate>,
    /// Novo tipo de multa: `"percent_once"` | `"fixed_once"`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub fine_type: Nullable<PayFineType>,
    /// Novo tipo de juros: `"percent_daily"` | `"percent_monthly"` | `"fixed_daily"`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub interest_type: Nullable<PayInterestType>,
    /// Novas instruções de cobrança livres.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub payment_instructions: Nullable<String>,
    /// Avisos da régua por e-mail. Ausente = mantém. Exige `auto_collect`
    /// ligado no resultado.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub remind_email: Nullable<bool>,
    /// Avisos da régua por WhatsApp. Ausente = mantém. Exige `auto_collect`
    /// ligado no resultado.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub remind_whatsapp: Nullable<bool>,
}

impl UpdateReceivableBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            auto_collect: Nullable::Absent,
            category_id: Nullable::Absent,
            chart_of_account_id: Nullable::Absent,
            closing_days_before: Nullable::Absent,
            competence_date: Nullable::Absent,
            cost_center_id: Nullable::Absent,
            description: Nullable::Absent,
            document_number: Nullable::Absent,
            due_date: Nullable::Absent,
            fine_type: Nullable::Absent,
            interest_type: Nullable::Absent,
            payment_instructions: Nullable::Absent,
            remind_email: Nullable::Absent,
            remind_whatsapp: Nullable::Absent,
        }
    }

    /// Preenche `auto_collect`.
    #[must_use]
    #[inline]
    pub fn auto_collect(mut self, auto_collect: impl Into<Nullable<bool>>) -> Self {
        self.auto_collect = auto_collect.into();
        self
    }

    /// Preenche `category_id`.
    #[must_use]
    #[inline]
    pub fn category_id(mut self, category_id: impl Into<Nullable<String>>) -> Self {
        self.category_id = category_id.into();
        self
    }

    /// Preenche `chart_of_account_id`.
    #[must_use]
    #[inline]
    pub fn chart_of_account_id(mut self, chart_of_account_id: impl Into<Nullable<String>>) -> Self {
        self.chart_of_account_id = chart_of_account_id.into();
        self
    }

    /// Preenche `closing_days_before`.
    #[must_use]
    #[inline]
    pub fn closing_days_before(mut self, closing_days_before: impl Into<Nullable<i32>>) -> Self {
        self.closing_days_before = closing_days_before.into();
        self
    }

    /// Preenche `competence_date`.
    #[must_use]
    #[inline]
    pub fn competence_date(mut self, competence_date: impl Into<Nullable<String>>) -> Self {
        self.competence_date = competence_date.into();
        self
    }

    /// Preenche `cost_center_id`.
    #[must_use]
    #[inline]
    pub fn cost_center_id(mut self, cost_center_id: impl Into<Nullable<String>>) -> Self {
        self.cost_center_id = cost_center_id.into();
        self
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<Nullable<String>>) -> Self {
        self.description = description.into();
        self
    }

    /// Preenche `document_number`.
    #[must_use]
    #[inline]
    pub fn document_number(mut self, document_number: impl Into<Nullable<String>>) -> Self {
        self.document_number = document_number.into();
        self
    }

    /// Preenche `due_date`.
    #[must_use]
    #[inline]
    pub fn due_date(mut self, due_date: impl Into<Nullable<NaiveDate>>) -> Self {
        self.due_date = due_date.into();
        self
    }

    /// Preenche `fine_type`.
    #[must_use]
    #[inline]
    pub fn fine_type(mut self, fine_type: impl Into<Nullable<PayFineType>>) -> Self {
        self.fine_type = fine_type.into();
        self
    }

    /// Preenche `interest_type`.
    #[must_use]
    #[inline]
    pub fn interest_type(mut self, interest_type: impl Into<Nullable<PayInterestType>>) -> Self {
        self.interest_type = interest_type.into();
        self
    }

    /// Preenche `payment_instructions`.
    #[must_use]
    #[inline]
    pub fn payment_instructions(
        mut self,
        payment_instructions: impl Into<Nullable<String>>,
    ) -> Self {
        self.payment_instructions = payment_instructions.into();
        self
    }

    /// Preenche `remind_email`.
    #[must_use]
    #[inline]
    pub fn remind_email(mut self, remind_email: impl Into<Nullable<bool>>) -> Self {
        self.remind_email = remind_email.into();
        self
    }

    /// Preenche `remind_whatsapp`.
    #[must_use]
    #[inline]
    pub fn remind_whatsapp(mut self, remind_whatsapp: impl Into<Nullable<bool>>) -> Self {
        self.remind_whatsapp = remind_whatsapp.into();
        self
    }
}

/// Corpo da atualização em lote das parcelas de uma série de recebíveis.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UpdateReceivableSeriesBody {
    /// Novo valor por parcela como string decimal. Omitir = não altera.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub amount: Nullable<Decimal>,
    /// Nova descrição. Omitir = não altera.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
    /// Escopo: `"from_current"` (parcela âncora + futuras) | `"all_open"` (todas).
    pub scope: PaySeriesUpdateScope,
}

impl UpdateReceivableSeriesBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(scope: PaySeriesUpdateScope) -> Self {
        Self {
            scope,
            amount: Nullable::Absent,
            description: Nullable::Absent,
        }
    }

    /// Preenche `amount`.
    #[must_use]
    #[inline]
    pub fn amount(mut self, amount: impl Into<Nullable<Decimal>>) -> Self {
        self.amount = amount.into();
        self
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<Nullable<String>>) -> Self {
        self.description = description.into();
        self
    }
}

/// Corpo do bulk update em série de parcelas.
///
/// Ao menos um campo (`amount` ou `description`) deve ser informado; ambos
/// opcionais para permitir atualizações parciais (só valor, só descrição, ou ambos).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UpdateSeriesBody {
    /// Novo valor por parcela como string decimal. Omitir = não altera.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub amount: Nullable<Decimal>,
    /// Nova descrição. Omitir = não altera.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
    /// Escopo: `"from_current"` (parcela âncora + futuras) | `"all_open"` (todas).
    pub scope: PaySeriesUpdateScope,
}

impl UpdateSeriesBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(scope: PaySeriesUpdateScope) -> Self {
        Self {
            scope,
            amount: Nullable::Absent,
            description: Nullable::Absent,
        }
    }

    /// Preenche `amount`.
    #[must_use]
    #[inline]
    pub fn amount(mut self, amount: impl Into<Nullable<Decimal>>) -> Self {
        self.amount = amount.into();
        self
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<Nullable<String>>) -> Self {
        self.description = description.into();
        self
    }
}

/// Corpo de atualização de Alíquota (PATCH).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct UpdateTaxRateBody {
    /// Novo fim de vigência (`YYYY-MM-DD`); `""` reabre a vigência.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub effective_to: Nullable<String>,
    /// Nova observação.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub note: Nullable<String>,
    /// Nova alíquota em %.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub rate: Nullable<Decimal>,
}

impl UpdateTaxRateBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            effective_to: Nullable::Absent,
            note: Nullable::Absent,
            rate: Nullable::Absent,
        }
    }

    /// Preenche `effective_to`.
    #[must_use]
    #[inline]
    pub fn effective_to(mut self, effective_to: impl Into<Nullable<String>>) -> Self {
        self.effective_to = effective_to.into();
        self
    }

    /// Preenche `note`.
    #[must_use]
    #[inline]
    pub fn note(mut self, note: impl Into<Nullable<String>>) -> Self {
        self.note = note.into();
        self
    }

    /// Preenche `rate`.
    #[must_use]
    #[inline]
    pub fn rate(mut self, rate: impl Into<Nullable<Decimal>>) -> Self {
        self.rate = rate.into();
        self
    }
}

/// Corpo de `POST /v1/pay/acquiring/holder-account/documents`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UploadHolderDocumentBody {
    /// PDF em base64, até 2 MB decodificado.
    pub content_base64: String,
    /// Nome do arquivo enviado.
    pub filename: String,
    /// Tipo do documento: `articles_of_incorporation`, `income_statement`,
    /// `power_of_attorney`, `proof_of_address` ou `other` (empresa);
    /// `identity_front`, `identity_back` ou `selfie` (representante).
    pub kind: String,
    /// `company` ou `representative`.
    pub owner: String,
}

impl UploadHolderDocumentBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        content_base64: impl Into<String>,
        filename: impl Into<String>,
        kind: impl Into<String>,
        owner: impl Into<String>,
    ) -> Self {
        Self {
            content_base64: content_base64.into(),
            filename: filename.into(),
            kind: kind.into(),
            owner: owner.into(),
        }
    }
}

/// Saldo derivado de uma wallet.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WalletBalanceDto {
    /// Saldo (decimal; `SUM` dos lançamentos).
    #[serde(with = "crate::wire::exact")]
    pub balance: Decimal,
    /// Moeda.
    pub currency: String,
    /// Wallet.
    pub wallet_id: String,
}

/// Linha de saldo de uma wallet (componente do snapshot de posição).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WalletBalanceLineDto {
    /// Saldo derivado (Decimal canônico).
    #[serde(with = "crate::wire::exact")]
    pub balance: Decimal,
    /// Moeda ISO 4217.
    pub currency: String,
    /// Snowflake da wallet.
    pub wallet_id: String,
}

/// Wallet (carteira por moeda × adquirente).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WalletDto {
    /// Criação (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Limite de saldo negativo (decimal).
    #[serde(with = "crate::wire::exact")]
    pub credit_limit: Decimal,
    /// Moeda ISO 4217.
    pub currency: String,
    /// Conta gráfica dona.
    pub financial_account_id: String,
    /// Snowflake.
    pub id: String,
    /// Adquirente.
    pub provider_id: String,
    /// Estado (`active`, `frozen`, `closed`).
    pub status: PayWalletStatus,
    /// Versão (optimistic lock).
    pub version: i32,
}

/// Opção de wallet pré-rotulada para seletores da UI (ex.: destino de baixa).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WalletOptionDto {
    /// Moeda ISO 4217 da wallet.
    pub currency: String,
    /// Snowflake da wallet.
    pub id: String,
    /// Rótulo pronto para exibição.
    ///
    /// Nas rotas **administrativas** (`/wallets/internal`, `/wallets/all`) é
    /// `"Nome da Conta · MOEDA · Adquirente"` - desde o R2 uma conta tem uma
    /// wallet POR ADQUIRENTE, e sem o nome do provedor duas opções da mesma
    /// conta+moeda ficavam com texto idêntico no `<select>`, indistinguíveis.
    /// Se o provedor não puder ser resolvido, degrada para `"Nome · MOEDA"` -
    /// nunca expõe o `provider_id` cru.
    ///
    /// Na rota de checkout (`/wallets/charge-beneficiaries`) permanece
    /// `"Nome da Conta · MOEDA"`, **sem** o adquirente: revelar qual PSP roda o
    /// pagamento é proibido no fluxo cliente-facing (ver `CLIENT_VISIBLE_ROLES`).
    pub label: String,
    /// Person (`iam`) dona da conta da wallet. Os checkouts de cobrança emitem
    /// com `beneficiary_person_id` (a API resolve a wallet do provedor
    /// ROTEADO - R2), então uma conta com carteira em N adquirentes aparece UMA
    /// vez no seletor sem revelar qual PSP roda o pagamento.
    pub person_id: String,
    /// O adquirente desta wallet ainda está ativo?
    ///
    /// `false` quando a wallet aponta para um provedor desativado (ex.: Pagar.me
    /// pela ). A wallet continua existindo e precisa de rótulo legível,
    /// mas quem escolhe destino de dinheiro tem de saber que aquela rota não
    /// liquida mais: regra apontada para ela nunca paga. Nas rotas
    /// cliente-facing (`with_provider: false`) o campo vem `true`, porque ali o
    /// PSP não é revelado e a wallet oferecida já é a roteável.
    pub provider_active: bool,
}

/// Envelope da listagem consolidada de wallets internas (`{ "wallets": [...] }`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WalletsInternalListDto {
    /// Wallets internas, já rotuladas para seleção direta na UI.
    pub wallets: Vec<WalletOptionDto>,
}

/// Lista paginada de wallets (envelope keyset).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WalletsListDto {
    /// Wallets da página.
    pub items: Vec<WalletDto>,
    /// Cursor opaco da próxima página (vazio = última página).
    pub next_page_token: String,
}

impl crate::Page for WalletsListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for WalletsListDto {
    type Item = WalletDto;
    fn into_items(self) -> Vec<WalletDto> {
        self.items
    }
}
