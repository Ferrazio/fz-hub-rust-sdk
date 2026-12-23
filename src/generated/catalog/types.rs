//! Tipos do módulo `catalog`.
// Gerado por scripts/generate.ts. Não edite.

use crate::types::{Nullable, string_enum, tagged_union};
use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

/// Corpo de `POST /v1/catalog/collections/{id}/products`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AddCollectionProductsBody {
    /// IDs dos produtos (o modelo, não a variante). De 1 a 100.
    pub product_ids: Vec<String>,
}

impl AddCollectionProductsBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(product_ids: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            product_ids: product_ids.into_iter().map(Into::into).collect(),
        }
    }
}

/// Corpo de `POST /v1/catalog/products/{id}/media`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AddProductMediaBody {
    /// O arquivo que a pessoa subiu no Files (`POST /v1/archive/files`).
    pub archive_file_id: String,
}

impl AddProductMediaBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(archive_file_id: impl Into<String>) -> Self {
        Self {
            archive_file_id: archive_file_id.into(),
        }
    }
}

/// Um par atributo/valor dentro da assinatura de uma variante.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AssignmentBody {
    /// Atributo de variação.
    pub attribute_id: String,
    /// Valor escolhido nesse atributo.
    pub value_id: String,
}

impl AssignmentBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(attribute_id: impl Into<String>, value_id: impl Into<String>) -> Self {
        Self {
            attribute_id: attribute_id.into(),
            value_id: value_id.into(),
        }
    }
}

/// Um valor possível de um atributo de variação ou de um campo de seleção.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AttributeValueBody {
    /// Código estável do valor. É o que a assinatura da variante referencia, então
    /// renomear o rótulo não reescreve variante gravada.
    pub code: String,
    /// Texto exibido ao usuário.
    pub label: String,
    /// Posição na lista exibida.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort_order: Option<i32>,
}

impl AttributeValueBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(code: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            label: label.into(),
            sort_order: None,
        }
    }

    /// Preenche `sort_order`.
    #[must_use]
    #[inline]
    pub fn sort_order(mut self, sort_order: i32) -> Self {
        self.sort_order = Some(sort_order);
        self
    }
}

/// Um eixo da geração combinatória: um atributo e os valores dele que entram no
/// produto cartesiano.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AxisSelectionBody {
    /// Atributo que forma o eixo.
    pub attribute_id: String,
    /// Valores desse eixo que participam da geração (até 500).
    pub value_ids: Vec<String>,
}

impl AxisSelectionBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        attribute_id: impl Into<String>,
        value_ids: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self {
            attribute_id: attribute_id.into(),
            value_ids: value_ids.into_iter().map(Into::into).collect(),
        }
    }
}

/// O valor de um eixo numa variante: `value_id` de um valor que existe OU
/// `value_label`, que casa com o valor de mesmo rótulo ou código (sem caixa nem
/// acento) e, sem par, cria o valor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AxisValueBody {
    /// Eixo.
    pub attribute_id: String,
    /// Valor existente do eixo. Exclusivo com `value_label`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub value_id: Nullable<String>,
    /// Rótulo do valor ("Preto", "16"). Exclusivo com `value_id`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub value_label: Nullable<String>,
}

impl AxisValueBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(attribute_id: impl Into<String>) -> Self {
        Self {
            attribute_id: attribute_id.into(),
            value_id: Nullable::Absent,
            value_label: Nullable::Absent,
        }
    }

    /// Preenche `value_id`.
    #[must_use]
    #[inline]
    pub fn value_id(mut self, value_id: impl Into<Nullable<String>>) -> Self {
        self.value_id = value_id.into();
        self
    }

    /// Preenche `value_label`.
    #[must_use]
    #[inline]
    pub fn value_label(mut self, value_label: impl Into<Nullable<String>>) -> Self {
        self.value_label = value_label.into();
        self
    }
}

/// Uma linha da ficha, no JSON.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BomLineBody {
    /// `stock` (vira mercadoria) ou `normal_loss` (quebra esperada). Só em
    /// saída; ausente numa saída significa `stock`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub disposition: Nullable<CatalogBomDisposition>,
    /// Quantidade de referência, na unidade base, como decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// `input` (consumido) ou `output` (resultante).
    ///
    /// ⚠️ Obrigatório e sem padrão: um lado omitido não é "provavelmente
    /// entrada". Adivinhar poria a matéria-prima entre as resultantes, e a
    /// ficha passaria a descrever outro processo sem ninguém ver.
    pub role: CatalogBomRole,
    /// Cota do rateio em porcento. Só em saída, e só com `declared_share`.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub share_percent: Nullable<Decimal>,
    /// A variante (SKU estocável).
    pub variant_id: String,
}

impl BomLineBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(quantity: Decimal, role: CatalogBomRole, variant_id: impl Into<String>) -> Self {
        Self {
            quantity,
            role,
            variant_id: variant_id.into(),
            disposition: Nullable::Absent,
            share_percent: Nullable::Absent,
        }
    }

    /// Preenche `disposition`.
    #[must_use]
    #[inline]
    pub fn disposition(mut self, disposition: impl Into<Nullable<CatalogBomDisposition>>) -> Self {
        self.disposition = disposition.into();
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

string_enum! {
    /// Critério de rateio do custo da ficha técnica: só documenta os valores, o fio é texto.
    pub enum CatalogAllocationCriterion {
        DeclaredShare = "declared_share",
        MarketValue = "market_value",
    }
}

/// Um par atributo e valor de uma combinação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CatalogAttributeAssignmentDto {
    /// Atributo.
    pub attribute_id: String,
    /// Valor do atributo.
    pub value_id: String,
}

/// Eixo de variação do tenant: Cor, Tamanho, Acabamento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CatalogAttributeDto {
    /// Código curto, único no escopo.
    pub code: String,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Nome de exibição.
    pub name: String,
    /// Ordem de exibição.
    pub sort_order: i32,
    /// Valores possíveis, na ordem de exibição.
    pub values: Vec<CatalogAttributeValueDto>,
}

/// Página de `CatalogAttributeDto`, em ordem estável, com o cursor da próxima.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CatalogAttributePageDto {
    /// Os itens desta página.
    pub items: Vec<CatalogAttributeDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for CatalogAttributePageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for CatalogAttributePageDto {
    type Item = CatalogAttributeDto;
    fn into_items(self) -> Vec<CatalogAttributeDto> {
        self.items
    }
}

/// Um valor possível de um atributo de variação ("Azul" em "Cor").
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CatalogAttributeValueDto {
    /// "azul"
    pub code: String,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// "Azul"
    pub label: String,
    /// Ordem de exibição.
    pub sort_order: i32,
}

string_enum! {
    /// Destino da saída da ficha técnica: só documenta os valores, o fio é texto.
    pub enum CatalogBomDisposition {
        Stock = "stock",
        NormalLoss = "normal_loss",
    }
}

/// Ficha técnica: a proporção entre o que é consumido e o que resulta de uma transformação, e como o custo se distribui.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CatalogBomDto {
    /// Rótulo estável.
    ///
    /// Valores: `declared_share`, `market_value`.
    pub allocation_criterion: CatalogAllocationCriterion,
    /// Código curto, único no escopo.
    pub code: String,
    /// Quando foi registrado (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Descrição.
    pub description: String,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Linhas do documento.
    pub lines: Vec<CatalogBomLineDto>,
    /// Nome de exibição.
    pub name: String,
    /// Estado do registro.
    ///
    /// Valores: `active`, `archived`.
    pub status: CatalogBomStatus,
    /// Última alteração (RFC 3339); `null` quando nunca mudou.
    pub updated_at: Option<DateTime<Utc>>,
}

/// Uma linha da ficha técnica: um insumo consumido ou um produto resultante.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CatalogBomLineDto {
    /// Rótulo estável.
    ///
    /// Valores: `stock`, `normal_loss`.
    pub disposition: Option<CatalogBomDisposition>,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Posição da linha no documento, a partir de 1.
    pub line_number: i32,
    /// Quantidade de REFERÊNCIA, na unidade base. A ficha descreve uma proporção,
    /// não uma ordem: quem produz o dobro dobra as duas pontas.
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Rótulo estável.
    ///
    /// Valores: `input`, `output`.
    pub role: CatalogBomRole,
    /// Cota do rateio em porcento. Só em saída, e só com `declared_share`.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub share_percent: Option<Decimal>,
    /// Variante (SKU) do catálogo.
    pub variant_id: String,
}

/// Página de `CatalogBomDto`, em ordem estável, com o cursor da próxima.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CatalogBomPageDto {
    /// Os itens desta página.
    pub items: Vec<CatalogBomDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for CatalogBomPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for CatalogBomPageDto {
    type Item = CatalogBomDto;
    fn into_items(self) -> Vec<CatalogBomDto> {
        self.items
    }
}

string_enum! {
    /// Lado da linha na ficha técnica: só documenta os valores, o fio é texto.
    pub enum CatalogBomRole {
        Input = "input",
        Output = "output",
    }
}

string_enum! {
    /// Estado da ficha técnica: só documenta os valores, o fio é texto.
    pub enum CatalogBomStatus {
        Active = "active",
        Archived = "archived",
    }
}

/// Marca cadastrada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CatalogBrandDto {
    /// Criação, RFC 3339.
    pub created_at: String,
    /// Texto livre; vazio quando não há.
    pub description: String,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Nome de exibição.
    pub name: String,
    /// Produtos não arquivados com a marca.
    #[serde(with = "crate::wire::exact")]
    pub product_count: i64,
    /// Endereço na loja.
    pub slug: String,
}

/// Uma página de marcas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CatalogBrandPageDto {
    /// As marcas, da mais nova para a mais antiga.
    pub items: Vec<CatalogBrandDto>,
    /// Cursor da próxima página; vazio no fim.
    pub next_page_token: String,
}

impl crate::Page for CatalogBrandPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for CatalogBrandPageDto {
    type Item = CatalogBrandDto;
    fn into_items(self) -> Vec<CatalogBrandDto> {
        self.items
    }
}

/// Categoria do catálogo, em árvore, com o que a loja virtual mostra.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CatalogCategoryDto {
    /// O que a loja mostra sob o nome; vazio quando não há.
    pub description: String,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// A imagem ou o ícone; `null` quando não há.
    pub image: Option<CatalogCategoryImageDto>,
    /// Nome de exibição.
    pub name: String,
    /// Categoria pai; `null` no topo da árvore.
    pub parent_id: Option<String>,
    /// Ordem entre as irmãs, a partir de 0. A listagem vem nesta ordem.
    pub position: i32,
    /// Aparece na loja virtual.
    pub show_in_store: bool,
    /// Endereço na loja; estável (renomear não muda).
    pub slug: Option<String>,
}

/// Imagem da categoria: arquivo do Files, lido por
/// `GET /v1/archive/files/{archive_file_id}`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CatalogCategoryImageDto {
    /// O arquivo no Files.
    pub archive_file_id: String,
    /// `image/png`, `image/jpeg`, `image/webp` ou `image/svg+xml`.
    pub content_type: String,
    /// Nome do arquivo.
    pub file_name: String,
}

/// As filhas do pai, na ordem nova.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CatalogCategoryListDto {
    /// As categorias, na ordem nova.
    pub items: Vec<CatalogCategoryDto>,
}

/// Página de `CatalogCategoryDto`, em ordem estável, com o cursor da próxima.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CatalogCategoryPageDto {
    /// Os itens desta página.
    pub items: Vec<CatalogCategoryDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for CatalogCategoryPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for CatalogCategoryPageDto {
    type Item = CatalogCategoryDto;
    fn into_items(self) -> Vec<CatalogCategoryDto> {
        self.items
    }
}

string_enum! {
    /// Que mídia a vitrine da loja mostra. Quem monta a vitrine aplica.
    pub enum CatalogCollectionMediaFilter {
        Any = "any",
        Image = "image",
        Video = "video",
    }
}

string_enum! {
    /// Qual tipo de mídia vem primeiro na vitrine.
    pub enum CatalogCollectionMediaOrder {
        ImageFirst = "image_first",
        VideoFirst = "video_first",
    }
}

string_enum! {
    /// A ordem dos produtos de uma coleção.
    pub enum CatalogCollectionProductOrder {
        Newest = "newest",
        Manual = "manual",
    }
}

/// Uma combinação de valores de atributos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CatalogCombinationRefDto {
    /// Os pares atributo e valor da combinação.
    pub attributes: Vec<CatalogAttributeAssignmentDto>,
}

/// Definição de um campo personalizado do catálogo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CatalogCustomFieldDefDto {
    /// "peso_liquido"
    pub code: String,
    /// Rótulo estável.
    ///
    /// Valores: `number`, `date`, `bool`, `select`, `text`.
    pub data_type: CatalogFieldDataType,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Preenchimento obrigatório.
    pub is_required: bool,
    /// "Peso líquido (kg)"
    pub label: String,
    /// Só para o tipo de escolha.
    pub options: Vec<CatalogCustomFieldOptionDto>,
    /// Rótulo estável.
    ///
    /// Valores: `variant`, `lot`, `serial`, `product`.
    pub scope: CatalogFieldScope,
    /// Ordem de exibição.
    pub sort_order: i32,
}

/// Página de `CatalogCustomFieldDefDto`, em ordem estável, com o cursor da próxima.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CatalogCustomFieldDefPageDto {
    /// Os itens desta página.
    pub items: Vec<CatalogCustomFieldDefDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for CatalogCustomFieldDefPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for CatalogCustomFieldDefPageDto {
    type Item = CatalogCustomFieldDefDto;
    fn into_items(self) -> Vec<CatalogCustomFieldDefDto> {
        self.items
    }
}

/// Uma opção de um campo do tipo `select`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CatalogCustomFieldOptionDto {
    /// Código curto, único no escopo.
    pub code: String,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Rótulo exibido.
    pub label: String,
    /// Ordem de exibição.
    pub sort_order: i32,
}

/// O valor de um campo personalizado, na forma que `type` anuncia.
///
/// Texto para `text`, `number` (string decimal), `date` (AAAA-MM-DD) e
/// `select` (id da opção); booleano só para `bool`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(clippy::large_enum_variant)]
#[serde(untagged)]
pub enum CatalogCustomValue {
    /// Texto, número decimal, data ou id da opção.
    Text(String),
    /// Campo `bool`.
    Flag(bool),
}

/// Um valor de campo personalizado preenchido.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CatalogCustomValueDto {
    /// Código do campo; `null` quando o catálogo não define mais o campo.
    pub field_code: Option<String>,
    /// Campo (definição).
    pub field_id: String,
    /// `text`, `number`, `date`, `bool`, `select` ou `none` (sem valor): diz a
    /// forma de `value`.
    pub r#type: CatalogCustomValueType,
    /// O valor, na forma que `type` anuncia; `null` quando `none`.
    pub value: Option<CatalogCustomValue>,
}

string_enum! {
    /// Forma do valor preenchido (`none` = sem valor): só documenta os valores, o fio é texto.
    pub enum CatalogCustomValueType {
        Text = "text",
        Number = "number",
        Date = "date",
        Bool = "bool",
        Select = "select",
        None = "none",
    }
}

/// Os valores de campos personalizados, como ficaram gravados.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CatalogCustomValuesDto {
    /// Os valores preenchidos.
    pub values: Vec<CatalogCustomValueDto>,
}

string_enum! {
    /// Tipo de dado do campo personalizado: só documenta os valores, o fio é texto.
    pub enum CatalogFieldDataType {
        Text = "text",
        Number = "number",
        Date = "date",
        Bool = "bool",
        Select = "select",
    }
}

string_enum! {
    /// A que o campo personalizado se aplica: só documenta os valores, o fio é texto.
    pub enum CatalogFieldScope {
        Product = "product",
        Variant = "variant",
        Lot = "lot",
        Serial = "serial",
    }
}

/// Identificadores fiscais de uma mercadoria.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct CatalogFiscalDto {
    /// CEST (7 dígitos); `null` quando não informado.
    pub cest: Option<String>,
    /// Perfil fiscal do `fiscal` que descreve a mercadoria; `null` = sem
    /// perfil (na variante, herda o da família).
    pub fiscal_profile_id: Option<String>,
    /// NCM (8 dígitos); `null` quando não informado.
    pub ncm: Option<String>,
    /// Origem da mercadoria, tabela da NF-e (0-8); `null` quando não informada.
    pub origin: Option<i32>,
}

/// Resultado da geração de variantes a partir dos eixos do produto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CatalogGeneratedVariantsDto {
    /// Quantas já existiam e não foram recriadas.
    pub already_existing: i32,
    /// As variantes criadas; vazio em `dry_run`.
    pub created: Vec<CatalogVariantDto>,
    /// As combinações que seriam criadas; preenchido só em `dry_run`.
    pub preview: Vec<CatalogCombinationRefDto>,
    /// Quantas combinações a requisição produz depois das exclusões.
    pub total: i32,
}

/// Peso líquido e arestas da peça sem embalagem.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct CatalogItemMeasuresDto {
    /// Altura, em milímetros.
    pub height_mm: Option<i32>,
    /// Comprimento, em milímetros.
    pub length_mm: Option<i32>,
    /// Peso líquido em gramas.
    pub net_weight_grams: Option<i32>,
    /// Largura, em milímetros.
    pub width_mm: Option<i32>,
}

string_enum! {
    /// Como o kit sai na nota fiscal.
    pub enum CatalogKitInvoiceMode {
        Components = "components",
        Single = "single",
    }
}

/// Ficha do produto para a loja e o marketplace.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CatalogListingDto {
    /// Estado de conservação.
    pub condition: ProductConditionWire,
    /// Descrição para o buscador; `null` = a loja usa a descrição curta.
    pub seo_description: Option<String>,
    /// Título para o buscador; `null` = a loja usa o nome.
    pub seo_title: Option<String>,
    /// A linha do cartão na vitrine.
    pub short_description: Option<String>,
    /// Aparece na loja virtual.
    pub show_in_store: bool,
    /// Endereço do produto na loja; estável (renomear não muda).
    pub slug: Option<String>,
    /// Garantia do vendedor em meses; `null` = só a legal.
    pub warranty_months: Option<i32>,
}

string_enum! {
    /// Tipo de mídia do produto: só documenta os valores, o fio é texto.
    pub enum CatalogMediaKind {
        Image = "image",
        Video = "video",
    }
}

/// Resultado da remoção de uma embalagem da variante.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CatalogPackagingRemovedDto {
    /// `true` quando a embalagem existia e foi removida.
    pub removed: bool,
}

/// Resultado do arquivamento de um produto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CatalogProductArchivedDto {
    /// `true` quando o produto foi arquivado agora; `false` quando já estava.
    pub archived: bool,
}

/// Eixo de variação de um produto (um atributo que o modelo varia).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CatalogProductAxisDto {
    /// Código do atributo.
    pub attribute_code: String,
    /// Atributo.
    pub attribute_id: String,
    /// Nome do atributo.
    pub attribute_name: String,
    /// Posição do eixo no produto, a partir de 1.
    pub position: i32,
}

/// Produto criado e as variantes que nascem junto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CatalogProductCreatedDto {
    /// O modelo (família).
    pub product: Option<CatalogProductDto>,
    /// A variante criada junto; nunca falta. No modelo variado, a primeira de
    /// `variants`.
    pub variant: Option<CatalogVariantDto>,
    /// Todas as variantes criadas, na ordem do pedido, com a combinação.
    pub variants: Vec<CatalogVariantDto>,
}

/// O MODELO. Raiz de agregado. NÃO é estocável: não tem GTIN nem saldo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CatalogProductDto {
    /// Eixos que este modelo varia. Vazio = produto simples, e o front nem
    /// mostra o conceito.
    pub axes: Vec<CatalogProductAxisDto>,
    /// Unidade em que o saldo é mantido. Todas as variantes medem nesta unidade.
    pub base_uom_id: String,
    /// Nome da marca (cópia do nome de `brand_id`); `null` quando não há.
    pub brand: Option<String>,
    /// A marca cadastrada; `null` quando não há.
    pub brand_id: Option<String>,
    /// Categoria; `null` quando o produto não está categorizado.
    pub category_id: Option<String>,
    /// Código do modelo (opcional). O código que importa é o `sku` da variante.
    pub code: Option<String>,
    /// Quando foi registrado (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Só vem preenchido na leitura unitária - na listagem custaria uma
    /// consulta por linha.
    pub custom_values: Vec<CatalogCustomValueDto>,
    /// Descrição.
    pub description: Option<String>,
    /// Identificadores fiscais do modelo; `null` quando não cadastrados.
    pub fiscal: Option<CatalogFiscalDto>,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// `false` = inativado; some das listas, mas o histórico fica.
    pub is_active: bool,
    /// false = o produto é um SERVIÇO: aparece na nota, não tem saldo.
    pub is_stockable: bool,
    /// `standard` ou `kit`. A composição do kit fica em cada
    /// variante: `GET /v1/catalog/variants/{id}/kit`.
    pub kind: CatalogProductKind,
    /// Ficha da loja virtual e do marketplace.
    pub listing: CatalogListingDto,
    /// Fornecedor principal, pessoa do cadastro de pessoas.
    pub main_supplier_person_id: Option<String>,
    /// Nome de exibição.
    pub name: String,
    /// Resumo da linha para a tabela de produtos: só na listagem, `null` na
    /// leitura unitária.
    pub summary: Option<CatalogProductSummaryDto>,
    /// Complexidade progressiva: política uniforme da família,
    /// default false - a empresa que só quer "entrou 10" nunca vê o conceito.
    pub track_lots: bool,
    /// Controla número de série por peça.
    pub track_serials: bool,
    /// Última alteração (RFC 3339).
    pub updated_at: Option<DateTime<Utc>>,
    /// Quantas variantes o modelo tem hoje.
    pub variant_count: i32,
}

string_enum! {
    /// O tipo do produto.
    pub enum CatalogProductKind {
        Standard = "standard",
        Kit = "kit",
    }
}

/// Página de `CatalogProductDto`, em ordem estável, com o cursor da próxima.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CatalogProductPageDto {
    /// Os itens desta página.
    pub items: Vec<CatalogProductDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for CatalogProductPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for CatalogProductPageDto {
    type Item = CatalogProductDto;
    fn into_items(self) -> Vec<CatalogProductDto> {
        self.items
    }
}

/// O que a tabela de produtos mostra de cada linha, agregado pela página
/// inteira (nunca uma consulta por linha).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CatalogProductSummaryDto {
    /// Moeda da lista padrão; `null` quando não há preço.
    pub currency: Option<String>,
    /// Fotos do modelo.
    pub image_count: i32,
    /// Maior preço; igual a `price_min` quando todas custam o mesmo.
    #[serde(default, with = "crate::wire::exact")]
    pub price_max: Option<Decimal>,
    /// Menor preço das variantes na lista padrão da organização; `null` = sem preço.
    #[serde(default, with = "crate::wire::exact")]
    pub price_min: Option<Decimal>,
    /// Saldo disponível somado (próprio, menos reservas); `null` = o estoque não respondeu.
    #[serde(default, with = "crate::wire::exact")]
    pub stock_available: Option<Decimal>,
    /// Saldo físico somado das variantes; `null` = o estoque não respondeu.
    #[serde(default, with = "crate::wire::exact")]
    pub stock_quantity: Option<Decimal>,
    /// Vídeos do modelo.
    pub video_count: i32,
}

/// Resolução de um código lido (GTIN, SKU ou código do fornecedor).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CatalogResolveDto {
    /// Fator para a unidade base quando se bipou a caixa ou quando o
    /// fornecedor fatura em outra unidade (string decimal); `null` = 1.
    #[serde(default, with = "crate::wire::exact")]
    pub factor: Option<Decimal>,
    /// Por onde o código casou: `base_gtin`, `internal_barcode`,
    /// `packaging_gtin`, `supplier_code`, `sku` ou `none`. `none` não é erro: a tela pergunta ao usuário.
    pub r#match: CatalogResolveMatch,
    /// Unidade do código lido; `null` quando é a unidade base.
    pub uom_id: Option<String>,
    /// A variante resolvida; `null` quando `match = none`.
    pub variant: Option<CatalogVariantDto>,
}

string_enum! {
    /// Por onde o código lido casou com a variante: só documenta os valores, o fio é texto.
    pub enum CatalogResolveMatch {
        BaseGtin = "base_gtin",
        InternalBarcode = "internal_barcode",
        PackagingGtin = "packaging_gtin",
        SupplierCode = "supplier_code",
        Sku = "sku",
        None = "none",
    }
}

string_enum! {
    /// Unidade de venda da variante: `UN` vende por peça (quantidade
    /// inteira no caixa), `KG` por peso (quantidade fracionária).
    pub enum CatalogSaleUnit {
        Un = "UN",
        Kg = "KG",
    }
}

/// Zero no fio = não medido, e no JSON isso vira `null`: `0` pareceria "pesa
/// zero grama", que é uma afirmação, e não a ausência de uma.
/// Medidas de frete de uma variante; cada uma é `null` quando não medida.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CatalogShippingDto {
    /// Altura, em milímetros.
    pub height_mm: Option<i32>,
    /// Embalagem fora do formato de caixa (rolo, tubo, peça sem embalagem).
    pub irregular_shape: bool,
    /// Comprimento (maior aresta), em milímetros.
    pub length_mm: Option<i32>,
    /// Peso bruto em gramas.
    pub weight_grams: Option<i32>,
    /// Largura, em milímetros.
    pub width_mm: Option<i32>,
}

/// De-para `(fornecedor, cProd) -> variante`. Aprendido na conferência de entrada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CatalogSupplierCodeDto {
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Última nota em que o código apareceu (RFC 3339); `null` quando cadastrado à mão e nunca visto.
    pub last_seen_at: Option<DateTime<Utc>>,
    /// O `cProd` como o fornecedor emite.
    pub supplier_code: String,
    /// Pessoa do `iam` (sem FK cross-serviço).
    pub supplier_person_id: String,
    /// Unidade em que ELE fatura (ex.: CX). Vazio = a unidade base.
    pub supplier_uom_id: Option<String>,
    /// Variante (SKU) do catálogo.
    pub variant_id: String,
}

/// Página de `CatalogSupplierCodeDto`, em ordem estável, com o cursor da próxima.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CatalogSupplierCodePageDto {
    /// Os itens desta página.
    pub items: Vec<CatalogSupplierCodeDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for CatalogSupplierCodePageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for CatalogSupplierCodePageDto {
    type Item = CatalogSupplierCodeDto;
    fn into_items(self) -> Vec<CatalogSupplierCodeDto> {
        self.items
    }
}

/// Unidade de medida.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CatalogUomDto {
    /// Sigla (`UN`, `KG`, `L`, `CX`).
    pub code: String,
    /// Casas decimais aceitas (0-6): `KG` aceita fração, `UN` não.
    pub decimals: i32,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// `true` = unidade global do sistema, que o tenant não edita.
    pub is_global: bool,
    /// Nome de exibição.
    pub name: String,
}

/// Página de `CatalogUomDto`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CatalogUomPageDto {
    /// Os itens desta página.
    pub items: Vec<CatalogUomDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for CatalogUomPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for CatalogUomPageDto {
    type Item = CatalogUomDto;
    fn into_items(self) -> Vec<CatalogUomDto> {
        self.items
    }
}

/// Um par atributo e valor de uma variante ("Cor: Azul").
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CatalogVariantAttributeDto {
    /// "cor"
    pub attribute_code: String,
    /// Atributo.
    pub attribute_id: String,
    /// "azul"
    pub value_code: String,
    /// Valor do atributo.
    pub value_id: String,
    /// "Azul"
    pub value_label: String,
}

/// O SKU ESTOCÁVEL. É esta linha que o `stock` conta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CatalogVariantDto {
    /// A combinação legível ("Cor: Azul; Tamanho: 18cm"), montada a partir
    /// dos pares. Vazia num produto sem variação.
    pub attributes: Vec<CatalogVariantAttributeDto>,
    /// Quando foi registrado (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Valores dos campos personalizados de escopo VARIANT gravados para este SKU.
    /// Somente leitura - ver a nota em `Product.custom_values`.
    pub custom_values: Vec<CatalogCustomValueDto>,
    /// Fiscal EFETIVO (override da variante com fallback no modelo). Vem só
    /// na leitura unitária - na listagem fica null para não custar uma
    /// consulta ao modelo por linha.
    pub fiscal: Option<CatalogFiscalDto>,
    /// Override fiscal da variante. Campo vazio = herda do modelo.
    pub fiscal_override: Option<CatalogFiscalDto>,
    /// EAN/GTIN da unidade base - o que o leitor bipa.
    pub gtin: Option<String>,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Código de barras interno (EAN-13 da faixa restrita `29`),
    /// gerado pelo catálogo e somente leitura. A etiqueta usa quando `gtin`
    /// está vazio e o `resolve` aceita; nota fiscal e marketplace nunca usam.
    pub internal_barcode: Option<String>,
    /// `false` = inativado; some das listas, mas o histórico fica.
    pub is_active: bool,
    /// Peso líquido e arestas da peça sem embalagem: ficha
    /// técnica, nunca frete. `null` quando não veio.
    pub item: Option<CatalogItemMeasuresDto>,
    /// Nome de exibição.
    pub name: String,
    /// Embalagens desta variante e seus fatores para a unidade base.
    pub packagings: Vec<CatalogVariantUomDto>,
    /// Produto (família) do catálogo.
    pub product_id: String,
    /// Unidade de venda: `UN` por peça, `KG` por peso. O caixa só
    /// aceita quantidade fracionária em `KG`.
    pub sale_unit: CatalogSaleUnit,
    /// Peso e dimensões da unidade base. Ausente = não medido, e a
    /// variante não é cotável para frete.
    pub shipping: Option<CatalogShippingDto>,
    /// Código SKU.
    pub sku: String,
    /// Última alteração (RFC 3339).
    pub updated_at: Option<DateTime<Utc>>,
}

/// Página de `CatalogVariantDto`, em ordem estável, com o cursor da próxima.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CatalogVariantPageDto {
    /// Os itens desta página.
    pub items: Vec<CatalogVariantDto>,
    /// Cursor opaco da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for CatalogVariantPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for CatalogVariantPageDto {
    type Item = CatalogVariantDto;
    fn into_items(self) -> Vec<CatalogVariantDto> {
        self.items
    }
}

/// Embalagem de uma variante: uma unidade de medida e o fator para a unidade base.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CatalogVariantUomDto {
    /// Quantas unidades BASE cabem em 1 desta. String decimal, sempre > 0.
    /// SEMPRE relativo à base, nunca encadeado - encadear acumula arredondamento a
    /// cada salto, e isto multiplica dinheiro.
    #[serde(with = "crate::wire::exact")]
    pub factor: Decimal,
    /// A caixa costuma ter EAN próprio. É por variante, não por modelo:
    /// a caixa do azul tem código diferente da caixa do preto.
    pub gtin: Option<String>,
    /// Identificador (Snowflake, em string).
    pub id: String,
    /// Embalagem padrão na compra.
    pub is_purchase_default: bool,
    /// Embalagem padrão na venda.
    pub is_sale_default: bool,
    /// Unidade de medida da embalagem.
    pub uom_id: String,
}

/// Corpo do cadastro de categoria de produto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CategoryBody {
    /// O que a loja mostra sob o nome, até 1.000 caracteres.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Nome da categoria, até 80 caracteres.
    pub name: String,
    /// Categoria pai. Ausente cria uma raiz.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub parent_id: Nullable<String>,
    /// Aparece na loja virtual. Ausente: `false` (categoria interna de
    /// relatório não vaza para o site).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_in_store: Option<bool>,
    /// Endereço na loja: minúsculas, dígitos e hífen simples, até 80, único
    /// no tenant. Ausente nasce do nome; renomear não muda.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub slug: Nullable<String>,
}

impl CategoryBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            description: None,
            parent_id: Nullable::Absent,
            show_in_store: None,
            slug: Nullable::Absent,
        }
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Preenche `parent_id`.
    #[must_use]
    #[inline]
    pub fn parent_id(mut self, parent_id: impl Into<Nullable<String>>) -> Self {
        self.parent_id = parent_id.into();
        self
    }

    /// Preenche `show_in_store`.
    #[must_use]
    #[inline]
    pub fn show_in_store(mut self, show_in_store: bool) -> Self {
        self.show_in_store = Some(show_in_store);
        self
    }

    /// Preenche `slug`.
    #[must_use]
    #[inline]
    pub fn slug(mut self, slug: impl Into<Nullable<String>>) -> Self {
        self.slug = slug.into();
        self
    }
}

/// Corpo do `PUT /v1/catalog/categories/{id}/image`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CategoryImageBody {
    /// O arquivo que a pessoa subiu no Files (`POST /v1/archive/files`). O
    /// catálogo guarda uma cópia; PNG, JPEG, WebP ou SVG estático.
    pub archive_file_id: String,
}

impl CategoryImageBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(archive_file_id: impl Into<String>) -> Self {
        Self {
            archive_file_id: archive_file_id.into(),
        }
    }
}

/// Corpo da criação e da troca de nome.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CollectionBody {
    /// Para que serve a coleção.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Nome, único no tenant entre as coleções comuns vivas (sem caixa). A
    /// coleção gerenciada por integração (`managed_by`) fica fora dessa
    /// unicidade e pode ter o mesmo nome de uma comum.
    pub name: String,
}

impl CollectionBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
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

/// Uma coleção.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CollectionDto {
    /// RFC 3339.
    pub created_at: DateTime<Utc>,
    /// Descrição (pode ser vazia).
    pub description: String,
    /// ID da coleção.
    pub id: String,
    /// Integração que gerencia a coleção (ex.: `jimpress`). `null` = coleção
    /// comum. A gerenciada não se apaga nem se renomeia no painel.
    pub managed_by: Option<String>,
    /// A vaga na integração (ex.: `novidades`). `null` = coleção comum.
    pub managed_key: Option<String>,
    /// Limite de produtos. `null` = sem limite próprio (o teto é 5.000).
    pub max_products: Option<i32>,
    /// Que mídia a vitrine mostra (da integração).
    pub media_filter: CatalogCollectionMediaFilter,
    /// Qual mídia vem primeiro (da integração).
    pub media_order: CatalogCollectionMediaOrder,
    /// Nome.
    pub name: String,
    /// Produtos não arquivados na coleção.
    #[serde(with = "crate::wire::exact")]
    pub product_count: i64,
    /// Ordem dos produtos.
    pub product_order: CatalogCollectionProductOrder,
    /// RFC 3339.
    pub updated_at: DateTime<Utc>,
}

/// Página de coleções.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CollectionPageDto {
    /// Coleções, da mais nova para a mais antiga.
    pub items: Vec<CollectionDto>,
    /// Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for CollectionPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for CollectionPageDto {
    type Item = CollectionDto;
    fn into_items(self) -> Vec<CollectionDto> {
        self.items
    }
}

/// Um produto da coleção.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CollectionProductDto {
    /// Quando entrou na coleção, RFC 3339.
    pub added_at: DateTime<Utc>,
    /// Passa do limite da coleção pela ordem atual: a vitrine não o mostra.
    pub beyond_limit: bool,
    /// Código do produto. Vazio quando não tem.
    pub code: String,
    /// Alguma variante ativa tem preço na tabela padrão.
    pub has_price: bool,
    /// Fotos do produto.
    pub image_count: i32,
    /// Produto inativo continua na coleção.
    pub is_active: bool,
    /// Nome do produto.
    pub name: String,
    /// Ordem manual, a partir de 0.
    pub position: i32,
    /// ID do produto (o modelo).
    pub product_id: String,
    /// Vídeos do produto.
    pub video_count: i32,
}

/// Página de produtos da coleção.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CollectionProductPageDto {
    /// Produtos na ordem da coleção (manual, ou do mais novo para o mais
    /// antigo). Arquivado não aparece.
    pub items: Vec<CollectionProductDto>,
    /// Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for CollectionProductPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for CollectionProductPageDto {
    type Item = CollectionProductDto;
    fn into_items(self) -> Vec<CollectionProductDto> {
        self.items
    }
}

/// Resposta da inclusão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CollectionProductsAddedDto {
    /// Quantos entraram de fato (quem já estava não conta).
    #[serde(with = "crate::wire::exact")]
    pub added: i64,
}

/// O preço da opção quando outra opção foi escolhida (o sabor na pizza
/// grande).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ConditionalPriceDto {
    /// O preço nesse caso, decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub price: Decimal,
    /// A outra opção (o tamanho), de outro grupo.
    pub when_option_id: String,
}

impl ConditionalPriceDto {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(price: Decimal, when_option_id: impl Into<String>) -> Self {
        Self {
            price,
            when_option_id: when_option_id.into(),
        }
    }
}

/// Corpo do cadastro de atributo de variação, como cor ou tamanho.
///
/// É atributo de variação, e não campo personalizado, quando as opções precisam de
/// saldo, GTIN ou preço separados: essa é a pergunta que decide entre os dois.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateAttributeBody {
    /// Código estável do atributo.
    pub code: String,
    /// Nome exibível do atributo.
    pub name: String,
    /// Posição na lista exibida.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort_order: Option<i32>,
    /// Os valores possíveis, já na criação (de 1 a 500, o teto de um eixo).
    pub values: Vec<AttributeValueBody>,
}

impl CreateAttributeBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        code: impl Into<String>,
        name: impl Into<String>,
        values: impl IntoIterator<Item = impl Into<AttributeValueBody>>,
    ) -> Self {
        Self {
            code: code.into(),
            name: name.into(),
            values: values.into_iter().map(Into::into).collect(),
            sort_order: None,
        }
    }

    /// Preenche `sort_order`.
    #[must_use]
    #[inline]
    pub fn sort_order(mut self, sort_order: i32) -> Self {
        self.sort_order = Some(sort_order);
        self
    }
}

/// Corpo de criação de ficha.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateBomBody {
    /// `market_value` (padrão) ou `declared_share`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub allocation_criterion: Nullable<CatalogAllocationCriterion>,
    /// Código curto, único no tenant. É o que integração de terceiro guarda.
    pub code: String,
    /// Texto livre.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
    /// As linhas, dos dois lados.
    pub lines: Vec<BomLineBody>,
    /// Nome legível.
    pub name: String,
}

impl CreateBomBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        code: impl Into<String>,
        lines: impl IntoIterator<Item = impl Into<BomLineBody>>,
        name: impl Into<String>,
    ) -> Self {
        Self {
            code: code.into(),
            lines: lines.into_iter().map(Into::into).collect(),
            name: name.into(),
            allocation_criterion: Nullable::Absent,
            description: Nullable::Absent,
        }
    }

    /// Preenche `allocation_criterion`.
    #[must_use]
    #[inline]
    pub fn allocation_criterion(
        mut self,
        allocation_criterion: impl Into<Nullable<CatalogAllocationCriterion>>,
    ) -> Self {
        self.allocation_criterion = allocation_criterion.into();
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

/// Corpo do `POST /v1/catalog/brands`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateBrandBody {
    /// Texto livre sobre a marca.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Nome, único no tenant sem caixa, acento nem espaço repetido.
    pub name: String,
    /// Endereço na loja; ausente nasce do nome.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub slug: Nullable<String>,
}

impl CreateBrandBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            description: None,
            slug: Nullable::Absent,
        }
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Preenche `slug`.
    #[must_use]
    #[inline]
    pub fn slug(mut self, slug: impl Into<Nullable<String>>) -> Self {
        self.slug = slug.into();
        self
    }
}

/// Corpo do cadastro de campo personalizado de produto ou variante.
///
/// Campo personalizado é **definição tipada**, nunca JSONB solto: o tipo é
/// declarado aqui e o valor é validado contra ele, que é o que impede o cadastro
/// de virar depósito de texto sem contrato.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateCustomFieldBody {
    /// Código estável do campo.
    pub code: String,
    /// `text` | `number` | `date` | `bool` | `select`.
    pub data_type: CatalogFieldDataType,
    /// Torna o preenchimento obrigatório.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_required: Option<bool>,
    /// Rótulo exibido no formulário.
    pub label: String,
    /// Opções do campo, exigidas quando o tipo é `select` e ignoradas nos demais.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub options: Option<Vec<AttributeValueBody>>,
    /// `product`, `variant`, `lot` ou `serial` (peça serializada).
    pub scope: CatalogFieldScope,
    /// Posição do campo no formulário.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort_order: Option<i32>,
}

impl CreateCustomFieldBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        code: impl Into<String>,
        data_type: CatalogFieldDataType,
        label: impl Into<String>,
        scope: CatalogFieldScope,
    ) -> Self {
        Self {
            code: code.into(),
            data_type,
            label: label.into(),
            scope,
            is_required: None,
            options: None,
            sort_order: None,
        }
    }

    /// Preenche `is_required`.
    #[must_use]
    #[inline]
    pub fn is_required(mut self, is_required: bool) -> Self {
        self.is_required = Some(is_required);
        self
    }

    /// Preenche `options`.
    #[must_use]
    #[inline]
    pub fn options(
        mut self,
        options: impl IntoIterator<Item = impl Into<AttributeValueBody>>,
    ) -> Self {
        self.options = Some(options.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `sort_order`.
    #[must_use]
    #[inline]
    pub fn sort_order(mut self, sort_order: i32) -> Self {
        self.sort_order = Some(sort_order);
        self
    }
}

/// Corpo da criação de produto.
///
/// O produto é o **modelo** ("kipá de veludo"); quem é estocável é a variante
/// ("kipá azul 18cm").
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateProductBody {
    /// Eixos de variação do modelo, na ordem da tela. Com eixos,
    /// as variantes vêm em `variants` e `sku`, `gtin`, `variant_name` e
    /// `unit_price` ficam ausentes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub axis_ids: Option<Vec<String>>,
    /// Unidade de medida **base**: aquela em que o saldo é guardado.
    ///
    /// Toda outra unidade do produto é convertida para esta antes de mexer em saldo, e
    /// é por isso que ela não muda depois de existir movimento.
    pub base_uom_id: String,
    /// Marca do produto.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub brand: Nullable<String>,
    /// A marca cadastrada (`GET /v1/catalog/brands`). Com ela, `brand` é
    /// ignorado; sem ela, `brand` acha a marca de mesmo nome (sem caixa nem
    /// espaço repetido) ou cria uma.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub brand_id: Nullable<String>,
    /// Categoria do produto, na árvore de categorias do tenant.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub category_id: Nullable<String>,
    /// Código interno do produto. Ausente, o serviço gera um.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub code: Nullable<String>,
    /// Descrição livre do produto.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
    /// Dados fiscais herdados por todas as variantes que não declararem os próprios.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub fiscal: Nullable<FiscalBody>,
    /// Código de barras da primeira variante, quando houver: 8, 12, 13 ou 14
    /// dígitos.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub gtin: Nullable<String>,
    /// `false` para o que não tem saldo, como serviço. Item não estocável entra em nota
    /// e em cobrança, mas nunca em movimento de estoque.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_stockable: Option<bool>,
    /// Peso líquido e arestas do item de cada variante que nasce aqui.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub item: Nullable<ItemBody>,
    /// `standard` (padrão) ou `kit`. O kit nasce não
    /// estocável, sem lote nem série, e o tipo não muda depois. A composição
    /// de cada variante vai em `PUT /v1/catalog/variants/{id}/kit`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub kind: Nullable<CatalogProductKind>,
    /// Ficha da loja virtual e do marketplace.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub listing: Nullable<ListingBody>,
    /// Fornecedor principal: a pessoa do cadastro de pessoas.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub main_supplier_person_id: Nullable<String>,
    /// Nome do modelo, como aparece nas telas e nos relatórios.
    pub name: String,
    /// Embalagem de cada variante que nasce aqui; a opção de `variants` pode
    /// trazer a sua.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub shipping: Nullable<ShippingBody>,
    /// SKU da primeira variante. Opcional: em branco, a variante recebe o código
    /// Ferrazio (`FZ-<id>`), que não muda e liga o produto aos anúncios.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sku: Option<String>,
    /// Liga o rastreio por lote: cada entrada passa a exigir lote, e a saída consome
    /// lote identificado.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track_lots: Option<bool>,
    /// Liga o rastreio por número de série: uma peça por movimento.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track_serials: Option<bool>,
    /// Preço de venda da variante do produto simples, como **string decimal**,
    /// na tabela padrão da empresa (sem nenhuma, a "Tabela padrão" nasce junto).
    /// Ausente, sem preço.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub unit_price: Nullable<Decimal>,
    /// Nome da variante; ausente herda o do produto.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub variant_name: Nullable<String>,
    /// As variantes do modelo variado (1 a 500), criadas na mesma transação do
    /// produto, dos valores novos dos eixos e dos preços. Só com `axis_ids`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variants: Option<Vec<VariantDraftBody>>,
}

impl CreateProductBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(base_uom_id: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            base_uom_id: base_uom_id.into(),
            name: name.into(),
            axis_ids: None,
            brand: Nullable::Absent,
            brand_id: Nullable::Absent,
            category_id: Nullable::Absent,
            code: Nullable::Absent,
            description: Nullable::Absent,
            fiscal: Nullable::Absent,
            gtin: Nullable::Absent,
            is_stockable: None,
            item: Nullable::Absent,
            kind: Nullable::Absent,
            listing: Nullable::Absent,
            main_supplier_person_id: Nullable::Absent,
            shipping: Nullable::Absent,
            sku: None,
            track_lots: None,
            track_serials: None,
            unit_price: Nullable::Absent,
            variant_name: Nullable::Absent,
            variants: None,
        }
    }

    /// Preenche `axis_ids`.
    #[must_use]
    #[inline]
    pub fn axis_ids(mut self, axis_ids: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.axis_ids = Some(axis_ids.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `brand`.
    #[must_use]
    #[inline]
    pub fn brand(mut self, brand: impl Into<Nullable<String>>) -> Self {
        self.brand = brand.into();
        self
    }

    /// Preenche `brand_id`.
    #[must_use]
    #[inline]
    pub fn brand_id(mut self, brand_id: impl Into<Nullable<String>>) -> Self {
        self.brand_id = brand_id.into();
        self
    }

    /// Preenche `category_id`.
    #[must_use]
    #[inline]
    pub fn category_id(mut self, category_id: impl Into<Nullable<String>>) -> Self {
        self.category_id = category_id.into();
        self
    }

    /// Preenche `code`.
    #[must_use]
    #[inline]
    pub fn code(mut self, code: impl Into<Nullable<String>>) -> Self {
        self.code = code.into();
        self
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<Nullable<String>>) -> Self {
        self.description = description.into();
        self
    }

    /// Preenche `fiscal`.
    #[must_use]
    #[inline]
    pub fn fiscal(mut self, fiscal: impl Into<Nullable<FiscalBody>>) -> Self {
        self.fiscal = fiscal.into();
        self
    }

    /// Preenche `gtin`.
    #[must_use]
    #[inline]
    pub fn gtin(mut self, gtin: impl Into<Nullable<String>>) -> Self {
        self.gtin = gtin.into();
        self
    }

    /// Preenche `is_stockable`.
    #[must_use]
    #[inline]
    pub fn is_stockable(mut self, is_stockable: bool) -> Self {
        self.is_stockable = Some(is_stockable);
        self
    }

    /// Preenche `item`.
    #[must_use]
    #[inline]
    pub fn item(mut self, item: impl Into<Nullable<ItemBody>>) -> Self {
        self.item = item.into();
        self
    }

    /// Preenche `kind`.
    #[must_use]
    #[inline]
    pub fn kind(mut self, kind: impl Into<Nullable<CatalogProductKind>>) -> Self {
        self.kind = kind.into();
        self
    }

    /// Preenche `listing`.
    #[must_use]
    #[inline]
    pub fn listing(mut self, listing: impl Into<Nullable<ListingBody>>) -> Self {
        self.listing = listing.into();
        self
    }

    /// Preenche `main_supplier_person_id`.
    #[must_use]
    #[inline]
    pub fn main_supplier_person_id(
        mut self,
        main_supplier_person_id: impl Into<Nullable<String>>,
    ) -> Self {
        self.main_supplier_person_id = main_supplier_person_id.into();
        self
    }

    /// Preenche `shipping`.
    #[must_use]
    #[inline]
    pub fn shipping(mut self, shipping: impl Into<Nullable<ShippingBody>>) -> Self {
        self.shipping = shipping.into();
        self
    }

    /// Preenche `sku`.
    #[must_use]
    #[inline]
    pub fn sku(mut self, sku: impl Into<String>) -> Self {
        self.sku = Some(sku.into());
        self
    }

    /// Preenche `track_lots`.
    #[must_use]
    #[inline]
    pub fn track_lots(mut self, track_lots: bool) -> Self {
        self.track_lots = Some(track_lots);
        self
    }

    /// Preenche `track_serials`.
    #[must_use]
    #[inline]
    pub fn track_serials(mut self, track_serials: bool) -> Self {
        self.track_serials = Some(track_serials);
        self
    }

    /// Preenche `unit_price`.
    #[must_use]
    #[inline]
    pub fn unit_price(mut self, unit_price: impl Into<Nullable<Decimal>>) -> Self {
        self.unit_price = unit_price.into();
        self
    }

    /// Preenche `variant_name`.
    #[must_use]
    #[inline]
    pub fn variant_name(mut self, variant_name: impl Into<Nullable<String>>) -> Self {
        self.variant_name = variant_name.into();
        self
    }

    /// Preenche `variants`.
    #[must_use]
    #[inline]
    pub fn variants(
        mut self,
        variants: impl IntoIterator<Item = impl Into<VariantDraftBody>>,
    ) -> Self {
        self.variants = Some(variants.into_iter().map(Into::into).collect());
        self
    }
}

/// Corpo do cadastro de unidade de medida do tenant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateUomBody {
    /// Sigla da unidade, como `UN`, `KG` ou `CX`.
    pub code: String,
    /// Casas decimais aceitas nesta unidade.
    ///
    /// É o que impede meia peça onde meia peça não existe: quantidade mais fina que
    /// isso é recusada, nunca arredondada em silêncio. De 0 a 6.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decimals: Option<i32>,
    /// Nome por extenso da unidade.
    pub name: String,
}

impl CreateUomBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(code: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            name: name.into(),
            decimals: None,
        }
    }

    /// Preenche `decimals`.
    #[must_use]
    #[inline]
    pub fn decimals(mut self, decimals: i32) -> Self {
        self.decimals = Some(decimals);
        self
    }
}

/// Corpo da criação de variante.
///
/// A variante é o **SKU estocável**: é `variant_id`, não `product_id`, que o
/// `stock` usa como chave de saldo em praticamente todas as tabelas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateVariantBody {
    /// Dados fiscais próprios; ausentes, valem os do modelo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub fiscal: Nullable<FiscalBody>,
    /// Código de barras da variante: 8, 12, 13 ou 14 dígitos.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub gtin: Nullable<String>,
    /// Peso líquido e arestas do item. Ausente, não medido.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub item: Nullable<ItemBody>,
    /// Nome exibível da variante, normalmente o do modelo mais os valores de eixo.
    pub name: String,
    /// Modelo ao qual esta variante pertence.
    pub product_id: String,
    /// Unidade de venda. Ausente, `UN`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub sale_unit: Nullable<CatalogSaleUnit>,
    /// Peso e dimensões da unidade base. Ausente, a variante nasce sem medida e
    /// não é cotável para entrega.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub shipping: Nullable<ShippingBody>,
    /// Código único da variante dentro do tenant. É o que a etiqueta, o pedido e o
    /// inventário citam. Opcional: em branco, vira o código Ferrazio (`FZ-<id>`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sku: Option<String>,
    /// Preço de venda como **string decimal**, na tabela padrão da empresa (sem
    /// nenhuma, a "Tabela padrão" nasce junto). Ausente, sem preço.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub unit_price: Nullable<Decimal>,
    /// Um valor por eixo declarado pelo modelo, por id ou por rótulo (rótulo
    /// sem par cria o valor). Ausente = variante sem combinação.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub values: Option<Vec<AxisValueBody>>,
}

impl CreateVariantBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>, product_id: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            product_id: product_id.into(),
            fiscal: Nullable::Absent,
            gtin: Nullable::Absent,
            item: Nullable::Absent,
            sale_unit: Nullable::Absent,
            shipping: Nullable::Absent,
            sku: None,
            unit_price: Nullable::Absent,
            values: None,
        }
    }

    /// Preenche `fiscal`.
    #[must_use]
    #[inline]
    pub fn fiscal(mut self, fiscal: impl Into<Nullable<FiscalBody>>) -> Self {
        self.fiscal = fiscal.into();
        self
    }

    /// Preenche `gtin`.
    #[must_use]
    #[inline]
    pub fn gtin(mut self, gtin: impl Into<Nullable<String>>) -> Self {
        self.gtin = gtin.into();
        self
    }

    /// Preenche `item`.
    #[must_use]
    #[inline]
    pub fn item(mut self, item: impl Into<Nullable<ItemBody>>) -> Self {
        self.item = item.into();
        self
    }

    /// Preenche `sale_unit`.
    #[must_use]
    #[inline]
    pub fn sale_unit(mut self, sale_unit: impl Into<Nullable<CatalogSaleUnit>>) -> Self {
        self.sale_unit = sale_unit.into();
        self
    }

    /// Preenche `shipping`.
    #[must_use]
    #[inline]
    pub fn shipping(mut self, shipping: impl Into<Nullable<ShippingBody>>) -> Self {
        self.shipping = shipping.into();
        self
    }

    /// Preenche `sku`.
    #[must_use]
    #[inline]
    pub fn sku(mut self, sku: impl Into<String>) -> Self {
        self.sku = Some(sku.into());
        self
    }

    /// Preenche `unit_price`.
    #[must_use]
    #[inline]
    pub fn unit_price(mut self, unit_price: impl Into<Nullable<Decimal>>) -> Self {
        self.unit_price = unit_price.into();
        self
    }

    /// Preenche `values`.
    #[must_use]
    #[inline]
    pub fn values(mut self, values: impl IntoIterator<Item = impl Into<AxisValueBody>>) -> Self {
        self.values = Some(values.into_iter().map(Into::into).collect());
        self
    }
}

/// O valor de um campo, no JSON. **Nenhum preenchido = o
/// cliente está apagando aquele campo**: é como se limpa um valor sem precisar
/// de uma rota `DELETE` por campo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CustomValueBody {
    /// Valor de campo `bool`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub boolean: Nullable<bool>,
    /// `YYYY-MM-DD`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub date: Nullable<NaiveDate>,
    /// Campo personalizado ao qual este valor pertence.
    pub field_id: String,
    /// String decimal - nunca número JSON (float não toca dado que
    /// pode virar dinheiro ou quantidade).
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub number: Nullable<Decimal>,
    /// Opção escolhida num campo `select`. É o id da opção cadastrada, nunca o rótulo:
    /// renomear a opção não reescreve o que já foi respondido.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub option_id: Nullable<String>,
    /// Valor de campo `text`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub text: Nullable<String>,
}

impl CustomValueBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(field_id: impl Into<String>) -> Self {
        Self {
            field_id: field_id.into(),
            boolean: Nullable::Absent,
            date: Nullable::Absent,
            number: Nullable::Absent,
            option_id: Nullable::Absent,
            text: Nullable::Absent,
        }
    }

    /// Preenche `boolean`.
    #[must_use]
    #[inline]
    pub fn boolean(mut self, boolean: impl Into<Nullable<bool>>) -> Self {
        self.boolean = boolean.into();
        self
    }

    /// Preenche `date`.
    #[must_use]
    #[inline]
    pub fn date(mut self, date: impl Into<Nullable<NaiveDate>>) -> Self {
        self.date = date.into();
        self
    }

    /// Preenche `number`.
    #[must_use]
    #[inline]
    pub fn number(mut self, number: impl Into<Nullable<Decimal>>) -> Self {
        self.number = number.into();
        self
    }

    /// Preenche `option_id`.
    #[must_use]
    #[inline]
    pub fn option_id(mut self, option_id: impl Into<Nullable<String>>) -> Self {
        self.option_id = option_id.into();
        self
    }

    /// Preenche `text`.
    #[must_use]
    #[inline]
    pub fn text(mut self, text: impl Into<Nullable<String>>) -> Self {
        self.text = text.into();
        self
    }
}

/// Os dados fiscais de um produto ou de uma variante.
///
/// São o que a emissão da nota lê por referência; guardá-los no cadastro evita
/// redigitá-los a cada documento e é o que permite corrigir a classificação de um
/// item num lugar só.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct FiscalBody {
    /// Código Especificador da Substituição Tributária. Só existe para mercadoria
    /// sujeita a ST, e nesse caso acompanha o NCM. Sete dígitos, sem ponto.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cest: Nullable<String>,
    /// Perfil fiscal do módulo fiscal que descreve esta mercadoria, como id.
    ///
    /// É o que liga o item da venda ao NCM, CFOP, unidade e grupos de
    /// ICMS/PIS/COFINS usados para emitir a nota. Na variante, ausente herda o
    /// do produto.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub fiscal_profile_id: Nullable<String>,
    /// Nomenclatura Comum do Mercosul: a classificação fiscal da mercadoria.
    /// Oito dígitos, sem ponto.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub ncm: Nullable<String>,
    /// Origem da mercadoria na tabela da SEFAZ, de 0 a 8: nacional, importada direta,
    /// adquirida no mercado interno e assim por diante.
    ///
    /// Entra na composição do CST e muda a tributação, então não é campo descritivo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub origin: Nullable<i32>,
}

impl FiscalBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            cest: Nullable::Absent,
            fiscal_profile_id: Nullable::Absent,
            ncm: Nullable::Absent,
            origin: Nullable::Absent,
        }
    }

    /// Preenche `cest`.
    #[must_use]
    #[inline]
    pub fn cest(mut self, cest: impl Into<Nullable<String>>) -> Self {
        self.cest = cest.into();
        self
    }

    /// Preenche `fiscal_profile_id`.
    #[must_use]
    #[inline]
    pub fn fiscal_profile_id(mut self, fiscal_profile_id: impl Into<Nullable<String>>) -> Self {
        self.fiscal_profile_id = fiscal_profile_id.into();
        self
    }

    /// Preenche `ncm`.
    #[must_use]
    #[inline]
    pub fn ncm(mut self, ncm: impl Into<Nullable<String>>) -> Self {
        self.ncm = ncm.into();
        self
    }

    /// Preenche `origin`.
    #[must_use]
    #[inline]
    pub fn origin(mut self, origin: impl Into<Nullable<i32>>) -> Self {
        self.origin = origin.into();
        self
    }
}

string_enum! {
    /// Como se cobra a pizza de vários sabores (só no grupo `topping`).
    pub enum FractionPricingDto {
        Highest = "highest",
        Average = "average",
        Proportional = "proportional",
    }
}

/// Corpo de `POST /v1/catalog/products/{id}/kit/generate`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct GenerateKitVariantsBody {
    /// O `preview_digest` da prévia que a pessoa confirmou. Prévia velha
    /// (o catálogo mudou desde então) é `412`.
    pub preview_digest: String,
    /// A MESMA seleção mandada na prévia.
    pub selection: KitVariantsBody,
}

impl GenerateKitVariantsBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(preview_digest: impl Into<String>, selection: KitVariantsBody) -> Self {
        Self {
            preview_digest: preview_digest.into(),
            selection,
        }
    }
}

/// Corpo da geração combinatória de variantes.
///
/// Gera o produto cartesiano dos eixos, menos as combinações excluídas. Existe
/// porque um catálogo de roupa com cinco cores e seis tamanhos são trinta SKUs, e
/// digitá-los à mão é onde nascem os duplicados.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct GenerateVariantsBody {
    /// Os eixos a combinar (até 50).
    pub axes: Vec<AxisSelectionBody>,
    /// `true` devolve o que **seria** criado sem criar nada.
    ///
    /// É a defesa contra a geração acidental de centenas de SKUs: conferir antes é
    /// barato, desfazer depois não é.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
    /// Combinações que não devem nascer, cada uma descrita pelos pares atributo/valor
    /// que a identificam. É o que cobre a cor que não sai naquele tamanho.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exclude: Option<Vec<Vec<AssignmentBody>>>,
    /// Molde do SKU gerado. Ausente, o serviço deriva um a partir do código do produto
    /// e dos valores de eixo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub sku_pattern: Nullable<String>,
}

impl GenerateVariantsBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(axes: impl IntoIterator<Item = impl Into<AxisSelectionBody>>) -> Self {
        Self {
            axes: axes.into_iter().map(Into::into).collect(),
            dry_run: None,
            exclude: None,
            sku_pattern: Nullable::Absent,
        }
    }

    /// Preenche `dry_run`.
    #[must_use]
    #[inline]
    pub fn dry_run(mut self, dry_run: bool) -> Self {
        self.dry_run = Some(dry_run);
        self
    }

    /// Preenche `exclude`.
    #[must_use]
    #[inline]
    pub fn exclude(
        mut self,
        exclude: impl IntoIterator<Item = impl Into<Vec<AssignmentBody>>>,
    ) -> Self {
        self.exclude = Some(exclude.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `sku_pattern`.
    #[must_use]
    #[inline]
    pub fn sku_pattern(mut self, sku_pattern: impl Into<Nullable<String>>) -> Self {
        self.sku_pattern = sku_pattern.into();
        self
    }
}

/// Uma opção no corpo do grupo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct GroupOptionBody {
    /// Grupos que escolher esta opção abre ("Combo" abre "Escolha a bebida").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub child_group_ids: Option<Vec<String>>,
    /// Preço por escolha de outra opção.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conditional_prices: Option<Vec<ConditionalPriceDto>>,
    /// Descrição (até 500 caracteres).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
    /// Id da opção que já existe neste grupo; ausente = opção nova. Opção do
    /// grupo que não vier no corpo é arquivada.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub id: Nullable<String>,
    /// Desligada, some do cardápio sem apagar o cadastro.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_available: Option<bool>,
    /// Quantas vezes a mesma opção cabe numa escolha (1 a 100).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_quantity: Option<i32>,
    /// O que o cliente lê (até 100 caracteres).
    pub name: String,
    /// Acréscimo sobre o item, decimal em texto. Zero é legítimo.
    #[serde(with = "crate::wire::exact")]
    pub price: Decimal,
    /// A opção que é SKU (o refrigerante do combo): baixa estoque e vai na
    /// nota como item próprio.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub variant_id: Nullable<String>,
}

impl GroupOptionBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>, price: Decimal) -> Self {
        Self {
            name: name.into(),
            price,
            child_group_ids: None,
            conditional_prices: None,
            description: Nullable::Absent,
            id: Nullable::Absent,
            is_available: None,
            max_quantity: None,
            variant_id: Nullable::Absent,
        }
    }

    /// Preenche `child_group_ids`.
    #[must_use]
    #[inline]
    pub fn child_group_ids(
        mut self,
        child_group_ids: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.child_group_ids = Some(child_group_ids.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `conditional_prices`.
    #[must_use]
    #[inline]
    pub fn conditional_prices(
        mut self,
        conditional_prices: impl IntoIterator<Item = impl Into<ConditionalPriceDto>>,
    ) -> Self {
        self.conditional_prices = Some(conditional_prices.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<Nullable<String>>) -> Self {
        self.description = description.into();
        self
    }

    /// Preenche `id`.
    #[must_use]
    #[inline]
    pub fn id(mut self, id: impl Into<Nullable<String>>) -> Self {
        self.id = id.into();
        self
    }

    /// Preenche `is_available`.
    #[must_use]
    #[inline]
    pub fn is_available(mut self, is_available: bool) -> Self {
        self.is_available = Some(is_available);
        self
    }

    /// Preenche `max_quantity`.
    #[must_use]
    #[inline]
    pub fn max_quantity(mut self, max_quantity: i32) -> Self {
        self.max_quantity = Some(max_quantity);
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

/// Uma opção gravada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct GroupOptionDto {
    /// Grupos que esta opção abre.
    pub child_group_ids: Vec<String>,
    /// Preço por escolha de outra opção.
    pub conditional_prices: Vec<ConditionalPriceDto>,
    /// Descrição; vazio quando não há.
    pub description: String,
    /// Id estável da opção.
    pub id: String,
    /// Disponível agora.
    pub is_available: bool,
    /// Quantidade máxima da mesma opção.
    pub max_quantity: i32,
    /// Nome.
    pub name: String,
    /// Acréscimo, decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub price: Decimal,
    /// SKU da opção; vazio = escolha sem saldo.
    pub variant_id: String,
}

/// Peso líquido e arestas da peça **sem** embalagem.
///
/// Ficha técnica da loja e peso líquido da NF-e; o frete lê só a embalagem
/// (`shipping`). As três arestas andam juntas; nenhuma medida é exigida; peso
/// líquido acima do bruto da embalagem é recusado. Zero vale como não medido.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct ItemBody {
    /// Altura da peça, em milímetros, de 1 a 10 000.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub height_mm: Nullable<i32>,
    /// Comprimento da peça, em **milímetros**, de 1 a 10 000.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub length_mm: Nullable<i32>,
    /// Peso líquido da unidade base, em **gramas**, de 1 a 2 000 000.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub net_weight_grams: Nullable<i32>,
    /// Largura da peça, em milímetros, de 1 a 10 000.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub width_mm: Nullable<i32>,
}

impl ItemBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            height_mm: Nullable::Absent,
            length_mm: Nullable::Absent,
            net_weight_grams: Nullable::Absent,
            width_mm: Nullable::Absent,
        }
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

    /// Preenche `net_weight_grams`.
    #[must_use]
    #[inline]
    pub fn net_weight_grams(mut self, net_weight_grams: impl Into<Nullable<i32>>) -> Self {
        self.net_weight_grams = net_weight_grams.into();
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

/// Um par eixo e valor da combinação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct KitAttributeDto {
    /// Eixo.
    pub attribute_id: String,
    /// Valor do eixo.
    pub value_id: String,
}

/// Um componente do kit, como o cadastro manda.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct KitComponentBody {
    /// Variante do componente.
    pub component_variant_id: String,
    /// Percentual do preço do kit que fica com este componente. Ausente = o catálogo rateia sozinho. Informado em um, obrigatório
    /// em todos, e a soma é exatamente 100.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub price_share: Nullable<Decimal>,
    /// Quantidade por UMA unidade do kit, maior que zero. String decimal.
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
}

impl KitComponentBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(component_variant_id: impl Into<String>, quantity: Decimal) -> Self {
        Self {
            component_variant_id: component_variant_id.into(),
            quantity,
            price_share: Nullable::Absent,
        }
    }

    /// Preenche `price_share`.
    #[must_use]
    #[inline]
    pub fn price_share(mut self, price_share: impl Into<Nullable<Decimal>>) -> Self {
        self.price_share = price_share.into();
        self
    }
}

/// Um componente gravado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct KitComponentDto {
    /// Variante do componente.
    pub component_variant_id: String,
    /// Nome do componente.
    pub name: String,
    /// 0-based: a ordem da tela e das linhas filhas da venda.
    pub position: i32,
    /// Percentual do preço do kit. `null` = rateio automático.
    #[serde(default, with = "crate::wire::exact")]
    pub price_share: Option<Decimal>,
    /// Produto do componente.
    pub product_id: String,
    /// Por UMA unidade do kit. String decimal.
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// SKU do componente.
    pub sku: String,
}

/// A composição de uma variante de kit.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct KitDto {
    /// Os componentes, na ordem.
    pub components: Vec<KitComponentDto>,
    /// Como o kit sai na nota.
    pub invoice_mode: CatalogKitInvoiceMode,
    /// A variante do kit.
    pub kit_variant_id: String,
    /// O produto kit.
    pub product_id: String,
    /// RFC 3339. `null` = nunca gravado.
    pub updated_at: Option<DateTime<Utc>>,
    /// Sobe a cada gravação que muda algo. Vai no `expected_version`.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

/// Um componente na seleção do gerador: fixo (`component_variant_id`, igual
/// em todas as variantes do kit) ou variável (`product_id`, e cada variante
/// escolhida dele gera uma variante do kit).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct KitSelectionBody {
    /// Componente fixo. Exclusivo com `product_id`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub component_variant_id: Nullable<String>,
    /// Percentual do preço do kit. Ausente = rateio automático.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub price_share: Nullable<Decimal>,
    /// Componente variável. Exclusivo com `component_variant_id`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub product_id: Nullable<String>,
    /// Quantidade por UMA unidade do kit. String decimal.
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Com `product_id`: as variantes escolhidas. Ausente = todas as ativas.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant_ids: Option<Vec<String>>,
}

impl KitSelectionBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(quantity: Decimal) -> Self {
        Self {
            quantity,
            component_variant_id: Nullable::Absent,
            price_share: Nullable::Absent,
            product_id: Nullable::Absent,
            variant_ids: None,
        }
    }

    /// Preenche `component_variant_id`.
    #[must_use]
    #[inline]
    pub fn component_variant_id(
        mut self,
        component_variant_id: impl Into<Nullable<String>>,
    ) -> Self {
        self.component_variant_id = component_variant_id.into();
        self
    }

    /// Preenche `price_share`.
    #[must_use]
    #[inline]
    pub fn price_share(mut self, price_share: impl Into<Nullable<Decimal>>) -> Self {
        self.price_share = price_share.into();
        self
    }

    /// Preenche `product_id`.
    #[must_use]
    #[inline]
    pub fn product_id(mut self, product_id: impl Into<Nullable<String>>) -> Self {
        self.product_id = product_id.into();
        self
    }

    /// Preenche `variant_ids`.
    #[must_use]
    #[inline]
    pub fn variant_ids(mut self, variant_ids: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.variant_ids = Some(variant_ids.into_iter().map(Into::into).collect());
        self
    }
}

/// Uma variante de kit que usa o componente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct KitUsageDto {
    /// A variante do kit.
    pub kit_variant_id: String,
    /// O produto kit.
    pub product_id: String,
}

/// Página dos kits que usam um componente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct KitUsagePageDto {
    /// Variantes de kit, pelo id.
    pub items: Vec<KitUsageDto>,
    /// Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for KitUsagePageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for KitUsagePageDto {
    type Item = KitUsageDto;
    fn into_items(self) -> Vec<KitUsageDto> {
        self.items
    }
}

/// Uma variante do kit na prévia.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct KitVariantPreviewDto {
    /// A combinação dos eixos das variantes variáveis escolhidas.
    pub attributes: Vec<KitAttributeDto>,
    /// A composição que a variante receberia.
    pub components: Vec<KitComponentDto>,
    /// Preenchido quando a variante já existe: o gerador só troca a
    /// composição.
    pub existing_variant_id: Option<String>,
    /// Nome legível ("Luva M").
    pub label: String,
    /// SKU que a variante nova receberia. `null` quando ela já existe.
    pub sku: Option<String>,
}

/// Corpo da prévia: a seleção que monta as variantes do kit.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct KitVariantsBody {
    /// De 1 a 20, na ordem da tela.
    pub components: Vec<KitSelectionBody>,
    /// `components` (padrão) ou `single`, para todas as variantes geradas.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub invoice_mode: Nullable<CatalogKitInvoiceMode>,
    /// Padrão do SKU derivado, como no `generate-variants`. Ausente =
    /// derivado do código do produto kit.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub sku_pattern: Nullable<String>,
}

impl KitVariantsBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(components: impl IntoIterator<Item = impl Into<KitSelectionBody>>) -> Self {
        Self {
            components: components.into_iter().map(Into::into).collect(),
            invoice_mode: Nullable::Absent,
            sku_pattern: Nullable::Absent,
        }
    }

    /// Preenche `invoice_mode`.
    #[must_use]
    #[inline]
    pub fn invoice_mode(
        mut self,
        invoice_mode: impl Into<Nullable<CatalogKitInvoiceMode>>,
    ) -> Self {
        self.invoice_mode = invoice_mode.into();
        self
    }

    /// Preenche `sku_pattern`.
    #[must_use]
    #[inline]
    pub fn sku_pattern(mut self, sku_pattern: impl Into<Nullable<String>>) -> Self {
        self.sku_pattern = sku_pattern.into();
        self
    }
}

/// Resultado do gerador.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct KitVariantsGeneratedDto {
    /// As variantes do kit criadas por esta chamada.
    pub created: Vec<CatalogVariantDto>,
    /// As composições gravadas, uma por variante da prévia.
    pub kits: Vec<KitDto>,
    /// As que já existiam e tiveram a composição gravada.
    pub updated: i32,
}

/// A prévia do gerador. Nada foi gravado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct KitVariantsPreviewDto {
    /// Quantas já existem no produto kit.
    pub already_existing: i32,
    /// Os eixos que o produto kit passa a variar, na ordem.
    pub axis_ids: Vec<String>,
    /// Resumo da prévia. Vai no `generate`.
    pub preview_digest: String,
    /// Combinações dos eixos sem variante escolhida que as atenda.
    pub skipped_conflicting: i32,
    /// Quantas variantes a seleção produz.
    pub total: i32,
    /// As variantes que a seleção produz.
    pub variants: Vec<KitVariantPreviewDto>,
}

/// Texto fixo ou com campos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LabelElementDtoText {
    /// `left`, `center` ou `right`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub align: Option<String>,
    /// Negrito.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bold: Option<bool>,
    /// Conteúdo, com campos entre chaves.
    pub content: String,
    /// Altura da letra, em dmm (10 a 500).
    pub font_height: i32,
    /// Linhas quando quebra (1 a 4).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_lines: Option<i32>,
    /// Largura da caixa, em dmm. `0` = uma linha, sem caixa.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_width: Option<i32>,
    /// `0`, `90`, `180` ou `270`, sentido horário.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rotation: Option<i32>,
    /// Canto superior esquerdo, em dmm.
    pub x: i32,
    /// Canto superior esquerdo, em dmm.
    pub y: i32,
}

impl LabelElementDtoText {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(content: impl Into<String>, font_height: i32, x: i32, y: i32) -> Self {
        Self {
            content: content.into(),
            font_height,
            x,
            y,
            align: None,
            bold: None,
            max_lines: None,
            max_width: None,
            rotation: None,
        }
    }

    /// Preenche `align`.
    #[must_use]
    #[inline]
    pub fn align(mut self, align: impl Into<String>) -> Self {
        self.align = Some(align.into());
        self
    }

    /// Preenche `bold`.
    #[must_use]
    #[inline]
    pub fn bold(mut self, bold: bool) -> Self {
        self.bold = Some(bold);
        self
    }

    /// Preenche `max_lines`.
    #[must_use]
    #[inline]
    pub fn max_lines(mut self, max_lines: i32) -> Self {
        self.max_lines = Some(max_lines);
        self
    }

    /// Preenche `max_width`.
    #[must_use]
    #[inline]
    pub fn max_width(mut self, max_width: i32) -> Self {
        self.max_width = Some(max_width);
        self
    }

    /// Preenche `rotation`.
    #[must_use]
    #[inline]
    pub fn rotation(mut self, rotation: i32) -> Self {
        self.rotation = Some(rotation);
        self
    }
}

/// Código de barras.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LabelElementDtoBarcode {
    /// Conteúdo, normalmente `{gtin}` ou `{sku}`.
    pub content: String,
    /// Altura das barras, em dmm (30 a 1500).
    pub height: i32,
    /// Texto legível embaixo das barras.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub human_readable: Option<bool>,
    /// Barra mais fina, em pontos da impressora (1 a 10).
    pub module_dots: i32,
    /// `0`, `90`, `180` ou `270`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rotation: Option<i32>,
    /// `ean13` ou `code128`.
    pub symbology: String,
    /// Canto superior esquerdo, em dmm.
    pub x: i32,
    /// Canto superior esquerdo, em dmm.
    pub y: i32,
}

impl LabelElementDtoBarcode {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(required: LabelElementDtoBarcodeRequired) -> Self {
        Self {
            content: required.content,
            height: required.height,
            module_dots: required.module_dots,
            symbology: required.symbology,
            x: required.x,
            y: required.y,
            human_readable: None,
            rotation: None,
        }
    }

    /// Preenche `human_readable`.
    #[must_use]
    #[inline]
    pub fn human_readable(mut self, human_readable: bool) -> Self {
        self.human_readable = Some(human_readable);
        self
    }

    /// Preenche `rotation`.
    #[must_use]
    #[inline]
    pub fn rotation(mut self, rotation: i32) -> Self {
        self.rotation = Some(rotation);
        self
    }
}

/// Campos obrigatórios de [`LabelElementDtoBarcode`].
#[derive(Debug, Clone, PartialEq)]
pub struct LabelElementDtoBarcodeRequired {
    /// Conteúdo, normalmente `{gtin}` ou `{sku}`.
    pub content: String,
    /// Altura das barras, em dmm (30 a 1500).
    pub height: i32,
    /// Barra mais fina, em pontos da impressora (1 a 10).
    pub module_dots: i32,
    /// `ean13` ou `code128`.
    pub symbology: String,
    /// Canto superior esquerdo, em dmm.
    pub x: i32,
    /// Canto superior esquerdo, em dmm.
    pub y: i32,
}

/// QR code.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LabelElementDtoQr {
    /// Conteúdo.
    pub content: String,
    /// Lado do módulo, em pontos da impressora (1 a 10).
    pub module_dots: i32,
    /// `0`, `90`, `180` ou `270`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rotation: Option<i32>,
    /// Canto superior esquerdo, em dmm.
    pub x: i32,
    /// Canto superior esquerdo, em dmm.
    pub y: i32,
}

impl LabelElementDtoQr {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(content: impl Into<String>, module_dots: i32, x: i32, y: i32) -> Self {
        Self {
            content: content.into(),
            module_dots,
            x,
            y,
            rotation: None,
        }
    }

    /// Preenche `rotation`.
    #[must_use]
    #[inline]
    pub fn rotation(mut self, rotation: i32) -> Self {
        self.rotation = Some(rotation);
        self
    }
}

/// Retângulo; com altura igual à espessura, uma linha.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LabelElementDtoBox {
    /// Altura, em dmm.
    pub height: i32,
    /// `0`, `90`, `180` ou `270`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rotation: Option<i32>,
    /// Espessura do traço, em dmm.
    pub thickness: i32,
    /// Largura, em dmm.
    pub width: i32,
    /// Canto superior esquerdo, em dmm.
    pub x: i32,
    /// Canto superior esquerdo, em dmm.
    pub y: i32,
}

impl LabelElementDtoBox {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(height: i32, thickness: i32, width: i32, x: i32, y: i32) -> Self {
        Self {
            height,
            thickness,
            width,
            x,
            y,
            rotation: None,
        }
    }

    /// Preenche `rotation`.
    #[must_use]
    #[inline]
    pub fn rotation(mut self, rotation: i32) -> Self {
        self.rotation = Some(rotation);
        self
    }
}

tagged_union! {
    /// Um elemento do desenho. `kind` decide os demais campos.
    ///
    /// Texto, código de barras e QR aceitam campos do produto entre chaves
    /// (`"R$ {price}"`): `name`, `product_name`, `variant`, `variant_1`,
    /// `variant_2`, `variant_3`, `sku`, `gtin`, `code`, `price` e `unit`.
    pub enum LabelElementDto by "kind" {
        Text(LabelElementDtoText) = "text",
        Barcode(LabelElementDtoBarcode) = "barcode",
        Qr(LabelElementDtoQr) = "qr",
        Box(LabelElementDtoBox) = "box",
    }
}

/// O desenho de um modelo de etiqueta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LabelLayoutDto {
    /// Espaço entre colunas, em dmm (até 200).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub column_gap: Option<i32>,
    /// Etiquetas lado a lado no rolo (1 a 4).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub columns: Option<i32>,
    /// Resolução da impressora: `203`, `300` ou `600`.
    pub dpi: i32,
    /// Elementos, até 60.
    pub elements: Vec<LabelElementDto>,
    /// Altura de uma etiqueta, em dmm (50 a 3000).
    pub height: i32,
    /// Imprime a etiqueta inteira de cabeça para baixo (180 graus), para a
    /// impressora que solta o rolo ao contrário de como o desenho foi feito.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inverted: Option<bool>,
    /// Nome do modelo, único no tenant sem diferença de caixa (até 80
    /// caracteres).
    pub name: String,
    /// Largura de uma etiqueta, em dmm (100 a 2500).
    pub width: i32,
}

impl LabelLayoutDto {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        dpi: i32,
        elements: impl IntoIterator<Item = impl Into<LabelElementDto>>,
        height: i32,
        name: impl Into<String>,
        width: i32,
    ) -> Self {
        Self {
            dpi,
            elements: elements.into_iter().map(Into::into).collect(),
            height,
            name: name.into(),
            width,
            column_gap: None,
            columns: None,
            inverted: None,
        }
    }

    /// Preenche `column_gap`.
    #[must_use]
    #[inline]
    pub fn column_gap(mut self, column_gap: i32) -> Self {
        self.column_gap = Some(column_gap);
        self
    }

    /// Preenche `columns`.
    #[must_use]
    #[inline]
    pub fn columns(mut self, columns: i32) -> Self {
        self.columns = Some(columns);
        self
    }

    /// Preenche `inverted`.
    #[must_use]
    #[inline]
    pub fn inverted(mut self, inverted: bool) -> Self {
        self.inverted = Some(inverted);
        self
    }
}

/// Um modelo de etiqueta gravado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LabelTemplateDto {
    /// RFC 3339.
    pub created_at: DateTime<Utc>,
    /// ID do modelo.
    pub id: String,
    /// O desenho.
    pub layout: LabelLayoutDto,
    /// RFC 3339.
    pub updated_at: DateTime<Utc>,
    /// Versão, sobe a cada gravação.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

/// Página de modelos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LabelTemplatePageDto {
    /// Modelos, do mais novo para o mais antigo.
    pub items: Vec<LabelTemplateDto>,
    /// Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for LabelTemplatePageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for LabelTemplatePageDto {
    type Item = LabelTemplateDto;
    fn into_items(self) -> Vec<LabelTemplateDto> {
        self.items
    }
}

/// O que a loja virtual e o marketplace leem do produto.
///
/// Na criação, ausente é o padrão (slug do nome, novo, aparece na loja). Na
/// alteração, presente substitui a ficha inteira, menos o `slug` ausente, que
/// mantém o endereço publicado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct ListingBody {
    /// Estado de conservação. Ausente: `new`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub condition: Nullable<ProductConditionWire>,
    /// Descrição para o buscador, até 320. Ausente, a loja usa a descrição
    /// curta.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub seo_description: Nullable<String>,
    /// Título para o buscador, até 120. Ausente, a loja usa o nome.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub seo_title: Nullable<String>,
    /// A linha do cartão na vitrine, até 300 caracteres.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub short_description: Nullable<String>,
    /// Aparece na loja virtual. Ausente: `true`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub show_in_store: Nullable<bool>,
    /// Endereço do produto na loja: minúsculas, dígitos e hífen simples, até
    /// 80. Ausente na criação nasce do nome; renomear não muda.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub slug: Nullable<String>,
    /// Garantia do vendedor em meses, de 1 a 120. Ausente: só a garantia legal.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub warranty_months: Nullable<i32>,
}

impl ListingBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            condition: Nullable::Absent,
            seo_description: Nullable::Absent,
            seo_title: Nullable::Absent,
            short_description: Nullable::Absent,
            show_in_store: Nullable::Absent,
            slug: Nullable::Absent,
            warranty_months: Nullable::Absent,
        }
    }

    /// Preenche `condition`.
    #[must_use]
    #[inline]
    pub fn condition(mut self, condition: impl Into<Nullable<ProductConditionWire>>) -> Self {
        self.condition = condition.into();
        self
    }

    /// Preenche `seo_description`.
    #[must_use]
    #[inline]
    pub fn seo_description(mut self, seo_description: impl Into<Nullable<String>>) -> Self {
        self.seo_description = seo_description.into();
        self
    }

    /// Preenche `seo_title`.
    #[must_use]
    #[inline]
    pub fn seo_title(mut self, seo_title: impl Into<Nullable<String>>) -> Self {
        self.seo_title = seo_title.into();
        self
    }

    /// Preenche `short_description`.
    #[must_use]
    #[inline]
    pub fn short_description(mut self, short_description: impl Into<Nullable<String>>) -> Self {
        self.short_description = short_description.into();
        self
    }

    /// Preenche `show_in_store`.
    #[must_use]
    #[inline]
    pub fn show_in_store(mut self, show_in_store: impl Into<Nullable<bool>>) -> Self {
        self.show_in_store = show_in_store.into();
        self
    }

    /// Preenche `slug`.
    #[must_use]
    #[inline]
    pub fn slug(mut self, slug: impl Into<Nullable<String>>) -> Self {
        self.slug = slug.into();
        self
    }

    /// Preenche `warranty_months`.
    #[must_use]
    #[inline]
    pub fn warranty_months(mut self, warranty_months: impl Into<Nullable<i32>>) -> Self {
        self.warranty_months = warranty_months.into();
        self
    }
}

/// Corpo de `PUT /v1/catalog/collections/managed/{managed_by}/{managed_key}`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ManagedCollectionBody {
    /// Descrição que a lojista vê no painel. Regravada a cada chamada.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Limite inicial (1 a 200; `0` ou ausente = sem limite). Só vale na
    /// criação: depois quem muda é a lojista.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub max_products: Nullable<i32>,
    /// `any` (padrão), `image` ou `video`. Regravado a cada chamada.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub media_filter: Nullable<CatalogCollectionMediaFilter>,
    /// `image_first` (padrão) ou `video_first`. Regravado a cada chamada.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub media_order: Nullable<CatalogCollectionMediaOrder>,
    /// Nome da vitrine (ex.: "Novidades da semana"). Regravado a cada
    /// chamada.
    pub name: String,
    /// Ordem inicial, `manual` (padrão) ou `newest`. Só vale na criação.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub product_order: Nullable<CatalogCollectionProductOrder>,
}

impl ManagedCollectionBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            description: None,
            max_products: Nullable::Absent,
            media_filter: Nullable::Absent,
            media_order: Nullable::Absent,
            product_order: Nullable::Absent,
        }
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Preenche `max_products`.
    #[must_use]
    #[inline]
    pub fn max_products(mut self, max_products: impl Into<Nullable<i32>>) -> Self {
        self.max_products = max_products.into();
        self
    }

    /// Preenche `media_filter`.
    #[must_use]
    #[inline]
    pub fn media_filter(
        mut self,
        media_filter: impl Into<Nullable<CatalogCollectionMediaFilter>>,
    ) -> Self {
        self.media_filter = media_filter.into();
        self
    }

    /// Preenche `media_order`.
    #[must_use]
    #[inline]
    pub fn media_order(
        mut self,
        media_order: impl Into<Nullable<CatalogCollectionMediaOrder>>,
    ) -> Self {
        self.media_order = media_order.into();
        self
    }

    /// Preenche `product_order`.
    #[must_use]
    #[inline]
    pub fn product_order(
        mut self,
        product_order: impl Into<Nullable<CatalogCollectionProductOrder>>,
    ) -> Self {
        self.product_order = product_order.into();
        self
    }
}

/// Resposta da vaga gerenciada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ManagedCollectionDto {
    /// A coleção.
    pub collection: CollectionDto,
    /// `true` = a vaga nasceu nesta chamada.
    pub created: bool,
}

/// Corpo da migração de modelo simples para modelo com variação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MigrateToVariantsBody {
    /// Os eixos que o modelo passa a variar, na ordem da tela. Lista vazia é
    /// recusada: migrar sem eixo não é migrar.
    pub attribute_ids: Vec<String>,
    /// A combinação da variante que **já existe**, um valor por eixo acima. É a
    /// resposta a "a camiseta que já está no estoque é de que cor?".
    pub attributes: Vec<AssignmentBody>,
    /// Opcional. Renomeia o SKU migrado no mesmo passo. Ausente mantém o SKU,
    /// que é a chave por onde integração de terceiro lê o item.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub new_sku: Nullable<String>,
}

impl MigrateToVariantsBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        attribute_ids: impl IntoIterator<Item = impl Into<String>>,
        attributes: impl IntoIterator<Item = impl Into<AssignmentBody>>,
    ) -> Self {
        Self {
            attribute_ids: attribute_ids.into_iter().map(Into::into).collect(),
            attributes: attributes.into_iter().map(Into::into).collect(),
            new_sku: Nullable::Absent,
        }
    }

    /// Preenche `new_sku`.
    #[must_use]
    #[inline]
    pub fn new_sku(mut self, new_sku: impl Into<Nullable<String>>) -> Self {
        self.new_sku = new_sku.into();
        self
    }
}

/// Corpo de `PUT /v1/catalog/options/{id}/availability`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OptionAvailabilityBody {
    /// `false` = esgotada agora.
    pub available: bool,
}

impl OptionAvailabilityBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(available: bool) -> Self {
        Self { available }
    }
}

/// O grupo, como o cadastro grava (criar ou trocar inteiro).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OptionGroupBody {
    /// Nome interno, único no tenant (até 60 caracteres).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub code: Nullable<String>,
    /// Cobrança da pizza de vários sabores; só no grupo `topping`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub fraction_pricing: Nullable<FractionPricingDto>,
    /// Desligado, o grupo sai do cardápio sem perder as ligações.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_active: Option<bool>,
    /// Máximo de escolhas (1 a 100).
    pub max_choices: i32,
    /// Mínimo de escolhas.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_choices: Option<i32>,
    /// O que o cliente lê ("Escolha a borda"), até 100 caracteres.
    pub name: String,
    /// As opções, na ordem em que o cliente vê (1 a 200).
    pub options: Vec<GroupOptionBody>,
    /// Papel do grupo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<OptionGroupRoleDto>,
}

impl OptionGroupBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        max_choices: i32,
        name: impl Into<String>,
        options: impl IntoIterator<Item = impl Into<GroupOptionBody>>,
    ) -> Self {
        Self {
            max_choices,
            name: name.into(),
            options: options.into_iter().map(Into::into).collect(),
            code: Nullable::Absent,
            fraction_pricing: Nullable::Absent,
            is_active: None,
            min_choices: None,
            role: None,
        }
    }

    /// Preenche `code`.
    #[must_use]
    #[inline]
    pub fn code(mut self, code: impl Into<Nullable<String>>) -> Self {
        self.code = code.into();
        self
    }

    /// Preenche `fraction_pricing`.
    #[must_use]
    #[inline]
    pub fn fraction_pricing(
        mut self,
        fraction_pricing: impl Into<Nullable<FractionPricingDto>>,
    ) -> Self {
        self.fraction_pricing = fraction_pricing.into();
        self
    }

    /// Preenche `is_active`.
    #[must_use]
    #[inline]
    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = Some(is_active);
        self
    }

    /// Preenche `min_choices`.
    #[must_use]
    #[inline]
    pub fn min_choices(mut self, min_choices: i32) -> Self {
        self.min_choices = Some(min_choices);
        self
    }

    /// Preenche `role`.
    #[must_use]
    #[inline]
    pub fn role(mut self, role: OptionGroupRoleDto) -> Self {
        self.role = Some(role);
        self
    }
}

/// Um grupo de opção gravado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OptionGroupDto {
    /// Nome interno; vazio quando não há.
    pub code: String,
    /// Criação (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Cobrança dos sabores, só no grupo `topping`.
    pub fraction_pricing: Option<FractionPricingDto>,
    /// Id.
    pub id: String,
    /// Ativo.
    pub is_active: bool,
    /// Máximo de escolhas.
    pub max_choices: i32,
    /// Mínimo de escolhas.
    pub min_choices: i32,
    /// Nome que o cliente lê.
    pub name: String,
    /// Opções, na ordem.
    pub options: Vec<GroupOptionDto>,
    /// Papel.
    pub role: OptionGroupRoleDto,
    /// Última gravação (RFC 3339); `null` quando nunca foi trocado.
    pub updated_at: Option<DateTime<Utc>>,
    /// Versão, para a próxima troca.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

/// Página de grupos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OptionGroupPageDto {
    /// Grupos, do mais novo para o mais antigo.
    pub items: Vec<OptionGroupDto>,
    /// Cursor da próxima página; vazio no fim.
    pub next_page_token: String,
}

impl crate::Page for OptionGroupPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for OptionGroupPageDto {
    type Item = OptionGroupDto;
    fn into_items(self) -> Vec<OptionGroupDto> {
        self.items
    }
}

string_enum! {
    /// Papel do grupo. `default` serve para quase tudo; os outros existem porque o
    /// iFood monta a pizza a partir deles e trata talher e ingrediente removível
    /// de outro jeito na tela do cliente.
    pub enum OptionGroupRoleDto {
        Default = "default",
        Specification = "specification",
        Ingredients = "ingredients",
        Cutlery = "cutlery",
        Size = "size",
        Crust = "crust",
        Edge = "edge",
        Topping = "topping",
    }
}

/// Uma embalagem da variante: caixa, fardo, display.
///
/// Existe para que comprar em caixa e vender em unidade não obriguem ninguém a
/// fazer conta de cabeça; o saldo continua guardado na unidade base.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PackagingBody {
    /// Quantas unidades BASE cabem em 1 desta. String decimal - nunca float.
    #[serde(with = "crate::wire::exact")]
    pub factor: Decimal,
    /// Código de barras da embalagem, que é diferente do da unidade solta: 8,
    /// 12, 13 ou 14 dígitos.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub gtin: Nullable<String>,
    /// Unidade sugerida na compra.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_purchase_default: Option<bool>,
    /// Unidade sugerida na venda.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_sale_default: Option<bool>,
}

impl PackagingBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(factor: Decimal) -> Self {
        Self {
            factor,
            gtin: Nullable::Absent,
            is_purchase_default: None,
            is_sale_default: None,
        }
    }

    /// Preenche `gtin`.
    #[must_use]
    #[inline]
    pub fn gtin(mut self, gtin: impl Into<Nullable<String>>) -> Self {
        self.gtin = gtin.into();
        self
    }

    /// Preenche `is_purchase_default`.
    #[must_use]
    #[inline]
    pub fn is_purchase_default(mut self, is_purchase_default: bool) -> Self {
        self.is_purchase_default = Some(is_purchase_default);
        self
    }

    /// Preenche `is_sale_default`.
    #[must_use]
    #[inline]
    pub fn is_sale_default(mut self, is_sale_default: bool) -> Self {
        self.is_sale_default = Some(is_sale_default);
        self
    }
}

string_enum! {
    /// Estado de conservação do produto.
    pub enum ProductConditionWire {
        New = "new",
        Used = "used",
        Refurbished = "refurbished",
    }
}

/// Uma foto ou o vídeo do produto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProductMediaDto {
    /// O arquivo no Files (`GET /v1/archive/files/{id}` abre).
    pub archive_file_id: String,
    /// Formato do arquivo.
    pub content_type: String,
    /// Quando entrou no produto (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Nome do arquivo.
    pub file_name: String,
    /// ID da mídia.
    pub id: String,
    /// `image` ou `video`.
    pub kind: CatalogMediaKind,
    /// Ordem dentro do tipo. A primeira foto é a capa.
    pub position: i32,
    /// ID do produto.
    pub product_id: String,
    /// Tamanho, em bytes.
    #[serde(with = "crate::wire::exact")]
    pub size_bytes: i64,
}

/// O que um tipo de mídia aceita. Vem da configuração do serviço.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProductMediaLimitDto {
    /// Formatos aceitos.
    pub content_types: Vec<String>,
    /// `image` ou `video`.
    pub kind: CatalogMediaKind,
    /// Teto de um arquivo, em bytes.
    #[serde(with = "crate::wire::exact")]
    pub max_bytes: i64,
    /// Quantas o produto pode ter. Zero = tipo desligado.
    pub max_count: i32,
}

/// As mídias do produto e os limites em vigor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProductMediaListDto {
    /// Por tipo e ordem.
    pub items: Vec<ProductMediaDto>,
    /// Um por tipo.
    pub limits: Vec<ProductMediaLimitDto>,
}

/// Um grupo ligado ao produto. Mínimo e máximo próprios vêm juntos, ou
/// nenhum dos dois (vale a regra do grupo).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProductOptionGroupLinkDto {
    /// O grupo.
    pub group_id: String,
    /// Máximo próprio do produto (1 a 100).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub max_choices: Nullable<i32>,
    /// Mínimo próprio do produto.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub min_choices: Nullable<i32>,
}

impl ProductOptionGroupLinkDto {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(group_id: impl Into<String>) -> Self {
        Self {
            group_id: group_id.into(),
            max_choices: Nullable::Absent,
            min_choices: Nullable::Absent,
        }
    }

    /// Preenche `max_choices`.
    #[must_use]
    #[inline]
    pub fn max_choices(mut self, max_choices: impl Into<Nullable<i32>>) -> Self {
        self.max_choices = max_choices.into();
        self
    }

    /// Preenche `min_choices`.
    #[must_use]
    #[inline]
    pub fn min_choices(mut self, min_choices: impl Into<Nullable<i32>>) -> Self {
        self.min_choices = min_choices.into();
        self
    }
}

/// Corpo de `PUT /v1/catalog/products/{id}/option-groups`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProductOptionGroupsBody {
    /// Os grupos, na ordem em que o cliente vê. Vazio solta todos.
    pub groups: Vec<ProductOptionGroupLinkDto>,
}

impl ProductOptionGroupsBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(groups: impl IntoIterator<Item = impl Into<ProductOptionGroupLinkDto>>) -> Self {
        Self {
            groups: groups.into_iter().map(Into::into).collect(),
        }
    }
}

/// Os grupos de um produto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProductOptionGroupsDto {
    /// Os grupos, na ordem.
    pub groups: Vec<ProductOptionGroupLinkDto>,
    /// O produto.
    pub product_id: String,
}

/// Corpo de `PUT /v1/catalog/products/{id}/payment-rule`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct ProductPaymentRuleBody {
    /// Teto de parcelas no cartão (1 a 16). Ausente ou `null` = não limita.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub max_installments: Nullable<i32>,
    /// Meios aceitos. Vazio = todos os da cesta.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payment_methods: Option<Vec<String>>,
}

impl ProductPaymentRuleBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            max_installments: Nullable::Absent,
            payment_methods: None,
        }
    }

    /// Preenche `max_installments`.
    #[must_use]
    #[inline]
    pub fn max_installments(mut self, max_installments: impl Into<Nullable<i32>>) -> Self {
        self.max_installments = max_installments.into();
        self
    }

    /// Preenche `payment_methods`.
    #[must_use]
    #[inline]
    pub fn payment_methods(
        mut self,
        payment_methods: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.payment_methods = Some(payment_methods.into_iter().map(Into::into).collect());
        self
    }
}

/// A regra de pagamento de um produto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProductPaymentRuleDto {
    /// `false` = não há regra: o produto não restringe meio nem parcelas.
    pub configured: bool,
    /// Teto de parcelas no cartão (1 a 16). Ausente = não limita; `1` = à
    /// vista.
    pub max_installments: Option<i32>,
    /// Meios aceitos (`pix`, `boleto`, `card`, `crypto`). Vazio = todos os
    /// da cesta.
    pub payment_methods: Vec<String>,
    /// ID do produto.
    pub product_id: String,
    /// Variante dona da regra. Ausente = regra do produto.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant_id: Option<String>,
}

/// Corpo de `PUT /v1/catalog/products/{id}/sale-limit`. Pelo menos um campo;
/// o ausente não limita. Apagar o limite é o `DELETE`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct ProductSaleLimitBody {
    /// Maior desconto da linha, de 0 a 100 (%).
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub max_discount_percent: Nullable<Decimal>,
    /// Mais unidades do item sem supervisor, maior que zero.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub max_quantity: Nullable<Decimal>,
    /// Menor preço unitário líquido, maior ou igual a zero.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub min_unit_price: Nullable<Decimal>,
}

impl ProductSaleLimitBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            max_discount_percent: Nullable::Absent,
            max_quantity: Nullable::Absent,
            min_unit_price: Nullable::Absent,
        }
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

    /// Preenche `max_quantity`.
    #[must_use]
    #[inline]
    pub fn max_quantity(mut self, max_quantity: impl Into<Nullable<Decimal>>) -> Self {
        self.max_quantity = max_quantity.into();
        self
    }

    /// Preenche `min_unit_price`.
    #[must_use]
    #[inline]
    pub fn min_unit_price(mut self, min_unit_price: impl Into<Nullable<Decimal>>) -> Self {
        self.min_unit_price = min_unit_price.into();
        self
    }
}

/// O limite de venda de um produto ou de uma variante.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProductSaleLimitDto {
    /// `false` = não há limite: o item não pede supervisor por preço,
    /// desconto nem quantidade (a variante sem limite segue o do produto).
    pub configured: bool,
    /// Maior desconto da linha, em % (0 a 100), contando o preço abaixo da
    /// tabela padrão como desconto.
    #[serde(default, with = "crate::wire::exact")]
    pub max_discount_percent: Option<Decimal>,
    /// Mais unidades do item sem supervisor. Vence o `max_item_quantity` do
    /// terminal.
    #[serde(default, with = "crate::wire::exact")]
    pub max_quantity: Option<Decimal>,
    /// Menor preço unitário líquido (preço menos o desconto da linha, por
    /// unidade). Abaixo dele a venda de balcão pede supervisor.
    #[serde(default, with = "crate::wire::exact")]
    pub min_unit_price: Option<Decimal>,
    /// ID do produto.
    pub product_id: String,
    /// Variante dona do limite. Ausente = limite do produto.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant_id: Option<String>,
}

/// Corpo do `PATCH /v1/catalog/uoms/{id}`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RenameUomBody {
    /// Novo nome legível da unidade.
    pub name: String,
}

impl RenameUomBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }
}

/// Corpo do `PUT /v1/catalog/categories/order`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReorderCategoriesBody {
    /// A lista COMPLETA das filhas vivas do pai, na ordem nova (1 a 200).
    /// Lista que não seja exatamente esse conjunto é `422`: uma lista parcial
    /// esconderia a corrida com outra aba que criou ou apagou categoria.
    pub category_ids: Vec<String>,
    /// O pai das categorias reordenadas; ausente = as de topo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub parent_id: Nullable<String>,
}

impl ReorderCategoriesBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(category_ids: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            category_ids: category_ids.into_iter().map(Into::into).collect(),
            parent_id: Nullable::Absent,
        }
    }

    /// Preenche `parent_id`.
    #[must_use]
    #[inline]
    pub fn parent_id(mut self, parent_id: impl Into<Nullable<String>>) -> Self {
        self.parent_id = parent_id.into();
        self
    }
}

/// Corpo de `PUT /v1/catalog/collections/{id}/products/order`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReorderCollectionProductsBody {
    /// TODOS os produtos da coleção (os não arquivados), na ordem nova. Lista
    /// que não seja exatamente esse conjunto é `422`.
    pub product_ids: Vec<String>,
}

impl ReorderCollectionProductsBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(product_ids: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            product_ids: product_ids.into_iter().map(Into::into).collect(),
        }
    }
}

/// Corpo de `PUT /v1/catalog/products/{id}/media/order`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReorderProductMediaBody {
    /// `image` ou `video`: a ordem é dentro do tipo.
    pub kind: CatalogMediaKind,
    /// TODAS as mídias daquele tipo, na ordem nova. A primeira foto é a capa.
    pub media_ids: Vec<String>,
}

impl ReorderProductMediaBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        kind: CatalogMediaKind,
        media_ids: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self {
            kind,
            media_ids: media_ids.into_iter().map(Into::into).collect(),
        }
    }
}

/// Corpo de `PUT /v1/catalog/variants/{id}/kit`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SetKitBody {
    /// De 1 a 20, na ordem da tela.
    pub components: Vec<KitComponentBody>,
    /// A `version` lida no `GET` (0 = kit ainda sem composição). Versão velha
    /// é `412`.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub expected_version: Option<i64>,
    /// `components` (padrão) ou `single`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub invoice_mode: Nullable<CatalogKitInvoiceMode>,
}

impl SetKitBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(components: impl IntoIterator<Item = impl Into<KitComponentBody>>) -> Self {
        Self {
            components: components.into_iter().map(Into::into).collect(),
            expected_version: None,
            invoice_mode: Nullable::Absent,
        }
    }

    /// Preenche `expected_version`.
    #[must_use]
    #[inline]
    pub fn expected_version(mut self, expected_version: i64) -> Self {
        self.expected_version = Some(expected_version);
        self
    }

    /// Preenche `invoice_mode`.
    #[must_use]
    #[inline]
    pub fn invoice_mode(
        mut self,
        invoice_mode: impl Into<Nullable<CatalogKitInvoiceMode>>,
    ) -> Self {
        self.invoice_mode = invoice_mode.into();
        self
    }
}

/// Corpo que define quais atributos variam naquele produto.
///
/// Substitui o conjunto inteiro: os atributos enviados passam a ser os eixos de
/// variação do produto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SetProductAttributesBody {
    /// Ordem de exibição na tela. A posição sai daqui; a assinatura da variante
    /// **não** depende dela (ordena por id), então reordenar não reescreve
    /// variante já gravada. Até 50, o mesmo teto dos eixos da migração.
    pub attribute_ids: Vec<String>,
    /// O valor que as variantes que **já existem** recebem em cada eixo NOVO
    /// da lista acima, o mesmo para todas ("a regata que já está no estoque é
    /// de que cor?"). Obrigatório quando o modelo tem variante a preencher:
    /// falta dá 412. Valor de eixo que não é novo, ou que não é do eixo, dá
    /// 422. Ausente vale lista vazia.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fill_values: Option<Vec<AssignmentBody>>,
}

impl SetProductAttributesBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(attribute_ids: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            attribute_ids: attribute_ids.into_iter().map(Into::into).collect(),
            fill_values: None,
        }
    }

    /// Preenche `fill_values`.
    #[must_use]
    #[inline]
    pub fn fill_values(
        mut self,
        fill_values: impl IntoIterator<Item = impl Into<AssignmentBody>>,
    ) -> Self {
        self.fill_values = Some(fill_values.into_iter().map(Into::into).collect());
        self
    }
}

/// Peso e dimensões da variante: o que a torna despachável.
///
/// Sem medida não há pacote, e sem pacote transportadora nenhuma cota frete. É
/// por isso que este bloco mora no cadastro e não num campo personalizado: base
/// de cálculo não pode depender de alguém ter escolhido o nome certo.
///
/// ⚠️ **Inteiro em grama e em milímetro**, e não decimal com casas: é medida
/// física, não dinheiro. A unidade menor dispensa a pergunta "quantas casas?"
/// em cada fronteira.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct ShippingBody {
    /// Altura da embalagem, em milímetros, de 1 a 10 000.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub height_mm: Nullable<i32>,
    /// Embalagem fora do formato de caixa (rolo, tubo, peça sem embalagem).
    /// Não é medida: vale com ou sem as arestas. Ausente: `false`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub irregular_shape: Option<bool>,
    /// Maior aresta da embalagem, em **milímetros**, de 1 a 10 000.
    ///
    /// As três arestas andam juntas: informar uma exige as outras duas, porque
    /// comprimento sem altura não produz cubagem nenhuma. E dimensão exige
    /// peso, porque a transportadora cobra pelo **maior** entre o peso real e o
    /// cubado: volume sem peso real deixaria a conta sair pela metade. Zero
    /// vale como não medido, nesta e nas outras duas arestas.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub length_mm: Nullable<i32>,
    /// Peso bruto da unidade base, em **gramas**, de 1 a 2 000 000 (2 toneladas).
    /// Zero vale como não medido.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub weight_grams: Nullable<i32>,
    /// Largura da embalagem, em milímetros, de 1 a 10 000.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub width_mm: Nullable<i32>,
}

impl ShippingBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            height_mm: Nullable::Absent,
            irregular_shape: None,
            length_mm: Nullable::Absent,
            weight_grams: Nullable::Absent,
            width_mm: Nullable::Absent,
        }
    }

    /// Preenche `height_mm`.
    #[must_use]
    #[inline]
    pub fn height_mm(mut self, height_mm: impl Into<Nullable<i32>>) -> Self {
        self.height_mm = height_mm.into();
        self
    }

    /// Preenche `irregular_shape`.
    #[must_use]
    #[inline]
    pub fn irregular_shape(mut self, irregular_shape: bool) -> Self {
        self.irregular_shape = Some(irregular_shape);
        self
    }

    /// Preenche `length_mm`.
    #[must_use]
    #[inline]
    pub fn length_mm(mut self, length_mm: impl Into<Nullable<i32>>) -> Self {
        self.length_mm = length_mm.into();
        self
    }

    /// Preenche `weight_grams`.
    #[must_use]
    #[inline]
    pub fn weight_grams(mut self, weight_grams: impl Into<Nullable<i32>>) -> Self {
        self.weight_grams = weight_grams.into();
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

/// O de-para entre o código que o fornecedor usa e o SKU do tenant.
///
/// É o que permite a entrada por NF-e reconhecer sozinha o item da nota: sem ele,
/// cada recebimento vira digitação manual de vínculo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SupplierCodeBody {
    /// Código do item no catálogo do fornecedor, como vem na nota dele.
    pub supplier_code: String,
    /// Fornecedor a que este código pertence. O mesmo código pode significar coisas
    /// diferentes em fornecedores diferentes.
    pub supplier_person_id: String,
    /// Unidade em que o fornecedor fatura, quando não é a unidade base.
    ///
    /// É o que faz "12 caixas" na nota virar a quantidade certa no saldo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub supplier_uom_id: Nullable<String>,
    /// Variante do tenant correspondente a esse código.
    pub variant_id: String,
}

impl SupplierCodeBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        supplier_code: impl Into<String>,
        supplier_person_id: impl Into<String>,
        variant_id: impl Into<String>,
    ) -> Self {
        Self {
            supplier_code: supplier_code.into(),
            supplier_person_id: supplier_person_id.into(),
            variant_id: variant_id.into(),
            supplier_uom_id: Nullable::Absent,
        }
    }

    /// Preenche `supplier_uom_id`.
    #[must_use]
    #[inline]
    pub fn supplier_uom_id(mut self, supplier_uom_id: impl Into<Nullable<String>>) -> Self {
        self.supplier_uom_id = supplier_uom_id.into();
        self
    }
}

/// Corpo de atualização. O `code` fica de fora de propósito.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UpdateBomBody {
    /// `market_value` ou `declared_share`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub allocation_criterion: Nullable<CatalogAllocationCriterion>,
    /// Texto livre.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
    /// As linhas. **Substituem** as anteriores, nunca se somam a elas.
    pub lines: Vec<BomLineBody>,
    /// Nome legível.
    pub name: String,
}

impl UpdateBomBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        lines: impl IntoIterator<Item = impl Into<BomLineBody>>,
        name: impl Into<String>,
    ) -> Self {
        Self {
            lines: lines.into_iter().map(Into::into).collect(),
            name: name.into(),
            allocation_criterion: Nullable::Absent,
            description: Nullable::Absent,
        }
    }

    /// Preenche `allocation_criterion`.
    #[must_use]
    #[inline]
    pub fn allocation_criterion(
        mut self,
        allocation_criterion: impl Into<Nullable<CatalogAllocationCriterion>>,
    ) -> Self {
        self.allocation_criterion = allocation_criterion.into();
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

/// Corpo do `PATCH /v1/catalog/brands/{id}`: campo ausente mantém.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct UpdateBrandBody {
    /// Descrição; vazio limpa.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
    /// Nome novo; vale também no texto da marca dos produtos dela.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub name: Nullable<String>,
    /// Endereço na loja.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub slug: Nullable<String>,
}

impl UpdateBrandBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            description: Nullable::Absent,
            name: Nullable::Absent,
            slug: Nullable::Absent,
        }
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<Nullable<String>>) -> Self {
        self.description = description.into();
        self
    }

    /// Preenche `name`.
    #[must_use]
    #[inline]
    pub fn name(mut self, name: impl Into<Nullable<String>>) -> Self {
        self.name = name.into();
        self
    }

    /// Preenche `slug`.
    #[must_use]
    #[inline]
    pub fn slug(mut self, slug: impl Into<Nullable<String>>) -> Self {
        self.slug = slug.into();
        self
    }
}

/// Corpo do `PATCH /v1/catalog/categories/{id}`: remendo.
///
/// Campo ausente mantém o gravado; remendo sem campo nenhum é `422`. O pai
/// não muda aqui.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct UpdateCatalogCategoryBody {
    /// Descrição; vazio limpa.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
    /// Nome novo. Renomear não muda o slug.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub name: Nullable<String>,
    /// Aparece na loja virtual.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub show_in_store: Nullable<bool>,
    /// Endereço na loja (único no tenant, `409` quando em uso).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub slug: Nullable<String>,
}

impl UpdateCatalogCategoryBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            description: Nullable::Absent,
            name: Nullable::Absent,
            show_in_store: Nullable::Absent,
            slug: Nullable::Absent,
        }
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<Nullable<String>>) -> Self {
        self.description = description.into();
        self
    }

    /// Preenche `name`.
    #[must_use]
    #[inline]
    pub fn name(mut self, name: impl Into<Nullable<String>>) -> Self {
        self.name = name.into();
        self
    }

    /// Preenche `show_in_store`.
    #[must_use]
    #[inline]
    pub fn show_in_store(mut self, show_in_store: impl Into<Nullable<bool>>) -> Self {
        self.show_in_store = show_in_store.into();
        self
    }

    /// Preenche `slug`.
    #[must_use]
    #[inline]
    pub fn slug(mut self, slug: impl Into<Nullable<String>>) -> Self {
        self.slug = slug.into();
        self
    }
}

/// Corpo da troca de nome, limite e ordem (`PUT /v1/catalog/collections/{id}`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UpdateCollectionBody {
    /// Para que serve a coleção.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Limite de produtos (1 a 200). `0` tira o limite; ausente fica como
    /// está. Baixar abaixo do que a coleção tem é aceito: os de sobra vêm
    /// com `beyond_limit`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub max_products: Nullable<i32>,
    /// Nome, único no tenant entre as coleções comuns. A coleção gerenciada
    /// pela loja não troca de nome (`412`): mande o nome que ela já tem.
    pub name: String,
    /// `newest` (do mais novo para o mais antigo) ou `manual` (a ordem
    /// escolhida). Ausente fica como está.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub product_order: Nullable<CatalogCollectionProductOrder>,
}

impl UpdateCollectionBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            description: None,
            max_products: Nullable::Absent,
            product_order: Nullable::Absent,
        }
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Preenche `max_products`.
    #[must_use]
    #[inline]
    pub fn max_products(mut self, max_products: impl Into<Nullable<i32>>) -> Self {
        self.max_products = max_products.into();
        self
    }

    /// Preenche `product_order`.
    #[must_use]
    #[inline]
    pub fn product_order(
        mut self,
        product_order: impl Into<Nullable<CatalogCollectionProductOrder>>,
    ) -> Self {
        self.product_order = product_order.into();
        self
    }
}

/// Corpo da atualização de campo personalizado.
///
/// O código e o tipo não estão aqui de propósito: mudar o tipo de um campo já
/// preenchido tornaria ilegível o valor gravado sob a regra anterior.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UpdateCustomFieldBody {
    /// Obrigatoriedade do preenchimento.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_required: Option<bool>,
    /// Rótulo exibido.
    pub label: String,
    /// Posição no formulário.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort_order: Option<i32>,
}

impl UpdateCustomFieldBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            is_required: None,
            sort_order: None,
        }
    }

    /// Preenche `is_required`.
    #[must_use]
    #[inline]
    pub fn is_required(mut self, is_required: bool) -> Self {
        self.is_required = Some(is_required);
        self
    }

    /// Preenche `sort_order`.
    #[must_use]
    #[inline]
    pub fn sort_order(mut self, sort_order: i32) -> Self {
        self.sort_order = Some(sort_order);
        self
    }
}

/// Corpo de `PUT /v1/catalog/label-templates/{id}`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UpdateLabelTemplateBody {
    /// A versão que a pessoa abriu. Diferente da gravada = `412`: alguém
    /// gravou antes, recarregar.
    #[serde(with = "crate::wire::exact")]
    pub expected_version: i64,
    /// O desenho novo, inteiro.
    pub layout: LabelLayoutDto,
}

impl UpdateLabelTemplateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(expected_version: i64, layout: LabelLayoutDto) -> Self {
        Self {
            expected_version,
            layout,
        }
    }
}

/// Corpo de `PUT /v1/catalog/option-groups/{id}`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UpdateOptionGroupBody {
    /// A versão que a pessoa abriu. Diferente da gravada = `412`: alguém
    /// gravou antes (ou a cozinha desligou uma opção), recarregar.
    #[serde(with = "crate::wire::exact")]
    pub expected_version: i64,
    /// O grupo novo, inteiro.
    pub group: OptionGroupBody,
}

impl UpdateOptionGroupBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(expected_version: i64, group: OptionGroupBody) -> Self {
        Self {
            expected_version,
            group,
        }
    }
}

/// Corpo da atualização do produto. Substituição dos campos do **modelo**: não
/// toca variante, saldo nem custo.
///
/// Remendo de verdade: campo ausente mantém o gravado; nos campos
/// que aceitam `null`, `null` limpa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct UpdateProductBody {
    /// Marca. Ausente mantém, `null` ou vazio limpa.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub brand: Nullable<String>,
    /// Marca cadastrada. Vence `brand`. Ausente mantém, `null` ou vazio tira a
    /// marca.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub brand_id: Nullable<String>,
    /// Categoria na árvore do tenant. Ausente mantém, `null` ou vazio limpa.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub category_id: Nullable<String>,
    /// Descrição livre. Ausente mantém, `null` ou vazio limpa.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
    /// Dados fiscais do modelo. Ausente mantém; presente substitui o bloco
    /// inteiro; `null` limpa.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub fiscal: Nullable<FiscalBody>,
    /// `false` aposenta o produto: ele some das telas de cadastro mas continua
    /// explicando o histórico que já referencia. Ausente mantém.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub is_active: Nullable<bool>,
    /// Ficha da loja. Ausente mantém; presente substitui a ficha inteira,
    /// menos o `slug` ausente, que mantém o endereço publicado.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub listing: Nullable<ListingBody>,
    /// Fornecedor principal. Ausente mantém, `null` ou vazio tira.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub main_supplier_person_id: Nullable<String>,
    /// Nome do modelo. Ausente mantém; em branco é recusado.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub name: Nullable<String>,
    /// Rastreio por lote. Ausente mantém.
    ///
    /// Ligar depois de já existir saldo não reclassifica o que entrou sem lote: o
    /// histórico continua como está, e a exigência vale das próximas entradas em
    /// diante.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub track_lots: Nullable<bool>,
    /// Rastreio por número de série, com a mesma ressalva do lote. Ausente mantém.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub track_serials: Nullable<bool>,
}

impl UpdateProductBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            brand: Nullable::Absent,
            brand_id: Nullable::Absent,
            category_id: Nullable::Absent,
            description: Nullable::Absent,
            fiscal: Nullable::Absent,
            is_active: Nullable::Absent,
            listing: Nullable::Absent,
            main_supplier_person_id: Nullable::Absent,
            name: Nullable::Absent,
            track_lots: Nullable::Absent,
            track_serials: Nullable::Absent,
        }
    }

    /// Preenche `brand`.
    #[must_use]
    #[inline]
    pub fn brand(mut self, brand: impl Into<Nullable<String>>) -> Self {
        self.brand = brand.into();
        self
    }

    /// Preenche `brand_id`.
    #[must_use]
    #[inline]
    pub fn brand_id(mut self, brand_id: impl Into<Nullable<String>>) -> Self {
        self.brand_id = brand_id.into();
        self
    }

    /// Preenche `category_id`.
    #[must_use]
    #[inline]
    pub fn category_id(mut self, category_id: impl Into<Nullable<String>>) -> Self {
        self.category_id = category_id.into();
        self
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<Nullable<String>>) -> Self {
        self.description = description.into();
        self
    }

    /// Preenche `fiscal`.
    #[must_use]
    #[inline]
    pub fn fiscal(mut self, fiscal: impl Into<Nullable<FiscalBody>>) -> Self {
        self.fiscal = fiscal.into();
        self
    }

    /// Preenche `is_active`.
    #[must_use]
    #[inline]
    pub fn is_active(mut self, is_active: impl Into<Nullable<bool>>) -> Self {
        self.is_active = is_active.into();
        self
    }

    /// Preenche `listing`.
    #[must_use]
    #[inline]
    pub fn listing(mut self, listing: impl Into<Nullable<ListingBody>>) -> Self {
        self.listing = listing.into();
        self
    }

    /// Preenche `main_supplier_person_id`.
    #[must_use]
    #[inline]
    pub fn main_supplier_person_id(
        mut self,
        main_supplier_person_id: impl Into<Nullable<String>>,
    ) -> Self {
        self.main_supplier_person_id = main_supplier_person_id.into();
        self
    }

    /// Preenche `name`.
    #[must_use]
    #[inline]
    pub fn name(mut self, name: impl Into<Nullable<String>>) -> Self {
        self.name = name.into();
        self
    }

    /// Preenche `track_lots`.
    #[must_use]
    #[inline]
    pub fn track_lots(mut self, track_lots: impl Into<Nullable<bool>>) -> Self {
        self.track_lots = track_lots.into();
        self
    }

    /// Preenche `track_serials`.
    #[must_use]
    #[inline]
    pub fn track_serials(mut self, track_serials: impl Into<Nullable<bool>>) -> Self {
        self.track_serials = track_serials.into();
        self
    }
}

/// Corpo da atualização de variante. Não move saldo nem recalcula custo.
///
/// Remendo de verdade: campo ausente mantém o gravado; nos campos
/// que aceitam `null`, `null` limpa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct UpdateVariantBody {
    /// Dados fiscais próprios da variante. Ausente mantém; presente substitui o
    /// bloco inteiro; `null` limpa (volta a herdar do modelo).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub fiscal: Nullable<FiscalBody>,
    /// Código de barras (8, 12, 13 ou 14 dígitos). Ausente mantém, `null` ou
    /// vazio limpa.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub gtin: Nullable<String>,
    /// `false` aposenta a variante. O saldo dela continua existindo e continua sendo
    /// contado: desativar é decisão de catálogo, não de estoque. Ausente mantém.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub is_active: Nullable<bool>,
    /// Peso líquido e arestas do item. Ausente mantém; presente
    /// substitui o bloco inteiro; `null` apaga.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub item: Nullable<ItemBody>,
    /// Nome exibível. Ausente mantém.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub name: Nullable<String>,
    /// Unidade de venda: `UN` ou `KG`. Ausente mantém.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub sale_unit: Nullable<CatalogSaleUnit>,
    /// Peso e dimensões da unidade base. Ausente mantém; `null` apaga a medida.
    ///
    /// ⚠️ Presente, o bloco é **substituído inteiro**, não remendado: mandá-lo
    /// pela metade apaga o que não veio dele.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub shipping: Nullable<ShippingBody>,
    /// Código único da variante no tenant. Ausente mantém; em branco é recusado.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub sku: Nullable<String>,
}

impl UpdateVariantBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            fiscal: Nullable::Absent,
            gtin: Nullable::Absent,
            is_active: Nullable::Absent,
            item: Nullable::Absent,
            name: Nullable::Absent,
            sale_unit: Nullable::Absent,
            shipping: Nullable::Absent,
            sku: Nullable::Absent,
        }
    }

    /// Preenche `fiscal`.
    #[must_use]
    #[inline]
    pub fn fiscal(mut self, fiscal: impl Into<Nullable<FiscalBody>>) -> Self {
        self.fiscal = fiscal.into();
        self
    }

    /// Preenche `gtin`.
    #[must_use]
    #[inline]
    pub fn gtin(mut self, gtin: impl Into<Nullable<String>>) -> Self {
        self.gtin = gtin.into();
        self
    }

    /// Preenche `is_active`.
    #[must_use]
    #[inline]
    pub fn is_active(mut self, is_active: impl Into<Nullable<bool>>) -> Self {
        self.is_active = is_active.into();
        self
    }

    /// Preenche `item`.
    #[must_use]
    #[inline]
    pub fn item(mut self, item: impl Into<Nullable<ItemBody>>) -> Self {
        self.item = item.into();
        self
    }

    /// Preenche `name`.
    #[must_use]
    #[inline]
    pub fn name(mut self, name: impl Into<Nullable<String>>) -> Self {
        self.name = name.into();
        self
    }

    /// Preenche `sale_unit`.
    #[must_use]
    #[inline]
    pub fn sale_unit(mut self, sale_unit: impl Into<Nullable<CatalogSaleUnit>>) -> Self {
        self.sale_unit = sale_unit.into();
        self
    }

    /// Preenche `shipping`.
    #[must_use]
    #[inline]
    pub fn shipping(mut self, shipping: impl Into<Nullable<ShippingBody>>) -> Self {
        self.shipping = shipping.into();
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

/// Uma variante do cadastro com variações ("Opção 1: Preto, 16, SKU, preço").
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VariantDraftBody {
    /// Código de barras: 8, 12, 13 ou 14 dígitos.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub gtin: Nullable<String>,
    /// Item desta opção. Ausente, o do produto.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub item: Nullable<ItemBody>,
    /// Nome. Ausente, o do modelo com a combinação.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub name: Nullable<String>,
    /// Embalagem desta opção. Ausente, a do produto.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub shipping: Nullable<ShippingBody>,
    /// SKU. Em branco, o serviço deriva do código do modelo e dos valores
    /// (`<CÓDIGO>-PRETO-16`), como o Gerar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sku: Option<String>,
    /// Preço de venda como **string decimal**, na tabela padrão. Ausente, sem preço.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub unit_price: Nullable<Decimal>,
    /// Um valor por eixo de `axis_ids`.
    pub values: Vec<AxisValueBody>,
}

impl VariantDraftBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(values: impl IntoIterator<Item = impl Into<AxisValueBody>>) -> Self {
        Self {
            values: values.into_iter().map(Into::into).collect(),
            gtin: Nullable::Absent,
            item: Nullable::Absent,
            name: Nullable::Absent,
            shipping: Nullable::Absent,
            sku: None,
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

    /// Preenche `item`.
    #[must_use]
    #[inline]
    pub fn item(mut self, item: impl Into<Nullable<ItemBody>>) -> Self {
        self.item = item.into();
        self
    }

    /// Preenche `name`.
    #[must_use]
    #[inline]
    pub fn name(mut self, name: impl Into<Nullable<String>>) -> Self {
        self.name = name.into();
        self
    }

    /// Preenche `shipping`.
    #[must_use]
    #[inline]
    pub fn shipping(mut self, shipping: impl Into<Nullable<ShippingBody>>) -> Self {
        self.shipping = shipping.into();
        self
    }

    /// Preenche `sku`.
    #[must_use]
    #[inline]
    pub fn sku(mut self, sku: impl Into<String>) -> Self {
        self.sku = Some(sku.into());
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
