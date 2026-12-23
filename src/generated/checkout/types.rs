//! Tipos do módulo `checkout`.
// Gerado por scripts/generate.ts. Não edite.

use crate::generated::shared::{CardChallengeDto, PowSolutionBody};
use crate::types::{Nullable, Secret, string_enum};
use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Corpo de `POST /v1/checkout/public/checkouts/{token}/lead`. Não há documento, endereço nem cartão aqui de
/// propósito: o lead precisa de por onde chamar a pessoa de volta, e o cadastro
/// de verdade nasce no pagamento, conferido por quem emite a cobrança.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CaptureLeadBody {
    /// 🚨 A pessoa marcou que aceita ser procurada sobre esta compra.
    ///
    /// ⚠️ `false` é **recusa** (`consent_required`), nunca descarte silencioso:
    /// responder "aceito" sem guardar faria a página acreditar que o contato
    /// está lá, e a cesta abandonada seguiria sem ninguém a quem avisar.
    pub consent: bool,
    /// O texto que a página exibiu ao pedir o consentimento, como ela o exibiu.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub consent_text: Option<String>,
    /// E-mail digitado. Vazio é legítimo **se** houver telefone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Nome, como a pessoa o escreveu. Vazio é legítimo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Código do país do telefone (ex.: `+55`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone_country_code: Option<String>,
    /// Número do telefone. Vazio é legítimo **se** houver e-mail.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// A prova de trabalho desta escrita.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub pow: Nullable<PowSolutionBody>,
}

impl CaptureLeadBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(consent: bool) -> Self {
        Self {
            consent,
            consent_text: None,
            email: None,
            name: None,
            phone_country_code: None,
            phone_number: None,
            pow: Nullable::Absent,
        }
    }

    /// Preenche `consent_text`.
    #[must_use]
    #[inline]
    pub fn consent_text(mut self, consent_text: impl Into<String>) -> Self {
        self.consent_text = Some(consent_text.into());
        self
    }

    /// Preenche `email`.
    #[must_use]
    #[inline]
    pub fn email(mut self, email: impl Into<String>) -> Self {
        self.email = Some(email.into());
        self
    }

    /// Preenche `name`.
    #[must_use]
    #[inline]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Preenche `phone_country_code`.
    #[must_use]
    #[inline]
    pub fn phone_country_code(mut self, phone_country_code: impl Into<String>) -> Self {
        self.phone_country_code = Some(phone_country_code.into());
        self
    }

    /// Preenche `phone_number`.
    #[must_use]
    #[inline]
    pub fn phone_number(mut self, phone_number: impl Into<String>) -> Self {
        self.phone_number = Some(phone_number.into());
        self
    }

    /// Preenche `pow`.
    #[must_use]
    #[inline]
    pub fn pow(mut self, pow: impl Into<Nullable<PowSolutionBody>>) -> Self {
        self.pow = pow.into();
        self
    }
}

/// Pedido da chave de tokenização para um número de parcelas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CardKeyBody {
    /// Ofertas marcadas até agora: entram no valor, como no pagamento.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accepted_bumps: Option<Vec<i32>>,
    /// Cupom digitado, quando há. Exige `pow`, como a prévia do cupom.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub coupon_code: Nullable<String>,
    /// Parcelas escolhidas (1 = à vista).
    pub installments: i32,
    /// Prova de trabalho, só com cupom.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub pow: Nullable<PowSolutionBody>,
}

impl CardKeyBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(installments: i32) -> Self {
        Self {
            installments,
            accepted_bumps: None,
            coupon_code: Nullable::Absent,
            pow: Nullable::Absent,
        }
    }

    /// Preenche `accepted_bumps`.
    #[must_use]
    #[inline]
    pub fn accepted_bumps(
        mut self,
        accepted_bumps: impl IntoIterator<Item = impl Into<i32>>,
    ) -> Self {
        self.accepted_bumps = Some(accepted_bumps.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `coupon_code`.
    #[must_use]
    #[inline]
    pub fn coupon_code(mut self, coupon_code: impl Into<Nullable<String>>) -> Self {
        self.coupon_code = coupon_code.into();
        self
    }

    /// Preenche `pow`.
    #[must_use]
    #[inline]
    pub fn pow(mut self, pow: impl Into<Nullable<PowSolutionBody>>) -> Self {
        self.pow = pow.into();
        self
    }
}

/// Um layout pronto, uma paleta fechada e a identidade por cima.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CheckoutAppearanceDto {
    /// A cor da marca, `#rrggbb` minúsculo, ou `null` para valer a paleta.
    pub brand_color: Option<String>,
    /// `retos`, `suaves` ou `redondos`.
    pub corners: CheckoutCorners,
    /// `padrao`, `neutra`, `geometrica` ou `classica`.
    pub font: CheckoutFont,
    /// `bilhete`, `vitrine` ou `direto`.
    pub layout: CheckoutLayout,
    /// `auto` (segue o aparelho), `claro` ou `escuro`.
    pub mode: CheckoutMode,
    /// `floresta`, `oceano`, `ameixa`, `ambar` ou `grafite`. Com `brand_color`,
    /// a página gera a paleta da marca e esta fica de reserva.
    pub palette: CheckoutPalette,
    /// A versão do motor de template que desenha esta escolha,
    /// `maior.menor`, sempre presente. A escolha gravada antes da versão lê
    /// `1.0`, o motor antigo.
    pub template_version: String,
    /// Os tokens de design, sempre presentes: o que não foi
    /// escolhido vem no padrão.
    pub tokens: CheckoutAppearanceTokensDto,
}

/// A escolha do escopo da sessão, como o painel precisa ver.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CheckoutAppearanceSettingDto {
    /// O que a cesta deste escopo usa de fato: a escolha dele ou a do tenant.
    /// `null` quando ninguém escolheu e a página segue o domínio.
    pub effective: Option<CheckoutAppearanceDto>,
    /// A logo que a cesta deste escopo mostra: a dele ou a do tenant.
    pub effective_logo: Option<CheckoutLogoDto>,
    /// A medição que a cesta deste escopo carrega: a dele ou a do tenant.
    pub effective_tracking: Option<CheckoutTrackingDto>,
    /// O que este escopo escolheu. `null` quando ele herda.
    pub own: Option<CheckoutAppearanceDto>,
    /// A logo que este escopo gravou. `null` quando ele herda.
    pub own_logo: Option<CheckoutLogoDto>,
    /// A medição que este escopo gravou. `null` quando ele herda.
    pub own_tracking: Option<CheckoutTrackingDto>,
    /// A versão do motor que a cesta deste escopo usa: a de
    /// `effective`, ou `1.0` (o motor antigo) quando ninguém escolheu.
    pub template_version: String,
}

/// Os tokens de design na escrita. Campo ausente, `null` ou
/// vazio vale o padrão; palavra fora da lista é recusada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct CheckoutAppearanceTokensBody {
    /// `plain` (o padrão), `subtle` ou `brand`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub background: Nullable<CheckoutBackground>,
    /// `none`, `small`, `medium` (o padrão), `large` ou `pill`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub button_radius: Nullable<CheckoutButtonRadius>,
    /// `pay` (o padrão), `buy`, `confirm`, `donate` ou `subscribe`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub button_text: Nullable<CheckoutButtonText>,
    /// A imagem de capa: `https`, sem credencial, host público, até 2048
    /// caracteres. Ausente ou `null`: sem capa.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cover_image_url: Nullable<String>,
    /// `compact`, `regular` (o padrão) ou `relaxed`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub spacing: Nullable<CheckoutSpacing>,
}

impl CheckoutAppearanceTokensBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            background: Nullable::Absent,
            button_radius: Nullable::Absent,
            button_text: Nullable::Absent,
            cover_image_url: Nullable::Absent,
            spacing: Nullable::Absent,
        }
    }

    /// Preenche `background`.
    #[must_use]
    #[inline]
    pub fn background(mut self, background: impl Into<Nullable<CheckoutBackground>>) -> Self {
        self.background = background.into();
        self
    }

    /// Preenche `button_radius`.
    #[must_use]
    #[inline]
    pub fn button_radius(
        mut self,
        button_radius: impl Into<Nullable<CheckoutButtonRadius>>,
    ) -> Self {
        self.button_radius = button_radius.into();
        self
    }

    /// Preenche `button_text`.
    #[must_use]
    #[inline]
    pub fn button_text(mut self, button_text: impl Into<Nullable<CheckoutButtonText>>) -> Self {
        self.button_text = button_text.into();
        self
    }

    /// Preenche `cover_image_url`.
    #[must_use]
    #[inline]
    pub fn cover_image_url(mut self, cover_image_url: impl Into<Nullable<String>>) -> Self {
        self.cover_image_url = cover_image_url.into();
        self
    }

    /// Preenche `spacing`.
    #[must_use]
    #[inline]
    pub fn spacing(mut self, spacing: impl Into<Nullable<CheckoutSpacing>>) -> Self {
        self.spacing = spacing.into();
        self
    }
}

/// Os tokens de design da página, todos em lista fechada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CheckoutAppearanceTokensDto {
    /// `plain` (o padrão), `subtle` ou `brand`.
    pub background: CheckoutBackground,
    /// `none`, `small`, `medium` (o padrão), `large` ou `pill`.
    pub button_radius: CheckoutButtonRadius,
    /// `pay` (o padrão), `buy`, `confirm`, `donate` ou `subscribe`: a chave,
    /// e não o texto; a página traduz.
    pub button_text: CheckoutButtonText,
    /// A imagem de capa, `https` público, ou `null` para não ter capa.
    pub cover_image_url: Option<String>,
    /// `compact`, `regular` (o padrão) ou `relaxed`.
    pub spacing: CheckoutSpacing,
}

string_enum! {
    /// Fundo da página: só documenta os valores, o fio é texto.
    pub enum CheckoutBackground {
        Plain = "plain",
        Subtle = "subtle",
        Brand = "brand",
    }
}

string_enum! {
    /// Raio do botão de pagar: só documenta os valores, o fio é texto.
    pub enum CheckoutButtonRadius {
        None = "none",
        Small = "small",
        Medium = "medium",
        Large = "large",
        Pill = "pill",
    }
}

string_enum! {
    /// O texto do botão de pagar, em chave: a página traduz; só
    /// documenta os valores, o fio é texto.
    pub enum CheckoutButtonText {
        Pay = "pay",
        Buy = "buy",
        Confirm = "confirm",
        Donate = "donate",
        Subscribe = "subscribe",
    }
}

/// O cartão como a página anônima o entrega.
///
/// 🚨 **Não existe campo de número de cartão, e é isso que mantém a plataforma
/// fora do escopo caro da norma.** O navegador tokeniza direto no adquirente
/// com a chave de `GET.../card-key`, e o que chega aqui é um token de uso
/// único. Um campo que o servidor "ignorasse" ainda chegaria ao servidor e
/// ainda passaria por log de acesso: o que não existe não vaza.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CheckoutCardBody {
    /// Token de uso único devolvido pelo SDK do adquirente.
    pub card_token: Secret,
    /// Parcelas escolhidas entre as de `POST.../installments`.
    /// Ausente = à vista. Número fora das opções volta `422`
    /// `installments_not_offered` antes de qualquer cobrança.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub installments: Nullable<i32>,
    /// O `provider_code` da chave com que o cartão foi tokenizado. A emissão
    /// fica presa a esse adquirente; ausente, roteia sem ele.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub provider_code: Nullable<String>,
}

impl CheckoutCardBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(card_token: impl Into<Secret>) -> Self {
        Self {
            card_token: card_token.into(),
            installments: Nullable::Absent,
            provider_code: Nullable::Absent,
        }
    }

    /// Preenche `installments`.
    #[must_use]
    #[inline]
    pub fn installments(mut self, installments: impl Into<Nullable<i32>>) -> Self {
        self.installments = installments.into();
        self
    }

    /// Preenche `provider_code`.
    #[must_use]
    #[inline]
    pub fn provider_code(mut self, provider_code: impl Into<Nullable<String>>) -> Self {
        self.provider_code = provider_code.into();
        self
    }
}

string_enum! {
    /// Operação do cartão da cesta: só documenta os valores, o fio é texto.
    pub enum CheckoutCardOperation {
        AuthAndCapture = "auth_and_capture",
        AuthOnly = "auth_only",
    }
}

string_enum! {
    /// Canal do código de posse: só documenta os valores, o fio é texto.
    pub enum CheckoutCodeChannel {
        Email = "email",
        Whatsapp = "whatsapp",
    }
}

string_enum! {
    /// Cantos da página de pagamento: só documenta os valores, o fio é texto.
    pub enum CheckoutCorners {
        Retos = "retos",
        Suaves = "suaves",
        Redondos = "redondos",
    }
}

string_enum! {
    /// Até quando o desconto da campanha vale: só documenta os valores, o fio é texto.
    pub enum CheckoutCouponScope {
        FirstCycle = "first_cycle",
        NCycles = "n_cycles",
        UntilDate = "until_date",
        Forever = "forever",
    }
}

/// Corpo de `POST /v1/checkout/publishable-keys`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CheckoutCreatePublishableKeyBody {
    /// `live` (`pk_live_…`, abre cestas reais) ou `test` (`pk_test_…`, abre
    /// só cestas criadas pela chave de API `test_`).
    pub mode: PublishableKeyMode,
    /// Rótulo para o lojista reconhecer a chave (1 a 80 caracteres).
    pub name: String,
}

impl CheckoutCreatePublishableKeyBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(mode: PublishableKeyMode, name: impl Into<String>) -> Self {
        Self {
            mode,
            name: name.into(),
        }
    }
}

string_enum! {
    /// Criptomoeda da cobrança: só documenta os valores, o fio é texto.
    pub enum CheckoutCryptoAsset {
        Xmr = "XMR",
        Btc = "BTC",
        Ltc = "LTC",
        Doge = "DOGE",
    }
}

string_enum! {
    /// Andamento do pagamento em cripto: só documenta os valores, o fio é texto.
    pub enum CheckoutCryptoProgress {
        Awaiting = "awaiting",
        Detected = "detected",
        Partial = "partial",
        Paid = "paid",
        Expired = "expired",
        Closed = "closed",
    }
}

/// A cesta como o **lojista** a vê.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CheckoutDto {
    /// Instante em que a varredura marcou a cesta como abandonada (RFC3339; `null` = nunca). Continua preenchido depois de paga: a cesta
    /// recuperada é a que tem as duas datas.
    pub abandoned_at: Option<DateTime<Utc>>,
    /// Se a página oferece o campo de cupom ao comprador.
    pub accepts_coupon: bool,
    /// Métodos oferecidos ao pagador.
    pub allowed_methods: Vec<CheckoutMethodName>,
    /// Cupom que o PAGADOR digitou e que o pagamento resgatou (vazio
    /// = cesta sem cupom digitado, ou ainda não paga). Este é o desconto de uma compra só, decidido
    /// na tela pública.
    pub applied_coupon_code: String,
    /// Quanto esse cupom abateu (decimal em texto; vazio = nenhum).
    ///
    /// ⚠️ O `items_total` continua sendo o valor **cheio**: o bruto e o líquido
    /// são duas perguntas diferentes, e é a subtração que explica por que o
    /// título nasceu menor que a soma das linhas.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub applied_coupon_discount: Option<Decimal>,
    /// Para onde o botão "voltar à loja" leva quem desiste (vazio = nenhum).
    pub cancel_url: String,
    /// Categoria de lançamento do título (vazio = nenhuma).
    pub category_id: String,
    /// Cobrança emitida pelo pagamento (vazio = nenhuma ainda).
    ///
    /// ⚠️ Sai da coluna da cesta, e não de uma varredura do título: com o
    /// `pay` do outro lado de uma chamada de rede, "a cobrança mais recente
    /// do título" não é resposta idempotente, e uma retentativa depois de uma
    /// resposta perdida emitiria um segundo código de barras. E só existe aqui
    /// - a vista anônima publica o instrumento e jamais o id da cobrança.
    pub charge_id: String,
    /// O segredo da cesta para a sessão do SDK, `cs_` + 64 hex.
    /// 🚨 Vem **só na criação** (o banco guarda o hash); nas leituras, `null`.
    /// Vai para o front do integrador, que o troca pelo token com a chave
    /// publicável em `POST /v1/checkout/public/sessions`.
    pub client_secret: Option<Secret>,
    /// Instante em que a cesta virou documento (RFC3339; `null` = ainda não).
    ///
    /// ⚠️ Não é "quando o dinheiro entrou": o boleto emitido aqui é pago dias
    /// depois, e quem sabe disso é o título.
    pub consumed_at: Option<DateTime<Utc>>,
    /// Código da campanha repassada à adesão (vazio = sem cupom).
    pub coupon_code: String,
    /// Ciclos cobertos (`0` fora de `n_cycles`).
    pub coupon_cycles: i32,
    /// Alcance do desconto (vazio = sem cupom).
    pub coupon_scope: String,
    /// Data final (`AAAA-MM-DD`; `null` fora de `until_date`).
    pub coupon_until: Option<NaiveDate>,
    /// Criação (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Moeda ISO 4217.
    pub currency: String,
    /// Carteira que recebe.
    pub destination_wallet_id: String,
    /// Prazo do título criado pelo pagamento, em dias.
    pub due_in_days: i32,
    /// Prazo próprio da cesta (RFC3339; `null` = sem prazo).
    pub expires_at: Option<DateTime<Utc>>,
    /// O **formulário** publicado, na forma canônica. Ausente =
    /// a cesta só tem a ficha.
    pub form: Option<Map<String, Value>>,
    /// As **respostas** do comprador aos campos que não são cadastro
    /// (`birth_date`, `custom.*`), conferidas contra o formulário. Ausente =
    /// ninguém respondeu ainda.
    ///
    /// 🚨 Dado pessoal: sai só aqui, na leitura do lojista.
    pub form_answers: Option<Map<String, Value>>,
    /// De qual formulário salvo a cesta copiou `form`. Ausente =
    /// formulário inline ou nenhum.
    pub form_id: Option<String>,
    /// Snowflake da cesta.
    pub id: String,
    /// Linhas congeladas.
    pub items: Vec<CheckoutItemDto>,
    /// Soma das linhas (decimal em texto), sem o plano.
    #[serde(with = "crate::wire::exact")]
    pub items_total: Decimal,
    /// `false` = cesta de TESTE: criada por chave `test_`,
    /// pagamento simulado, nunca vira título, venda nem lançamento.
    pub livemode: bool,
    /// Idioma da página: `pt-BR`, `en-US` ou `es-ES`.
    pub locale: String,
    /// Teto de parcelas da venda. Ausente = a cesta não limita.
    pub max_installments: Option<i32>,
    /// Operação do cartão: `auth_and_capture` ou `auth_only`.
    pub operation_type: CheckoutCardOperation,
    /// Organização dona (vazio = escopo tenant).
    pub organization_id: String,
    /// Id do registro de origem (vazio = cesta avulsa).
    pub origin_id: String,
    /// Módulo que originou a cesta (vazio = cesta avulsa).
    pub origin_module: String,
    /// Nome de quem cobra, congelado na criação (vazio = não resolvido).
    pub payee_display_name: String,
    /// A **ficha** publicada com a cesta, na ordem de exibição.
    pub payer_form: Vec<CheckoutFormFieldDto>,
    /// Pagador conhecido (vazio = cesta aberta).
    pub person_id: String,
    /// Plano assinado junto (vazio = cesta só de itens).
    pub plan_id: String,
    /// Pedido de venda que passou a existir (vazio fora de `projected`).
    pub projected_order_id: String,
    /// Por que não virou venda, ou em que etapa a projeção falhou (vazio em
    /// `pending` e em `projected`).
    pub projection_reason: String,
    /// Desfecho da projeção em venda: `pending`, `projected`, `skipped` ou
    /// `failed`.
    ///
    /// 🚨 **`skipped` e `failed` não são a mesma coisa.** `skipped` é terminal
    /// e legítimo (a cesta é uma cobrança avulsa, não uma venda de mercadoria);
    /// `failed` é transitório e pede gente. Lê-los como um "não projetado" só
    /// faria a mensalidade normal parecer defeito.
    pub projection_state: CheckoutProjectionState,
    /// O endereço que o comprador abre, já composto.
    ///
    /// ⚠️ **Vazio quando a base da página do comprador não está configurada
    /// neste ambiente**, e isso é estado legítimo: a página do comprador não
    /// mora neste repositório. Quem consome NÃO deve compor a URL por conta
    /// própria a partir do `token` - inventar o host manda o cliente para uma
    /// página que não existe, e um botão "copiar endereço" com URL errada é pior
    /// que um botão desabilitado.
    ///
    /// 🚨 Vale o mesmo aviso do `token`: quem tem esta URL paga a cesta. Ela sai
    /// aqui e jamais na listagem.
    pub public_url: String,
    /// Título que o pagamento criou (vazio = ainda não paga).
    ///
    /// ⚠️ Não é um status: é o documento que passou a existir. Status seria uma
    /// segunda verdade sobre um fato que o próprio título já conta.
    pub resulting_receivable_id: String,
    /// Assinatura que o pagamento criou (vazio = nenhuma).
    pub resulting_subscription_id: String,
    /// Para onde o pagador é mandado depois de pagar (vazio = nenhum).
    pub return_url: String,
    /// Instante da revogação (RFC3339; `null` = no ar).
    pub revoked_at: Option<DateTime<Utc>>,
    /// O frete desta cesta. Ausente = não despacha mercadoria.
    pub shipping: Option<CheckoutShippingDto>,
    /// Termos congelados na cesta. `null` = sem termos.
    pub terms_id: Option<String>,
    /// Versão dos termos congelada (0 quando sem termos).
    pub terms_version: i32,
    /// Token opaco publicado ao pagador.
    ///
    /// Sai aqui porque quem cria precisa montar a URL para enviar. É a única
    /// resposta da API que o devolve: nenhuma leitura anônima o repete.
    pub token: Secret,
    /// Depósitos de onde a venda separa, em ordem. Vazio = o Principal.
    pub warehouse_ids: Vec<String>,
}

string_enum! {
    /// Por que o primeiro ciclo tem o valor que tem: só documenta os valores, o fio é texto.
    pub enum CheckoutFirstCycleKind {
        Full = "full",
        Prorated = "prorated",
        Fixed = "fixed",
        Trial = "trial",
        Skipped = "skipped",
    }
}

string_enum! {
    /// Família de letra da página de pagamento: só documenta os valores, o fio é texto.
    pub enum CheckoutFont {
        Padrao = "padrao",
        Neutra = "neutra",
        Geometrica = "geometrica",
        Classica = "classica",
    }
}

/// Uma linha da **ficha** no corpo da criação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CheckoutFormFieldBody {
    /// Qual campo: `name`, `document`, `email`, `phone`, `address.zip_code`,
    /// `address.street`, `address.number`, `address.complement`,
    /// `address.neighborhood`, `address.city` ou `address.state`.
    pub field: String,
    /// Sem ele o pagamento recusa. Ausente = opcional.
    ///
    /// ⚠️ A régua do **método** continua sendo o piso: o boleto registrado quer
    /// endereço do sacado ainda que a ficha não peça, e a criação recusa a
    /// ficha que não cobre o que os métodos oferecidos exigem.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
}

impl CheckoutFormFieldBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(field: impl Into<String>) -> Self {
        Self {
            field: field.into(),
            required: None,
        }
    }

    /// Preenche `required`.
    #[must_use]
    #[inline]
    pub fn required(mut self, required: bool) -> Self {
        self.required = Some(required);
        self
    }
}

/// Uma linha da **ficha**, como as respostas a devolvem.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CheckoutFormFieldDto {
    /// Qual campo, no mesmo vocabulário da recusa (`details.fields`).
    pub field: String,
    /// Sem ele o pagamento recusa.
    pub required: bool,
}

string_enum! {
    /// Frequência do plano assinado na cesta: só documenta os valores, o fio é texto.
    pub enum CheckoutFrequency {
        Monthly = "monthly",
        Quarterly = "quarterly",
        Semiannual = "semiannual",
        Annual = "annual",
    }
}

/// Uma opção de parcelamento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CheckoutInstallmentOptionDto {
    /// Cada parcela (decimal em texto), a sobra do arredondamento na primeira.
    #[serde(with = "crate::wire::exact")]
    pub amounts: Vec<Decimal>,
    /// O comprador paga a taxa de parcelamento nesta opção.
    pub buyer_pays_fee: bool,
    /// Valor de uma parcela cheia (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub installment_amount: Decimal,
    /// Número de parcelas.
    pub installments: i32,
    /// O que o portador paga (decimal em texto), com o repasse quando há.
    #[serde(with = "crate::wire::exact")]
    pub total: Decimal,
}

/// As opções de parcelamento do cartão sobre o total da cesta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CheckoutInstallmentQuoteDto {
    /// Moeda ISO 4217.
    pub currency: String,
    /// Quem limitou abaixo da plataforma: `acquirer`, `merchant_disabled`,
    /// `merchant`, `sale`, `min_installment_amount`, `subscription`. Ausente =
    /// nada.
    pub limited_by: Option<CheckoutLimitedBy>,
    /// Com `limited_by = sale`, o item da venda que deu o teto, para
    /// a tela dizer ao comprador por que não há mais parcelas.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limited_by_note: Option<String>,
    /// Maior número de parcelas oferecido.
    pub max_installments: i32,
    /// As opções; vazia na cesta com plano (só à vista).
    pub options: Vec<CheckoutInstallmentOptionDto>,
}

/// Uma linha da cesta, como o **lojista** a vê.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CheckoutItemDto {
    /// Quando o pagador marcou a oferta (RFC3339; `null` = não marcou ou não é
    /// oferta).
    ///
    /// É a **prova** do consentimento, e é o que responde "por que esta compra
    /// veio 40 reais maior" no dia da contestação.
    pub accepted_at: Option<DateTime<Utc>>,
    /// O que o pagador lê.
    pub description: String,
    /// Referência opaca ao módulo de origem (vazio = nenhuma).
    pub external_variant_id: String,
    /// Total da linha (decimal em texto; é **valor**).
    #[serde(with = "crate::wire::exact")]
    pub line_total: Decimal,
    /// Preço unitário cheio, o "de" da promoção (vazio = sem
    /// promoção).
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub list_price: Option<Decimal>,
    /// O que o pagador recebe nesta linha.
    pub nature: CheckoutItemNature,
    /// Linha opcional (oferta extra).
    pub optional: bool,
    /// Quantidade (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Preço unitário (decimal em texto; é **taxa**).
    #[serde(with = "crate::wire::exact")]
    pub unit_price: Decimal,
}

string_enum! {
    /// O que o pagador recebe numa linha: só documenta os valores, o fio é texto.
    pub enum CheckoutItemNature {
        Unspecified = "unspecified",
        Physical = "physical",
        Digital = "digital",
        Service = "service",
    }
}

string_enum! {
    /// Layout pronto da página de pagamento: só documenta os valores, o fio é texto.
    pub enum CheckoutLayout {
        Bilhete = "bilhete",
        Vitrine = "vitrine",
        Direto = "direto",
    }
}

string_enum! {
    /// Quem limitou as parcelas abaixo da plataforma: só documenta os valores, o fio é texto.
    pub enum CheckoutLimitedBy {
        Acquirer = "acquirer",
        MerchantDisabled = "merchant_disabled",
        Merchant = "merchant",
        Sale = "sale",
        MinInstallmentAmount = "min_installment_amount",
        Subscription = "subscription",
    }
}

/// Uma cesta na **listagem** do lojista.
///
/// ⚠️ **Não traz o `token`, e é a razão de ela não ser a `CheckoutDto`.** O
/// token é o endereço publicável da cesta: devolvê-lo em lote daria a quem só
/// tem `pay.checkout.read` a capacidade de pagar ou republicar qualquer cesta do
/// tenant. Nem traz as linhas: a página é fina de propósito, e quem quer o
/// conteúdo abre a cesta pelo id.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CheckoutListEntryDto {
    /// Instante em que a varredura marcou a cesta como abandonada (RFC3339; `null` = nunca). Continua preenchido depois de paga: a cesta
    /// recuperada é a que tem as duas datas.
    pub abandoned_at: Option<DateTime<Utc>>,
    /// Instante em que a cesta virou documento (RFC3339; `null` = ainda não).
    pub consumed_at: Option<DateTime<Utc>>,
    /// Criação (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Moeda ISO 4217.
    pub currency: String,
    /// Prazo próprio da cesta (RFC3339; `null` = sem prazo).
    pub expires_at: Option<DateTime<Utc>>,
    /// Snowflake da cesta.
    pub id: String,
    /// Soma das linhas (decimal em texto), sem o plano.
    #[serde(with = "crate::wire::exact")]
    pub items_total: Decimal,
    /// Organização dona (vazio = escopo tenant).
    pub organization_id: String,
    /// Id do registro de origem (vazio = cesta avulsa).
    pub origin_id: String,
    /// Módulo que originou a cesta (vazio = cesta avulsa).
    ///
    /// Entra na página fina porque *"quais cestas saíram deste pedido"* é
    /// pergunta de suporte, e sem o par ela exigiria abrir cesta por cesta.
    pub origin_module: String,
    /// Nome de quem cobra, congelado na criação (vazio = não resolvido).
    pub payee_display_name: String,
    /// Pagador conhecido (vazio = cesta aberta).
    pub person_id: String,
    /// Plano assinado junto (vazio = cesta só de itens).
    pub plan_id: String,
    /// Pedido de venda que passou a existir (vazio fora de `projected`).
    pub projected_order_id: String,
    /// Desfecho da projeção em venda (`pending`, `projected`, `skipped`,
    /// `failed`).
    ///
    /// Entra na página fina porque *"o que vendi hoje entrou no estoque?"* é
    /// pergunta de operação diária. O **motivo** fica na leitura de uma cesta
    /// só: numa lista ele é texto longo que ninguém lê.
    pub projection_state: CheckoutProjectionState,
    /// Título que o pagamento criou (vazio = ainda não paga).
    pub resulting_receivable_id: String,
    /// Assinatura que o pagamento criou (vazio = nenhuma).
    pub resulting_subscription_id: String,
    /// Instante da revogação (RFC3339; `null` = no ar).
    pub revoked_at: Option<DateTime<Utc>>,
    /// Ciclo de vida derivado: `open`, `consumed`, `revoked` ou `expired`.
    ///
    /// ⚠️ **`consumed` não é "pago".** A cesta virou documento; quem sabe do
    /// dinheiro é o título. Ler isto como pagamento faria despachar mercadoria
    /// contra um boleto em aberto.
    pub status: CheckoutStatus,
}

/// A logo da loja.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CheckoutLogoDto {
    /// `image/png`, `image/jpeg` ou `image/webp`, lido dos bytes pelo serviço.
    pub content_type: String,
    /// A imagem em base64 (padrão, com `=`), até 64 KiB decodificada.
    pub data_base64: String,
}

string_enum! {
    /// Meio de pagamento da cesta: só documenta os valores, o fio é texto.
    pub enum CheckoutMethodName {
        Pix = "pix",
        Boleto = "boleto",
        Card = "card",
        Crypto = "crypto",
    }
}

/// O que a cesta paga num meio. Cartão aqui é à vista.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CheckoutMethodOfferDto {
    /// Cupom que vale neste meio (decimal em texto). Zero quando o desconto
    /// do meio ganhou e o lojista não deixa somar.
    #[serde(with = "crate::wire::exact")]
    pub coupon_discount: Decimal,
    /// `pix`, `boleto` ou `card`.
    pub method: CheckoutMethodName,
    /// Desconto do meio (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub method_discount: Decimal,
    /// Total do comprador neste meio (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub total: Decimal,
}

string_enum! {
    /// Claro ou escuro na página de pagamento: só documenta os valores, o fio é texto.
    pub enum CheckoutMode {
        Auto = "auto",
        Claro = "claro",
        Escuro = "escuro",
    }
}

string_enum! {
    /// Paleta fechada da página de pagamento: só documenta os valores, o fio é texto.
    pub enum CheckoutPalette {
        Floresta = "floresta",
        Oceano = "oceano",
        Ameixa = "ameixa",
        Ambar = "ambar",
        Grafite = "grafite",
    }
}

/// O total da cesta em cada meio, com o desconto por meio do lojista.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CheckoutPaymentOfferDto {
    /// Moeda ISO 4217.
    pub currency: String,
    /// Um por meio que a cesta oferece. Meio ausente paga o total da cesta.
    pub offers: Vec<CheckoutMethodOfferDto>,
}

string_enum! {
    /// Desfecho da projeção da cesta em venda: só documenta os valores, o fio é texto.
    pub enum CheckoutProjectionState {
        Pending = "pending",
        Projected = "projected",
        Skipped = "skipped",
        Failed = "failed",
    }
}

/// Uma chave publicável, sem o segredo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CheckoutPublishableKeyDto {
    /// Criação (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Id (Snowflake decimal).
    pub id: String,
    /// Os primeiros caracteres da chave, para o lojista reconhecê-la na tela.
    pub key_prefix: String,
    /// `live` ou `test`.
    pub mode: PublishableKeyMode,
    /// Rótulo.
    pub name: String,
    /// Revogação (RFC3339). `null` = ativa.
    pub revoked_at: Option<DateTime<Utc>>,
}

/// As chaves publicáveis do tenant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CheckoutPublishableKeyListDto {
    /// Da mais nova para a mais antiga, revogadas incluídas.
    pub keys: Vec<CheckoutPublishableKeyDto>,
}

/// Corpo de `POST /v1/checkout/public/checkouts/{token}/return`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CheckoutReturnBody {
    /// `paid` (só com a cesta paga) ou `canceled`.
    pub status: CheckoutReturnStatus,
}

impl CheckoutReturnBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(status: CheckoutReturnStatus) -> Self {
        Self { status }
    }
}

/// A URL para onde a página manda o comprador.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CheckoutReturnDto {
    /// `return_url` (ou `cancel_url`) com `checkout_id`, `status`,
    /// `ts` e, havendo segredo de retorno, `sig` =
    /// hex(HMAC-SHA256(segredo, "<`checkout_id`>.<`status`>.<`ts`>")).
    pub url: String,
}

string_enum! {
    /// Desfecho do retorno ao site do integrador.
    pub enum CheckoutReturnStatus {
        Paid = "paid",
        Canceled = "canceled",
    }
}

/// Corpo de `POST /v1/checkout/public/sessions`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CheckoutSessionBody {
    /// O `client_secret` que a API do integrador recebeu ao criar a cesta.
    pub client_secret: Secret,
    /// `pk_live_…` ou `pk_test_…`.
    pub publishable_key: String,
}

impl CheckoutSessionBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(client_secret: impl Into<Secret>, publishable_key: impl Into<String>) -> Self {
        Self {
            client_secret: client_secret.into(),
            publishable_key: publishable_key.into(),
        }
    }
}

/// A sessão do SDK: o token da página e o modo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CheckoutSessionDto {
    /// `false` = cesta de teste.
    pub livemode: bool,
    /// Token opaco da cesta: o mesmo de `GET /v1/checkout/public/checkouts/{token}`.
    pub token: Secret,
}

/// O volume que a cesta despacha, como o **lojista** o declara.
///
/// **Um volume, e não um por linha.** Somar caixa é problema de empacotamento, e
/// aproximá-lo (somar peso, empilhar altura) inventa um preço que a
/// transportadora não cobra.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CheckoutShippingBody {
    /// Altura da caixa em **milímetros**, maior que zero.
    ///
    /// ⚠️ Faltando uma dimensão não há cubagem, e a cotação sairia pelo peso
    /// puro num volume que a transportadora cobra por metro cúbico.
    pub height_mm: i32,
    /// Comprimento da caixa em **milímetros**, maior que zero.
    pub length_mm: i32,
    /// Origem por CEP (8 dígitos), para quem despacha de um lugar que não é
    /// depósito.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub origin_postal_code: Nullable<String>,
    /// Depósito de origem, na chave do `stock`. **Ganha do CEP** quando os
    /// dois vêm. Um dos dois é obrigatório, exceto com `warehouse_ids` na
    /// cesta: aí a origem sai da lista na cotação.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub origin_warehouse_id: Nullable<String>,
    /// Peso bruto em **gramas**, maior que zero.
    ///
    /// Grama, e não decimal em texto, porque peso não é dinheiro: a
    /// transportadora cobra por faixa, e fração de grama não existe em tabela
    /// nenhuma.
    pub weight_grams: i32,
    /// Largura da caixa em **milímetros**, maior que zero.
    pub width_mm: i32,
}

impl CheckoutShippingBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(height_mm: i32, length_mm: i32, weight_grams: i32, width_mm: i32) -> Self {
        Self {
            height_mm,
            length_mm,
            weight_grams,
            width_mm,
            origin_postal_code: Nullable::Absent,
            origin_warehouse_id: Nullable::Absent,
        }
    }

    /// Preenche `origin_postal_code`.
    #[must_use]
    #[inline]
    pub fn origin_postal_code(mut self, origin_postal_code: impl Into<Nullable<String>>) -> Self {
        self.origin_postal_code = origin_postal_code.into();
        self
    }

    /// Preenche `origin_warehouse_id`.
    #[must_use]
    #[inline]
    pub fn origin_warehouse_id(mut self, origin_warehouse_id: impl Into<Nullable<String>>) -> Self {
        self.origin_warehouse_id = origin_warehouse_id.into();
        self
    }
}

/// O frete da cesta, como o **lojista** o lê.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CheckoutShippingDto {
    /// A opção escolhida, com o preço congelado (ausente = ninguém escolheu, e
    /// o pagamento recusa com `shipping_required`).
    pub chosen: Option<ShippingOptionDto>,
    /// Para onde o comprador mandou cotar (vazio = ninguém cotou ainda).
    pub destination_postal_code: String,
    /// Altura em milímetros.
    pub height_mm: i32,
    /// Comprimento em milímetros.
    pub length_mm: i32,
    /// CEP de origem (vazio = despacha de um depósito).
    pub origin_postal_code: String,
    /// Depósito de origem (vazio = despacha por CEP).
    pub origin_warehouse_id: String,
    /// Peso bruto em gramas.
    pub weight_grams: i32,
    /// Largura em milímetros.
    pub width_mm: i32,
}

string_enum! {
    /// Respiro da página: só documenta os valores, o fio é texto.
    pub enum CheckoutSpacing {
        Compact = "compact",
        Regular = "regular",
        Relaxed = "relaxed",
    }
}

string_enum! {
    /// Ciclo de vida da cesta: só documenta os valores, o fio é texto.
    pub enum CheckoutStatus {
        Open = "open",
        Consumed = "consumed",
        Revoked = "revoked",
        Expired = "expired",
    }
}

/// Termos de compra do tenant, na versão vigente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CheckoutTermsDto {
    /// Texto integral.
    pub body: String,
    /// Criação (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Id (Snowflake decimal).
    pub id: String,
    /// É o padrão do tenant.
    pub is_default: bool,
    /// Título.
    pub title: String,
    /// Última versão (RFC3339).
    pub updated_at: DateTime<Utc>,
    /// Versão vigente (começa em 1; cada edição soma 1). A cesta congela a
    /// versão da criação.
    pub version: i32,
}

/// Os termos ativos do tenant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CheckoutTermsListDto {
    /// Os termos ativos (arquivados não aparecem).
    pub terms: Vec<CheckoutTermsDto>,
}

/// Os termos de compra como a página os mostra.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CheckoutTermsViewDto {
    /// Texto integral (texto puro; a página não interpreta HTML).
    pub body: String,
    /// Id dos termos.
    pub id: String,
    /// Título.
    pub title: String,
    /// Versão congelada; é a que o pagamento devolve em `terms_accepted_version`.
    pub version: i32,
}

/// A medição da loja. Só os ids: quem monta o carregador é a
/// página, nunca um script do lojista.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct CheckoutTrackingDto {
    /// O id de medição do GA4. `null` = sem GA4.
    pub ga4_measurement_id: Option<String>,
    /// O id do Meta Pixel, só dígitos. `null` = sem Pixel.
    pub meta_pixel_id: Option<String>,
}

string_enum! {
    /// Evento do webhook direto do checkout.
    pub enum CheckoutWebhookEvent {
        CheckoutCreated = "checkout.created",
        CheckoutSubmitted = "checkout.submitted",
        CheckoutPaid = "checkout.paid",
        CheckoutRevoked = "checkout.revoked",
        CheckoutExpired = "checkout.expired",
        CheckoutAbandoned = "checkout.abandoned",
    }
}

/// Página de cestas (envelope keyset).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CheckoutsPageDto {
    /// Cestas da página, da mais nova para a mais antiga.
    pub items: Vec<CheckoutListEntryDto>,
    /// Cursor da próxima página; vazio = fim.
    pub next_page_token: String,
}

impl crate::Page for CheckoutsPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for CheckoutsPageDto {
    type Item = CheckoutListEntryDto;
    fn into_items(self) -> Vec<CheckoutListEntryDto> {
        self.items
    }
}

/// Corpo de `POST /v1/checkout/public/checkouts/{token}/shipping/choice`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChooseShippingBody {
    /// A opção escolhida, vinda da cotação **desta** cesta.
    ///
    /// ⚠️ O preço **não** vem no corpo: o que se congela é o que o `shipping`
    /// devolve agora. Aceitar um valor daqui deixaria quem abre o console
    /// escolher quanto vai pagar de frete.
    pub option_id: String,
}

impl ChooseShippingBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(option_id: impl Into<String>) -> Self {
        Self {
            option_id: option_id.into(),
        }
    }
}

/// O canal do código de posse daquele tenant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CodeChannelDto {
    /// `email` (padrão) ou `whatsapp`.
    pub channel: CheckoutCodeChannel,
    /// Template aprovado no provider. Vazio = não configurado.
    ///
    /// ⚠️ Sai como string vazia, e não some do corpo: quem lê precisa separar
    /// "escolhi WhatsApp e falta o template" de "nunca configurei nada".
    pub whatsapp_template_id: String,
}

/// O que o cupom faria na cesta, devolvido pela simulação.
///
/// ⚠️ Nada aqui é dado pessoal nem identificador interno: sai o código que a
/// pessoa digitou (na grafia da campanha) e três valores. O id da campanha
/// **não** sai, pelo mesmo motivo de o `plan_id` não sair.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CouponPreviewDto {
    /// Código na grafia canônica da campanha.
    pub code: String,
    /// Moeda ISO 4217.
    pub currency: String,
    /// Quanto o cupom abate (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub discount_amount: Decimal,
    /// Só no cupom de dias grátis da cesta de plano: quantos dias
    /// ele concede. Com ele não há abatimento, `recurrence_scope` vem ausente e
    /// `total_amount` é o que se cobra hoje (em geral zero).
    pub free_days: Option<i32>,
    /// O que seria cobrado sem o cupom (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub original_total: Decimal,
    /// Ciclos cobertos; só em `n_cycles`.
    pub recurrence_cycles: Option<i32>,
    /// Só na cesta de plano: quanto tempo o desconto acompanha a
    /// assinatura. Com ele, `discount_amount` é o abatimento de CADA ciclo
    /// coberto, e os dois totais são o valor de hoje.
    ///
    /// Valores: `first_cycle`, `n_cycles`, `until_date`, `forever`.
    pub recurrence_scope: Option<CheckoutCouponScope>,
    /// Último dia de início de ciclo coberto (`YYYY-MM-DD`); só em `until_date`.
    pub recurrence_until: Option<NaiveDate>,
    /// Valor cheio de cada ciclo (decimal em texto); só na cesta de plano.
    #[serde(default, with = "crate::wire::exact")]
    pub recurring_amount: Option<Decimal>,
    /// O que passa a ser cobrado (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub total_amount: Decimal,
    /// Primeira cobrança já com os dias do cupom (`YYYY-MM-DD`); só junto com
    /// `free_days`.
    pub trial_ends_on: Option<NaiveDate>,
}

/// Corpo de `POST /v1/checkout/checkouts`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateCheckoutBody {
    /// Se a página oferece o campo de cupom ao comprador. Ausente
    /// = `true`: o padrão é oferecer, e digitar é sempre opcional. Com `false`
    /// a página não desenha o campo e o serviço recusa o código digitado
    /// (`coupon_not_applicable`). O `coupon_code` do lojista não depende disto.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub accepts_coupon: Nullable<bool>,
    /// Métodos oferecidos ao pagador: `pix`, `boleto`, `card` e/ou `crypto`.
    ///
    /// Com `crypto`, a cesta guarda as criptomoedas em que a carteira recebe
    /// na criação, e recusa com `412` a carteira que não recebe em
    /// nenhuma.
    ///
    /// ⚠️ **Oferecer não é poder cobrar.** Quem decide é a carteira que recebe:
    /// a criação confere, método a método, se ela tem adquirente roteado e
    /// subconta ativa, e recusa com `412` nomeando o que falta cadastrar. Medido em produção em 20/09/2026: `pix` responde
    /// `412 pix: no acquirer is enabled for pix BRL cash-in`, enquanto `boleto`
    /// e `card` nascem. Recusar na criação é deliberado: quem pode corrigir é o
    /// lojista, e descobrir isso na frente de quem está pagando é tarde.
    pub allowed_methods: Vec<CheckoutMethodName>,
    /// Para onde o botão "voltar à loja" leva quem DESISTE da compra. Mesma regra do `return_url`: `https` e host coberto por domínio
    /// VERIFICADO do tenant; fora disso, 422 com `cancel_url`. Ausente = a
    /// página não mostra o botão. A página acrescenta `status`=canceled`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cancel_url: Nullable<String>,
    /// Categoria de lançamento do título que o pagamento cria.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub category_id: Nullable<String>,
    /// Código da campanha repassada à adesão.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub coupon_code: Nullable<String>,
    /// Quantidade de ciclos, obrigatória em `n_cycles`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub coupon_cycles: Nullable<i32>,
    /// Até quando o desconto vale: `first_cycle`, `n_cycles`, `until_date` ou
    /// `forever`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub coupon_scope: Nullable<CheckoutCouponScope>,
    /// Data final (`YYYY-MM-DD`), obrigatória em `until_date`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub coupon_until: Nullable<NaiveDate>,
    /// Moeda ISO 4217.
    pub currency: String,
    /// Carteira que recebe (Snowflake decimal).
    pub destination_wallet_id: String,
    /// Prazo do título criado pelo pagamento, em dias (0 a 90). Ausente = 3.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub due_in_days: Nullable<i32>,
    /// Prazo da própria cesta (RFC3339). Preço congelado envelhece.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub expires_at: Nullable<DateTime<Utc>>,
    /// O **formulário** da tela do comprador: passos, colunas,
    /// campos padrão e próprios, regras e condições. Versão `1`.
    ///
    /// ⚠️ Exclui `payer_form`: a ficha passa a ser derivada dos campos do
    /// cadastro que o formulário desenha. Quem confere o esquema é o serviço,
    /// e não um tipo aqui: o vocabulário é dele, e a recusa diz
    /// o caminho do que está errado (`steps[0].fields[2].rules.min_age`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub form: Nullable<Map<String, Value>>,
    /// Um formulário **salvo** no studio (`GET /v1/checkout/forms`),
    /// copiado para a cesta na criação: editar o salvo depois não muda esta
    /// cesta.
    ///
    /// ⚠️ Exclui `form` e `payer_form`. Sem nenhum dos três, a cesta usa o
    /// formulário padrão do escopo quando ele cabe nos métodos dela, e a ficha
    /// padrão quando não cabe.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub form_id: Nullable<String>,
    /// Linhas da cesta, congeladas na criação.
    ///
    /// ⚠️ **Ausente é válido** desde a cesta de assinatura: o que se
    /// compra ali é o plano, e exigir uma linha aqui obrigaria a inventar uma.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<CreateCheckoutItemBody>>,
    /// Idioma da página: `pt-BR` (padrão), `en-US` ou `es-ES`.
    /// Fora do vocabulário é 422 com `locale`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub locale: Nullable<String>,
    /// Teto de parcelas do cartão nesta venda, de 1 a 16. Ausente =
    /// a cesta não limita: valem o adquirente e a política de parcelas do
    /// lojista. `1` = só à vista. Cesta com plano nunca parcela.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub max_installments: Nullable<i32>,
    /// Por que a venda tem esse teto, no texto do comprador: o item
    /// cuja regra de pagamento limitou. Até 200 caracteres; ignorado sem
    /// `max_installments`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub max_installments_note: Nullable<String>,
    /// Operação do cartão: `auth_and_capture` (padrão) ou `auth_only`
    /// (pré-autorização). Outro valor é recusado com 422.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub operation_type: Nullable<CheckoutCardOperation>,
    /// Organização dona (vazio = escopo tenant).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// Id do registro de origem, na chave do módulo dono.
    ///
    /// ⚠️ **Opaco**: gravado como veio e devolvido como veio. O `checkout`
    /// nunca o resolve, porque resolver faria uma indisponibilidade do módulo de
    /// origem impedir que alguém pagasse.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub origin_id: Nullable<String>,
    /// Módulo que mandou montar a cesta (`catalog`, `pos`, `marketplace`...). É o que
    /// permite, depois do pagamento, chegar do título à cesta e da cesta ao
    /// pedido que a originou.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub origin_module: Nullable<String>,
    /// Pagador **avulso** digitado por quem cria a cesta: nome, CPF/CNPJ e
    /// e-mail obrigatórios, telefone e endereço quando o método pede.
    ///
    /// Exclui `person_id`. O serviço acha a pessoa pelo documento ou a cria, e
    /// a cesta nasce nominal, com a mesma conferência de cadastro da cesta com
    /// `person_id`: o cadastro que não serve a algum método da cesta recusa com
    /// `400` aqui, e não na página do pagador. A pessoa achada **não** é
    /// alterada pelo que foi digitado.
    ///
    /// É o caminho para cobrar no cartão quem não está cadastrado sem que a
    /// tela toque no cartão: o pagador digita os dados do cartão na página
    /// hospedada.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub payer: Nullable<PayerRegistrationBody>,
    /// A **ficha**: o que esta cesta pergunta ao pagador.
    ///
    /// ⚠️ **Ausente é a ficha padrão** (nome, documento, e-mail e telefone,
    /// todos obrigatórios), e não "não perguntar nada": cesta sem formulário
    /// desenha uma tela que o pagamento recusa por falta de dado.
    ///
    /// A ficha **acrescenta**, nunca subtrai: ela é recusada quando não cobre o
    /// que os métodos oferecidos exigem.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub payer_form: Nullable<Vec<CheckoutFormFieldBody>>,
    /// Pagador conhecido (Snowflake decimal): a cesta **nominal**.
    ///
    /// Ausente, junto com `payer`, é a cesta **aberta**: quem paga digita o
    /// cadastro na página, e a pessoa nasce no pagamento.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub person_id: Nullable<String>,
    /// Plano assinado junto (Snowflake decimal).
    ///
    /// Pagar a cesta **adere** o pagador ao plano e emite o primeiro ciclo. A cesta de plano não leva linhas avulsas e oferece
    /// **um** método: o do plano, inclusive `card` (o portão `P- fechou em
    /// 13/09/2026 e o entrega a tokenização).
    ///
    /// ⚠️ **A restrição do cofre é da ADESÃO, não da criação da cesta**: a cesta
    /// de plano de cartão nasce e publica link normalmente.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub plan_id: Nullable<String>,
    /// Para onde mandar o pagador depois de pagar.
    ///
    /// Validado pelo serviço: só `https`, host obrigatório e sem
    /// credencial embutida. `http` é recusado, exceto onde a tabela de
    /// capacidades o autoriza. ⚠️ A recusa é de **criação**, e é deliberado:
    /// quem preenche é o lojista, e é ele quem pode corrigir.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub return_url: Nullable<String>,
    /// O volume que esta cesta despacha. Ausente = **não despacha**.
    ///
    /// 🚨 A presença deste bloco é a marca de "mercadoria física", e não um
    /// booleano separado: com dois campos existiriam "físico sem medida" (que
    /// não cota) e "medida sem físico" (que cota o que não se entrega).
    ///
    /// ⚠️ Declará-lo **promove o endereço a obrigatório** na ficha (CEP,
    /// logradouro, número, bairro, cidade, UF), ainda que o `payer_form` não
    /// peça: não há como entregar sem saber onde. E o pagamento passa a exigir
    /// frete escolhido.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub shipping: Nullable<CheckoutShippingBody>,
    /// Termos de compra: ausente = os termos PADRÃO do tenant (se
    /// houver); um id = aqueles termos; `""` = cesta sem termos. A versão
    /// vigente é CONGELADA na cesta.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub terms_id: Nullable<String>,
    /// Depósitos do `stock` de onde a venda desta cesta separa, em ordem de
    /// prioridade: cada linha sai **inteira** do primeiro que tem saldo. Até
    /// 10, sem repetição, todos ativos da organização da cesta (fora disso,
    /// 422 com o id ruim). Ausente ou vazio = o depósito Principal.
    ///
    /// Com a lista, `shipping` pode vir sem origem: a cotação parte do
    /// primeiro depósito da lista com saldo para todas as linhas físicas, ou
    /// do primeiro da lista quando nenhum cobre tudo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub warehouse_ids: Option<Vec<String>>,
}

impl CreateCheckoutBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        allowed_methods: impl IntoIterator<Item = impl Into<CheckoutMethodName>>,
        currency: impl Into<String>,
        destination_wallet_id: impl Into<String>,
    ) -> Self {
        Self {
            allowed_methods: allowed_methods.into_iter().map(Into::into).collect(),
            currency: currency.into(),
            destination_wallet_id: destination_wallet_id.into(),
            accepts_coupon: Nullable::Absent,
            cancel_url: Nullable::Absent,
            category_id: Nullable::Absent,
            coupon_code: Nullable::Absent,
            coupon_cycles: Nullable::Absent,
            coupon_scope: Nullable::Absent,
            coupon_until: Nullable::Absent,
            due_in_days: Nullable::Absent,
            expires_at: Nullable::Absent,
            form: Nullable::Absent,
            form_id: Nullable::Absent,
            items: None,
            locale: Nullable::Absent,
            max_installments: Nullable::Absent,
            max_installments_note: Nullable::Absent,
            operation_type: Nullable::Absent,
            organization_id: Nullable::Absent,
            origin_id: Nullable::Absent,
            origin_module: Nullable::Absent,
            payer: Nullable::Absent,
            payer_form: Nullable::Absent,
            person_id: Nullable::Absent,
            plan_id: Nullable::Absent,
            return_url: Nullable::Absent,
            shipping: Nullable::Absent,
            terms_id: Nullable::Absent,
            warehouse_ids: None,
        }
    }

    /// Preenche `accepts_coupon`.
    #[must_use]
    #[inline]
    pub fn accepts_coupon(mut self, accepts_coupon: impl Into<Nullable<bool>>) -> Self {
        self.accepts_coupon = accepts_coupon.into();
        self
    }

    /// Preenche `cancel_url`.
    #[must_use]
    #[inline]
    pub fn cancel_url(mut self, cancel_url: impl Into<Nullable<String>>) -> Self {
        self.cancel_url = cancel_url.into();
        self
    }

    /// Preenche `category_id`.
    #[must_use]
    #[inline]
    pub fn category_id(mut self, category_id: impl Into<Nullable<String>>) -> Self {
        self.category_id = category_id.into();
        self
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
    pub fn coupon_scope(mut self, coupon_scope: impl Into<Nullable<CheckoutCouponScope>>) -> Self {
        self.coupon_scope = coupon_scope.into();
        self
    }

    /// Preenche `coupon_until`.
    #[must_use]
    #[inline]
    pub fn coupon_until(mut self, coupon_until: impl Into<Nullable<NaiveDate>>) -> Self {
        self.coupon_until = coupon_until.into();
        self
    }

    /// Preenche `due_in_days`.
    #[must_use]
    #[inline]
    pub fn due_in_days(mut self, due_in_days: impl Into<Nullable<i32>>) -> Self {
        self.due_in_days = due_in_days.into();
        self
    }

    /// Preenche `expires_at`.
    #[must_use]
    #[inline]
    pub fn expires_at(mut self, expires_at: impl Into<Nullable<DateTime<Utc>>>) -> Self {
        self.expires_at = expires_at.into();
        self
    }

    /// Preenche `form`.
    #[must_use]
    #[inline]
    pub fn form(mut self, form: impl Into<Nullable<Map<String, Value>>>) -> Self {
        self.form = form.into();
        self
    }

    /// Preenche `form_id`.
    #[must_use]
    #[inline]
    pub fn form_id(mut self, form_id: impl Into<Nullable<String>>) -> Self {
        self.form_id = form_id.into();
        self
    }

    /// Preenche `items`.
    #[must_use]
    #[inline]
    pub fn items(
        mut self,
        items: impl IntoIterator<Item = impl Into<CreateCheckoutItemBody>>,
    ) -> Self {
        self.items = Some(items.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `locale`.
    #[must_use]
    #[inline]
    pub fn locale(mut self, locale: impl Into<Nullable<String>>) -> Self {
        self.locale = locale.into();
        self
    }

    /// Preenche `max_installments`.
    #[must_use]
    #[inline]
    pub fn max_installments(mut self, max_installments: impl Into<Nullable<i32>>) -> Self {
        self.max_installments = max_installments.into();
        self
    }

    /// Preenche `max_installments_note`.
    #[must_use]
    #[inline]
    pub fn max_installments_note(
        mut self,
        max_installments_note: impl Into<Nullable<String>>,
    ) -> Self {
        self.max_installments_note = max_installments_note.into();
        self
    }

    /// Preenche `operation_type`.
    #[must_use]
    #[inline]
    pub fn operation_type(
        mut self,
        operation_type: impl Into<Nullable<CheckoutCardOperation>>,
    ) -> Self {
        self.operation_type = operation_type.into();
        self
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }

    /// Preenche `origin_id`.
    #[must_use]
    #[inline]
    pub fn origin_id(mut self, origin_id: impl Into<Nullable<String>>) -> Self {
        self.origin_id = origin_id.into();
        self
    }

    /// Preenche `origin_module`.
    #[must_use]
    #[inline]
    pub fn origin_module(mut self, origin_module: impl Into<Nullable<String>>) -> Self {
        self.origin_module = origin_module.into();
        self
    }

    /// Preenche `payer`.
    #[must_use]
    #[inline]
    pub fn payer(mut self, payer: impl Into<Nullable<PayerRegistrationBody>>) -> Self {
        self.payer = payer.into();
        self
    }

    /// Preenche `payer_form`.
    #[must_use]
    #[inline]
    pub fn payer_form(
        mut self,
        payer_form: impl Into<Nullable<Vec<CheckoutFormFieldBody>>>,
    ) -> Self {
        self.payer_form = payer_form.into();
        self
    }

    /// Preenche `person_id`.
    #[must_use]
    #[inline]
    pub fn person_id(mut self, person_id: impl Into<Nullable<String>>) -> Self {
        self.person_id = person_id.into();
        self
    }

    /// Preenche `plan_id`.
    #[must_use]
    #[inline]
    pub fn plan_id(mut self, plan_id: impl Into<Nullable<String>>) -> Self {
        self.plan_id = plan_id.into();
        self
    }

    /// Preenche `return_url`.
    #[must_use]
    #[inline]
    pub fn return_url(mut self, return_url: impl Into<Nullable<String>>) -> Self {
        self.return_url = return_url.into();
        self
    }

    /// Preenche `shipping`.
    #[must_use]
    #[inline]
    pub fn shipping(mut self, shipping: impl Into<Nullable<CheckoutShippingBody>>) -> Self {
        self.shipping = shipping.into();
        self
    }

    /// Preenche `terms_id`.
    #[must_use]
    #[inline]
    pub fn terms_id(mut self, terms_id: impl Into<Nullable<String>>) -> Self {
        self.terms_id = terms_id.into();
        self
    }

    /// Preenche `warehouse_ids`.
    #[must_use]
    #[inline]
    pub fn warehouse_ids(
        mut self,
        warehouse_ids: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.warehouse_ids = Some(warehouse_ids.into_iter().map(Into::into).collect());
        self
    }
}

/// Uma linha da cesta, como o lojista a manda.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateCheckoutItemBody {
    /// O que o pagador vai ler na tela.
    pub description: String,
    /// Referência opaca ao módulo de origem (o `pay` nunca a resolve).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub external_variant_id: Nullable<String>,
    /// Preço unitário **cheio**, o "de" da promoção (decimal em texto; é
    /// **taxa**).
    ///
    /// Ausente = sem promoção: o `unit_price` já é o preço cheio. Menor que o
    /// `unit_price` é recusado. É ele que faz o cupom **exclusivo** substituir a
    /// promoção em vez de somar por cima dela, e que deixa a página mostrar o
    /// "de" riscado.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub list_price: Nullable<Decimal>,
    /// O que o pagador recebe nesta linha: `physical`, `digital`,
    /// `service` ou `unspecified`.
    ///
    /// ⚠️ **Rótulo de tela, e nada além**: não entra em total, frete nem
    /// emissão. Ele existe porque numa cesta mista o comprador lê linhas com a
    /// mesma cara e não sabe qual chega pelo correio - o bloco `shipping` é da
    /// CESTA (um volume, nunca um por linha) e só diz que ALGO ali é despachado.
    ///
    /// ⚠️ Ausente é `unspecified`, que é linha **sem ícone** na tela. O padrão
    /// não é `digital`: fazê-lo diria, para toda cesta escrita antes deste
    /// campo, que nada será enviado - inclusive nas que enviam.
    ///
    /// 🚨 `physical` **exige** que a cesta declare `shipping`, e a recusa é na
    /// criação: linha despachada sem volume declarado nunca seria cotada, e
    /// quem descobriria seria o comprador, na hora de pagar.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub nature: Nullable<CheckoutItemNature>,
    /// Linha **opcional**: oferta extra que só entra no total se o pagador
    /// marcar (order bump).
    ///
    /// ⚠️ Ausente ou `false` é a linha normal, que é cobrada sempre. Uma cesta
    /// feita só de ofertas é recusada na criação: não haveria compra nenhuma
    /// para a qual oferecer o extra.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub optional: Option<bool>,
    /// Quantidade (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Preço unitário (decimal em texto).
    ///
    /// ⚠️ É **taxa**, não valor: pode ter mais casas que a moeda. Validá-lo com
    /// a régua do total recusaria preço legítimo.
    #[serde(with = "crate::wire::exact")]
    pub unit_price: Decimal,
}

impl CreateCheckoutItemBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(description: impl Into<String>, quantity: Decimal, unit_price: Decimal) -> Self {
        Self {
            description: description.into(),
            quantity,
            unit_price,
            external_variant_id: Nullable::Absent,
            list_price: Nullable::Absent,
            nature: Nullable::Absent,
            optional: None,
        }
    }

    /// Preenche `external_variant_id`.
    #[must_use]
    #[inline]
    pub fn external_variant_id(mut self, external_variant_id: impl Into<Nullable<String>>) -> Self {
        self.external_variant_id = external_variant_id.into();
        self
    }

    /// Preenche `list_price`.
    #[must_use]
    #[inline]
    pub fn list_price(mut self, list_price: impl Into<Nullable<Decimal>>) -> Self {
        self.list_price = list_price.into();
        self
    }

    /// Preenche `nature`.
    #[must_use]
    #[inline]
    pub fn nature(mut self, nature: impl Into<Nullable<CheckoutItemNature>>) -> Self {
        self.nature = nature.into();
        self
    }

    /// Preenche `optional`.
    #[must_use]
    #[inline]
    pub fn optional(mut self, optional: bool) -> Self {
        self.optional = Some(optional);
        self
    }
}

/// Corpo de `POST /v1/checkout/terms`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateCheckoutTermsBody {
    /// Texto integral, texto puro (1 a 20 000 caracteres).
    pub body: String,
    /// Vira o padrão do tenant (as cestas criadas sem `terms_id` o usam).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_default: Option<bool>,
    /// Título (1 a 200 caracteres).
    pub title: String,
}

impl CreateCheckoutTermsBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(body: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            body: body.into(),
            title: title.into(),
            is_default: None,
        }
    }

    /// Preenche `is_default`.
    #[must_use]
    #[inline]
    pub fn is_default(mut self, is_default: bool) -> Self {
        self.is_default = Some(is_default);
        self
    }
}

/// Corpo de `POST /v1/checkout/webhooks`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateWebhookEndpointBody {
    /// Rótulo livre (até 200 caracteres).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Os eventos que este destino recebe (1 a 6, sem repetição).
    pub events: Vec<CheckoutWebhookEvent>,
    /// `https://…`, host público (IP privado, `localhost` e credencial na URL
    /// são recusados). Até 2048 caracteres.
    pub url: String,
}

impl CreateWebhookEndpointBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        events: impl IntoIterator<Item = impl Into<CheckoutWebhookEvent>>,
        url: impl Into<String>,
    ) -> Self {
        Self {
            events: events.into_iter().map(Into::into).collect(),
            url: url.into(),
            description: None,
        }
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
}

/// O resultado da troca do ticket.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ExchangedSessionDto {
    /// Token da **cesta**, para o integrador montar a URL da própria página.
    pub checkout_token: String,
    /// Quando ela morre (RFC3339).
    pub expires_at: DateTime<Utc>,
    /// Token opaco da sessão identificada.
    pub session_token: Secret,
}

/// O ticket de handoff recém-emitido.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HandoffTicketDto {
    /// Quando ele deixa de valer (RFC3339).
    pub expires_at: DateTime<Utc>,
    /// Segundos de vida, para quem monta a URL não precisar calcular.
    #[serde(with = "crate::wire::exact")]
    pub expires_in_seconds: i64,
    /// Ticket opaco de uso único. Existe **uma vez**.
    pub ticket: String,
}

/// A cara da loja dona de um host verificado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HostConfigDto {
    /// Layout e paleta do tenant. `null` = padrão.
    pub appearance: Option<CheckoutAppearanceDto>,
    /// A ficha padrão (formulário salvo) do tenant. `null` = nenhuma.
    pub default_form: Option<Map<String, Value>>,
    /// O domínio verificado que cobriu o host.
    pub domain: String,
    /// Logo. `null` = nenhuma.
    pub logo: Option<CheckoutLogoDto>,
    /// A versão do motor de template, `maior.menor`: a de
    /// `appearance`, ou `1.0` (o motor antigo) quando o tenant não escolheu.
    pub template_version: String,
    /// Medição. `null` = nenhuma.
    pub tracking: Option<CheckoutTrackingDto>,
}

/// A sessão identificada recém-aberta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IdentifiedSessionDto {
    /// Quando a sessão morre (RFC3339). Prazo **absoluto**, sem renovação.
    pub expires_at: DateTime<Utc>,
    /// Token opaco da sessão. ⚠️ Existe **uma vez**: guarde-o em memória, nunca
    /// em `localStorage` - a página do pagador é de outra origem, e o que ela
    /// grava no disco sobrevive ao fim da compra.
    pub session_token: Secret,
}

/// Corpo de `POST /v1/checkout/public/checkouts/{token}/identify`.
///
/// ⚠️ **A rota não recebia corpo nenhum, e continua sem receber dado pessoal**
/// : o único campo é a prova, que não fala de ninguém.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct IdentifyBody {
    /// A prova de trabalho desta escrita.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub pow: Nullable<PowSolutionBody>,
}

impl IdentifyBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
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

/// Corpo de `POST /v1/checkout/public/checkouts/{token}/pay`.
///
/// Método, chave de idempotência e, **só na cesta aberta**, o cadastro digitado.
/// É o contrato da
/// cesta no servidor. Acrescentar um campo aqui que decida DINHEIRO é dar ao
/// caller anônimo poder sobre o dinheiro de outra pessoa; dizer quem ele é não
/// é isso.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PayPublicCheckoutBody {
    /// Posições das ofertas extras que o pagador **marcou**, vindas
    /// de `bumps` na vista pública.
    ///
    /// ⚠️ Vazio é o padrão e é o caso comum: oferta nenhuma vem marcada de
    /// fábrica. Posição que não é oferta viva é recusa `bump_not_offered`, e
    /// não omissão silenciosa - ignorá-la cobraria um total diferente do que a
    /// pessoa marcou na tela. O preço continua saindo da linha congelada.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accepted_bumps: Option<Vec<i32>>,
    /// Respostas aos campos do formulário que não são cadastro:
    /// objeto de chave do formulário (`birth_date`, `custom.tamanho`) para
    /// texto, lista de textos ou booleano.
    ///
    /// ⚠️ Os campos do cadastro continuam em `payer`. Chave que o formulário
    /// não pergunta é descartada pelo serviço, e não guardada.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub answers: Nullable<Map<String, Value>>,
    /// Cartão TOKENIZADO, obrigatório quando `method` é `card`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub card: Nullable<CheckoutCardBody>,
    /// Cupom digitado. Vazio e ausente são a mesma coisa.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coupon_code: Option<String>,
    /// Criptomoeda escolhida (`XMR`...), obrigatória quando `method` é
    /// `crypto` e recusada nos demais. Só vale uma das
    /// `crypto_assets` da vista; outra qualquer é `method_not_offered`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub crypto_asset: Nullable<String>,
    /// Chave de idempotência **do checkout**.
    ///
    /// ⚠️ Do documento, nunca de uma linha. Numa página pública a aba aberta
    /// duas vezes é o caso comum, e sem esta chave o clique duplo criaria dois
    /// títulos para a mesma cesta. Mesma chave com corpo diferente é **recusa**,
    /// jamais retentativa.
    ///
    /// Semântica: o escopo é a cesta; a chave fica gravada na
    /// cesta consumida para sempre. Mesma chave e mesmo corpo devolvem a vista
    /// da cesta (o instrumento já emitido ou a confirmação). Mesma chave com
    /// corpo diferente dá 409 `duplicate_request`. Chave **diferente** numa
    /// cesta já consumida devolve a vista da cesta sem conferir o corpo (não há
    /// pedido anterior com aquela chave a comparar), e nunca emite um segundo
    /// título. A chave de uma tentativa recusada pelo adquirente não é
    /// lembrada: a próxima tentativa pode usar outra.
    pub idempotency_key: String,
    /// Método escolhido, entre os que a cesta declara: `pix`, `boleto`, `card`
    /// ou `crypto`.
    pub method: CheckoutMethodName,
    /// Cadastro digitado. Obrigatório na cesta **aberta**, ignorado na nominal.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub payer: Nullable<PayerRegistrationBody>,
    /// Prova de trabalho, OBRIGATÓRIA quando `method` é `card`
    /// (`POST /v1/checkout/public/challenge`, escopo `checkout`). Ausente ou
    /// errada = 422 `bot_check_failed`. Nos demais métodos é ignorada.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub pow: Nullable<PowSolutionBody>,
    /// Versão dos termos que o pagador aceitou. OBRIGATÓRIA quando a
    /// vista traz `terms`, e tem de ser a `terms.version` dela: ausente ou
    /// outra versão = 422 `terms_not_accepted`. Sem termos na cesta, ignorada.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub terms_accepted_version: Nullable<i32>,
}

impl PayPublicCheckoutBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(idempotency_key: impl Into<String>, method: CheckoutMethodName) -> Self {
        Self {
            idempotency_key: idempotency_key.into(),
            method,
            accepted_bumps: None,
            answers: Nullable::Absent,
            card: Nullable::Absent,
            coupon_code: None,
            crypto_asset: Nullable::Absent,
            payer: Nullable::Absent,
            pow: Nullable::Absent,
            terms_accepted_version: Nullable::Absent,
        }
    }

    /// Preenche `accepted_bumps`.
    #[must_use]
    #[inline]
    pub fn accepted_bumps(
        mut self,
        accepted_bumps: impl IntoIterator<Item = impl Into<i32>>,
    ) -> Self {
        self.accepted_bumps = Some(accepted_bumps.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `answers`.
    #[must_use]
    #[inline]
    pub fn answers(mut self, answers: impl Into<Nullable<Map<String, Value>>>) -> Self {
        self.answers = answers.into();
        self
    }

    /// Preenche `card`.
    #[must_use]
    #[inline]
    pub fn card(mut self, card: impl Into<Nullable<CheckoutCardBody>>) -> Self {
        self.card = card.into();
        self
    }

    /// Preenche `coupon_code`.
    #[must_use]
    #[inline]
    pub fn coupon_code(mut self, coupon_code: impl Into<String>) -> Self {
        self.coupon_code = Some(coupon_code.into());
        self
    }

    /// Preenche `crypto_asset`.
    #[must_use]
    #[inline]
    pub fn crypto_asset(mut self, crypto_asset: impl Into<Nullable<String>>) -> Self {
        self.crypto_asset = crypto_asset.into();
        self
    }

    /// Preenche `payer`.
    #[must_use]
    #[inline]
    pub fn payer(mut self, payer: impl Into<Nullable<PayerRegistrationBody>>) -> Self {
        self.payer = payer.into();
        self
    }

    /// Preenche `pow`.
    #[must_use]
    #[inline]
    pub fn pow(mut self, pow: impl Into<Nullable<PowSolutionBody>>) -> Self {
        self.pow = pow.into();
        self
    }

    /// Preenche `terms_accepted_version`.
    #[must_use]
    #[inline]
    pub fn terms_accepted_version(
        mut self,
        terms_accepted_version: impl Into<Nullable<i32>>,
    ) -> Self {
        self.terms_accepted_version = terms_accepted_version.into();
        self
    }
}

/// O cadastro que o pagador **digita** na cesta aberta.
///
/// ⚠️ Isto é dado do pagador sobre ELE MESMO, e é a única exceção ao princípio
/// de que nada vindo do caller anônimo decide coisa alguma. Ele não escolhe
/// valor, moeda, carteira nem destino: escolhe quem ele é, para o instrumento
/// sair no nome certo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct PayerRegistrationBody {
    /// Cidade.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// Complemento.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub complement: Option<String>,
    /// País ISO 3166-1 (vazio = BRA).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// CPF/CNPJ (pontuação é aceita e descartada).
    ///
    /// ⚠️ Vazio é aceito aqui pelo motivo do `name`. E há um caso em que
    /// **precisa** ser: a ficha montável do lojista não é obrigada a pedir
    /// documento, e uma cesta nominal ignora o cadastro digitado inteiro. Exigir documento no corpo recusaria, no schema, uma cobrança
    /// que o serviço emitiria sem ele.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document: Option<String>,
    /// E-mail: é por onde o instrumento chega.
    ///
    /// ⚠️ Vazio é aceito aqui pelo motivo do `name`. Quem exige e-mail é o
    /// método: o boleto exige, e `missing_for` diz isso nomeando `email`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Nome como consta no documento.
    ///
    /// ⚠️ **Vazio é aceito AQUI, e a exigência é do serviço.** Ela existe: sem
    /// nome não sai cobrança nenhuma. Mas quem cobra é `missing_for`, que
    /// recusa com `payer_data_missing` e **nomeia** o campo em `details`.
    /// Mesmo raciocínio do corpo do `lead`, que já nasceu assim.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Bairro.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub neighborhood: Option<String>,
    /// Número.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    /// Código do país do telefone (ex.: `+55`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone_country_code: Option<String>,
    /// Telefone (pontuação é aceita e descartada).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// UF.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// Logradouro. Exigido pelo boleto registrado.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub street: Option<String>,
    /// CEP (pontuação é aceita e descartada).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zip_code: Option<String>,
}

impl PayerRegistrationBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            city: None,
            complement: None,
            country: None,
            document: None,
            email: None,
            name: None,
            neighborhood: None,
            number: None,
            phone_country_code: None,
            phone_number: None,
            state: None,
            street: None,
            zip_code: None,
        }
    }

    /// Preenche `city`.
    #[must_use]
    #[inline]
    pub fn city(mut self, city: impl Into<String>) -> Self {
        self.city = Some(city.into());
        self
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

    /// Preenche `name`.
    #[must_use]
    #[inline]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Preenche `neighborhood`.
    #[must_use]
    #[inline]
    pub fn neighborhood(mut self, neighborhood: impl Into<String>) -> Self {
        self.neighborhood = Some(neighborhood.into());
        self
    }

    /// Preenche `number`.
    #[must_use]
    #[inline]
    pub fn number(mut self, number: impl Into<String>) -> Self {
        self.number = Some(number.into());
        self
    }

    /// Preenche `phone_country_code`.
    #[must_use]
    #[inline]
    pub fn phone_country_code(mut self, phone_country_code: impl Into<String>) -> Self {
        self.phone_country_code = Some(phone_country_code.into());
        self
    }

    /// Preenche `phone_number`.
    #[must_use]
    #[inline]
    pub fn phone_number(mut self, phone_number: impl Into<String>) -> Self {
        self.phone_number = Some(phone_number.into());
        self
    }

    /// Preenche `state`.
    #[must_use]
    #[inline]
    pub fn state(mut self, state: impl Into<String>) -> Self {
        self.state = Some(state.into());
        self
    }

    /// Preenche `street`.
    #[must_use]
    #[inline]
    pub fn street(mut self, street: impl Into<String>) -> Self {
        self.street = Some(street.into());
        self
    }

    /// Preenche `zip_code`.
    #[must_use]
    #[inline]
    pub fn zip_code(mut self, zip_code: impl Into<String>) -> Self {
        self.zip_code = Some(zip_code.into());
        self
    }
}

/// Corpo de `POST /v1/checkout/public/checkouts/{token}/coupon`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PreviewCouponBody {
    /// Ofertas marcadas até agora, para a base bater com a do pagamento.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accepted_bumps: Option<Vec<i32>>,
    /// Código digitado.
    pub code: String,
    /// A prova de trabalho desta simulação.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub pow: Nullable<PowSolutionBody>,
}

impl PreviewCouponBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(code: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            accepted_bumps: None,
            pow: Nullable::Absent,
        }
    }

    /// Preenche `accepted_bumps`.
    #[must_use]
    #[inline]
    pub fn accepted_bumps(
        mut self,
        accepted_bumps: impl IntoIterator<Item = impl Into<i32>>,
    ) -> Self {
        self.accepted_bumps = Some(accepted_bumps.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `pow`.
    #[must_use]
    #[inline]
    pub fn pow(mut self, pow: impl Into<Nullable<PowSolutionBody>>) -> Self {
        self.pow = pow.into();
        self
    }
}

/// Uma oferta extra que o pagador pode marcar, como ele a vê.
///
/// ⚠️ A `position` **não** é identificador interno: é a ordem da linha
/// dentro desta cesta, não serve fora dela e não diz nada sobre nenhuma outra.
/// É ela que volta em `accepted_bumps` ao pagar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PublicCheckoutBumpDto {
    /// O que está sendo oferecido.
    pub description: String,
    /// Quanto a compra aumenta ao marcar (decimal em texto; é **valor**).
    #[serde(with = "crate::wire::exact")]
    pub line_total: Decimal,
    /// O que o pagador recebe se marcar.
    pub nature: CheckoutItemNature,
    /// Ordem da linha dentro desta cesta; é o que se manda em `accepted_bumps`.
    pub position: i32,
    /// Quantidade (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Preço unitário (decimal em texto; é **taxa**).
    #[serde(with = "crate::wire::exact")]
    pub unit_price: Decimal,
}

/// A cobrança cripto como o **pagador anônimo** a vê.
///
/// ⚠️ Sem posição na carteira, sem impressão digital dela e sem hash de
/// transação: nada disso ajuda a pagar. Decimais em texto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PublicCheckoutCryptoDto {
    /// Endereço exclusivo desta cobrança.
    pub address: String,
    /// Criptomoeda: `XMR`, `BTC`, `LTC` ou `DOGE`.
    pub asset: CheckoutCryptoAsset,
    /// Menor número de confirmações entre as entradas vistas.
    pub confirmations: i32,
    /// Valor travado no ativo.
    #[serde(with = "crate::wire::exact")]
    pub crypto_amount: Decimal,
    /// Fim da cotação travada (RFC3339).
    pub expires_at: DateTime<Utc>,
    /// Valor da compra, na moeda dela.
    #[serde(with = "crate::wire::exact")]
    pub fiat_amount: Decimal,
    /// Moeda da compra (ISO 4217).
    pub fiat_currency: String,
    /// Fim da carência (RFC3339): pagamento atrasado ainda vale até aqui.
    pub grace_until: DateTime<Utc>,
    /// Link que as carteiras entendem, para o QR code
    /// (ex.: `monero:<endereço>?tx_amount=0.01`).
    pub payment_uri: String,
    /// `awaiting`, `detected`, `partial`, `paid`, `expired` ou `closed`.
    pub progress: CheckoutCryptoProgress,
    /// Preço de 1 unidade do ativo na moeda da compra, na emissão.
    #[serde(with = "crate::wire::exact")]
    pub quote: Decimal,
    /// Visto na rede, confirmado ou não.
    #[serde(with = "crate::wire::exact")]
    pub received_amount: Decimal,
    /// Quanto falta chegar.
    #[serde(with = "crate::wire::exact")]
    pub remaining_amount: Decimal,
    /// Confirmações que a rede exige para liberar.
    pub required_confirmations: i32,
}

/// A vista pública da cesta: a resposta das **duas** rotas anônimas.
///
/// ⚠️ Não há id de cesta, de título, de tenant, de carteira, de plano nem de
/// cobrança, e não há nome, documento, endereço ou cartão de ninguém.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PublicCheckoutDto {
    /// Se a tela desenha o campo de cupom. `false` = o lojista o
    /// desligou, e a simulação e o pagamento recusam o código digitado.
    pub accepts_coupon: bool,
    /// Métodos que o pagador pode escolher (vazio quando já está pago).
    pub allowed_methods: Vec<CheckoutMethodName>,
    /// Layout e paleta que o lojista escolheu. `null` quando
    /// ninguém escolheu: a página segue o padrão do domínio onde está servida.
    /// Só a leitura da cesta preenche; a resposta do pagamento sai sem ele.
    pub appearance: Option<CheckoutAppearanceDto>,
    /// Cupom que o comprador resgatou, na grafia da campanha. Vazio
    /// = nenhum, inclusive antes de pagar: a simulação não consome nada.
    pub applied_coupon_code: String,
    /// Quanto esse cupom abateu (decimal em texto; vazio = nenhum).
    ///
    /// ⚠️ O `items_total` continua sendo o valor **cheio**. O que a cobrança
    /// leva é `items_total` menos este abatimento, mais o frete escolhido: sem
    /// este campo a página mostraria o cheio ao lado de um PIX emitido com
    /// desconto.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub applied_coupon_discount: Option<Decimal>,
    /// Ofertas extras ainda não marcadas (vazio = nenhuma).
    ///
    /// ⚠️ Não entram em `items` nem em `items_total`: o total mostrado é o que
    /// se paga sem marcar nada. Some da vista depois que a cesta é paga.
    pub bumps: Vec<PublicCheckoutBumpDto>,
    /// Para onde o botão "voltar à loja" leva quem desiste (vazio = a página não mostra o botão). A página acrescenta
    /// `status`=canceled`.
    pub cancel_url: String,
    /// Desafio 3-D Secure pendente, quando o emissor exigiu autenticação.
    ///
    /// ⚠️ Ausente em toda leitura, e presente **só** na resposta do pagamento
    /// que o criou: é credencial de uso único.
    pub card_authentication: Option<CardChallengeDto>,
    /// Criptomoedas que o pagador pode escolher em `crypto`, na
    /// ordem de exibição. Vazia sem `crypto` e depois de pagar.
    pub crypto_assets: Vec<String>,
    /// Moeda ISO 4217.
    pub currency: String,
    /// Prazo da cesta (RFC3339; `null` = sem prazo).
    ///
    /// ⚠️ É o único relógio que a página anônima mostra, e ele é honesto: quando
    /// zera, a tela **relê** em vez de decidir sozinha que expirou. Quem decide
    /// isso é o servidor, que a partir daí devolve o mesmo `404` de todo
    /// desfecho negativo.
    pub expires_at: Option<DateTime<Utc>>,
    /// O **formulário** que a tela desenha: passos, colunas,
    /// campos e regras. Ausente = o lojista não montou formulário, e a tela
    /// desenha a ficha (`payer_form`).
    ///
    /// ⚠️ São as PERGUNTAS, nunca as respostas.
    pub form: Option<Map<String, Value>>,
    /// Instrumento já emitido. Ausente = escolha um método; nunca significa erro.
    pub instrument: Option<PublicCheckoutInstrumentDto>,
    /// Linhas da cesta, na ordem de exibição.
    pub items: Vec<PublicCheckoutItemDto>,
    /// Soma das linhas (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub items_total: Decimal,
    /// `false` = cesta de TESTE: a página mostra a faixa "modo
    /// de teste", e o pagamento é simulado (cartões `tok_test_*`).
    pub livemode: bool,
    /// Idioma da página: `pt-BR`, `en-US` ou `es-ES`.
    pub locale: String,
    /// A logo da loja. `null` quando nem a organização nem o
    /// tenant gravaram uma. Como `appearance`, só a leitura da cesta preenche.
    pub logo: Option<CheckoutLogoDto>,
    /// Teto de parcelas declarado pelo lojista. As opções vêm de
    /// `POST.../installments`; ausente = a cesta não limita.
    pub max_installments: Option<i32>,
    /// O item que deu o teto. Ausente = sem motivo declarado.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_installments_note: Option<String>,
    /// Nome de quem está cobrando (vazio = não resolvido).
    pub payee_display_name: String,
    /// O cadastro do pagador, presente **só** com sessão identificada.
    pub payer: Option<PublicPayerDto>,
    /// A **ficha**: o que esta cesta pergunta, na ordem de exibição.
    ///
    /// ⚠️ Não é dado pessoal: é a lista de PERGUNTAS, nunca as
    /// respostas. É ela que faz a tela desenhar exatamente o que o pagamento vai
    /// exigir, em vez de um formulário decidido no deploy do front.
    pub payer_form: Vec<CheckoutFormFieldDto>,
    /// Valor de cada ciclo do plano (decimal em texto; vazio = nenhum).
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub plan_amount: Option<Decimal>,
    /// Nome do plano assinado junto (vazio = nenhum).
    pub plan_name: String,
    /// A conta da **assinatura** nesta compra. Ausente = a cesta não
    /// tem plano, ou já foi paga.
    ///
    /// 🚨 É o que impede a soma de parecer errada na cesta **mista**: ali o
    /// total de hoje é a mercadoria MAIS o primeiro ciclo, e `items_total`
    /// carrega só a mercadoria. Sem este bloco o comprador veria um violão de
    /// R$ 300 e um boleto de R$ 500, e nada na página explicando os R$ 200.
    pub recurrence: Option<PublicRecurrenceDto>,
    /// A cesta já virou documento e o instrumento dela morreu sem pagar: volta
    /// a oferecer os métodos (menos cartão) para emitir outro contra o mesmo
    /// título, com itens, cupom, frete e cadastro já fechados.
    pub reopened: bool,
    /// Para onde a tela manda o pagador depois de pagar (vazio = nenhum). A
    /// página acrescenta `status`=paid`.
    pub return_url: String,
    /// O frete desta cesta. Ausente = não despacha mercadoria, e a
    /// tela não desenha o passo de frete.
    pub shipping: Option<PublicShippingDto>,
    /// `open` (dá para pagar) ou `paid` (acabou de ser pago).
    ///
    /// Revogada, expirada e cesta morta não aparecem aqui: viram o mesmo `404`
    /// de token inexistente.
    pub status: PublicCheckoutStatus,
    /// A versão do motor de template que desenha a página,
    /// `maior.menor`: a de `appearance`, ou `1.0` (o motor antigo) quando
    /// ninguém escolheu. Como `appearance`, só a leitura da cesta preenche;
    /// `null` na resposta do pagamento.
    pub template_version: Option<String>,
    /// Termos que o pagador precisa aceitar, na versão congelada na
    /// cesta. `null` = sem termos. O pagamento manda `terms_accepted_version`.
    pub terms: Option<CheckoutTermsViewDto>,
    /// A medição da loja: o GA4 e o Meta Pixel que a página carrega.
    /// `null` quando ninguém configurou, e então a página não fala com
    /// terceiro nenhum. Como `logo`, só a leitura da cesta preenche.
    pub tracking: Option<CheckoutTrackingDto>,
    /// Domínios VERIFICADOS do tenant da cesta (até 20),
    /// pode embutir a cesta (`/e/<token>`) e de quem a página aceita
    /// `postMessage`. Domínio pendente e domínio de outro tenant nunca
    /// aparecem. Vazio na resposta do pagamento (só a leitura preenche).
    pub trusted_domains: Vec<String>,
}

/// Instrumento de pagamento, como o **pagador anônimo** o vê.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PublicCheckoutInstrumentDto {
    /// Quanto este instrumento cobra, decimal em texto na moeda da cesta
    /// (`null` em `crypto`, onde vale `crypto.fiat_amount`).
    #[serde(default, with = "crate::wire::exact")]
    pub amount: Option<Decimal>,
    /// Linha digitável do boleto (vazio fora do boleto).
    pub boleto_barcode: String,
    /// Endereço do boleto imprimível (vazio fora do boleto).
    pub boleto_url: String,
    /// O lado cripto; ausente fora de `crypto`.
    pub crypto: Option<PublicCheckoutCryptoDto>,
    /// Vencimento do instrumento (`YYYY-MM-DD`; `null` = método sem vencimento).
    pub due_date: Option<NaiveDate>,
    /// Método emitido: `pix`, `boleto`, `card` ou `crypto`.
    pub method: CheckoutMethodName,
    /// Copia e cola do PIX (vazio fora do PIX).
    pub qr_code: String,
}

/// Uma linha da cesta, como o **pagador anônimo** a vê.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PublicCheckoutItemDto {
    /// O que está sendo comprado.
    pub description: String,
    /// Total da linha (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub line_total: Decimal,
    /// Preço unitário cheio, o "de" da promoção, em **taxa**: a
    /// página o mostra riscado ao lado do `unit_price`. Vazio = sem promoção.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub list_price: Option<Decimal>,
    /// O que o pagador recebe nesta linha: `physical`, `digital`,
    /// `service` ou `unspecified`. `unspecified` é linha sem afirmação, e a tela não desenha ícone
    /// nenhum nela.
    pub nature: CheckoutItemNature,
    /// Quantidade (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Preço unitário (decimal em texto).
    ///
    /// ⚠️ A tela formata com a régua de **taxa**, não a de valor: cortar em duas
    /// casas mostraria `R$ 0,33` numa linha de 3 × `0,3333` que soma `R$ 1,00`.
    #[serde(with = "crate::wire::exact")]
    pub unit_price: Decimal,
}

string_enum! {
    /// Estado da cesta para o pagador: só documenta os valores, o fio é texto.
    pub enum PublicCheckoutStatus {
        Open = "open",
        Paid = "paid",
    }
}

/// O cadastro do pagador, liberado **só** pela sessão identificada.
///
/// 🚨 Ausente na leitura anônima sempre, inclusive quando a cesta é nominal e o
/// cadastro existe inteiro: devolvê-lo mascarado já seria devolver, porque
/// confirmaria que aquele token tem cadastro por trás.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PublicPayerDto {
    /// Cidade.
    pub city: String,
    /// Complemento.
    pub complement: String,
    /// País ISO 3166-1 alpha-2.
    pub country: String,
    /// CPF/CNPJ, só dígitos.
    pub document: String,
    /// E-mail cadastrado.
    pub email: String,
    /// Nome como consta no cadastro.
    pub name: String,
    /// Bairro.
    pub neighborhood: String,
    /// Número.
    pub number: String,
    /// Telefone cadastrado.
    pub phone: String,
    /// UF.
    pub state: String,
    /// Logradouro.
    pub street: String,
    /// CEP, só dígitos.
    pub zip_code: String,
}

/// O que a assinatura cobra hoje e o que ela passa a cobrar. Este bloco existe para a página
/// poder ESCREVER a frase "hoje R$ X, e a partir de DD/MM R$ Y por mês".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PublicRecurrenceDto {
    /// Dias que o proporcional cobre. `0` fora dele.
    pub covered_days: i32,
    /// Quanto a mensalidade acrescenta ao total de **hoje** (decimal em texto).
    ///
    /// ⚠️ Vazio é "nada a cobrar hoje", e não zero: período de teste e piso de
    /// dias respondem assim, e o total de hoje é só a mercadoria.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub first_cycle_amount: Option<Decimal>,
    /// Por que o valor é esse: `full`, `prorated`, `fixed`, `trial`, `skipped`.
    ///
    /// A tela escolhe a frase por aqui: "primeiro mês proporcional" não é a
    /// mesma promessa que "primeiro mês por R$ 1".
    pub first_cycle_kind: CheckoutFirstCycleKind,
    /// `monthly` | `quarterly` | `semiannual` | `annual`.
    pub frequency: CheckoutFrequency,
    /// Quando a assinatura passa a cobrar sozinha (`YYYY-MM-DD`): o "a partir
    /// de" da frase.
    pub next_charge_on: NaiveDate,
    /// Valor cheio de cada ciclo seguinte (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub recurring_amount: Decimal,
}

/// O frete da cesta, como a **tela do comprador** o lê.
///
/// ⚠️ **Não carrega origem nem medidas**: depósito, peso e cubagem são dado do
/// lojista, e publicá-los na página anônima entregaria a logística dele a quem
/// tivesse um token.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PublicShippingDto {
    /// O que ele já escolheu (ausente = a tela desenha o passo de frete).
    pub chosen: Option<ShippingOptionDto>,
    /// O CEP que ele já digitou, normalizado (vazio = ainda não cotou).
    pub destination_postal_code: String,
}

/// A chave recém-criada, com o valor INTEIRO (única vez).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PublishableKeyCreatedDto {
    /// O registro.
    pub key: CheckoutPublishableKeyDto,
    /// `pk_live_…` ou `pk_test_…`. Vai no front do integrador (não é segredo
    /// de servidor), mas só sai aqui: o serviço guarda o hash.
    pub publishable_key: String,
}

string_enum! {
    /// Modo de uma chave publicável.
    pub enum PublishableKeyMode {
        Live = "live",
        Test = "test",
    }
}

/// Corpo de `POST /v1/checkout/public/checkouts/{token}/installments`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct QuoteInstallmentsBody {
    /// Ofertas marcadas até agora: entram no valor, como no pagamento.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accepted_bumps: Option<Vec<i32>>,
    /// Cupom digitado, quando há. Exige `pow`, como a prévia do cupom.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub coupon_code: Nullable<String>,
    /// Prova de trabalho, só com cupom.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub pow: Nullable<PowSolutionBody>,
}

impl QuoteInstallmentsBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            accepted_bumps: None,
            coupon_code: Nullable::Absent,
            pow: Nullable::Absent,
        }
    }

    /// Preenche `accepted_bumps`.
    #[must_use]
    #[inline]
    pub fn accepted_bumps(
        mut self,
        accepted_bumps: impl IntoIterator<Item = impl Into<i32>>,
    ) -> Self {
        self.accepted_bumps = Some(accepted_bumps.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `coupon_code`.
    #[must_use]
    #[inline]
    pub fn coupon_code(mut self, coupon_code: impl Into<Nullable<String>>) -> Self {
        self.coupon_code = coupon_code.into();
        self
    }

    /// Preenche `pow`.
    #[must_use]
    #[inline]
    pub fn pow(mut self, pow: impl Into<Nullable<PowSolutionBody>>) -> Self {
        self.pow = pow.into();
        self
    }
}

/// Corpo de `POST /v1/checkout/public/checkouts/{token}/shipping/quotes`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct QuoteShippingBody {
    /// CEP de destino, como a pessoa digitou. Sai normalizado na resposta.
    pub destination_postal_code: String,
    /// A prova de trabalho desta cotação.
    ///
    /// Cotar vira chamada a transportadora: sem a prova, a rota mais cara do
    /// serviço seria a mais fácil de martelar.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub pow: Nullable<PowSolutionBody>,
}

impl QuoteShippingBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(destination_postal_code: impl Into<String>) -> Self {
        Self {
            destination_postal_code: destination_postal_code.into(),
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

/// Corpo de `POST /v1/checkout/domains`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RegisterDomainBody {
    /// O nome, só o nome: `loja.exemplo.com.br`.
    ///
    /// ⚠️ Sem esquema, sem caminho, sem porta e sem curinga. O serviço recusa em
    /// vez de adivinhar o que a pessoa quis dizer: adivinhar aqui faria a lista
    /// guardar um nome diferente do que ela leu na tela.
    pub domain: String,
}

impl RegisterDomainBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(domain: impl Into<String>) -> Self {
        Self {
            domain: domain.into(),
        }
    }
}

/// O erro que a página viu. Tudo em slug: o serviço descarta o
/// que não for, e nunca registra texto livre.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReportClientErrorBody {
    /// O código que o navegador viu, em slug (`[a-z0-9_.]`, até 64).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// NOMES dos campos envolvidos (`zip_code`), nunca o valor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fields: Option<Vec<String>>,
    /// O método escolhido, quando houver.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    /// Onde quebrou: `card_tokenize`, `card_3ds`, `wallet`, `pix`, `boleto`,
    /// `submit`, `render` ou `network`. Fora da lista vira `other`.
    pub stage: String,
}

impl ReportClientErrorBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(stage: impl Into<String>) -> Self {
        Self {
            stage: stage.into(),
            code: None,
            fields: None,
            method: None,
        }
    }

    /// Preenche `code`.
    #[must_use]
    #[inline]
    pub fn code(mut self, code: impl Into<String>) -> Self {
        self.code = Some(code.into());
        self
    }

    /// Preenche `fields`.
    #[must_use]
    #[inline]
    pub fn fields(mut self, fields: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.fields = Some(fields.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `method`.
    #[must_use]
    #[inline]
    pub fn method(mut self, method: impl Into<String>) -> Self {
        self.method = Some(method.into());
        self
    }
}

/// Corpo de `POST /v1/checkout/projections/{id}/retry`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct RetryProjectionBody {
    /// Organização dona (vazio = escopo tenant).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
}

impl RetryProjectionBody {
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

/// O segredo recém-gerado (única vez).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReturnSecretRotatedDto {
    /// Quando girou (RFC3339).
    pub rotated_at: DateTime<Utc>,
    /// `rs_` + 64 hex. Guardar na API do integrador: é a chave do
    /// HMAC-SHA256 de `sig`. O anterior deixa de valer na hora.
    pub secret: Secret,
}

/// Se o tenant tem segredo de retorno.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReturnSecretStatusDto {
    /// `false` = a `return_url` sai sem `sig`.
    pub configured: bool,
    /// Último giro (RFC3339). `null` quando não há segredo.
    pub rotated_at: Option<DateTime<Utc>>,
}

/// Corpo de `POST /v1/checkout/checkouts/{id}/revoke`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct RevokeCheckoutBody {
    /// Organização dona (vazio = escopo tenant).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
}

impl RevokeCheckoutBody {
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

/// Corpo de `POST /v1/checkout/forms` e `PUT /v1/checkout/forms/{id}`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SavedFormBody {
    /// O formulário, versão `1` (o mesmo `form` da criação da cesta). Quem
    /// confere é o serviço, e a recusa diz o caminho do que está errado.
    pub form: Map<String, Value>,
    /// Se passa a ser o padrão do escopo (tira a marca do anterior).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_default: Option<bool>,
    /// Como o lojista o chama, até 80 caracteres.
    pub name: String,
}

impl SavedFormBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(form: Map<String, Value>, name: impl Into<String>) -> Self {
        Self {
            form,
            name: name.into(),
            is_default: None,
        }
    }

    /// Preenche `is_default`.
    #[must_use]
    #[inline]
    pub fn is_default(mut self, is_default: bool) -> Self {
        self.is_default = Some(is_default);
        self
    }
}

/// Um formulário salvo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SavedFormDto {
    /// Criação, RFC 3339.
    pub created_at: DateTime<Utc>,
    /// O formulário na forma canônica (o mesmo vocabulário do `form` da
    /// cesta).
    pub form: Map<String, Value>,
    /// O que a cesta referencia como `form_id`.
    pub id: String,
    /// Do tenant, visto de uma organização: ela lê e usa, mas não altera.
    pub inherited: bool,
    /// Padrão do próprio escopo: a cesta sem ficha nem formulário o usa
    /// quando ele cabe nos métodos dela.
    pub is_default: bool,
    /// Como o lojista o chama.
    pub name: String,
    /// Última alteração, RFC 3339. Ausente = nunca alterado.
    pub updated_at: Option<DateTime<Utc>>,
}

/// A lista de formulários do escopo da sessão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SavedFormListDto {
    /// Por nome.
    pub items: Vec<SavedFormDto>,
}

/// Corpo de `PUT /v1/checkout/appearance`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SetCheckoutAppearanceBody {
    /// A cor da marca, `#rrggbb`. Ausente ou `null`: sem cor própria, vale a
    /// paleta.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub brand_color: Nullable<String>,
    /// `retos`, `suaves` (o padrão) ou `redondos`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub corners: Nullable<CheckoutCorners>,
    /// `padrao` (o padrão), `neutra`, `geometrica` ou `classica`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub font: Nullable<CheckoutFont>,
    /// `bilhete`, `vitrine` ou `direto`.
    pub layout: CheckoutLayout,
    /// `auto` (o padrão), `claro` ou `escuro`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub mode: Nullable<CheckoutMode>,
    /// `floresta`, `oceano`, `ameixa`, `ambar` ou `grafite`.
    pub palette: CheckoutPalette,
    /// A versão do motor de template: `1.0` ou `1.1`. Ausente
    /// ou `null`: mantém a da escolha já gravada e, na primeira gravação, usa
    /// a atual. Versão desconhecida é recusada (422).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub template_version: Nullable<String>,
    /// Os tokens de design. Ausente ou `null`: todos no
    /// padrão.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub tokens: Nullable<CheckoutAppearanceTokensBody>,
}

impl SetCheckoutAppearanceBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(layout: CheckoutLayout, palette: CheckoutPalette) -> Self {
        Self {
            layout,
            palette,
            brand_color: Nullable::Absent,
            corners: Nullable::Absent,
            font: Nullable::Absent,
            mode: Nullable::Absent,
            template_version: Nullable::Absent,
            tokens: Nullable::Absent,
        }
    }

    /// Preenche `brand_color`.
    #[must_use]
    #[inline]
    pub fn brand_color(mut self, brand_color: impl Into<Nullable<String>>) -> Self {
        self.brand_color = brand_color.into();
        self
    }

    /// Preenche `corners`.
    #[must_use]
    #[inline]
    pub fn corners(mut self, corners: impl Into<Nullable<CheckoutCorners>>) -> Self {
        self.corners = corners.into();
        self
    }

    /// Preenche `font`.
    #[must_use]
    #[inline]
    pub fn font(mut self, font: impl Into<Nullable<CheckoutFont>>) -> Self {
        self.font = font.into();
        self
    }

    /// Preenche `mode`.
    #[must_use]
    #[inline]
    pub fn mode(mut self, mode: impl Into<Nullable<CheckoutMode>>) -> Self {
        self.mode = mode.into();
        self
    }

    /// Preenche `template_version`.
    #[must_use]
    #[inline]
    pub fn template_version(mut self, template_version: impl Into<Nullable<String>>) -> Self {
        self.template_version = template_version.into();
        self
    }

    /// Preenche `tokens`.
    #[must_use]
    #[inline]
    pub fn tokens(mut self, tokens: impl Into<Nullable<CheckoutAppearanceTokensBody>>) -> Self {
        self.tokens = tokens.into();
        self
    }
}

/// Corpo de `PUT /v1/checkout/appearance/logo`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SetCheckoutLogoBody {
    /// A imagem em base64 (padrão). O tipo não é declarado: o serviço o lê
    /// dos primeiros bytes e aceita PNG, JPEG ou WebP, até 64 KiB.
    pub data_base64: String,
}

impl SetCheckoutLogoBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(data_base64: impl Into<String>) -> Self {
        Self {
            data_base64: data_base64.into(),
        }
    }
}

/// Corpo de `PUT /v1/checkout/appearance/tracking`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct SetCheckoutTrackingBody {
    /// `G-` seguido de 4 a 16 letras ou dígitos. Ausente, `null` ou vazio:
    /// sem GA4.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub ga4_measurement_id: Nullable<String>,
    /// De 5 a 20 dígitos. Ausente, `null` ou vazio: sem Pixel.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub meta_pixel_id: Nullable<String>,
}

impl SetCheckoutTrackingBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            ga4_measurement_id: Nullable::Absent,
            meta_pixel_id: Nullable::Absent,
        }
    }

    /// Preenche `ga4_measurement_id`.
    #[must_use]
    #[inline]
    pub fn ga4_measurement_id(mut self, ga4_measurement_id: impl Into<Nullable<String>>) -> Self {
        self.ga4_measurement_id = ga4_measurement_id.into();
        self
    }

    /// Preenche `meta_pixel_id`.
    #[must_use]
    #[inline]
    pub fn meta_pixel_id(mut self, meta_pixel_id: impl Into<Nullable<String>>) -> Self {
        self.meta_pixel_id = meta_pixel_id.into();
        self
    }
}

/// Corpo de `PUT /v1/checkout/code-channel`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SetCodeChannelBody {
    /// `email` ou `whatsapp`.
    ///
    /// ⚠️ `sms` é recusado **pelo nome**: é a palavra que o integrador vai
    /// tentar, e um erro genérico o faria procurar erro de digitação num canal
    /// que a plataforma decidiu não ter.
    pub channel: CheckoutCodeChannel,
    /// Template aprovado no provider, obrigatório quando o canal é `whatsapp`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub whatsapp_template_id: Option<String>,
}

impl SetCodeChannelBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(channel: CheckoutCodeChannel) -> Self {
        Self {
            channel,
            whatsapp_template_id: None,
        }
    }

    /// Preenche `whatsapp_template_id`.
    #[must_use]
    #[inline]
    pub fn whatsapp_template_id(mut self, whatsapp_template_id: impl Into<String>) -> Self {
        self.whatsapp_template_id = Some(whatsapp_template_id.into());
        self
    }
}

/// Uma opção de frete: o que a cotação oferece e o que a escolha congela.
///
/// ⚠️ O `id` **não é identificador interno**: é o que a própria página
/// devolve no passo seguinte, não serve fora desta cotação, e a cotação morre no
/// prazo dela.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ShippingOptionDto {
    /// Transportadora, por extenso.
    pub carrier_name: String,
    /// O que a página devolve ao escolher.
    pub id: String,
    /// Quanto custa (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub price: Decimal,
    /// Serviço, por extenso.
    pub service_name: String,
    /// Prazo em dias úteis.
    pub transit_days: i32,
}

/// A lista de opções, como a tela do comprador a lê.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ShippingQuoteDto {
    /// Moeda da **cesta**: o frete é cobrado junto com ela.
    pub currency: String,
    /// Para onde foi cotado, normalizado.
    pub destination_postal_code: String,
    /// ⚠️ **Vazio é desfecho, não erro**: "ninguém entrega nesse CEP" é uma
    /// resposta que a página precisa poder dar.
    pub options: Vec<ShippingOptionDto>,
}

/// Uma cesta **paga** cuja projeção em venda esgotou o orçamento.
///
/// 🚨 Cada linha é dinheiro que entrou sem virar venda: o título foi pago, o
/// estoque não baixou, não há documento e o lojista não vê pedido nenhum.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StuckProjectionDto {
    /// Tentativas gastas. Chega aqui igual ao teto da varredura.
    pub attempts: i32,
    /// Quando a cesta virou documento (RFC3339).
    pub consumed_at: DateTime<Utc>,
    /// Quando a cesta nasceu (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Moeda da cesta.
    pub currency: String,
    /// Snowflake da cesta.
    pub id: String,
    /// Total cobrado (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub items_total: Decimal,
    /// As linhas congeladas da cesta, na ordem de exibição.
    pub lines: Vec<StuckProjectionLineDto>,
    /// Organização dona (vazio = escopo tenant).
    pub organization_id: String,
    /// Pessoa que pagou.
    pub person_id: String,
    /// Onde parou e por quê, em texto do domínio.
    pub reason: String,
    /// O título que o cliente pagou. É por ele que se confronta o dinheiro que
    /// entrou com a venda que não nasceu.
    pub resulting_receivable_id: String,
}

/// Uma linha da cesta parada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StuckProjectionLineDto {
    /// O que estava sendo comprado.
    pub description: String,
    /// Variante do catálogo; vazia na linha de texto livre, que é o motivo mais
    /// comum de a cesta ser recusada por conteúdo.
    pub external_variant_id: String,
    /// Quantidade (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Preço unitário congelado na cesta (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub unit_price: Decimal,
}

/// Página da fila de projeções paradas (envelope keyset).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StuckProjectionsPageDto {
    /// Cestas paradas, da mais nova para a mais antiga.
    pub items: Vec<StuckProjectionDto>,
    /// Cursor da próxima página; vazio = fim.
    pub next_page_token: String,
}

impl crate::Page for StuckProjectionsPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for StuckProjectionsPageDto {
    type Item = StuckProjectionDto;
    fn into_items(self) -> Vec<StuckProjectionDto> {
        self.items
    }
}

/// O desfecho de uma conferência de DNS.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TenantDomainCheckDto {
    /// O registro como ficou depois da conferência.
    pub domain: TenantDomainDto,
    /// `verified`, `already_verified`, `record_not_found`, `lookup_failed` ou
    /// `too_soon`.
    pub outcome: TenantDomainCheckOutcome,
}

string_enum! {
    /// Resultado da conferência do domínio próprio: só documenta os valores, o fio é texto.
    pub enum TenantDomainCheckOutcome {
        Verified = "verified",
        AlreadyVerified = "already_verified",
        RecordNotFound = "record_not_found",
        LookupFailed = "lookup_failed",
        TooSoon = "too_soon",
    }
}

/// Um domínio do lojista, provado ou não.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TenantDomainDto {
    /// Onde publicar o TXT.
    pub challenge_record: String,
    /// O que publicar.
    ///
    /// ⚠️ **Não é segredo**: ele só serve para o dono da zona provar que é o
    /// dono, e o operador precisa relê-lo quantas vezes for para colar no painel
    /// de DNS.
    pub challenge_value: String,
    /// Quando o registro nasceu (RFC3339).
    pub created_at: DateTime<Utc>,
    /// O nome normalizado.
    pub domain: String,
    /// Id da linha (Snowflake decimal).
    pub id: String,
    /// Última consulta ao DNS (RFC3339).
    pub last_checked_at: Option<DateTime<Utc>>,
    /// Quando a posse foi provada (RFC3339). Nulo = **não** cobre `return_url`.
    pub verified_at: Option<DateTime<Utc>>,
}

/// A lista de domínios do tenant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TenantDomainListDto {
    /// Os domínios, do mais novo ao mais antigo.
    pub domains: Vec<TenantDomainDto>,
}

/// Resposta `200` de `GET /v1/checkout/public/tls-allow`. O Caddy só olha o
/// status; o corpo existe para a spec tipar a resposta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TlsAllowDto {
    /// Sempre `true`: a recusa é `404`.
    pub allowed: bool,
}

/// Corpo de `PUT /v1/checkout/terms/{id}`: gera a versão seguinte.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UpdateCheckoutTermsBody {
    /// Texto integral (1 a 20 000 caracteres).
    pub body: String,
    /// Título (1 a 200 caracteres).
    pub title: String,
}

impl UpdateCheckoutTermsBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(body: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            body: body.into(),
            title: title.into(),
        }
    }
}

/// O código que o pagador recebeu no canal cadastrado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VerifyIdentityBody {
    /// Seis dígitos. ⚠️ A recusa é **uma só** para errado, vencido, já usado e
    /// teto estourado (`challenge_failed`).
    pub code: String,
}

impl VerifyIdentityBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(code: impl Into<String>) -> Self {
        Self { code: code.into() }
    }
}

/// O destino recém-criado, com o segredo (única vez).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WebhookEndpointCreatedDto {
    /// O registro.
    pub endpoint: WebhookEndpointDto,
    /// `whsec_` + 64 hex. Chave do HMAC-SHA256 do cabeçalho
    /// `Ferrazio-Signature: t=<unix>,v1=<hex(hmac(secret, "<t>.<corpo>"))>`.
    pub secret: Secret,
}

/// Um destino de webhook, sem o segredo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WebhookEndpointDto {
    /// Criação (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Rótulo.
    pub description: String,
    /// Eventos assinados.
    pub events: Vec<CheckoutWebhookEvent>,
    /// Id (Snowflake decimal).
    pub id: String,
    /// URL de entrega.
    pub url: String,
}

/// Os destinos do tenant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WebhookEndpointListDto {
    /// Os destinos ativos.
    pub endpoints: Vec<WebhookEndpointDto>,
}
