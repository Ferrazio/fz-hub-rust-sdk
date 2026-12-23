//! Tipos do módulo `shipping`.
// Gerado por scripts/generate.ts. Não edite.

use crate::types::{Nullable, string_enum};
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

/// Para onde mandar o navegador, e o `state` que tem de voltar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CarrierAuthorizationDto {
    /// A tela de consentimento da transportadora.
    pub authorize_url: String,
    /// Quando o `state` morre.
    pub expires_at: DateTime<Utc>,
    /// Uso único, e só por 10 minutos.
    pub state: String,
}

/// Uma transportadora conectável, com a situação dela para este tenant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CarrierDto {
    /// Até quando o acesso atual vale. A renovação é automática.
    pub access_expires_at: Option<DateTime<Utc>>,
    /// `false` quando a plataforma não tem o aplicativo desta transportadora
    /// configurado: autorizar responde 412.
    pub available: bool,
    /// Código estável (`melhor_envio`).
    pub code: String,
    /// Quando foi autorizada pela última vez.
    pub connected_at: Option<DateTime<Utc>>,
    /// Por que a transportadora parou de cotar, quando parou.
    pub last_error: Option<String>,
    /// Nome legível.
    pub name: String,
    /// `not_connected` | `active` | `reauth_required`.
    pub status: ShippingCarrierStatus,
}

/// Uma transportadora que não respondeu, e por quê.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CarrierFailureDto {
    /// Quem não respondeu.
    pub carrier_code: String,
    /// Código do motivo; o detalhe fica no log do serviço.
    pub reason: String,
}

/// As transportadoras conectáveis.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CarriersDto {
    /// Uma linha por transportadora que a plataforma conhece.
    pub items: Vec<CarrierDto>,
}

/// O corpo de `POST /v1/shipping/carriers/{code}/authorize/complete`.
///
/// ⚠️ `state` e `code` são exatamente o que a transportadora devolveu na URL de
/// retorno. Nenhum token entra por este corpo: a troca é feita pelo serviço.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CompleteCarrierAuthorizationBody {
    /// O `code` que a transportadora devolveu no retorno.
    pub code: String,
    /// O `state` emitido em `/authorize`. Só vale uma vez, e só por 10 min.
    pub state: String,
}

impl CompleteCarrierAuthorizationBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(code: impl Into<String>, state: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            state: state.into(),
        }
    }
}

/// Cadastro de uma tabela de frete do lojista.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateRateTableBody {
    /// As faixas. Duas que cubram o mesmo par (CEP, peso) são recusadas.
    pub bands: Vec<RateBandBody>,
    /// Divisor de cubagem em cm³/kg (6000 é o usual do mercado).
    ///
    /// Ausente ou zero = esta tabela **não** cuba, cobra pelo peso real. É uma
    /// escolha do lojista, e não um default esquecido: quem entrega de motoboy
    /// na mesma cidade cobra por peso.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cubage_divisor: Nullable<i32>,
    /// Nome interno: "Entrega própria", "Motoboy zona sul".
    pub name: String,
    /// Como a opção aparece para quem compra.
    pub service_name: String,
}

impl CreateRateTableBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        bands: impl IntoIterator<Item = impl Into<RateBandBody>>,
        name: impl Into<String>,
        service_name: impl Into<String>,
    ) -> Self {
        Self {
            bands: bands.into_iter().map(Into::into).collect(),
            name: name.into(),
            service_name: service_name.into(),
            cubage_divisor: Nullable::Absent,
        }
    }

    /// Preenche `cubage_divisor`.
    #[must_use]
    #[inline]
    pub fn cubage_divisor(mut self, cubage_divisor: impl Into<Nullable<i32>>) -> Self {
        self.cubage_divisor = cubage_divisor.into();
        self
    }
}

/// Desfecho de um `DELETE`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DeleteRateTableDto {
    /// `true` quando a tabela saiu; `false` quando não havia tabela com o id.
    pub deleted: bool,
}

/// Desfecho de desligar uma transportadora.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DisconnectCarrierDto {
    /// `false` quando não havia conexão ligada.
    pub disconnected: bool,
}

/// Um volume a despachar.
///
/// ⚠️ Peso em **grama** e dimensão em **milímetro**, inteiros, exatamente como
/// saem do catálogo: medida física não é dinheiro, e a unidade menor
/// dispensa a pergunta "quantas casas?" em cada fronteira.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PackageBody {
    /// Valor declarado, para seguro e para a nota. Decimal em texto.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub declared_value: Nullable<Decimal>,
    /// Altura, em milímetros.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub height_mm: Nullable<i32>,
    /// Comprimento, em milímetros. As três dimensões andam juntas.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub length_mm: Nullable<i32>,
    /// Peso bruto, em gramas. Obrigatório: sem peso não há cotação.
    pub weight_grams: i32,
    /// Largura, em milímetros.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub width_mm: Nullable<i32>,
}

impl PackageBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(weight_grams: i32) -> Self {
        Self {
            weight_grams,
            declared_value: Nullable::Absent,
            height_mm: Nullable::Absent,
            length_mm: Nullable::Absent,
            width_mm: Nullable::Absent,
        }
    }

    /// Preenche `declared_value`.
    #[must_use]
    #[inline]
    pub fn declared_value(mut self, declared_value: impl Into<Nullable<Decimal>>) -> Self {
        self.declared_value = declared_value.into();
        self
    }

    /// Preenche `height_mm`.
    #[must_use]
    #[inline]
    pub fn height_mm(mut self, height_mm: impl Into<Nullable<i32>>) -> Self {
        self.height_mm = height_mm.into();
        self
    }

    /// Preenche `length_mm`.
    #[must_use]
    #[inline]
    pub fn length_mm(mut self, length_mm: impl Into<Nullable<i32>>) -> Self {
        self.length_mm = length_mm.into();
        self
    }

    /// Preenche `width_mm`.
    #[must_use]
    #[inline]
    pub fn width_mm(mut self, width_mm: impl Into<Nullable<i32>>) -> Self {
        self.width_mm = width_mm.into();
        self
    }
}

/// A cotação congelada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct QuoteDto {
    /// O peso **cobrado**: o maior entre o real e o cubado. É o número que
    /// explica por que uma almofada custa o frete de um tijolo.
    pub billable_weight_grams: i32,
    /// Quando foi cotada.
    pub created_at: DateTime<Utc>,
    /// Para onde vai.
    pub destination_postal_code: String,
    /// Depois disto a cotação não pode mais ser escolhida.
    pub expires_at: DateTime<Utc>,
    /// Quem não respondeu. Vem no corpo de propósito: transportadora que some
    /// sem deixar rastro vira "o frete ficou caro hoje" no suporte.
    pub failures: Vec<CarrierFailureDto>,
    /// Identidade.
    pub id: String,
    /// As opções que responderam, da mais barata para a mais cara.
    pub options: Vec<QuoteOptionDto>,
    /// De onde sai.
    pub origin_postal_code: String,
    /// Soma do peso real dos volumes, em gramas.
    pub total_weight_grams: i32,
}

/// Uma opção de frete dentro de uma cotação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct QuoteOptionDto {
    /// Código da transportadora (`own_table`...).
    pub carrier_code: String,
    /// Nome legível da transportadora.
    pub carrier_name: String,
    /// Quando esta opção foi escolhida. Nulo = ninguém escolheu.
    pub chosen_at: Option<DateTime<Utc>>,
    /// Identidade. É este id que o pedido guarda.
    pub id: String,
    /// O preço **congelado**. É este valor que se cobra.
    #[serde(with = "crate::wire::exact")]
    pub price: Decimal,
    /// Cotação a que pertence.
    pub quote_id: String,
    /// Código do serviço dentro da transportadora.
    pub service_code: String,
    /// Nome legível do serviço, como aparece para quem compra.
    pub service_name: String,
    /// Prazo em dias úteis.
    pub transit_days: i32,
}

/// O pedido de cotação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct QuoteShipmentBody {
    /// Destino. Obrigatório.
    pub destination_postal_code: String,
    /// Origem por CEP, quando não há depósito. Oito dígitos, com ou sem máscara.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub origin_postal_code: Nullable<String>,
    /// Origem por **depósito** (preferido): o serviço pergunta o CEP ao
    /// `stock`. Despacho sai de um lugar que existe no estoque, e não de um
    /// texto que alguém digitou.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub origin_warehouse_id: Nullable<String>,
    /// Os volumes, já medidos. Ao menos um.
    pub packages: Vec<PackageBody>,
}

impl QuoteShipmentBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        destination_postal_code: impl Into<String>,
        packages: impl IntoIterator<Item = impl Into<PackageBody>>,
    ) -> Self {
        Self {
            destination_postal_code: destination_postal_code.into(),
            packages: packages.into_iter().map(Into::into).collect(),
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

/// Uma faixa da tabela do lojista.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RateBandBody {
    /// Início do trecho de CEP, inclusive.
    pub postal_from: String,
    /// Fim do trecho de CEP, inclusive.
    pub postal_to: String,
    /// Preço da faixa. Decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub price: Decimal,
    /// Excedente por quilo acima de `weight_to_grams`.
    ///
    /// Ausente = a faixa **não** extrapola, e peso acima dela não é cotável. É
    /// uma resposta honesta: melhor dizer "não entrego isso" do que inventar um
    /// preço que o lojista paga do próprio bolso.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub price_per_extra_kg: Nullable<Decimal>,
    /// Prazo em dias úteis.
    pub transit_days: i32,
    /// Início da faixa de peso, em gramas, inclusive.
    pub weight_from_grams: i32,
    /// Fim da faixa de peso, em gramas, inclusive.
    pub weight_to_grams: i32,
}

impl RateBandBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(required: RateBandBodyRequired) -> Self {
        Self {
            postal_from: required.postal_from,
            postal_to: required.postal_to,
            price: required.price,
            transit_days: required.transit_days,
            weight_from_grams: required.weight_from_grams,
            weight_to_grams: required.weight_to_grams,
            price_per_extra_kg: Nullable::Absent,
        }
    }

    /// Preenche `price_per_extra_kg`.
    #[must_use]
    #[inline]
    pub fn price_per_extra_kg(mut self, price_per_extra_kg: impl Into<Nullable<Decimal>>) -> Self {
        self.price_per_extra_kg = price_per_extra_kg.into();
        self
    }
}

/// Campos obrigatórios de [`RateBandBody`].
#[derive(Debug, Clone, PartialEq)]
pub struct RateBandBodyRequired {
    /// Início do trecho de CEP, inclusive.
    pub postal_from: String,
    /// Fim do trecho de CEP, inclusive.
    pub postal_to: String,
    /// Preço da faixa. Decimal em texto.
    pub price: Decimal,
    /// Prazo em dias úteis.
    pub transit_days: i32,
    /// Início da faixa de peso, em gramas, inclusive.
    pub weight_from_grams: i32,
    /// Fim da faixa de peso, em gramas, inclusive.
    pub weight_to_grams: i32,
}

/// Uma faixa, como ela volta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RateBandDto {
    /// Início do trecho de CEP, inclusive.
    pub postal_from: String,
    /// Fim do trecho de CEP, inclusive.
    pub postal_to: String,
    /// Preço da faixa.
    #[serde(with = "crate::wire::exact")]
    pub price: Decimal,
    /// Excedente por quilo acima do teto. Nulo = a faixa não extrapola.
    #[serde(default, with = "crate::wire::exact")]
    pub price_per_extra_kg: Option<Decimal>,
    /// Prazo em dias úteis.
    pub transit_days: i32,
    /// Início da faixa de peso, em gramas.
    pub weight_from_grams: i32,
    /// Fim da faixa de peso, em gramas.
    pub weight_to_grams: i32,
}

/// A tabela de frete do lojista.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RateTableDto {
    /// As faixas.
    pub bands: Vec<RateBandDto>,
    /// Quando nasceu.
    pub created_at: DateTime<Utc>,
    /// Divisor de cubagem em cm³/kg. Zero = não cuba.
    pub cubage_divisor: i32,
    /// Identidade.
    pub id: String,
    /// `false` tira a tabela das cotações sem apagar o histórico.
    pub is_active: bool,
    /// Nome interno.
    pub name: String,
    /// Como a opção aparece para quem compra.
    pub service_name: String,
    /// Última alteração. Nulo enquanto ninguém editou.
    pub updated_at: Option<DateTime<Utc>>,
}

/// Página de tabelas de frete.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RateTablesPageDto {
    /// As tabelas, da mais nova para a mais antiga.
    pub items: Vec<RateTableDto>,
    /// Cursor opaco da página seguinte. Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for RateTablesPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for RateTablesPageDto {
    type Item = RateTableDto;
    fn into_items(self) -> Vec<RateTableDto> {
        self.items
    }
}

/// Troca em bloco das faixas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReplaceRateBandsBody {
    /// O conjunto novo, inteiro. Lista vazia deixa a tabela sem cotar nada.
    pub bands: Vec<RateBandBody>,
}

impl ReplaceRateBandsBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(bands: impl IntoIterator<Item = impl Into<RateBandBody>>) -> Self {
        Self {
            bands: bands.into_iter().map(Into::into).collect(),
        }
    }
}

string_enum! {
    /// Situação da conexão com a transportadora: só documenta os
    /// valores, o fio é texto.
    pub enum ShippingCarrierStatus {
        NotConnected = "not_connected",
        Active = "active",
        ReauthRequired = "reauth_required",
    }
}

/// Alteração **parcial** da tabela: campo ausente fica como
/// está.
///
/// 🚨 Ausente não é zero: `cubage_divisor` 0 desliga a cubagem e `is_active`
/// falso tira a tabela das cotações. Quem manda só o nome para renomear não
/// muda o preço de frete nenhum.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct UpdateRateTableBody {
    /// Divisor de cubagem. Ausente = fica como está; **zero** = não cuba.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cubage_divisor: Nullable<i32>,
    /// `false` tira a tabela das cotações **sem** apagar o histórico: cotação já
    /// congelada continua valendo, porque o preço está gravado nela. Ausente =
    /// fica como está.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub is_active: Nullable<bool>,
    /// Nome interno. Ausente = fica como está; em branco é recusado.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub name: Nullable<String>,
    /// Como a opção aparece para quem compra. Ausente = fica como está.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub service_name: Nullable<String>,
}

impl UpdateRateTableBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            cubage_divisor: Nullable::Absent,
            is_active: Nullable::Absent,
            name: Nullable::Absent,
            service_name: Nullable::Absent,
        }
    }

    /// Preenche `cubage_divisor`.
    #[must_use]
    #[inline]
    pub fn cubage_divisor(mut self, cubage_divisor: impl Into<Nullable<i32>>) -> Self {
        self.cubage_divisor = cubage_divisor.into();
        self
    }

    /// Preenche `is_active`.
    #[must_use]
    #[inline]
    pub fn is_active(mut self, is_active: impl Into<Nullable<bool>>) -> Self {
        self.is_active = is_active.into();
        self
    }

    /// Preenche `name`.
    #[must_use]
    #[inline]
    pub fn name(mut self, name: impl Into<Nullable<String>>) -> Self {
        self.name = name.into();
        self
    }

    /// Preenche `service_name`.
    #[must_use]
    #[inline]
    pub fn service_name(mut self, service_name: impl Into<Nullable<String>>) -> Self {
        self.service_name = service_name.into();
        self
    }
}
