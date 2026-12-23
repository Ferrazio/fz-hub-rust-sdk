//! Rotas do módulo `billing`.
// Gerado por scripts/generate.ts. Não edite.

use super::ops;
use super::{
    AssignLicenseBody, BillingAccountDto, BillingCardKeyDto, BillingWalletDto, CatalogDto,
    EnterpriseTrialDto, ExtraChargeBalancePaymentDto, ExtraChargeDetailDto, InvoiceDto,
    InvoiceSupportOpenedDto, InvoiceSupportRequestDto, LeadPackPurchaseResponseDto,
    LicenseHolderDto, LicensePurchaseResponseDto, LicenseSummaryDto, ModuleContractDto,
    ModuleContractsDto, ModulePurchaseResponseDto, OpenInvoiceSupportBody, PayInvoiceBody,
    PaymentMethodBody, PlanPoliciesDto, PlanPolicyDto, PurchaseLeadPacksBody, PurchaseLicensesBody,
    PurchaseModuleBody, QuoteRequestDto, RequestQuoteBody, SetPlanPolicyBody, StartTrialBody,
    TopUpWalletBody, TrialDto, WalletTopUpResponseDto,
};
use crate::{Call, Ferrazio};
use reqwest::Method;

/// Rotas de `billing`. Acesso: `fz.billing()`.
#[derive(Debug, Clone)]
pub struct Billing(pub(crate) Ferrazio);

impl Billing {
    /// Liga um módulo **grátis** para o tenant/org da sessão, com efeito imediato,
    /// ou reabre um módulo pago cujo fim estava agendado e ainda não chegou.
    ///
    /// Idempotente: ligar o que já está ligado devolve a mesma contratação, sem
    /// período novo e sem cobrança nova.
    ///
    /// ⛔ Módulo pago que não está contratado é recusado com 422: ele só abre
    /// depois de pago, pela rota de compra.
    ///
    /// 🚨 **503 não quer dizer "não aconteceu".** A contratação é gravada antes da
    /// concessão de acesso, então um 503 aqui significa "gravado, e
    /// o acesso ainda não confirmado". A cura é repetir esta mesma chamada.
    ///
    /// - `module_key`: Chave do módulo, ex.: pay, stock
    ///
    /// Rota: `POST /v1/billing/modules/{module_key}/activate`
    #[inline]
    pub fn activate_module(&self, module_key: &str) -> Call<ModuleContractDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/billing/modules/{module_key}/activate",
            &[&module_key],
        )
    }

    /// Escolhe qual organização paga a licença da pessoa.
    ///
    /// Reserva uma licença livre na organização escolhida, ou move a pessoa para
    /// lá, e grava a escolha. Sem licença livre, responde 402 e nada muda. Exige
    /// `billing.licenses.assign`.
    ///
    /// - `person_id`: A pessoa
    ///
    /// Rota: `PUT /v1/billing/licenses/holders/{person_id}`
    #[inline]
    pub fn assign_license(
        &self,
        person_id: &str,
        body: &AssignLicenseBody,
    ) -> Call<LicenseHolderDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/billing/licenses/holders/{person_id}",
            &[&person_id],
        );
        call.set_json(body);
        call
    }

    /// Agenda o fim de um módulo contratado.
    ///
    /// ⛔ Não corta o acesso na hora: até o fim do ciclo o módulo responde
    /// normalmente, porque aquele período está pago. Depois disso ele
    /// entra em somente leitura por um ano.
    ///
    /// - `module_key`: Chave do módulo, ex.: pay, stock
    ///
    /// Rota: `POST /v1/billing/modules/{module_key}/deactivate`
    #[inline]
    pub fn deactivate_module(&self, module_key: &str) -> Call<ModuleContractDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/billing/modules/{module_key}/deactivate",
            &[&module_key],
        )
    }

    /// A conta de cobrança do tenant/org da sessão.
    ///
    /// Traz a situação (em dia, em atraso, suspensa), como a conta paga, o uso
    /// medido agora (usuários ativos e disco) e a **próxima fatura** como ela
    /// sairia hoje, calculada pelo servidor com as mesmas regras da apuração.
    ///
    /// ⚠️ **Não é só leitura**: as faturas em aberto são conferidas no núcleo
    /// financeiro antes de responder. Quem pagou vê "pago", e a conta suspensa
    /// volta a ter acesso, sem esperar a varredura.
    ///
    /// Rota: `GET /v1/billing/account`
    #[inline]
    pub fn get_account(&self) -> Call<BillingAccountDto> {
        Call::json(&self.0, Method::GET, "/v1/billing/account", &[])
    }

    /// Detalhe do consumo de I.A. da organização.
    ///
    /// A soma da janela e os grupos (recurso, conexão do Social, campanha do
    /// Marketing ou conversa), quem gastou mais primeiro, com tokens, chamadas e
    /// o valor pelo preço ao cliente congelado em cada chamada. Só a
    /// classificação de lead sai do saldo; o resto está na mensalidade do
    /// `social_ai`. Leitura do `ia` sem gate de módulo: quem desligou o
    /// módulo ainda vê o que gastou.
    ///
    /// Rota: `GET /v1/billing/ai-usage`
    #[inline]
    pub fn get_ai_usage_breakdown(&self) -> ops::GetAiUsageBreakdown {
        ops::GetAiUsageBreakdown(Call::json(
            &self.0,
            Method::GET,
            "/v1/billing/ai-usage",
            &[],
        ))
    }

    /// Chave pública do adquirente da plataforma, para tokenizar o cartão no
    /// navegador antes de comprar ou de ligar o débito automático.
    ///
    /// ⚠️ Não é a chave de `GET /v1/pay/acquiring/public-key`: aquela é do
    /// adquirente do **tenant** (o que ele usa para vender); esta é do adquirente
    /// da **Ferrazio** (o que o tenant usa para pagar a plataforma).
    ///
    /// Rota: `GET /v1/billing/card-key`
    #[inline]
    pub fn get_card_key(&self) -> Call<BillingCardKeyDto> {
        Call::json(&self.0, Method::GET, "/v1/billing/card-key", &[])
    }

    /// Catálogo da loja de módulos: o que existe para contratar e por quanto.
    ///
    /// Preço, não permissão de uso: quem decide se o tenant JÁ contratou um
    /// módulo é o entitlement (`GET /v1/modules`), não esta rota.
    ///
    /// Rota: `GET /v1/billing/catalog`
    #[inline]
    pub fn get_catalog(&self) -> Call<CatalogDto> {
        Call::json(&self.0, Method::GET, "/v1/billing/catalog", &[])
    }

    /// O teste empresarial do tenant da sessão: estado, termo e janela.
    ///
    /// Responde também com a conta bloqueada: é a rota que a tela do bloqueio lê
    /// para dizer "assine o termo que foi para tal e-mail" ou "o teste acabou".
    /// Sem permissão de RBAC (dispensada): qualquer pessoa da conta bloqueada
    /// precisa saber por que não entra, e o que volta é só o estado do teste.
    ///
    /// Rota: `GET /v1/billing/enterprise-trial`
    #[inline]
    pub fn get_enterprise_trial(&self) -> Call<EnterpriseTrialDto> {
        Call::json(&self.0, Method::GET, "/v1/billing/enterprise-trial", &[])
    }

    /// Uma cobrança adicional com todas as parcelas.
    ///
    /// Cada parcela traz vencimento, valor, quanto foi pago e quanto falta, a
    /// situação, os instrumentos ainda pagáveis (boleto, Pix), o token do link de
    /// pagamento e as baixas. Cobrança de outra pessoa responde 404.
    ///
    /// - `id`: Id da cobrança adicional
    ///
    /// Rota: `GET /v1/billing/extra-charges/{id}`
    #[inline]
    pub fn get_extra_charge(&self, id: &str) -> Call<ExtraChargeDetailDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/billing/extra-charges/{id}",
            &[&id],
        )
    }

    /// Uma fatura. É o que faz a tela virar sozinha enquanto o cliente olha o QR.
    ///
    /// Fatura em aberto é conferida no núcleo financeiro antes de responder, então
    /// um Pix pago aparece como `paid` sem esperar a varredura do billing. Fatura
    /// de outra conta (outro tenant ou outra organização) responde 404.
    ///
    /// - `invoice_id`: Id da fatura
    ///
    /// Rota: `GET /v1/billing/invoices/{invoice_id}`
    #[inline]
    pub fn get_invoice(&self, invoice_id: &str) -> Call<InvoiceDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/billing/invoices/{invoice_id}",
            &[&invoice_id],
        )
    }

    /// Um pedido de suporte sobre fatura, com protocolo e estado.
    ///
    /// O estado é relido do atendimento a cada chamada; se o atendimento não
    /// responder, volta o último estado conhecido. Pedido de outra organização
    /// responde `404`.
    ///
    /// - `id`: Id do pedido
    ///
    /// Rota: `GET /v1/billing/support-requests/{id}`
    #[inline]
    pub fn get_invoice_support(&self, id: &str) -> Call<InvoiceSupportRequestDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/billing/support-requests/{id}",
            &[&id],
        )
    }

    /// Estado de uma compra de pacotes.
    ///
    /// ⚠️ **Não é só leitura**: se a cobrança pagou, os pacotes são entregues antes
    /// de esta chamada responder. O efeito é idempotente.
    ///
    /// - `purchase_id`: Id da compra devolvido pela rota de compra
    ///
    /// Rota: `GET /v1/billing/lead-packs/purchases/{purchase_id}`
    #[inline]
    pub fn get_lead_pack_purchase(&self, purchase_id: &str) -> Call<LeadPackPurchaseResponseDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/billing/lead-packs/purchases/{purchase_id}",
            &[&purchase_id],
        )
    }

    /// Estado de uma compra de licenças.
    ///
    /// ⚠️ **Não é só leitura**: se a cobrança pagou, as licenças nascem antes de
    /// esta chamada responder. O efeito é idempotente.
    ///
    /// - `purchase_id`: Id da compra devolvido pela rota de compra
    ///
    /// Rota: `GET /v1/billing/licenses/purchases/{purchase_id}`
    #[inline]
    pub fn get_license_purchase(&self, purchase_id: &str) -> Call<LicensePurchaseResponseDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/billing/licenses/purchases/{purchase_id}",
            &[&purchase_id],
        )
    }

    /// Licenças de usuário da organização.
    ///
    /// Quantas tem, quantas estão em uso, reservadas, livres, grátis, em
    /// excedente e com mês pago, o preço por licença e quanto o mês corrente
    /// custa até agora. `is_root` diz se a organização é a matriz, onde moram as
    /// 5 grátis do tenant.
    ///
    /// Rota: `GET /v1/billing/licenses`
    #[inline]
    pub fn get_licenses(&self) -> Call<LicenseSummaryDto> {
        Call::json(&self.0, Method::GET, "/v1/billing/licenses", &[])
    }

    /// Estado de uma compra. É o que faz a tela virar sozinha enquanto o cliente
    /// olha o QR.
    ///
    /// ⚠️ **Não é só leitura, e é de propósito**: se a cobrança pagou, o módulo liga
    /// antes de esta chamada responder. Adiar isso para outra chamada seria o
    /// cliente perder o acesso que acabou de comprar. O efeito é idempotente.
    ///
    /// - `purchase_id`: Id da compra devolvido pela rota de compra
    ///
    /// Rota: `GET /v1/billing/purchases/{purchase_id}`
    #[inline]
    pub fn get_purchase(&self, purchase_id: &str) -> Call<ModulePurchaseResponseDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/billing/purchases/{purchase_id}",
            &[&purchase_id],
        )
    }

    /// Detalhe da cobrança de Relatórios.
    ///
    /// A linha de excedente de Relatórios da fatura, item por item: cada
    /// exportação que entrou na conta do mês, com quem executou, quando, quanto
    /// levou, de que tamanho saiu, quem baixou, se ficou dentro da franquia e
    /// quanto pôs na fatura; e os relatórios personalizados do mês. A fatura de um
    /// mês cobra o uso do mês anterior. Paginada por cursor.
    ///
    /// Rota: `GET /v1/billing/usage/reports`
    #[inline]
    pub fn get_reports_usage(&self) -> ops::GetReportsUsage {
        ops::GetReportsUsage(Call::json(
            &self.0,
            Method::GET,
            "/v1/billing/usage/reports",
            &[],
        ))
    }

    /// O saldo pré-pago da conta do tenant/org da sessão.
    ///
    /// O saldo paga o consumo avulso (hoje, os pacotes de leads do Marketing) sem
    /// uma cobrança por compra. Leitura pura: não cria a conta.
    ///
    /// Rota: `GET /v1/billing/wallet`
    #[inline]
    pub fn get_wallet(&self) -> Call<BillingWalletDto> {
        Call::json(&self.0, Method::GET, "/v1/billing/wallet", &[])
    }

    /// Estado de uma recarga. É o que faz a tela virar sozinha enquanto o cliente
    /// olha o QR.
    ///
    /// ⚠️ **Não é só leitura**: se a cobrança pagou, o valor entra no saldo antes
    /// de esta chamada responder. O efeito é idempotente.
    ///
    /// - `top_up_id`: Id da recarga devolvido pela rota de recarga
    ///
    /// Rota: `GET /v1/billing/wallet/top-ups/{top_up_id}`
    #[inline]
    pub fn get_wallet_top_up(&self, top_up_id: &str) -> Call<WalletTopUpResponseDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/billing/wallet/top-ups/{top_up_id}",
            &[&top_up_id],
        )
    }

    /// Contratações de módulo do tenant/org da sessão.
    ///
    /// O fato COMERCIAL (o que foi ligado, quando, e até quando), não o acesso.
    /// Quem decide se a porta abre é o entitlement (`GET /v1/modules`):
    /// uma contratação recém-gravada cuja concessão ainda não foi confirmada
    /// aparece aqui com `entitlement_synced_at` vazio, e ainda assim não abre nada.
    ///
    /// Rota: `GET /v1/billing/modules`
    #[inline]
    pub fn list_contracts(&self) -> Call<ModuleContractsDto> {
        Call::json(&self.0, Method::GET, "/v1/billing/modules", &[])
    }

    /// Cobranças adicionais da Ferrazio para a organização da sessão, da mais nova para a mais antiga.
    ///
    /// São os serviços cobrados fora do sistema, separados da fatura mensal: um
    /// parcelamento aparece uma vez, com a parcela corrente. Nunca suspendem a
    /// conta. Sem organização na sessão ou sem cliente vinculado: página vazia.
    ///
    /// Rota: `GET /v1/billing/extra-charges`
    #[inline]
    pub fn list_extra_charges(&self) -> ops::ListExtraCharges {
        ops::ListExtraCharges(Call::json(
            &self.0,
            Method::GET,
            "/v1/billing/extra-charges",
            &[],
        ))
    }

    /// Faturas mensais da conta, da mais nova para a mais antiga, com as linhas.
    ///
    /// Uma fatura por mês: a mensalidade adiantada de cada módulo contratado mais
    /// o uso medido no fechamento (usuários ativos e disco).
    ///
    /// Rota: `GET /v1/billing/invoices`
    #[inline]
    pub fn list_invoices(&self) -> ops::ListInvoices {
        ops::ListInvoices(Call::json(
            &self.0,
            Method::GET,
            "/v1/billing/invoices",
            &[],
        ))
    }

    /// Lista os pedidos de suporte sobre fatura da organização da sessão.
    ///
    /// Do mais novo para o mais antigo, com o último estado conhecido do
    /// atendimento. `target_kind` com `target_id` restringe a lista a um alvo.
    ///
    /// Rota: `GET /v1/billing/support-requests`
    #[inline]
    pub fn list_invoice_support(&self) -> ops::ListInvoiceSupport {
        ops::ListInvoiceSupport(Call::json(
            &self.0,
            Method::GET,
            "/v1/billing/support-requests",
            &[],
        ))
    }

    /// Detalhe da cobrança por ativação.
    ///
    /// Toda licença (usuário da plataforma, Comunidade, Marketing) é cobrada na
    /// ativação: o mês cheio, mesmo que a pessoa saia no mesmo dia. Esta lista
    /// mostra cada ativação viva em algum momento do mês, com quem ativou e
    /// desativou, para justificar o valor. Paginada por cursor.
    ///
    /// Rota: `GET /v1/billing/licenses/activations`
    #[inline]
    pub fn list_license_activations(&self) -> ops::ListLicenseActivations {
        ops::ListLicenseActivations(Call::json(
            &self.0,
            Method::GET,
            "/v1/billing/licenses/activations",
            &[],
        ))
    }

    /// Pessoas com licença no tenant.
    ///
    /// Uma linha por pessoa, com a licença que ela ocupa, o tipo (grátis,
    /// comprada ou excedente), a organização que paga e a escolhida no cadastro,
    /// quando houver. Paginada por cursor.
    ///
    /// Rota: `GET /v1/billing/licenses/holders`
    #[inline]
    pub fn list_license_holders(&self) -> ops::ListLicenseHolders {
        ops::ListLicenseHolders(Call::json(
            &self.0,
            Method::GET,
            "/v1/billing/licenses/holders",
            &[],
        ))
    }

    /// Políticas de excedente dos planos contratados.
    ///
    /// Uma linha por métrica com limite e preço de excedente: o modo em vigor
    /// (`block` ou `overage`), o teto do excedente, se foi a empresa que escolheu
    /// e o que o plano inclui. O uso corrente vem em `GET /v1/billing/modules`.
    ///
    /// Rota: `GET /v1/billing/plan-policies`
    #[inline]
    pub fn list_plan_policies(&self) -> Call<PlanPoliciesDto> {
        Call::json(&self.0, Method::GET, "/v1/billing/plan-policies", &[])
    }

    /// Histórico do que a conta já comprou da plataforma.
    ///
    /// Junta a compra de módulo e a compra de pacotes de leads numa lista só, da
    /// mais nova para a mais velha, do escopo da sessão (tenant e organização).
    ///
    /// Leitura pura, ao contrário das consultas por id: não relê a cobrança, não
    /// liga módulo e não pede entrega. Mostra o estado que está gravado.
    ///
    /// ⚠️ Não é a fatura do mês: a cobrança mensal fica em
    /// `GET /v1/billing/invoices`. Aqui só aparece o que foi comprado e pago na
    /// hora.
    ///
    /// Rota: `GET /v1/billing/purchases`
    #[inline]
    pub fn list_purchases(&self) -> ops::ListPurchases {
        ops::ListPurchases(Call::json(
            &self.0,
            Method::GET,
            "/v1/billing/purchases",
            &[],
        ))
    }

    /// Extrato do saldo pré-pago, da linha mais nova para a mais velha.
    ///
    /// Cada recarga que entrou (`kind = top_up`) e cada gasto que saiu
    /// (`kind = spend`), com `amount` sempre positivo e `balance_after`, o saldo
    /// logo depois da linha. Paginação por cursor (`page_size`, padrão 20, teto
    /// 100, e `page_token`). Ação `billing.invoices.read`; o extrato é o da conta
    /// do tenant e da organização da sessão.
    ///
    /// Rota: `GET /v1/billing/wallet/entries`
    #[inline]
    pub fn list_wallet_entries(&self) -> ops::ListWalletEntries {
        ops::ListWalletEntries(Call::json(
            &self.0,
            Method::GET,
            "/v1/billing/wallet/entries",
            &[],
        ))
    }

    /// Abre um "Suporte sobre fatura" (.2): um pedido sobre a fatura
    /// do sistema ou sobre uma parcela de cobrança adicional, com os detalhes e o
    /// comprovante.
    ///
    /// O valor e o vencimento são lidos da fatura ou da parcela, nunca do corpo.
    /// O pedido chega ao atendimento da plataforma com o comprovante, e o cliente
    /// acompanha protocolo e estado aqui. Um pedido aberto por fatura ou parcela:
    /// com um aberto, este devolve o que já existe.
    ///
    /// Rota: `POST /v1/billing/support-requests`
    #[inline]
    pub fn open_invoice_support(
        &self,
        body: &OpenInvoiceSupportBody,
        idempotency_key: &str,
    ) -> Call<InvoiceSupportOpenedDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/billing/support-requests", &[]);
        call.set_json(body);
        call.set_header("idempotency-key", idempotency_key);
        call
    }

    /// Paga com o saldo pré-pago o que falta de uma parcela de cobrança adicional.
    ///
    /// O valor sai do saldo (o bônus primeiro) e a parcela é baixada como paga,
    /// mesmo com boleto ou Pix ainda aberto: se o cliente pagar esse boleto ou
    /// Pix depois, o valor volta ao saldo desta conta. Nunca suspende nem libera
    /// a conta.
    ///
    /// - `id`: Id da cobrança adicional
    /// - `installment_id`: Id da parcela, como em `installments[].id`
    ///
    /// Rota: `POST /v1/billing/extra-charges/{id}/installments/{installment_id}/pay-with-balance`
    #[inline]
    pub fn pay_extra_charge_with_balance(
        &self,
        id: &str,
        installment_id: &str,
        idempotency_key: &str,
    ) -> Call<ExtraChargeBalancePaymentDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/billing/extra-charges/{id}/installments/{installment_id}/pay-with-balance",
            &[&id, &installment_id],
        );
        call.set_header("idempotency-key", idempotency_key);
        call
    }

    /// Gera o Pix ou o boleto de uma fatura em aberto.
    ///
    /// Idempotente enquanto houver cobrança viva: o segundo clique devolve o mesmo
    /// copia e cola ou a mesma linha digitável. Pedir o outro meio com uma viva
    /// é recusado (422). Fatura já paga volta como está, sem cobrança nova.
    ///
    /// - `invoice_id`: Id da fatura
    ///
    /// Rota: `POST /v1/billing/invoices/{invoice_id}/pay`
    #[inline]
    pub fn pay_invoice(&self, invoice_id: &str, body: &PayInvoiceBody) -> Call<InvoiceDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/billing/invoices/{invoice_id}/pay",
            &[&invoice_id],
        );
        call.set_json(body);
        call
    }

    /// Compra pacotes de leads, R$ por par nicho x município no modo pedido,
    /// compra única.
    ///
    /// 🚨 Cobrança **real** no tenant da Ferrazio, sem título. A captação roda
    /// dentro da campanha `campaign_id`: paga a cobrança, os pacotes
    /// entram na fila da coleta e os leads chegam à base e à campanha quando a
    /// busca termina.
    ///
    /// Idempotente enquanto houver compra pendente do mesmo carrinho na mesma
    /// campanha: o segundo clique devolve a MESMA compra, com o mesmo QR.
    ///
    /// Com `method = wallet` não há cobrança: o total sai do saldo pré-pago da
    /// conta e os pacotes nascem nesta resposta. Saldo curto é
    /// 422, a não ser com `auto_top_up`: aí a diferença (mínimo R$ 5,00) é
    /// recarregada no cartão guardado da conta antes do desconto.
    ///
    /// Rota: `POST /v1/billing/lead-packs/purchases`
    #[inline]
    pub fn purchase_lead_packs(&self, body: &PurchaseLeadPacksBody) -> ops::PurchaseLeadPacks {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/billing/lead-packs/purchases",
            &[],
        );
        call.set_json(body);
        ops::PurchaseLeadPacks(call)
    }

    /// Compra licenças de usuário para a organização do contexto:
    /// quantidade x meses x preço, pago na hora.
    ///
    /// 🚨 Cobrança **real** no tenant da Ferrazio, sem título. As licenças nascem
    /// quando a cobrança paga. A cobrança de cada licença só começa quando alguém
    /// passa a usá-la; os meses comprados cobrem os meses cheios seguintes.
    ///
    /// Idempotente enquanto houver compra pendente com a mesma quantidade e os
    /// mesmos meses: o segundo clique devolve a mesma compra, com o mesmo QR. Com
    /// `Idempotency-Key`, em qualquer estado: a compra pelo saldo repetida não
    /// debita de novo.
    ///
    /// Rota: `POST /v1/billing/licenses/purchases`
    #[inline]
    pub fn purchase_licenses(&self, body: &PurchaseLicensesBody) -> ops::PurchaseLicenses {
        let mut call = Call::json(&self.0, Method::POST, "/v1/billing/licenses/purchases", &[]);
        call.set_json(body);
        ops::PurchaseLicenses(call)
    }

    /// Compra um módulo agora, pagando.
    ///
    /// 🚨 Diferente do `activate`, que só liga módulo grátis: aqui nasce uma
    /// cobrança **real** no tenant da Ferrazio, e o módulo só liga quando ela paga.
    /// No cartão isso costuma acontecer nesta mesma resposta; no Pix, não - a
    /// cobrança nasce pendente e o cliente ainda vai pagar.
    ///
    /// ⚠️ A cobrança **não cria título**: quem desiste antes de pagar não deixa
    /// dívida, não entra em aging e não vira régua de cobrança.
    ///
    /// Idempotente enquanto houver compra pendente do mesmo módulo: o segundo
    /// clique devolve a MESMA compra, com o mesmo QR. Com `Idempotency-Key`, em
    /// qualquer estado: a resposta perdida depois do cartão não cobra de novo.
    ///
    /// - `module_key`: Chave do módulo, ex.: pay, stock
    ///
    /// Rota: `POST /v1/billing/modules/{module_key}/purchase`
    #[inline]
    pub fn purchase_module(
        &self,
        module_key: &str,
        body: &PurchaseModuleBody,
    ) -> ops::PurchaseModule {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/billing/modules/{module_key}/purchase",
            &[&module_key],
        );
        call.set_json(body);
        ops::PurchaseModule(call)
    }

    /// Compra um pacote inteiro numa cobrança só.
    ///
    /// O valor cobrado agora é o pró-rata do mês corrente sobre a parte do pacote
    /// que cabe aos módulos que a conta **ainda não tem**. Quando a cobrança paga,
    /// todos os módulos do pacote ligam, e cada um entra na fatura mensal pelo
    /// valor promocional do pacote por três faturas, e pelo preço de tabela
    /// depois.
    ///
    /// O acompanhamento é o mesmo da compra de módulo:
    /// `GET /v1/billing/purchases/{purchase_id}`.
    ///
    /// - `package_key`: Chave do pacote no catálogo, ex.: mei
    ///
    /// Rota: `POST /v1/billing/packages/{package_key}/purchase`
    #[inline]
    pub fn purchase_package(
        &self,
        package_key: &str,
        body: &PurchaseModuleBody,
    ) -> ops::PurchasePackage {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/billing/packages/{package_key}/purchase",
            &[&package_key],
        );
        call.set_json(body);
        ops::PurchasePackage(call)
    }

    /// Pede proposta de um plano vendido sob consulta (`quote: true`).
    ///
    /// Não contrata nem cobra nada: grava o pedido com quem pediu, para o
    /// comercial responder. Pedir de novo o mesmo plano com o pedido ainda aberto
    /// devolve o mesmo pedido (`200`), sem fila duplicada.
    ///
    /// Rota: `POST /v1/billing/quotes`
    #[inline]
    pub fn request_quote(&self, body: &RequestQuoteBody) -> Call<QuoteRequestDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/billing/quotes", &[]);
        call.set_json(body);
        call
    }

    /// Escolhe como a conta paga as faturas: um Pix a cada mês, ou débito
    /// automático no cartão.
    ///
    /// No cartão, o número é tokenizado no navegador e só o token chega aqui; o
    /// cartão vai para o cofre do adquirente, e as faturas seguintes são debitadas
    /// sozinhas.
    ///
    /// O token é de uso único: com `Idempotency-Key`, a repetição da troca que já
    /// guardou o cartão devolve a conta em vez de falhar no cofre.
    ///
    /// Rota: `PUT /v1/billing/account/payment-method`
    #[inline]
    pub fn set_payment_method(&self, body: &PaymentMethodBody) -> ops::SetPaymentMethod {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/billing/account/payment-method",
            &[],
        );
        call.set_json(body);
        ops::SetPaymentMethod(call)
    }

    /// Escolhe o que acontece quando a métrica chega ao incluído do plano.
    ///
    /// `block` trava no incluído e a tela segue com o último dado; `overage`
    /// deixa passar até `overage_cap` a mais na janela da métrica e o excedente
    /// entra na fatura. Aceitar excedente é aceitar gasto: exige
    /// `billing.purchases.write`.
    ///
    /// - `module_key`: Módulo contratado
    /// - `metric`: Métrica do plano
    ///
    /// Rota: `PUT /v1/billing/plan-policies/{module_key}/{metric}`
    #[inline]
    pub fn set_plan_policy(
        &self,
        module_key: &str,
        metric: &str,
        body: &SetPlanPolicyBody,
    ) -> Call<PlanPolicyDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/billing/plan-policies/{module_key}/{metric}",
            &[&module_key, &metric],
        );
        call.set_json(body);
        call
    }

    /// Começa o teste grátis de um pacote, sem cartão.
    ///
    /// Abre todos os módulos do pacote pelos dias de teste do catálogo e, quando
    /// acaba, deixa os módulos em leitura. Não cria contratação nem cobra nada:
    /// comprar durante o teste segue o caminho normal da compra.
    ///
    /// Um teste por conta e um por CPF/CNPJ; quem já teve módulo pago não testa.
    /// A recusa é a mesma frase em todos esses casos.
    ///
    /// - `package_key`: Chave do pacote no catálogo, ex.: mei
    ///
    /// Rota: `POST /v1/billing/packages/{package_key}/trial`
    #[inline]
    pub fn start_trial(&self, package_key: &str, body: &StartTrialBody) -> Call<TrialDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/billing/packages/{package_key}/trial",
            &[&package_key],
        );
        call.set_json(body);
        call
    }

    /// Recarrega o saldo pré-pago.
    ///
    /// 🚨 Cobrança **real** no tenant da Ferrazio, sem título. O valor entra no
    /// saldo uma vez só, quando a cobrança paga: no cartão guardado costuma ser
    /// nesta resposta; no Pix, quando o cliente paga (acompanhe por
    /// `GET /v1/billing/wallet/top-ups/{top_up_id}`).
    ///
    /// Pix pendente do mesmo valor é idempotente: o segundo clique devolve a MESMA
    /// recarga, com o mesmo QR. Com `Idempotency-Key`, o cartão também: a
    /// resposta perdida depois da cobrança não cobra de novo.
    /// Conta com fatura vencida pode recarregar, mas não gastar.
    ///
    /// Rota: `POST /v1/billing/wallet/top-ups`
    #[inline]
    pub fn top_up_wallet(&self, body: &TopUpWalletBody) -> ops::TopUpWallet {
        let mut call = Call::json(&self.0, Method::POST, "/v1/billing/wallet/top-ups", &[]);
        call.set_json(body);
        ops::TopUpWallet(call)
    }
}
