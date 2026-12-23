//! Rotas do módulo `checkout`.
// Gerado por scripts/generate.ts. Não edite.

use super::ops;
use super::{
    CaptureLeadBody, CardKeyBody, CheckoutAppearanceSettingDto, CheckoutCardKeyDto,
    CheckoutCreatePublishableKeyBody, CheckoutInstallmentQuoteDto, CheckoutPaymentOfferDto,
    CheckoutPublishableKeyListDto, CheckoutReturnBody, CheckoutReturnDto, CheckoutSessionBody,
    CheckoutSessionDto, CheckoutTermsDto, CheckoutTermsListDto, ChooseShippingBody, CodeChannelDto,
    CouponPreviewDto, CreateCheckoutBody, CreateCheckoutTermsBody, CreateWebhookEndpointBody,
    ExchangedSessionDto, HandoffTicketDto, HostConfigDto, IdentifiedSessionDto, IdentifyBody,
    IssueSandboxCardTokenBody, PayPublicCheckoutBody, PowChallengeDto, PreviewCouponBody,
    PublicCheckoutDto, PublishableKeyCreatedDto, QuoteInstallmentsBody, QuoteShippingBody,
    RegisterDomainBody, ReportClientErrorBody, RetryProjectionBody, ReturnSecretRotatedDto,
    ReturnSecretStatusDto, RevokeCheckoutBody, SandboxCardTokenDto, SavedFormBody, SavedFormDto,
    SavedFormListDto, SetCheckoutAppearanceBody, SetCheckoutLogoBody, SetCheckoutTrackingBody,
    SetCodeChannelBody, ShippingQuoteDto, TenantDomainCheckDto, TenantDomainDto,
    TenantDomainListDto, TlsAllowDto, UpdateCheckoutTermsBody, VerifyIdentityBody,
    WebhookEndpointCreatedDto, WebhookEndpointListDto,
};
use crate::{Call, Ferrazio};
use reqwest::Method;

/// Rotas de `checkout`. Acesso: `fz.checkout()`.
#[derive(Debug, Clone)]
pub struct Checkout(pub(crate) Ferrazio);

impl Checkout {
    /// Arquiva os termos. O texto aceito continua guardado.
    ///
    /// Cestas já criadas seguem com a versão congelada.
    ///
    /// - `id`: Id dos termos
    ///
    /// Rota: `DELETE /v1/checkout/terms/{id}`
    #[inline]
    pub fn archive_checkout_terms(&self, id: &str) -> Call<()> {
        Call::empty(&self.0, Method::DELETE, "/v1/checkout/terms/{id}", &[&id])
    }

    /// Guarda o contato digitado, para que a cesta abandonada tenha a quem avisar.
    /// **Sem sessão.**
    ///
    /// 🚨 **Só grava com consentimento explícito** (`consent: true`). Guardar o
    /// contato "para o caso de" e decidir depois se pode usar é o que transforma
    /// recuperação de venda em contato não solicitado.
    ///
    /// ⚠️ **O lead não é pessoa e não vira pessoa**: quem compra nasce no cadastro
    /// no pagamento. Este contato serve a **uma** cesta, some por
    /// retenção e é apagado assim que a cesta é paga.
    ///
    /// ⚠️ **Uma cesta, um lead**: reenviar corrige o que está guardado, e é o que
    /// permite à pessoa voltar e trocar o e-mail digitado errado.
    ///
    /// - `token`: Token opaco da cesta
    ///
    /// Rota: `POST /v1/checkout/public/checkouts/{token}/lead` (pública)
    #[inline]
    pub fn capture_lead_public(&self, token: &str, body: &CaptureLeadBody) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::POST,
            "/v1/checkout/public/checkouts/{token}/lead",
            &[&token],
        )
        .public();
        call.set_json(body);
        call
    }

    /// Publica a chave com que o navegador tokeniza o cartão. **Sem sessão.**
    ///
    /// 🚨 É o que mantém o número do cartão fora da nossa fronteira: quem recebe o
    /// PAN é o adquirente, e o que chega ao pagamento é um token de uso único. A
    /// única rota com campo de número de cartão é a do sandbox, que só existe fora
    /// de produção e só aceita os cartões de teste do catálogo.
    ///
    /// ⚠️ **Rota própria, e não um campo da leitura da cesta**: a chave depende da
    /// carteira que recebe (é ela que decide a conta conectada em que a cobrança
    /// nasce), e a vista da cesta é lida por todo mundo que abre o link. A chave só
    /// interessa a quem escolheu cartão.
    ///
    /// - `token`: Token opaco da cesta
    ///
    /// Rota: `GET /v1/checkout/public/checkouts/{token}/card-key` (pública)
    #[inline]
    pub fn card_key_public(&self, token: &str) -> Call<CheckoutCardKeyDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/checkout/public/checkouts/{token}/card-key",
            &[&token],
        )
        .public()
    }

    /// A chave de tokenização para um número de parcelas. **Sem sessão.**
    ///
    /// Com o motor de menor custo o adquirente do cartão depende do
    /// valor e das parcelas: a mesma cesta em 1x e em 6x pode ir a adquirentes
    /// diferentes, e o token só existe no adquirente que o criou. A página pede a
    /// chave de novo a cada troca de parcela, oferta ou cupom, tokeniza com ela e
    /// manda o `provider_code` no pagamento.
    ///
    /// O valor é calculado no servidor (linhas, ofertas, cupom e frete), nunca
    /// recebido da página.
    ///
    /// - `token`: Token opaco da cesta
    ///
    /// Rota: `POST /v1/checkout/public/checkouts/{token}/card-key` (pública)
    #[inline]
    pub fn card_key_routed_public(
        &self,
        token: &str,
        body: &CardKeyBody,
    ) -> Call<CheckoutCardKeyDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/checkout/public/checkouts/{token}/card-key",
            &[&token],
        )
        .public();
        call.set_json(body);
        call
    }

    /// O `ask` do TLS sob demanda do Caddy. **Sem sessão.**
    ///
    /// Só o status importa ao Caddy: `200` emite, qualquer outro recusa.
    ///
    /// Rota: `GET /v1/checkout/public/tls-allow` (pública)
    #[inline]
    pub fn check_tls_allowed(&self, domain: &str) -> Call<TlsAllowDto> {
        let mut call =
            Call::json(&self.0, Method::GET, "/v1/checkout/public/tls-allow", &[]).public();
        call.set_query("domain", &domain);
        call
    }

    /// Escolhe uma opção da cotação desta cesta. **Sem sessão**.
    ///
    /// 🚨 **O preço congelado é o que o módulo de entrega devolve agora**, nunca o
    /// que a página diz que o comprador viu: a página é código que não revisamos, e
    /// aceitar um valor do corpo seria deixar quem abre o console escolher quanto
    /// vai pagar de frete. Por isso o corpo só carrega o `option_id`.
    ///
    /// Devolve a cesta pública inteira, e não um `ok`: a escolha **muda o total a
    /// pagar**, e uma resposta vazia obrigaria a tela a reler para descobrir quanto
    /// passou a ser.
    ///
    /// - `token`: Token opaco da cesta
    ///
    /// Rota: `POST /v1/checkout/public/checkouts/{token}/shipping/choice` (pública)
    #[inline]
    pub fn choose_shipping_public(
        &self,
        token: &str,
        body: &ChooseShippingBody,
    ) -> Call<PublicCheckoutDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/checkout/public/checkouts/{token}/shipping/choice",
            &[&token],
        )
        .public();
        call.set_json(body);
        call
    }

    /// Desfaz a escolha de aparência do escopo da sessão.
    ///
    /// A organização volta a herdar o padrão do tenant, e o tenant volta ao padrão
    /// do domínio. A resposta traz a aparência que passa a valer.
    ///
    /// Rota: `DELETE /v1/checkout/appearance`
    #[inline]
    pub fn clear_checkout_appearance(&self) -> Call<CheckoutAppearanceSettingDto> {
        Call::json(&self.0, Method::DELETE, "/v1/checkout/appearance", &[])
    }

    /// Tira a logo da loja do escopo da sessão.
    ///
    /// A organização volta a mostrar a logo da conta, quando houver, e a conta
    /// fica sem logo. A aparência (layout, paleta e identidade) não muda. A
    /// resposta traz a leitura nova do escopo.
    ///
    /// Rota: `DELETE /v1/checkout/appearance/logo`
    #[inline]
    pub fn clear_checkout_logo(&self) -> Call<CheckoutAppearanceSettingDto> {
        Call::json(&self.0, Method::DELETE, "/v1/checkout/appearance/logo", &[])
    }

    /// Tira a medição da loja do escopo da sessão.
    ///
    /// Apaga o GA4 e o Pixel juntos. Sem a linha da organização, a página de
    /// pagamento volta a usar a medição do tenant, ou fica sem nenhuma.
    ///
    /// Rota: `DELETE /v1/checkout/appearance/tracking`
    #[inline]
    pub fn clear_checkout_tracking(&self) -> Call<CheckoutAppearanceSettingDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/checkout/appearance/tracking",
            &[],
        )
    }

    /// Monta e publica a cesta que o cliente final compra.
    ///
    /// A resposta traz o `token`: a URL que o pagador recebe é o endereço público do
    /// front com ele.
    ///
    /// ⚠️ **Nada de dinheiro nasce aqui**: nem título, nem assinatura, nem linha de
    /// razão. A cesta é uma proposta com preço congelado, e é essa a decisão central
    /// do produto - criar o título junto faria toda cesta gerada entrar no aging e
    /// na régua de cobrança antes de existir venda.
    ///
    /// Rota: `POST /v1/checkout/checkouts`
    #[inline]
    pub fn create(&self, body: &CreateCheckoutBody) -> ops::Create {
        let mut call = Call::json(&self.0, Method::POST, "/v1/checkout/checkouts", &[]);
        call.set_json(body);
        ops::Create(call)
    }

    /// Cadastra termos de compra.
    ///
    /// O texto vai até 20.000 caracteres. Com `is_default`, vira o padrão do
    /// tenant. Até 50 termos ativos.
    ///
    /// Rota: `POST /v1/checkout/terms`
    #[inline]
    pub fn create_checkout_terms(&self, body: &CreateCheckoutTermsBody) -> Call<CheckoutTermsDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/checkout/terms", &[]);
        call.set_json(body);
        call
    }

    /// Cria uma chave publicável.
    ///
    /// O valor inteiro (`pk_live_…` ou `pk_test_…`) volta só nesta resposta; o
    /// serviço guarda o hash. Até 20 chaves ativas por tenant.
    ///
    /// Rota: `POST /v1/checkout/publishable-keys`
    #[inline]
    pub fn create_publishable_key(
        &self,
        body: &CheckoutCreatePublishableKeyBody,
    ) -> Call<PublishableKeyCreatedDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/checkout/publishable-keys", &[]);
        call.set_json(body);
        call
    }

    /// Grava um formulário novo no escopo da sessão.
    ///
    /// O serviço confere o esquema (passos, colunas e campos); a recusa vem com o
    /// caminho do problema dentro do formulário.
    ///
    /// Rota: `POST /v1/checkout/forms`
    #[inline]
    pub fn create_saved_form(&self, body: &SavedFormBody) -> Call<SavedFormDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/checkout/forms", &[]);
        call.set_json(body);
        call
    }

    /// Cadastra um destino de webhook direto.
    ///
    /// A URL precisa ser `https` e pública. O segredo (`whsec_…`) volta só nesta
    /// resposta. Até 10 destinos por tenant.
    ///
    /// Rota: `POST /v1/checkout/webhooks`
    #[inline]
    pub fn create_webhook_endpoint(
        &self,
        body: &CreateWebhookEndpointBody,
    ) -> Call<WebhookEndpointCreatedDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/checkout/webhooks", &[]);
        call.set_json(body);
        call
    }

    /// Apaga um formulário do escopo da sessão.
    ///
    /// As cestas que o usaram guardaram a cópia delas e não mudam. Formulário
    /// herdado do tenant não se apaga de uma sessão de organização (404).
    ///
    /// - `id`: Id do formulário
    ///
    /// Rota: `DELETE /v1/checkout/forms/{id}`
    #[inline]
    pub fn delete_saved_form(&self, id: &str) -> Call<()> {
        Call::empty(&self.0, Method::DELETE, "/v1/checkout/forms/{id}", &[&id])
    }

    /// Remove um destino de webhook direto.
    ///
    /// Entregas pendentes desse destino deixam de ser tentadas.
    ///
    /// - `id`: Id do destino
    ///
    /// Rota: `DELETE /v1/checkout/webhooks/{id}`
    #[inline]
    pub fn delete_webhook_endpoint(&self, id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/checkout/webhooks/{id}",
            &[&id],
        )
    }

    /// Troca o ticket pela sessão identificada. **Servidor-a-servidor.**
    ///
    /// 🚨 **Exige a `api_key` do tenant** (ação `pay.checkout.handoff`), e o portão é
    /// o controle e não a recomendação: um navegador não carrega a chave sem
    /// vazá-la, então esta rota é **inexprimível** a partir da página do pagador. É
    /// o que substitui o cookie httpOnly da, que uma origem alheia não
    /// conseguiria ler.
    ///
    /// ⚠️ O ticket vale **uma vez** e por 3 horas. Trocar duas vezes é recusa,
    /// não retentativa.
    ///
    /// - `ticket`: Ticket opaco de uso único
    ///
    /// Rota: `POST /v1/checkout/handoff/{ticket}`
    #[inline]
    pub fn exchange_handoff_ticket(&self, ticket: &str) -> Call<ExchangedSessionDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/checkout/handoff/{ticket}",
            &[&ticket],
        )
    }

    /// Layout e paleta da página de pagamento no escopo da sessão.
    ///
    /// `own` é o que este escopo escolheu; `effective` é o que a cesta usa de
    /// fato, já com o padrão do tenant aplicado. Os dois `null`: ninguém escolheu
    /// e a página segue o domínio.
    ///
    /// Rota: `GET /v1/checkout/appearance`
    #[inline]
    pub fn get_checkout_appearance(&self) -> Call<CheckoutAppearanceSettingDto> {
        Call::json(&self.0, Method::GET, "/v1/checkout/appearance", &[])
    }

    /// Por onde o código de posse sai neste tenant.
    ///
    /// Responde `email` para quem nunca configurou: é o comportamento de sempre, e
    /// não a ausência de configuração. O `whatsapp_template_id` sai como string
    /// vazia em vez de sumir do corpo, para que a tela separe "escolhi WhatsApp e
    /// falta o template" de "nunca escolhi nada".
    ///
    /// Rota: `GET /v1/checkout/code-channel`
    #[inline]
    pub fn get_code_channel(&self) -> Call<CodeChannelDto> {
        Call::json(&self.0, Method::GET, "/v1/checkout/code-channel", &[])
    }

    /// A configuração da página servida num domínio próprio. **Sem sessão.**
    ///
    /// Só responde a host verificado por exatamente um tenant; o resto é `404`.
    ///
    /// Rota: `GET /v1/checkout/public/host-config` (pública)
    #[inline]
    pub fn get_host_config(&self, host: &str) -> Call<HostConfigDto> {
        let mut call =
            Call::json(&self.0, Method::GET, "/v1/checkout/public/host-config", &[]).public();
        call.set_query("host", &host);
        call
    }

    /// Confere se a cesta publicada virou venda, e qual documento nasceu dela.
    ///
    /// É a ponte entre os dois lados do produto: o `resulting_receivable_id` e o
    /// `charge_id` ligam o endereço que o lojista publicou ao que o financeiro
    /// registrou. Sem ela, essa ligação exigiria varrer o contas a receber
    /// procurando o `external_ref` da cesta.
    ///
    /// - `id`: Snowflake da cesta
    ///
    /// Rota: `GET /v1/checkout/checkouts/{id}`
    #[inline]
    pub fn get_one(&self, id: &str) -> ops::GetOne {
        ops::GetOne(Call::json(
            &self.0,
            Method::GET,
            "/v1/checkout/checkouts/{id}",
            &[&id],
        ))
    }

    /// Diz se o tenant tem segredo de retorno, sem mostrá-lo.
    ///
    /// Responde `configured` e `rotated_at`. O segredo só aparece na rotação.
    ///
    /// Rota: `GET /v1/checkout/return-secret`
    #[inline]
    pub fn get_return_secret_status(&self) -> Call<ReturnSecretStatusDto> {
        Call::json(&self.0, Method::GET, "/v1/checkout/return-secret", &[])
    }

    /// Um formulário salvo que o escopo da sessão lê.
    ///
    /// Formulário de outro escopo responde 404, como se não existisse.
    ///
    /// - `id`: Id do formulário
    ///
    /// Rota: `GET /v1/checkout/forms/{id}`
    #[inline]
    pub fn get_saved_form(&self, id: &str) -> Call<SavedFormDto> {
        Call::json(&self.0, Method::GET, "/v1/checkout/forms/{id}", &[&id])
    }

    /// Manda um código de uso único ao canal **cadastrado** da pessoa da cesta.
    /// **Sem sessão.**
    ///
    /// 🚨 **Não recebe dado pessoal nenhum**, e essa ausência é a decisão: a cesta nominal já sabe de quem é o cadastro, então não há documento a
    /// submeter - e sem entrada não há o que correlacionar.
    ///
    /// - `token`: Token opaco da cesta
    ///
    /// Rota: `POST /v1/checkout/public/checkouts/{token}/identify` (pública)
    #[inline]
    pub fn identify_public(&self, token: &str, body: &IdentifyBody) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::POST,
            "/v1/checkout/public/checkouts/{token}/identify",
            &[&token],
        )
        .public();
        call.set_json(body);
        call
    }

    /// Emite o ticket que transfere a identificação já feita pelo lojista.
    ///
    /// É o lojista afirmando *"eu já autentiquei esta pessoa"*, e por isso a rota é
    /// autenticada como qualquer outra do produto.
    ///
    /// ⚠️ **A pessoa sai da CESTA, nunca do corpo**: não há `person_id` a mandar.
    /// Aceitá-lo deixaria o lojista abrir sessão identificada de qualquer pessoa do
    /// tenant sobre uma cesta que é de outra, e o cadastro de A apareceria para quem
    /// comprou como B.
    ///
    /// - `id`: Snowflake da cesta
    ///
    /// Rota: `POST /v1/checkout/checkouts/{id}/handoff-ticket`
    #[inline]
    pub fn issue_handoff_ticket(&self, id: &str) -> Call<HandoffTicketDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/checkout/checkouts/{id}/handoff-ticket",
            &[&id],
        )
    }

    /// **Sem sessão.**
    ///
    /// Existe porque as escritas públicas do Checkout (código de posse, lead e
    /// cupom) custam caro do lado de cá - sai e-mail ou WhatsApp para terceiro,
    /// grava-se contato, chama-se o motor de cupom - e nada do lado de lá. A prova
    /// inverte isso: o navegador paga alguns milhões de hashes por escrita, que o
    /// comprador não sente e a varredura automatizada sim.
    ///
    /// ⚠️ O desafio serve **uma vez** e vence em minutos. Resolver um e reusá-lo na
    /// escrita seguinte recusa igual a não ter resolvido nenhum.
    ///
    /// Rota: `POST /v1/checkout/public/challenge` (pública)
    #[inline]
    pub fn issue_pow_challenge(&self) -> Call<PowChallengeDto> {
        Call::json(&self.0, Method::POST, "/v1/checkout/public/challenge", &[]).public()
    }

    /// Lista as cestas do tenant, por keyset.
    ///
    /// É o que liga o produto ao próprio funil: sem ela, saber quais cestas existem
    /// dependia de guardar o id de cada uma no momento da criação.
    ///
    /// ⚠️ O filtro `expired` é **derivado** do prazo, nunca lido de
    /// uma coluna de status - é ele que sustenta a recuperação de venda, e checkout
    /// abandonado não deixa estado sujo para trás justamente porque nada nasceu
    /// antes do pagamento.
    ///
    /// Rota: `GET /v1/checkout/checkouts`
    #[inline]
    pub fn list(&self) -> ops::List {
        ops::List(Call::json(
            &self.0,
            Method::GET,
            "/v1/checkout/checkouts",
            &[],
        ))
    }

    /// Lista os termos ativos.
    ///
    /// Cada item traz a versão atual e se é o padrão.
    ///
    /// Rota: `GET /v1/checkout/terms`
    #[inline]
    pub fn list_checkout_terms(&self) -> Call<CheckoutTermsListDto> {
        Call::json(&self.0, Method::GET, "/v1/checkout/terms", &[])
    }

    /// Lista as chaves publicáveis do tenant.
    ///
    /// Traz prefixo, modo e datas; o valor inteiro nunca volta.
    ///
    /// Rota: `GET /v1/checkout/publishable-keys`
    #[inline]
    pub fn list_publishable_keys(&self) -> Call<CheckoutPublishableKeyListDto> {
        Call::json(&self.0, Method::GET, "/v1/checkout/publishable-keys", &[])
    }

    /// Os formulários salvos que o escopo da sessão lê.
    ///
    /// Os do próprio escopo e, numa sessão de organização, também os do tenant,
    /// marcados como `inherited`. A cesta usa um formulário salvo pelo `form_id` e
    /// copia o conteúdo na criação.
    ///
    /// Rota: `GET /v1/checkout/forms`
    #[inline]
    pub fn list_saved_forms(&self) -> Call<SavedFormListDto> {
        Call::json(&self.0, Method::GET, "/v1/checkout/forms", &[])
    }

    /// A fila do que ficou para trás.
    ///
    /// 🚨 Lista o que dói mais no produto: a cesta que foi **paga** e nunca virou
    /// venda. O estoque não baixou, não saiu documento e o lojista não vê pedido
    /// nenhum. Antes desta leitura o fato existia só num `error!` do log e numa
    /// série de métrica, e nenhuma das duas diz QUAIS cestas ficaram para trás.
    ///
    /// ⚠️ Só entra o que **não volta mais**: a cesta que falhou menos que o teto é
    /// retentada sozinha na rodada seguinte da varredura, e listá-la aqui encheria a
    /// fila de trabalho que não precisa de gente.
    ///
    /// Rota: `GET /v1/checkout/projections/stuck`
    #[inline]
    pub fn list_stuck_projections(&self) -> ops::ListStuckProjections {
        ops::ListStuckProjections(Call::json(
            &self.0,
            Method::GET,
            "/v1/checkout/projections/stuck",
            &[],
        ))
    }

    /// Os domínios do tenant, provados ou não.
    ///
    /// A lista é a allowlist de `return_url`: só o domínio com `verified_at` vale
    /// como destino de volta, e o não provado aparece aqui justamente para o
    /// lojista ver o que falta publicar no DNS.
    ///
    /// Rota: `GET /v1/checkout/domains`
    #[inline]
    pub fn list_tenant_domains(&self) -> Call<TenantDomainListDto> {
        Call::json(&self.0, Method::GET, "/v1/checkout/domains", &[])
    }

    /// Lista os destinos de webhook direto.
    ///
    /// Traz URL, eventos, descrição e datas; o segredo nunca volta.
    ///
    /// Rota: `GET /v1/checkout/webhooks`
    #[inline]
    pub fn list_webhook_endpoints(&self) -> Call<WebhookEndpointListDto> {
        Call::json(&self.0, Method::GET, "/v1/checkout/webhooks", &[])
    }

    /// Transforma a cesta em documento e emite o instrumento. **Sem sessão.**
    ///
    /// É aqui que a proposta vira dívida, e em nenhum momento antes. Chamar duas
    /// vezes devolve o mesmo instrumento: dois códigos vivos para uma dívida só
    /// seriam duas formas de pagá-la, e quem pagasse os dois só descobriria depois.
    ///
    /// ⚠️ **Toda recusa traz o MOTIVO no campo `code`**, e é nele que a
    /// tela ramifica: `error` é a classe (`validation` cobre método, cadastro e
    /// assinatura com a mesma palavra) e a `message` é prosa em inglês, que muda.
    /// Recusa do lado que emite é **desfecho** (`payer_data_rejected`, `422`);
    /// indisponibilidade é falha de **transporte** (`payment_unavailable`, `503`),
    /// e só esta última vale repetir.
    ///
    /// - `token`: Token opaco da cesta
    ///
    /// Rota: `POST /v1/checkout/public/checkouts/{token}/pay` (pública)
    #[inline]
    pub fn pay_public(&self, token: &str, body: &PayPublicCheckoutBody) -> ops::PayPublic {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/checkout/public/checkouts/{token}/pay",
            &[&token],
        )
        .public();
        call.set_json(body);
        ops::PayPublic(call)
    }

    /// Simula o cupom digitado e devolve o valor corrigido. **Sem sessão.**
    ///
    /// Existe porque quem digita um cupom precisa ver o valor novo **antes** de
    /// clicar em pagar. Nada é consumido aqui: simular mil vezes não gasta o cupom
    /// de ninguém, e o resgate de verdade acontece no pagamento, contra a cesta. A
    /// assimetria é deliberada - aqui nada foi prometido, e tirar a venda do ar por
    /// causa de um desconto trocaria o problema pequeno pelo grande. No pagamento,
    /// a tela já mostrou um total menor, e aí cobrar o cheio em silêncio é o erro
    /// caro.
    ///
    /// - `token`: Token opaco da cesta
    ///
    /// Rota: `POST /v1/checkout/public/checkouts/{token}/coupon` (pública)
    #[inline]
    pub fn preview_coupon_public(
        &self,
        token: &str,
        body: &PreviewCouponBody,
    ) -> Call<CouponPreviewDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/checkout/public/checkouts/{token}/coupon",
            &[&token],
        )
        .public();
        call.set_json(body);
        call
    }

    /// Cota as parcelas do cartão sobre o total da cesta. **Sem sessão**.
    ///
    /// O valor sai da cesta (linhas, ofertas marcadas, cupom, frete), nunca do
    /// corpo: deixar a página mandar o valor seria deixar quem paga escolher sobre
    /// quanto o parcelamento é calculado. A conta (política do lojista, adquirente,
    /// repasse da taxa) é do módulo financeiro.
    ///
    /// - `token`: Token opaco da cesta
    ///
    /// Rota: `POST /v1/checkout/public/checkouts/{token}/installments` (pública)
    #[inline]
    pub fn quote_installments_public(
        &self,
        token: &str,
        body: &QuoteInstallmentsBody,
    ) -> Call<CheckoutInstallmentQuoteDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/checkout/public/checkouts/{token}/installments",
            &[&token],
        )
        .public();
        call.set_json(body);
        call
    }

    /// Cota o total da cesta em cada meio de pagamento. **Sem sessão**.
    ///
    /// Mesmo corpo da cotação de parcelas: o valor sai da cesta (linhas, ofertas
    /// marcadas, cupom, frete), nunca da página. O desconto por meio (Pix 10% off,
    /// a cada R$ 100 R$ 10 off) é regra do lojista no módulo financeiro.
    ///
    /// - `token`: Token opaco da cesta
    ///
    /// Rota: `POST /v1/checkout/public/checkouts/{token}/payment-offer` (pública)
    #[inline]
    pub fn quote_payment_offer_public(
        &self,
        token: &str,
        body: &QuoteInstallmentsBody,
    ) -> Call<CheckoutPaymentOfferDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/checkout/public/checkouts/{token}/payment-offer",
            &[&token],
        )
        .public();
        call.set_json(body);
        call
    }

    /// Cota o frete da cesta para o CEP digitado. **Sem sessão**.
    ///
    /// O que passa por aqui é outra coisa: a cotação
    /// sai pelo **token de uma cesta**, com origem e volume já congelados por quem a
    /// publicou, e quem chega só diz para onde.
    ///
    /// ⚠️ **Cotar de novo apaga a escolha anterior**: a opção velha pertence a uma
    /// cotação velha, com outro destino e outro preço. Mantê-la deixaria a cesta
    /// cobrando o frete do CEP antigo depois de o comprador corrigir o endereço, e o
    /// erro só apareceria na etiqueta.
    ///
    /// - `token`: Token opaco da cesta
    ///
    /// Rota: `POST /v1/checkout/public/checkouts/{token}/shipping/quotes` (pública)
    #[inline]
    pub fn quote_shipping_public(
        &self,
        token: &str,
        body: &QuoteShippingBody,
    ) -> Call<ShippingQuoteDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/checkout/public/checkouts/{token}/shipping/quotes",
            &[&token],
        )
        .public();
        call.set_json(body);
        call
    }

    /// Registra o domínio do lojista e devolve o desafio a publicar.
    ///
    /// ⚠️ **Repetir devolve o MESMO desafio**, e é deliberado: sortear um valor novo
    /// invalidaria o TXT que o lojista já publicou, e a verificação passaria a
    /// falhar por causa da nossa rotação em vez do DNS dele.
    ///
    /// Rota: `POST /v1/checkout/domains`
    #[inline]
    pub fn register_tenant_domain(&self, body: &RegisterDomainBody) -> Call<TenantDomainDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/checkout/domains", &[]);
        call.set_json(body);
        call
    }

    /// Tira o domínio da lista.
    ///
    /// ⚠️ **Vale para a próxima criação**: a `return_url` que já foi congelada numa
    /// cesta continua como está, porque reescrevê-la mudaria um endereço que já
    /// circulou.
    ///
    /// - `id`: Id do domínio
    ///
    /// Rota: `DELETE /v1/checkout/domains/{id}`
    #[inline]
    pub fn remove_tenant_domain(&self, id: &str) -> Call<()> {
        Call::empty(&self.0, Method::DELETE, "/v1/checkout/domains/{id}", &[&id])
    }

    /// A página de pagamento conta um erro que só aconteceu no navegador
    /// : o cartão que o PSP não tokenizou, o 3DS que falhou, a tela que
    /// quebrou. **Sem sessão.** Vira evento de log com a cesta e o tenant
    /// (`target = "checkout.client_error"` no OpenObserve) e nada é gravado.
    ///
    /// 🚨 Só vocabulário fechado: o serviço reduz cada parte a slug e descarta o
    /// resto, então texto livre ou valor digitado nunca chegam ao log.
    ///
    /// - `token`: Token opaco da cesta
    ///
    /// Rota: `POST /v1/checkout/public/checkouts/{token}/client-errors` (pública)
    #[inline]
    pub fn report_client_error_public(
        &self,
        token: &str,
        body: &ReportClientErrorBody,
    ) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::POST,
            "/v1/checkout/public/checkouts/{token}/client-errors",
            &[&token],
        )
        .public();
        call.set_json(body);
        call
    }

    /// Troca chave publicável + `client_secret` pelo token da cesta. **Sem sessão.**
    ///
    /// 🚨 É o que deixa o SDK abrir a cesta no site do integrador sem expor a
    /// chave de API: a chave publicável sozinha não abre nada, e o `client_secret`
    /// sozinho também não; e os dois só valem vindos de um domínio provado.
    ///
    /// Rota: `POST /v1/checkout/public/sessions` (pública)
    #[inline]
    pub fn resolve_checkout_session(
        &self,
        body: &CheckoutSessionBody,
        origin: &str,
    ) -> Call<CheckoutSessionDto> {
        let mut call =
            Call::json(&self.0, Method::POST, "/v1/checkout/public/sessions", &[]).public();
        call.set_json(body);
        call.set_header("origin", origin);
        call
    }

    /// Resolve o token da cesta e devolve o que há para comprar. **Sem sessão.**
    ///
    /// É também o mecanismo de acompanhamento: depois de pagar um PIX, a tela relê
    /// esta rota até o status virar `paid`. Quem grava esse desfecho é o webhook do
    /// adquirente, nunca a tela.
    ///
    /// - `token`: Token opaco da cesta
    ///
    /// Rota: `GET /v1/checkout/public/checkouts/{token}` (pública)
    #[inline]
    pub fn resolve_public(&self, token: &str) -> Call<PublicCheckoutDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/checkout/public/checkouts/{token}",
            &[&token],
        )
        .public()
    }

    /// Empurra uma cesta parada de volta para a fila da varredura.
    ///
    /// Zera o orçamento de tentativas e solta a reivindicação. ⚠️ **Não projeta na
    /// hora**: projetar são três chamadas remotas ao `catalog`, e fazê-las dentro
    /// desta requisição devolveria um timeout em vez de uma resposta, justamente no
    /// caso em que o vizinho está com problema. A varredura já sabe fazer isso com
    /// concessão, lote e prazo.
    ///
    /// - `id`: Snowflake da cesta
    ///
    /// Rota: `POST /v1/checkout/projections/{id}/retry`
    #[inline]
    pub fn retry_projection(&self, id: &str, body: &RetryProjectionBody) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::POST,
            "/v1/checkout/projections/{id}/retry",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Tira a cesta do ar.
    ///
    /// É a saída para o endereço que vazou e para o preço errado, que a cesta
    /// congelada torna inalterável: não se edita, revoga-se e cria-se outra.
    ///
    /// ⚠️ Revogar cesta **já paga** é recusado: depois do pagamento o que existe é
    /// título e assinatura, e desfazê-los é estorno, com movimento de dinheiro e
    /// documento fiscal.
    ///
    /// - `id`: Snowflake da cesta
    ///
    /// Rota: `POST /v1/checkout/checkouts/{id}/revoke`
    #[inline]
    pub fn revoke(&self, id: &str, body: &RevokeCheckoutBody) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::POST,
            "/v1/checkout/checkouts/{id}/revoke",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Revoga a chave publicável: a sessão do SDK deixa de abrir na hora.
    ///
    /// Idempotente: revogar de novo responde `204`. Chave de outro tenant é `404`.
    ///
    /// - `id`: Id da chave
    ///
    /// Rota: `POST /v1/checkout/publishable-keys/{id}/revoke`
    #[inline]
    pub fn revoke_publishable_key(&self, id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::POST,
            "/v1/checkout/publishable-keys/{id}/revoke",
            &[&id],
        )
    }

    /// Gera ou gira o segredo do retorno assinado.
    ///
    /// O segredo novo (`rs_…`) volta só nesta resposta e invalida o anterior na
    /// hora. Guardado cifrado.
    ///
    /// Rota: `POST /v1/checkout/return-secret/rotate`
    #[inline]
    pub fn rotate_return_secret(&self) -> Call<ReturnSecretRotatedDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/checkout/return-secret/rotate",
            &[],
        )
    }

    /// Troca o cartão de TESTE digitado na página pelo token de sandbox.
    /// **Sem sessão**, e só fora de produção.
    ///
    /// Na página o campo do cartão é do adquirente e o CVV nunca chega até nós:
    /// o cartão canônico cujo CVV escolhe o desfecho seria inexpressável ali.
    /// Onde há sandbox (`card-key` com `sandbox = true`), a página desenha campos
    /// próprios e tokeniza por aqui. O corpo e a resposta são os de
    /// `POST /v1/pay/sandbox/card-tokens`, e a tabela é a de
    /// `GET /v1/pay/sandbox/cards`: o tokenizador é o mesmo.
    ///
    /// ⚠️ Só PAN do catálogo é aceito, e a recusa não repete o número: sem a lista
    /// branca, uma rota anônima com campo de cartão viraria coleta de cartão real.
    ///
    /// - `token`: Token opaco da cesta
    ///
    /// Rota: `POST /v1/checkout/public/checkouts/{token}/sandbox-card-token` (pública)
    #[inline]
    pub fn sandbox_card_token_public(
        &self,
        token: &str,
        body: &IssueSandboxCardTokenBody,
    ) -> Call<SandboxCardTokenDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/checkout/public/checkouts/{token}/sandbox-card-token",
            &[&token],
        )
        .public();
        call.set_json(body);
        call
    }

    /// Grava a aparência da página de pagamento no escopo da sessão.
    ///
    /// ⚠️ Layout e paleta juntos, sempre: cada paleta foi conferida em contraste
    /// contra cada layout, e aceitar só um deixaria o outro vir do domínio. A
    /// identidade é opcional campo a campo, e o que faltar volta ao padrão: a
    /// gravação é a escolha inteira, e não um remendo da anterior.
    ///
    /// Rota: `PUT /v1/checkout/appearance`
    #[inline]
    pub fn set_checkout_appearance(
        &self,
        body: &SetCheckoutAppearanceBody,
    ) -> Call<CheckoutAppearanceSettingDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/checkout/appearance", &[]);
        call.set_json(body);
        call
    }

    /// Grava a logo da loja no escopo da sessão.
    ///
    /// O base64 é decodificado na chegada; o tipo e o teto são conferidos no
    /// serviço, que lê o tipo dos primeiros bytes. SVG não é aceito: é documento
    /// com script, e não imagem.
    ///
    /// Rota: `PUT /v1/checkout/appearance/logo`
    #[inline]
    pub fn set_checkout_logo(
        &self,
        body: &SetCheckoutLogoBody,
    ) -> Call<CheckoutAppearanceSettingDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/checkout/appearance/logo", &[]);
        call.set_json(body);
        call
    }

    /// Grava a medição da loja no escopo da sessão.
    ///
    /// 🚨 Só ids, conferidos no serviço: nunca script. A linha do escopo vale
    /// inteira; um id vazio aqui não herda o do tenant.
    ///
    /// Rota: `PUT /v1/checkout/appearance/tracking`
    #[inline]
    pub fn set_checkout_tracking(
        &self,
        body: &SetCheckoutTrackingBody,
    ) -> Call<CheckoutAppearanceSettingDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/checkout/appearance/tracking",
            &[],
        );
        call.set_json(body);
        call
    }

    /// Grava por onde o código de posse sai neste tenant.
    ///
    /// ⚠️ **WhatsApp sem template aprovado é recusado aqui**, com o lojista ainda na
    /// chamada: aceitar deixaria a descoberta para o primeiro comprador que tentasse
    /// entrar, e o sintoma dele seria um código que nunca chega.
    ///
    /// Rota: `PUT /v1/checkout/code-channel`
    #[inline]
    pub fn set_code_channel(&self, body: &SetCodeChannelBody) -> Call<CodeChannelDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/checkout/code-channel", &[]);
        call.set_json(body);
        call
    }

    /// Torna estes termos o padrão do tenant.
    ///
    /// O padrão vale para cestas criadas sem `terms_id`.
    ///
    /// - `id`: Id dos termos
    ///
    /// Rota: `POST /v1/checkout/terms/{id}/default`
    #[inline]
    pub fn set_default_checkout_terms(&self, id: &str) -> Call<CheckoutTermsDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/checkout/terms/{id}/default",
            &[&id],
        )
    }

    /// Monta a URL de retorno assinada. **Sem sessão.**
    ///
    /// Devolve `{url}` com `checkout_id`, `status`, `ts` e `sig`.
    /// `paid` só sai com a cesta paga.
    ///
    /// - `token`: Token opaco da cesta
    ///
    /// Rota: `POST /v1/checkout/public/checkouts/{token}/return` (pública)
    #[inline]
    pub fn sign_checkout_return(
        &self,
        token: &str,
        body: &CheckoutReturnBody,
    ) -> Call<CheckoutReturnDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/checkout/public/checkouts/{token}/return",
            &[&token],
        )
        .public();
        call.set_json(body);
        call
    }

    /// Edita os termos: cria a versão seguinte. Cestas já criadas mantêm a delas.
    ///
    /// Cestas já criadas mantêm a versão que congelaram.
    ///
    /// - `id`: Id dos termos
    ///
    /// Rota: `PUT /v1/checkout/terms/{id}`
    #[inline]
    pub fn update_checkout_terms(
        &self,
        id: &str,
        body: &UpdateCheckoutTermsBody,
    ) -> Call<CheckoutTermsDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/checkout/terms/{id}", &[&id]);
        call.set_json(body);
        call
    }

    /// Substitui um formulário do escopo da sessão.
    ///
    /// ⚠️ Cesta já publicada guardou a cópia dela e não muda.
    ///
    /// - `id`: Id do formulário
    ///
    /// Rota: `PUT /v1/checkout/forms/{id}`
    #[inline]
    pub fn update_saved_form(&self, id: &str, body: &SavedFormBody) -> Call<SavedFormDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/checkout/forms/{id}", &[&id]);
        call.set_json(body);
        call
    }

    /// Confere o código e abre a sessão identificada. **Sem sessão.**
    ///
    /// A sessão volta **no corpo**, e isso é deliberado: a página do
    /// pagador é servida de outra origem, e um cookie da nossa não seria lido por
    /// ela. Guarde o token em memória.
    ///
    /// ⚠️ A sessão é uma **capacidade de uma cesta**: vale para aquele checkout,
    /// aquela pessoa e aquele tenant, por 3 horas absolutas. Ela não lista, não
    /// busca e não altera cadastro, e não vira sessão de operador em lugar nenhum.
    ///
    /// - `token`: Token opaco da cesta
    ///
    /// Rota: `POST /v1/checkout/public/checkouts/{token}/identify/verify` (pública)
    #[inline]
    pub fn verify_identity_public(
        &self,
        token: &str,
        body: &VerifyIdentityBody,
    ) -> Call<IdentifiedSessionDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/checkout/public/checkouts/{token}/identify/verify",
            &[&token],
        )
        .public();
        call.set_json(body);
        call
    }

    /// Consulta o TXT e, achando o desafio, prova a posse.
    ///
    /// 🚨 **DNS fora e registro ausente saem como `outcome`, com `200`**, e não como
    /// erro: o lojista não pode consertar a nossa infraestrutura, e um `500` o
    /// mandaria abrir chamado conosco para corrigir o DNS dele.
    ///
    /// ⚠️ Há **janela mínima entre consultas** (`too_soon`): sem ela, um botão
    /// repetido na tela faria a nossa infraestrutura consultar a zona de terceiro em
    /// rajada.
    ///
    /// - `id`: Id do domínio
    ///
    /// Rota: `POST /v1/checkout/domains/{id}/verify`
    #[inline]
    pub fn verify_tenant_domain(&self, id: &str) -> Call<TenantDomainCheckDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/checkout/domains/{id}/verify",
            &[&id],
        )
    }
}
