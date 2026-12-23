//! Rotas do módulo `catalog`.
// Gerado por scripts/generate.ts. Não edite.

use super::ops;
use super::{
    AddCollectionProductsBody, AddProductMediaBody, AttributeValueBody, CatalogAttributeDto,
    CatalogBomDto, CatalogBrandDto, CatalogCategoryDto, CatalogCategoryListDto,
    CatalogCustomFieldDefDto, CatalogCustomValuesDto, CatalogGeneratedVariantsDto,
    CatalogPackagingRemovedDto, CatalogProductArchivedDto, CatalogProductDto,
    CatalogSupplierCodeDto, CatalogUomDto, CatalogVariantDto, CatalogVariantUomDto, CategoryBody,
    CategoryImageBody, CollectionBody, CollectionDto, CollectionProductsAddedDto,
    CreateAttributeBody, CreateBomBody, CreateBrandBody, CreateCustomFieldBody, CreateProductBody,
    CreateUomBody, CreateVariantBody, CustomValueBody, GenerateKitVariantsBody,
    GenerateVariantsBody, KitDto, KitVariantsBody, KitVariantsGeneratedDto, KitVariantsPreviewDto,
    LabelLayoutDto, LabelTemplateDto, ManagedCollectionBody, ManagedCollectionDto,
    MigrateToVariantsBody, OptionAvailabilityBody, OptionGroupBody, OptionGroupDto, PackagingBody,
    ProductMediaDto, ProductMediaListDto, ProductOptionGroupsBody, ProductOptionGroupsDto,
    ProductPaymentRuleBody, ProductPaymentRuleDto, ProductSaleLimitBody, ProductSaleLimitDto,
    RenameUomBody, ReorderCategoriesBody, ReorderCollectionProductsBody, ReorderProductMediaBody,
    SetKitBody, SetProductAttributesBody, SheetImportBody, SheetImportReportDto, SupplierCodeBody,
    UpdateBomBody, UpdateBrandBody, UpdateCatalogCategoryBody, UpdateCollectionBody,
    UpdateCustomFieldBody, UpdateLabelTemplateBody, UpdateOptionGroupBody, UpdateProductBody,
    UpdateVariantBody,
};
use crate::{Call, Ferrazio};
use reqwest::Method;

/// Rotas de `catalog`. Acesso: `fz.catalog()`.
#[derive(Debug, Clone)]
pub struct Catalog(pub(crate) Ferrazio);

impl Catalog {
    /// Rotas de `catalog.attributes`.
    pub fn attributes(&self) -> Attributes {
        Attributes(self.0.clone())
    }

    /// Rotas de `catalog.brands`.
    pub fn brands(&self) -> Brands {
        Brands(self.0.clone())
    }

    /// Rotas de `catalog.categories`.
    pub fn categories(&self) -> Categories {
        Categories(self.0.clone())
    }

    /// Rotas de `catalog.collections`.
    pub fn collections(&self) -> Collections {
        Collections(self.0.clone())
    }

    /// Rotas de `catalog.custom_fields`.
    pub fn custom_fields(&self) -> CustomFields {
        CustomFields(self.0.clone())
    }

    /// Rotas de `catalog.fichas_tecnicas`.
    pub fn fichas_tecnicas(&self) -> FichasTecnicas {
        FichasTecnicas(self.0.clone())
    }

    /// Rotas de `catalog.kits`.
    pub fn kits(&self) -> Kits {
        Kits(self.0.clone())
    }

    /// Rotas de `catalog.labels`.
    pub fn labels(&self) -> Labels {
        Labels(self.0.clone())
    }

    /// Rotas de `catalog.option_groups`.
    pub fn option_groups(&self) -> OptionGroups {
        OptionGroups(self.0.clone())
    }

    /// Rotas de `catalog.products`.
    pub fn products(&self) -> Products {
        Products(self.0.clone())
    }

    /// Rotas de `catalog.resolve`.
    pub fn resolve(&self) -> Resolve {
        Resolve(self.0.clone())
    }

    /// Rotas de `catalog.supplier_codes`.
    pub fn supplier_codes(&self) -> SupplierCodes {
        SupplierCodes(self.0.clone())
    }

    /// Rotas de `catalog.uoms`.
    pub fn uoms(&self) -> Uoms {
        Uoms(self.0.clone())
    }

    /// Rotas de `catalog.variants`.
    pub fn variants(&self) -> Variants {
        Variants(self.0.clone())
    }
}

/// Rotas de `catalog.attributes`. Acesso: `fz.catalog().attributes()`.
#[derive(Debug, Clone)]
pub struct Attributes(pub(crate) Ferrazio);

impl Attributes {
    /// `POST /v1/catalog/attributes/{id}/values` - acrescenta um valor ao eixo.
    ///
    /// Existe separado de um `PATCH` do eixo porque acrescentar valor é a operação
    /// frequente ("chegou a cor verde") e não pode arrastar junto o risco de
    /// **remover** um valor que variantes já usam.
    ///
    /// - `id`: ID do eixo de variação
    ///
    /// Rota: `POST /v1/catalog/attributes/{id}/values`
    #[inline]
    pub fn add_attribute_value(
        &self,
        id: &str,
        body: &AttributeValueBody,
    ) -> Call<CatalogAttributeDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/catalog/attributes/{id}/values",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/catalog/attributes` - cria um eixo com os valores iniciais.
    ///
    /// Atributo é um **eixo de variação** (cor, tamanho), criado junto com os valores
    /// iniciais dele.
    ///
    /// A régua para decidir se algo é atributo de variação ou campo personalizado é
    /// prática: é atributo quando as opções precisam de saldo, GTIN ou preço
    /// separados. Se não precisam, é campo personalizado.
    ///
    /// Rota: `POST /v1/catalog/attributes`
    #[inline]
    pub fn create_attribute(&self, body: &CreateAttributeBody) -> Call<CatalogAttributeDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/catalog/attributes", &[]);
        call.set_json(body);
        call
    }

    /// `GET /v1/catalog/attributes` - lista os eixos do tenant, com valores.
    ///
    /// Lista os eixos de variação do tenant já com os valores de cada um, que é o que
    /// uma tela de cadastro precisa para montar o grid de combinações numa chamada só.
    ///
    /// Rota: `GET /v1/catalog/attributes`
    #[inline]
    pub fn list_attributes(&self) -> ops::AttributesListAttributes {
        ops::AttributesListAttributes(Call::json(
            &self.0,
            Method::GET,
            "/v1/catalog/attributes",
            &[],
        ))
    }
}

/// Rotas de `catalog.brands`. Acesso: `fz.catalog().brands()`.
#[derive(Debug, Clone)]
pub struct Brands(pub(crate) Ferrazio);

impl Brands {
    /// `POST /v1/catalog/brands`: cadastra uma marca.
    ///
    /// "Nike", "nike" e " NIKE " são a mesma marca: a segunda é `409`, e o
    /// seletor oferece a que já existe.
    ///
    /// Rota: `POST /v1/catalog/brands`
    #[inline]
    pub fn create_brand(&self, body: &CreateBrandBody) -> Call<CatalogBrandDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/catalog/brands", &[]);
        call.set_json(body);
        call
    }

    /// `DELETE /v1/catalog/brands/{id}`: apaga a marca sem produto vivo.
    ///
    /// Marca em uso é `412`: troque a marca dos produtos antes, ou renomeie.
    ///
    /// - `id`: ID da marca
    ///
    /// Rota: `DELETE /v1/catalog/brands/{id}`
    #[inline]
    pub fn delete_brand(&self, id: &str) -> Call<()> {
        Call::empty(&self.0, Method::DELETE, "/v1/catalog/brands/{id}", &[&id])
    }

    /// `GET /v1/catalog/brands`: as marcas do tenant.
    ///
    /// Alimenta o seletor de marca do produto e a tela de marcas; cada uma vem com
    /// quantos produtos vivos a usam.
    ///
    /// Rota: `GET /v1/catalog/brands`
    #[inline]
    pub fn list_brands(&self) -> ops::BrandsListBrands {
        ops::BrandsListBrands(Call::json(&self.0, Method::GET, "/v1/catalog/brands", &[]))
    }

    /// `PATCH /v1/catalog/brands/{id}`: remendo da marca.
    ///
    /// O nome novo regrava o texto da marca nos produtos dela, na mesma
    /// transação, para a listagem e a loja não mostrarem o nome antigo.
    ///
    /// - `id`: ID da marca
    ///
    /// Rota: `PATCH /v1/catalog/brands/{id}`
    #[inline]
    pub fn update_brand(&self, id: &str, body: &UpdateBrandBody) -> Call<CatalogBrandDto> {
        let mut call = Call::json(&self.0, Method::PATCH, "/v1/catalog/brands/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `catalog.categories`. Acesso: `fz.catalog().categories()`.
#[derive(Debug, Clone)]
pub struct Categories(pub(crate) Ferrazio);

impl Categories {
    /// `DELETE /v1/catalog/categories/{id}/image`: tira a imagem da categoria.
    ///
    /// A cópia vai para a lixeira do cofre. Categoria já sem imagem responde igual
    /// (idempotente).
    ///
    /// - `id`: ID da categoria
    ///
    /// Rota: `DELETE /v1/catalog/categories/{id}/image`
    #[inline]
    pub fn clear_category_image(&self, id: &str) -> Call<CatalogCategoryDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/catalog/categories/{id}/image",
            &[&id],
        )
    }

    /// `POST /v1/catalog/categories`.
    ///
    /// Cria uma categoria de produto do tenant. Categoria é classificação para
    /// navegação e relatório; não altera fiscal, saldo nem preço por si.
    ///
    /// Rota: `POST /v1/catalog/categories`
    #[inline]
    pub fn create_category(&self, body: &CategoryBody) -> Call<CatalogCategoryDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/catalog/categories", &[]);
        call.set_json(body);
        call
    }

    /// `DELETE /v1/catalog/categories/{id}`.
    ///
    /// Remove uma categoria que não tem subcategoria viva nem produto apontando
    /// para ela. Com uso, o serviço recusa e diz quantos dependentes existem.
    ///
    /// - `id`: Identificador da categoria
    ///
    /// Rota: `DELETE /v1/catalog/categories/{id}`
    #[inline]
    pub fn delete_category(&self, id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/catalog/categories/{id}",
            &[&id],
        )
    }

    /// `GET /v1/catalog/categories`.
    ///
    /// Lista as categorias do tenant na ordem escolhida (posição, depois id),
    /// para montar seletor, árvore de navegação e o "compre por categoria" da loja.
    ///
    /// Rota: `GET /v1/catalog/categories`
    #[inline]
    pub fn list_categories(&self) -> ops::CategoriesListCategories {
        ops::CategoriesListCategories(Call::json(
            &self.0,
            Method::GET,
            "/v1/catalog/categories",
            &[],
        ))
    }

    /// `PATCH /v1/catalog/categories/{id}`: remendo da categoria.
    ///
    /// Nome, descrição, slug e "mostrar na loja", cada um opcional. O pai não muda
    /// aqui: mover um nó da árvore é outra operação, com outro risco.
    ///
    /// - `id`: Identificador da categoria
    ///
    /// Rota: `PATCH /v1/catalog/categories/{id}`
    #[inline]
    pub fn rename_category(
        &self,
        id: &str,
        body: &UpdateCatalogCategoryBody,
    ) -> Call<CatalogCategoryDto> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/catalog/categories/{id}",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PUT /v1/catalog/categories/order`: a ordem das categorias de um pai.
    ///
    /// A ordem é a da loja ("compre por categoria") e a do seletor. Recebe a lista
    /// inteira das irmãs, nunca um pedaço.
    ///
    /// Rota: `PUT /v1/catalog/categories/order`
    #[inline]
    pub fn reorder_categories(&self, body: &ReorderCategoriesBody) -> Call<CatalogCategoryListDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/catalog/categories/order", &[]);
        call.set_json(body);
        call
    }

    /// `PUT /v1/catalog/categories/{id}/image`: põe a imagem ou o ícone da
    /// categoria.
    ///
    /// O arquivo sobe antes no Files; o catálogo copia e troca a imagem anterior,
    /// que vai para a lixeira do cofre. SVG com script, evento ou referência
    /// externa é recusado.
    ///
    /// - `id`: ID da categoria
    ///
    /// Rota: `PUT /v1/catalog/categories/{id}/image`
    #[inline]
    pub fn set_category_image(
        &self,
        id: &str,
        body: &CategoryImageBody,
    ) -> Call<CatalogCategoryDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/catalog/categories/{id}/image",
            &[&id],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `catalog.collections`. Acesso: `fz.catalog().collections()`.
#[derive(Debug, Clone)]
pub struct Collections(pub(crate) Ferrazio);

impl Collections {
    /// `POST /v1/catalog/collections/{id}/products`: põe produtos na coleção.
    ///
    /// Os novos vão para o fim, na ordem da lista. Repetir é seguro: quem já
    /// estava fica como estava.
    ///
    /// - `id`: ID da coleção
    ///
    /// Rota: `POST /v1/catalog/collections/{id}/products`
    #[inline]
    pub fn add_collection_products(
        &self,
        id: &str,
        body: &AddCollectionProductsBody,
    ) -> Call<CollectionProductsAddedDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/catalog/collections/{id}/products",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/catalog/collections`: cria uma coleção vazia.
    ///
    /// Nome único no tenant entre as coleções comuns (repetido é `409`; a
    /// gerenciada por integração não conta). Os produtos entram depois, pela
    /// rota de produtos da coleção.
    ///
    /// Rota: `POST /v1/catalog/collections`
    #[inline]
    pub fn create_collection(&self, body: &CollectionBody) -> ops::CollectionsCreateCollection {
        let mut call = Call::json(&self.0, Method::POST, "/v1/catalog/collections", &[]);
        call.set_json(body);
        ops::CollectionsCreateCollection(call)
    }

    /// `DELETE /v1/catalog/collections/{id}`: apaga a coleção.
    ///
    /// Os produtos ficam no catálogo; só a seleção some. Um agente do Chat I.A.
    /// preso a ela passa a não ver produto nenhum, nunca o catálogo inteiro.
    ///
    /// - `id`: ID da coleção
    ///
    /// Rota: `DELETE /v1/catalog/collections/{id}`
    #[inline]
    pub fn delete_collection(&self, id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/catalog/collections/{id}",
            &[&id],
        )
    }

    /// `GET /v1/catalog/collections/{id}`: uma coleção.
    ///
    /// Nome, descrição e a contagem de produtos. De outro tenant ou apagada é `404`.
    ///
    /// - `id`: ID da coleção
    ///
    /// Rota: `GET /v1/catalog/collections/{id}`
    #[inline]
    pub fn get_collection(&self, id: &str) -> Call<CollectionDto> {
        Call::json(&self.0, Method::GET, "/v1/catalog/collections/{id}", &[&id])
    }

    /// `GET /v1/catalog/collections/{id}/products`: os produtos da coleção.
    ///
    /// Na ordem da coleção: a manual, ou do modelo mais novo para o mais antigo.
    /// Produto arquivado não aparece. Cada item traz o que a vitrine da loja
    /// precisa para mostrá-lo (fotos, vídeos, preço, se passa do limite).
    ///
    /// - `id`: ID da coleção
    ///
    /// Rota: `GET /v1/catalog/collections/{id}/products`
    #[inline]
    pub fn list_collection_products(&self, id: &str) -> ops::CollectionsListCollectionProducts {
        ops::CollectionsListCollectionProducts(Call::json(
            &self.0,
            Method::GET,
            "/v1/catalog/collections/{id}/products",
            &[&id],
        ))
    }

    /// `GET /v1/catalog/collections`: as coleções do tenant.
    ///
    /// Da mais nova para a mais antiga, com a contagem de produtos de cada uma.
    ///
    /// Rota: `GET /v1/catalog/collections`
    #[inline]
    pub fn list_collections(&self) -> ops::CollectionsListCollections {
        ops::CollectionsListCollections(Call::json(
            &self.0,
            Method::GET,
            "/v1/catalog/collections",
            &[],
        ))
    }

    /// `GET /v1/catalog/collections/managed/{managed_by}`: as vagas vivas de uma
    /// integração.
    ///
    /// A loja virtual lê aqui as vitrines que já criou, com o limite e a ordem que
    /// a lojista escolheu no painel. A vaga solta não aparece.
    ///
    /// - `managed_by`: Integração (ex.: `jimpress`)
    ///
    /// Rota: `GET /v1/catalog/collections/managed/{managed_by}`
    #[inline]
    pub fn list_managed_collections(
        &self,
        managed_by: &str,
    ) -> ops::CollectionsListManagedCollections {
        ops::CollectionsListManagedCollections(Call::json(
            &self.0,
            Method::GET,
            "/v1/catalog/collections/managed/{managed_by}",
            &[&managed_by],
        ))
    }

    /// `DELETE /v1/catalog/collections/managed/{managed_by}/{managed_key}`: solta
    /// a vaga quando ela deixa de existir no site.
    ///
    /// A coleção some do painel; os produtos ficam no catálogo. Repetir é seguro.
    ///
    /// - `managed_by`: Integração (ex.: `jimpress`)
    /// - `managed_key`: A vaga (ex.: `novidades`)
    ///
    /// Rota: `DELETE /v1/catalog/collections/managed/{managed_by}/{managed_key}`
    #[inline]
    pub fn release_managed_collection(&self, managed_by: &str, managed_key: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/catalog/collections/managed/{managed_by}/{managed_key}",
            &[&managed_by, &managed_key],
        )
    }

    /// `DELETE /v1/catalog/collections/{id}/products/{product_id}`: tira o
    /// produto da coleção.
    ///
    /// O produto fica no catálogo. Repetir é seguro: tirar o que já saiu responde
    /// igual.
    ///
    /// - `id`: ID da coleção
    /// - `product_id`: ID do produto
    ///
    /// Rota: `DELETE /v1/catalog/collections/{id}/products/{product_id}`
    #[inline]
    pub fn remove_collection_product(&self, id: &str, product_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/catalog/collections/{id}/products/{product_id}",
            &[&id, &product_id],
        )
    }

    /// `PUT /v1/catalog/collections/{id}/products/order`: a ordem nova dos
    /// produtos.
    ///
    /// Recebe a lista inteira, nunca um pedaço: uma lista parcial esconderia a
    /// corrida com outra aba que pôs ou tirou produto. A coleção passa a `manual`.
    ///
    /// - `id`: ID da coleção
    ///
    /// Rota: `PUT /v1/catalog/collections/{id}/products/order`
    #[inline]
    pub fn reorder_collection_products(
        &self,
        id: &str,
        body: &ReorderCollectionProductsBody,
    ) -> Call<CollectionDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/catalog/collections/{id}/products/order",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PUT /v1/catalog/collections/{id}`: troca nome, descrição, limite e ordem.
    ///
    /// Os produtos ficam como estão. Nome repetido no tenant é `409`; a coleção
    /// gerenciada pela loja aceita limite e ordem, mas não nome novo (`412`).
    ///
    /// - `id`: ID da coleção
    ///
    /// Rota: `PUT /v1/catalog/collections/{id}`
    #[inline]
    pub fn update_collection(&self, id: &str, body: &UpdateCollectionBody) -> Call<CollectionDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/catalog/collections/{id}", &[&id]);
        call.set_json(body);
        call
    }

    /// `PUT /v1/catalog/collections/managed/{managed_by}/{managed_key}`: cria ou
    /// atualiza a vaga da integração.
    ///
    /// Idempotente pela chave: a integração chama a cada preparo do site. Nome,
    /// descrição e mídia são regravados sempre; limite e ordem só na criação,
    /// porque depois são curadoria da lojista. O nome não passa pela unicidade
    /// das coleções comuns: a vaga é identificada por `managed_by` e
    /// `managed_key`, e pode repetir o nome de outra coleção.
    ///
    /// - `managed_by`: Integração (ex.: `jimpress`), `[a-z0-9][a-z0-9_-]{0,39}`
    /// - `managed_key`: A vaga (ex.: `novidades`), `[a-z0-9][a-z0-9_-]{0,59}`
    ///
    /// Rota: `PUT /v1/catalog/collections/managed/{managed_by}/{managed_key}`
    #[inline]
    pub fn upsert_managed_collection(
        &self,
        managed_by: &str,
        managed_key: &str,
        body: &ManagedCollectionBody,
    ) -> Call<ManagedCollectionDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/catalog/collections/managed/{managed_by}/{managed_key}",
            &[&managed_by, &managed_key],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `catalog.custom_fields`. Acesso: `fz.catalog().custom_fields()`.
#[derive(Debug, Clone)]
pub struct CustomFields(pub(crate) Ferrazio);

impl CustomFields {
    /// `POST /v1/catalog/custom-fields` - cria a definição.
    ///
    /// Cria a **definição** de um campo personalizado, com escopo (produto ou
    /// variante), tipo, obrigatoriedade e, para o tipo lista, as opções válidas.
    ///
    /// É definição tipada de propósito, nunca um saco de JSON solto: campo sem tipo
    /// não valida, não filtra e não vira coluna de relatório depois.
    ///
    /// Rota: `POST /v1/catalog/custom-fields`
    #[inline]
    pub fn create_custom_field(
        &self,
        body: &CreateCustomFieldBody,
    ) -> Call<CatalogCustomFieldDefDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/catalog/custom-fields", &[]);
        call.set_json(body);
        call
    }

    /// `GET /v1/catalog/custom-fields` - lista as definições do tenant.
    ///
    /// Lista as definições de campo personalizado do tenant, com escopo e tipo, para o
    /// cliente montar o formulário de cadastro e validar antes de enviar.
    ///
    /// Rota: `GET /v1/catalog/custom-fields`
    #[inline]
    pub fn list_custom_fields(&self) -> ops::CustomFieldsListCustomFields {
        ops::CustomFieldsListCustomFields(Call::json(
            &self.0,
            Method::GET,
            "/v1/catalog/custom-fields",
            &[],
        ))
    }

    /// `PUT /v1/catalog/products/{id}/custom-values`.
    ///
    /// Grava os valores dos campos personalizados de escopo **produto** naquele
    /// modelo. Os valores são validados contra a definição: tipo errado ou opção fora
    /// da lista é recusado.
    ///
    /// Substitui o conjunto enviado; campo ausente do corpo não é apagado por omissão.
    ///
    /// - `id`: ID do produto
    ///
    /// Rota: `PUT /v1/catalog/products/{id}/custom-values`
    #[inline]
    pub fn set_product_custom_values(
        &self,
        id: &str,
        body: &[CustomValueBody],
    ) -> Call<CatalogCustomValuesDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/catalog/products/{id}/custom-values",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PUT /v1/catalog/variants/{id}/custom-values`.
    ///
    /// Mesma operação da anterior, no nível do SKU: grava os campos personalizados de
    /// escopo **variante**.
    ///
    /// Separado de propósito, porque campo de variante descreve o item que tem saldo, e
    /// campo de produto descreve o modelo inteiro.
    ///
    /// - `id`: ID da variante
    ///
    /// Rota: `PUT /v1/catalog/variants/{id}/custom-values`
    #[inline]
    pub fn set_variant_custom_values(
        &self,
        id: &str,
        body: &[CustomValueBody],
    ) -> Call<CatalogCustomValuesDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/catalog/variants/{id}/custom-values",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PATCH /v1/catalog/custom-fields/{id}` - rótulo, obrigatoriedade e ordem.
    ///
    /// **`data_type` não entra**: trocar o tipo com valores gravados quebraria a FK
    /// composta que trava tipo × coluna. Para mudar de tipo, crie outro campo.
    ///
    /// - `id`: ID da definição de campo
    ///
    /// Rota: `PATCH /v1/catalog/custom-fields/{id}`
    #[inline]
    pub fn update_custom_field(
        &self,
        id: &str,
        body: &UpdateCustomFieldBody,
    ) -> Call<CatalogCustomFieldDefDto> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/catalog/custom-fields/{id}",
            &[&id],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `catalog.fichas_tecnicas`. Acesso: `fz.catalog().fichas_tecnicas()`.
#[derive(Debug, Clone)]
pub struct FichasTecnicas(pub(crate) Ferrazio);

impl FichasTecnicas {
    /// `POST /v1/catalog/boms/{id}/archive` - aposenta a ficha.
    ///
    /// Terminal, e não há remoção: ordens de transformação passadas citam a ficha
    /// que usaram, e apagá-la deixaria essa citação órfã.
    ///
    /// - `id`: ID da ficha
    ///
    /// Rota: `POST /v1/catalog/boms/{id}/archive`
    #[inline]
    pub fn archive_bom(&self, id: &str) -> Call<CatalogBomDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/catalog/boms/{id}/archive",
            &[&id],
        )
    }

    /// `POST /v1/catalog/boms` - cadastra a ficha técnica.
    ///
    /// A ficha diz **proporção**: o que é consumido, o que resulta e como o custo
    /// do que entrou se distribui entre o que sai. Ela não custeia nada; quem
    /// transforma proporção em custo é o motor do estoque, na ordem de
    /// transformação.
    ///
    /// A ficha é **opcional** para transformar: ela poupa digitação, e o
    /// desmembramento (em que cada peça rende diferente) roda sem nenhuma.
    ///
    /// Rota: `POST /v1/catalog/boms`
    #[inline]
    pub fn create_bom(&self, body: &CreateBomBody) -> Call<CatalogBomDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/catalog/boms", &[]);
        call.set_json(body);
        call
    }

    /// `GET /v1/catalog/boms/{id}` - a ficha, com as linhas.
    ///
    /// A ficha é o cadastro da composição: o que entra, o que sai e a cota de cada
    /// resultante. Quem a executa é o `stock`, e ele a lê **uma vez**, ao montar
    /// a ordem de transformação.
    ///
    /// - `id`: ID da ficha
    ///
    /// Rota: `GET /v1/catalog/boms/{id}`
    #[inline]
    pub fn get_bom(&self, id: &str) -> Call<CatalogBomDto> {
        Call::json(&self.0, Method::GET, "/v1/catalog/boms/{id}", &[&id])
    }

    /// `GET /v1/catalog/boms` - lista as fichas do tenant.
    ///
    /// O filtro por `variant_id` é o que responde *"onde este insumo é usado?"*
    /// antes de alguém aposentar um SKU.
    ///
    /// Rota: `GET /v1/catalog/boms`
    #[inline]
    pub fn list_boms(&self) -> ops::FichasTecnicasListBoms {
        ops::FichasTecnicasListBoms(Call::json(&self.0, Method::GET, "/v1/catalog/boms", &[]))
    }

    /// `PUT /v1/catalog/boms/{id}` - substitui cabeçalho e linhas.
    ///
    /// ⚠️ `PUT` e não `PATCH` porque as linhas são **substituídas**, nunca
    /// mescladas: uma ficha é uma composição, e mesclar deixaria um insumo removido
    /// continuar valendo porque ninguém o citou na atualização.
    ///
    /// O `code` fica de fora: é a chave que integração de terceiro guarda.
    ///
    /// - `id`: ID da ficha
    ///
    /// Rota: `PUT /v1/catalog/boms/{id}`
    #[inline]
    pub fn update_bom(&self, id: &str, body: &UpdateBomBody) -> Call<CatalogBomDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/catalog/boms/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `catalog.kits`. Acesso: `fz.catalog().kits()`.
#[derive(Debug, Clone)]
pub struct Kits(pub(crate) Ferrazio);

impl Kits {
    /// `POST /v1/catalog/products/{id}/kit/generate`: grava a prévia confirmada.
    ///
    /// Cria as variantes que faltam e troca a composição das que já existem.
    /// Exige o `preview_digest` da prévia; repetir é idempotente.
    ///
    /// - `id`: ID do produto kit
    ///
    /// Rota: `POST /v1/catalog/products/{id}/kit/generate`
    #[inline]
    pub fn generate_kit_variants(
        &self,
        id: &str,
        body: &GenerateKitVariantsBody,
    ) -> Call<KitVariantsGeneratedDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/catalog/products/{id}/kit/generate",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `GET /v1/catalog/variants/{id}/kit`: a composição de uma variante de kit.
    ///
    /// Os componentes na ordem, com SKU e nome de cada um, o modo da nota e a
    /// `version` que vai no `PUT`.
    ///
    /// - `id`: ID da variante do kit
    ///
    /// Rota: `GET /v1/catalog/variants/{id}/kit`
    #[inline]
    pub fn get_kit(&self, id: &str) -> Call<KitDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/catalog/variants/{id}/kit",
            &[&id],
        )
    }

    /// `GET /v1/catalog/variants/{id}/used-in-kits`: os kits que usam a variante.
    ///
    /// Serve o aviso "esta variante está em N kits" antes de arquivar ou mexer
    /// no estoque dela.
    ///
    /// - `id`: ID da variante do componente
    ///
    /// Rota: `GET /v1/catalog/variants/{id}/used-in-kits`
    #[inline]
    pub fn list_kits_using(&self, id: &str) -> ops::KitsListKitsUsing {
        ops::KitsListKitsUsing(Call::json(
            &self.0,
            Method::GET,
            "/v1/catalog/variants/{id}/used-in-kits",
            &[&id],
        ))
    }

    /// `POST /v1/catalog/products/{id}/kit/preview`: monta as variantes do kit.
    ///
    /// A partir das variações escolhidas dos componentes, SEM gravar nada. A pessoa confere e confirma com o `generate`.
    ///
    /// - `id`: ID do produto kit
    ///
    /// Rota: `POST /v1/catalog/products/{id}/kit/preview`
    #[inline]
    pub fn preview_kit_variants(
        &self,
        id: &str,
        body: &KitVariantsBody,
    ) -> Call<KitVariantsPreviewDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/catalog/products/{id}/kit/preview",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PUT /v1/catalog/variants/{id}/kit`: troca a composição e o modo da nota.
    ///
    /// Sobre a versão lida (`expected_version`). Gravar a mesma composição de
    /// novo não muda a versão.
    ///
    /// - `id`: ID da variante do kit
    ///
    /// Rota: `PUT /v1/catalog/variants/{id}/kit`
    #[inline]
    pub fn set_kit_components(&self, id: &str, body: &SetKitBody) -> Call<KitDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/catalog/variants/{id}/kit",
            &[&id],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `catalog.labels`. Acesso: `fz.catalog().labels()`.
#[derive(Debug, Clone)]
pub struct Labels(pub(crate) Ferrazio);

impl Labels {
    /// `POST /v1/catalog/label-templates`: grava um modelo novo.
    ///
    /// O catálogo confere o desenho inteiro: medidas, campos citados e se cada
    /// elemento cabe na etiqueta.
    ///
    /// Rota: `POST /v1/catalog/label-templates`
    #[inline]
    pub fn create_label_template(&self, body: &LabelLayoutDto) -> Call<LabelTemplateDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/catalog/label-templates", &[]);
        call.set_json(body);
        call
    }

    /// `DELETE /v1/catalog/label-templates/{id}`: apaga o modelo.
    ///
    /// Apagar o que não existe também é `204`.
    ///
    /// - `id`: ID do modelo
    ///
    /// Rota: `DELETE /v1/catalog/label-templates/{id}`
    #[inline]
    pub fn delete_label_template(&self, id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/catalog/label-templates/{id}",
            &[&id],
        )
    }

    /// `GET /v1/catalog/label-templates/{id}`: um modelo.
    ///
    /// Modelo de outro tenant é `404`.
    ///
    /// - `id`: ID do modelo
    ///
    /// Rota: `GET /v1/catalog/label-templates/{id}`
    #[inline]
    pub fn get_label_template(&self, id: &str) -> Call<LabelTemplateDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/catalog/label-templates/{id}",
            &[&id],
        )
    }

    /// `GET /v1/catalog/label-templates`: os modelos de etiqueta do tenant.
    ///
    /// Do mais novo para o mais antigo, com o desenho inteiro de cada um.
    ///
    /// Rota: `GET /v1/catalog/label-templates`
    #[inline]
    pub fn list_label_templates(&self) -> ops::LabelsListLabelTemplates {
        ops::LabelsListLabelTemplates(Call::json(
            &self.0,
            Method::GET,
            "/v1/catalog/label-templates",
            &[],
        ))
    }

    /// `PUT /v1/catalog/label-templates/{id}`: troca o desenho inteiro.
    ///
    /// Só grava se a versão aberta ainda é a gravada; senão `412`, e a tela
    /// recarrega antes de gravar de novo.
    ///
    /// - `id`: ID do modelo
    ///
    /// Rota: `PUT /v1/catalog/label-templates/{id}`
    #[inline]
    pub fn update_label_template(
        &self,
        id: &str,
        body: &UpdateLabelTemplateBody,
    ) -> Call<LabelTemplateDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/catalog/label-templates/{id}",
            &[&id],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `catalog.option_groups`. Acesso: `fz.catalog().option_groups()`.
#[derive(Debug, Clone)]
pub struct OptionGroups(pub(crate) Ferrazio);

impl OptionGroups {
    /// `POST /v1/catalog/option-groups`: grava um grupo novo.
    ///
    /// Na criação toda opção é nova: opção com `id` é recusada.
    ///
    /// Rota: `POST /v1/catalog/option-groups`
    #[inline]
    pub fn create_option_group(&self, body: &OptionGroupBody) -> Call<OptionGroupDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/catalog/option-groups", &[]);
        call.set_json(body);
        call
    }

    /// `DELETE /v1/catalog/option-groups/{id}`: arquiva o grupo e as opções.
    ///
    /// Grupo em uso fica: solte dos produtos e das opções primeiro.
    ///
    /// - `id`: ID do grupo
    ///
    /// Rota: `DELETE /v1/catalog/option-groups/{id}`
    #[inline]
    pub fn delete_option_group(&self, id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/catalog/option-groups/{id}",
            &[&id],
        )
    }

    /// `GET /v1/catalog/option-groups/{id}`: um grupo.
    ///
    /// Com as opções na ordem do cliente e a versão para a próxima troca.
    ///
    /// - `id`: ID do grupo
    ///
    /// Rota: `GET /v1/catalog/option-groups/{id}`
    #[inline]
    pub fn get_option_group(&self, id: &str) -> Call<OptionGroupDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/catalog/option-groups/{id}",
            &[&id],
        )
    }

    /// `GET /v1/catalog/products/{id}/option-groups`: os grupos do produto.
    ///
    /// Na ordem em que o cliente vê, com o mínimo e o máximo próprios do produto
    /// quando ele foge da regra do grupo.
    ///
    /// - `id`: ID do produto
    ///
    /// Rota: `GET /v1/catalog/products/{id}/option-groups`
    #[inline]
    pub fn get_product_option_groups(&self, id: &str) -> Call<ProductOptionGroupsDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/catalog/products/{id}/option-groups",
            &[&id],
        )
    }

    /// `GET /v1/catalog/option-groups`: os grupos de opção do tenant.
    ///
    /// Do mais novo para o mais antigo, com as opções de cada um.
    ///
    /// Rota: `GET /v1/catalog/option-groups`
    #[inline]
    pub fn list_option_groups(&self) -> ops::OptionGroupsListOptionGroups {
        ops::OptionGroupsListOptionGroups(Call::json(
            &self.0,
            Method::GET,
            "/v1/catalog/option-groups",
            &[],
        ))
    }

    /// `PUT /v1/catalog/options/{id}/availability`: liga ou desliga uma opção.
    ///
    /// É o "acabou o catupiry" da cozinha: some do cardápio sem apagar o cadastro.
    /// Sobe a versão do grupo, para a tela aberta antes não religar a opção.
    ///
    /// - `id`: ID da opção
    ///
    /// Rota: `PUT /v1/catalog/options/{id}/availability`
    #[inline]
    pub fn set_option_availability(
        &self,
        id: &str,
        body: &OptionAvailabilityBody,
    ) -> Call<OptionGroupDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/catalog/options/{id}/availability",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PUT /v1/catalog/products/{id}/option-groups`: troca os grupos do produto.
    ///
    /// A lista inteira, na ordem do cliente. Vazia solta todos.
    ///
    /// - `id`: ID do produto
    ///
    /// Rota: `PUT /v1/catalog/products/{id}/option-groups`
    #[inline]
    pub fn set_product_option_groups(
        &self,
        id: &str,
        body: &ProductOptionGroupsBody,
    ) -> Call<ProductOptionGroupsDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/catalog/products/{id}/option-groups",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PUT /v1/catalog/option-groups/{id}`: troca o grupo inteiro.
    ///
    /// Opção com `id` mantém o id (o cardápio do canal e as vendas apontam para
    /// ele); opção do grupo que não veio é arquivada. Só grava sobre a versão
    /// aberta; senão `412`.
    ///
    /// - `id`: ID do grupo
    ///
    /// Rota: `PUT /v1/catalog/option-groups/{id}`
    #[inline]
    pub fn update_option_group(
        &self,
        id: &str,
        body: &UpdateOptionGroupBody,
    ) -> Call<OptionGroupDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/catalog/option-groups/{id}",
            &[&id],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `catalog.products`. Acesso: `fz.catalog().products()`.
#[derive(Debug, Clone)]
pub struct Products(pub(crate) Ferrazio);

impl Products {
    /// Põe no produto uma foto ou o vídeo que a pessoa subiu no Files.
    ///
    /// O formato decide o tipo. O catálogo guarda uma cópia gerenciada do produto
    /// no Files; o arquivo subido segue onde estava.
    ///
    /// - `id`: ID do produto
    ///
    /// Rota: `POST /v1/catalog/products/{id}/media`
    #[inline]
    pub fn add_product_media(&self, id: &str, body: &AddProductMediaBody) -> Call<ProductMediaDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/catalog/products/{id}/media",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `DELETE /v1/catalog/products/{id}` - arquiva o modelo **e as suas variantes**.
    ///
    /// Arquiva o modelo **e todas as variantes dele**, porque uma variante sem modelo
    /// não é vendável nem estocável.
    ///
    /// É arquivamento, não remoção física: o histórico de estoque e de faturamento
    /// continua apontando para SKUs que precisam continuar legíveis.
    ///
    /// - `id`: ID do produto (Snowflake)
    ///
    /// Rota: `DELETE /v1/catalog/products/{id}`
    #[inline]
    pub fn archive_product(&self, id: &str) -> Call<CatalogProductArchivedDto> {
        Call::json(&self.0, Method::DELETE, "/v1/catalog/products/{id}", &[&id])
    }

    /// `POST /v1/catalog/products` - cria o modelo **e a sua primeira variante**.
    ///
    /// O catálogo tem dois níveis: o **produto** é o modelo ("kipá de veludo") e a
    /// **variante** é o SKU estocável ("kipá azul 18cm"). Quem conta saldo e quem
    /// fatura usa `variant_id`, nunca `product_id`.
    ///
    /// Por isso esta rota cria os dois de uma vez: não existe caminho que produza um
    /// modelo sem SKU. Produto que não varia fica com uma única variante de assinatura
    /// vazia, o que dispensa exceção no motor de estoque. A resposta traz o envelope
    /// `{ product, variant }`.
    ///
    /// Rota: `POST /v1/catalog/products`
    #[inline]
    pub fn create_product(&self, body: &CreateProductBody) -> ops::ProductsCreateProduct {
        let mut call = Call::json(&self.0, Method::POST, "/v1/catalog/products", &[]);
        call.set_json(body);
        ops::ProductsCreateProduct(call)
    }

    /// Remove a regra de pagamento do produto.
    ///
    /// O produto volta a não restringir meio nem parcelas.
    ///
    /// - `id`: ID do produto
    ///
    /// Rota: `DELETE /v1/catalog/products/{id}/payment-rule`
    #[inline]
    pub fn delete_product_payment_rule(&self, id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/catalog/products/{id}/payment-rule",
            &[&id],
        )
    }

    /// Remove o limite de venda do produto.
    ///
    /// O produto volta a não limitar; as variantes com limite próprio seguem com
    /// ele.
    ///
    /// - `id`: ID do produto
    ///
    /// Rota: `DELETE /v1/catalog/products/{id}/sale-limit`
    #[inline]
    pub fn delete_product_sale_limit(&self, id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/catalog/products/{id}/sale-limit",
            &[&id],
        )
    }

    /// Remove a regra própria da variante.
    ///
    /// A variante volta a seguir a regra do produto.
    ///
    /// - `id`: ID do produto
    /// - `variant_id`: ID da variante
    ///
    /// Rota: `DELETE /v1/catalog/products/{id}/variants/{variant_id}/payment-rule`
    #[inline]
    pub fn delete_variant_payment_rule(&self, id: &str, variant_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/catalog/products/{id}/variants/{variant_id}/payment-rule",
            &[&id, &variant_id],
        )
    }

    /// Remove o limite de venda próprio da variante.
    ///
    /// A variante volta a seguir o limite do produto.
    ///
    /// - `id`: ID do produto
    /// - `variant_id`: ID da variante
    ///
    /// Rota: `DELETE /v1/catalog/products/{id}/variants/{variant_id}/sale-limit`
    #[inline]
    pub fn delete_variant_sale_limit(&self, id: &str, variant_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/catalog/products/{id}/variants/{variant_id}/sale-limit",
            &[&id, &variant_id],
        )
    }

    /// `POST /v1/catalog/products/{id}/generate-variants` - produto cartesiano.
    ///
    /// Gera o produto cartesiano dos eixos declarados, criando de uma vez as variantes
    /// que faltam. `exclude` tira combinações que não existem no mundo real, e
    /// `sku_pattern` define como o SKU de cada uma é montado.
    ///
    /// Com `dry_run` a rota devolve só o `preview`, sem gravar nada, que é como se
    /// confere um grid grande antes de criar. A resposta sempre informa
    /// `already_existing`: sem esse número, "pedi 6 e vieram 2" pareceria erro na tela
    /// quando na verdade 4 já existiam.
    ///
    /// - `id`: ID do produto
    ///
    /// Rota: `POST /v1/catalog/products/{id}/generate-variants`
    #[inline]
    pub fn generate_variants(
        &self,
        id: &str,
        body: &GenerateVariantsBody,
    ) -> Call<CatalogGeneratedVariantsDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/catalog/products/{id}/generate-variants",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `GET /v1/catalog/products/{id}`.
    ///
    /// Devolve um modelo do catálogo do tenant da sessão pelo id.
    ///
    /// Traz os dados do modelo, incluindo a herança fiscal declarada nele, que as
    /// variantes usam quando não sobrescrevem.
    ///
    /// - `id`: ID do produto (Snowflake)
    ///
    /// Rota: `GET /v1/catalog/products/{id}`
    #[inline]
    pub fn get_product(&self, id: &str) -> Call<CatalogProductDto> {
        Call::json(&self.0, Method::GET, "/v1/catalog/products/{id}", &[&id])
    }

    /// Lê os meios e as parcelas aceitos pelo produto.
    ///
    /// Sem regra gravada o produto não restringe meio nem parcelas.
    ///
    /// - `id`: ID do produto
    ///
    /// Rota: `GET /v1/catalog/products/{id}/payment-rule`
    #[inline]
    pub fn get_product_payment_rule(&self, id: &str) -> Call<ProductPaymentRuleDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/catalog/products/{id}/payment-rule",
            &[&id],
        )
    }

    /// Lê o limite de venda do produto.
    ///
    /// Valor mínimo, desconto máximo e quantidade máxima que a venda de balcão
    /// aceita sem supervisor.
    ///
    /// - `id`: ID do produto
    ///
    /// Rota: `GET /v1/catalog/products/{id}/sale-limit`
    #[inline]
    pub fn get_product_sale_limit(&self, id: &str) -> Call<ProductSaleLimitDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/catalog/products/{id}/sale-limit",
            &[&id],
        )
    }

    /// Lê os meios e as parcelas próprios da variante.
    ///
    /// Sem regra própria a variante segue a regra do produto.
    ///
    /// - `id`: ID do produto
    /// - `variant_id`: ID da variante
    ///
    /// Rota: `GET /v1/catalog/products/{id}/variants/{variant_id}/payment-rule`
    #[inline]
    pub fn get_variant_payment_rule(
        &self,
        id: &str,
        variant_id: &str,
    ) -> Call<ProductPaymentRuleDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/catalog/products/{id}/variants/{variant_id}/payment-rule",
            &[&id, &variant_id],
        )
    }

    /// Lê o limite de venda próprio da variante.
    ///
    /// Sem limite próprio a variante segue o do produto.
    ///
    /// - `id`: ID do produto
    /// - `variant_id`: ID da variante
    ///
    /// Rota: `GET /v1/catalog/products/{id}/variants/{variant_id}/sale-limit`
    #[inline]
    pub fn get_variant_sale_limit(&self, id: &str, variant_id: &str) -> Call<ProductSaleLimitDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/catalog/products/{id}/variants/{variant_id}/sale-limit",
            &[&id, &variant_id],
        )
    }

    /// `POST /v1/catalog/products/import` - importa produtos de uma planilha.
    ///
    /// Colunas: `nome` (obrigatória), `sku` (vazio = código Ferrazio `FZ-...`),
    /// `unidade` (sigla, vazia = `UN`),
    /// `codigo_de_barras`, `codigo`, `marca`, `descricao`, `ncm`, `cest`,
    /// `origem`, `servico` e `controla_lote` (sim/não). Cada linha passa pelo
    /// mesmo `CreateProduct` da tela. Com `dry_run`, só confere. Modelo e regras em.
    ///
    /// Rota: `POST /v1/catalog/products/import`
    #[inline]
    pub fn import_products(&self, body: &SheetImportBody) -> Call<SheetImportReportDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/catalog/products/import", &[]);
        call.set_json(body);
        call
    }

    /// Lista as fotos e o vídeo do produto, com o que ainda cabe.
    ///
    /// Os limites (imagens e vídeo por produto) vêm na mesma resposta, para a
    /// tela saber quantas mídias ainda pode receber.
    ///
    /// - `id`: ID do produto
    ///
    /// Rota: `GET /v1/catalog/products/{id}/media`
    #[inline]
    pub fn list_product_media(&self, id: &str) -> Call<ProductMediaListDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/catalog/products/{id}/media",
            &[&id],
        )
    }

    /// `GET /v1/catalog/products` - lista com keyset.
    ///
    /// Lista os modelos do tenant com paginação keyset por cursor opaco: `page_token`
    /// vem da resposta anterior e não é um id nem um número de página.
    ///
    /// Lista modelo, não SKU. Para o que tem saldo e preço, use `/v1/catalog/variants`.
    ///
    /// Rota: `GET /v1/catalog/products`
    #[inline]
    pub fn list_products(&self) -> ops::ProductsListProducts {
        ops::ProductsListProducts(Call::json(
            &self.0,
            Method::GET,
            "/v1/catalog/products",
            &[],
        ))
    }

    /// `POST /v1/catalog/products/{id}/migrate-to-variants` - modelo simples vira modelo com variação.
    ///
    /// O produto passa a variar pelos eixos informados e a variante que já existe
    /// recebe a combinação, **sem trocar de id**. É isso que mantém saldo, camadas de
    /// custo, movimentos, reservas e lotes do estoque apontando para um SKU que
    /// continua existindo: o `stock` guarda `variant_id` sem FK, porque é outro
    /// banco, e recriar a variante deixaria tudo isso órfão.
    ///
    /// Depois desta chamada, `generate-variants` acrescenta as outras combinações
    /// normalmente e pula esta, que já está gravada.
    ///
    /// - `id`: ID do produto
    ///
    /// Rota: `POST /v1/catalog/products/{id}/migrate-to-variants`
    #[inline]
    pub fn migrate_product_to_variants(
        &self,
        id: &str,
        body: &MigrateToVariantsBody,
    ) -> Call<CatalogVariantDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/catalog/products/{id}/migrate-to-variants",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Tira a foto ou o vídeo do produto.
    ///
    /// A cópia vai para a lixeira do Files. Mídia que não existe também responde
    /// 204: tirar duas vezes dá o mesmo resultado.
    ///
    /// - `id`: ID do produto
    /// - `media_id`: ID da mídia
    ///
    /// Rota: `DELETE /v1/catalog/products/{id}/media/{media_id}`
    #[inline]
    pub fn remove_product_media(&self, id: &str, media_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/catalog/products/{id}/media/{media_id}",
            &[&id, &media_id],
        )
    }

    /// Troca a ordem das fotos (ou do vídeo) do produto.
    ///
    /// Recebe a lista inteira do tipo, nunca um pedaço. A primeira foto passa a
    /// ser a capa, no painel e na loja virtual.
    ///
    /// - `id`: ID do produto
    ///
    /// Rota: `PUT /v1/catalog/products/{id}/media/order`
    #[inline]
    pub fn reorder_product_media(
        &self,
        id: &str,
        body: &ReorderProductMediaBody,
    ) -> Call<ProductMediaListDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/catalog/products/{id}/media/order",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PUT /v1/catalog/products/{id}/attributes` - declara os eixos do modelo.
    ///
    /// Declara **quais eixos** este modelo varia. É o passo anterior à geração das
    /// variantes: sem eixos declarados não há grid para combinar.
    ///
    /// Substitui a lista inteira, não faz merge.
    ///
    /// - `id`: ID do produto
    ///
    /// Rota: `PUT /v1/catalog/products/{id}/attributes`
    #[inline]
    pub fn set_product_attributes(
        &self,
        id: &str,
        body: &SetProductAttributesBody,
    ) -> Call<CatalogProductDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/catalog/products/{id}/attributes",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Grava os meios e as parcelas aceitos pelo produto.
    ///
    /// A venda com vários itens herda o menor teto e a interseção dos meios.
    ///
    /// - `id`: ID do produto
    ///
    /// Rota: `PUT /v1/catalog/products/{id}/payment-rule`
    #[inline]
    pub fn set_product_payment_rule(
        &self,
        id: &str,
        body: &ProductPaymentRuleBody,
    ) -> Call<ProductPaymentRuleDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/catalog/products/{id}/payment-rule",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Grava o limite de venda do produto.
    ///
    /// A venda de balcão que passa de qualquer um dos limites pede o PIN do
    /// supervisor (412 `SUPERVISOR_REQUIRED`), como o teto de desconto do
    /// terminal.
    ///
    /// - `id`: ID do produto
    ///
    /// Rota: `PUT /v1/catalog/products/{id}/sale-limit`
    #[inline]
    pub fn set_product_sale_limit(
        &self,
        id: &str,
        body: &ProductSaleLimitBody,
    ) -> Call<ProductSaleLimitDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/catalog/products/{id}/sale-limit",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Grava os meios e as parcelas próprios da variante.
    ///
    /// A regra da variante substitui a do produto para ela; a venda segue
    /// herdando o menor teto e a interseção dos meios dos itens.
    ///
    /// - `id`: ID do produto
    /// - `variant_id`: ID da variante
    ///
    /// Rota: `PUT /v1/catalog/products/{id}/variants/{variant_id}/payment-rule`
    #[inline]
    pub fn set_variant_payment_rule(
        &self,
        id: &str,
        variant_id: &str,
        body: &ProductPaymentRuleBody,
    ) -> Call<ProductPaymentRuleDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/catalog/products/{id}/variants/{variant_id}/payment-rule",
            &[&id, &variant_id],
        );
        call.set_json(body);
        call
    }

    /// Grava o limite de venda próprio da variante.
    ///
    /// O limite da variante substitui o do produto inteiro para ela.
    ///
    /// - `id`: ID do produto
    /// - `variant_id`: ID da variante
    ///
    /// Rota: `PUT /v1/catalog/products/{id}/variants/{variant_id}/sale-limit`
    #[inline]
    pub fn set_variant_sale_limit(
        &self,
        id: &str,
        variant_id: &str,
        body: &ProductSaleLimitBody,
    ) -> Call<ProductSaleLimitDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/catalog/products/{id}/variants/{variant_id}/sale-limit",
            &[&id, &variant_id],
        );
        call.set_json(body);
        call
    }

    /// `PATCH /v1/catalog/products/{id}`.
    ///
    /// Atualização parcial: só os campos presentes no corpo mudam.
    ///
    /// Mexer no modelo afeta as variantes que herdam dele (fiscal, categoria, marca),
    /// e não afeta as que declaram valor próprio.
    ///
    /// - `id`: ID do produto (Snowflake)
    ///
    /// Rota: `PATCH /v1/catalog/products/{id}`
    #[inline]
    pub fn update_product(&self, id: &str, body: &UpdateProductBody) -> Call<CatalogProductDto> {
        let mut call = Call::json(&self.0, Method::PATCH, "/v1/catalog/products/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `catalog.resolve`. Acesso: `fz.catalog().resolve()`.
#[derive(Debug, Clone)]
pub struct Resolve(pub(crate) Ferrazio);

impl Resolve {
    /// `GET /v1/catalog/resolve?code=…` - resolve um código lido para uma variante.
    ///
    /// **Não resolver não é erro**: devolve `match: "none"` com `variant: null`, e a
    /// UI pergunta ao usuário. Responder 404 faria o cliente tratar um fluxo normal
    /// de conferência como falha.
    ///
    /// Rota: `GET /v1/catalog/resolve`
    #[inline]
    pub fn resolve_item(&self, code: &str) -> ops::ResolveResolveItem {
        let mut call = Call::json(&self.0, Method::GET, "/v1/catalog/resolve", &[]);
        call.set_query("code", &code);
        ops::ResolveResolveItem(call)
    }
}

/// Rotas de `catalog.supplier_codes`. Acesso: `fz.catalog().supplier_codes()`.
#[derive(Debug, Clone)]
pub struct SupplierCodes(pub(crate) Ferrazio);

impl SupplierCodes {
    /// `GET /v1/catalog/supplier-codes` - exige filtro por fornecedor ou variante.
    ///
    /// Lista o de-para gravado. **Exige** filtro por fornecedor ou por variante: sem
    /// um dos dois a rota recusa, porque devolver o mapa inteiro do tenant não serve a
    /// nenhuma tela e é caro por construção.
    ///
    /// Rota: `GET /v1/catalog/supplier-codes`
    #[inline]
    pub fn list_supplier_codes(&self) -> ops::SupplierCodesListSupplierCodes {
        ops::SupplierCodesListSupplierCodes(Call::json(
            &self.0,
            Method::GET,
            "/v1/catalog/supplier-codes",
            &[],
        ))
    }

    /// `POST /v1/catalog/supplier-codes` - grava o de-para aprendido na conferência.
    ///
    /// Grava o de-para entre o código que o fornecedor usa para um item e a variante
    /// correspondente no catálogo do tenant.
    ///
    /// É o aprendizado da conferência de entrada: uma vez gravado, a próxima nota do
    /// mesmo fornecedor reconhece o item sozinha, em vez de exigir que alguém aponte a
    /// variante de novo.
    ///
    /// Rota: `POST /v1/catalog/supplier-codes`
    #[inline]
    pub fn upsert_supplier_code(&self, body: &SupplierCodeBody) -> Call<CatalogSupplierCodeDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/catalog/supplier-codes", &[]);
        call.set_json(body);
        call
    }
}

/// Rotas de `catalog.uoms`. Acesso: `fz.catalog().uoms()`.
#[derive(Debug, Clone)]
pub struct Uoms(pub(crate) Ferrazio);

impl Uoms {
    /// `POST /v1/catalog/uoms` - cria unidade **do tenant** (as globais são semeadas).
    ///
    /// Cria unidade **do tenant**. As globais já vêm semeadas e não são criadas nem
    /// alteradas por aqui.
    ///
    /// Use quando a unidade é específica do negócio e não existe no conjunto padrão.
    ///
    /// Rota: `POST /v1/catalog/uoms`
    #[inline]
    pub fn create_uom(&self, body: &CreateUomBody) -> Call<CatalogUomDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/catalog/uoms", &[]);
        call.set_json(body);
        call
    }

    /// `DELETE /v1/catalog/uoms/{id}`.
    ///
    /// Remove uma unidade **do tenant** que nenhum produto, embalagem de variante
    /// ou de-para de fornecedor usa. Unidade global não é removida por aqui.
    ///
    /// - `id`: Identificador da unidade
    ///
    /// Rota: `DELETE /v1/catalog/uoms/{id}`
    #[inline]
    pub fn delete_uom(&self, id: &str) -> Call<()> {
        Call::empty(&self.0, Method::DELETE, "/v1/catalog/uoms/{id}", &[&id])
    }

    /// `GET /v1/catalog/uoms` - globais do sistema + as do tenant.
    ///
    /// Devolve as unidades globais semeadas pelo sistema mais as criadas pelo tenant,
    /// numa lista só. O cliente não precisa saber a origem para montar um seletor.
    ///
    /// Unidade é o vocabulário de medida do catálogo: é o que dá sentido ao fator das
    /// embalagens e à quantidade nos movimentos de estoque.
    ///
    /// Rota: `GET /v1/catalog/uoms`
    #[inline]
    pub fn list_uoms(&self) -> ops::UomsListUoms {
        ops::UomsListUoms(Call::json(&self.0, Method::GET, "/v1/catalog/uoms", &[]))
    }

    /// `PATCH /v1/catalog/uoms/{id}`.
    ///
    /// Renomeia uma unidade **do tenant**. A sigla e as casas decimais não mudam
    /// aqui: a sigla é como o operador acha a unidade, e as casas decimais governam
    /// o saldo que já está gravado.
    ///
    /// - `id`: Identificador da unidade
    ///
    /// Rota: `PATCH /v1/catalog/uoms/{id}`
    #[inline]
    pub fn rename_uom(&self, id: &str, body: &RenameUomBody) -> Call<CatalogUomDto> {
        let mut call = Call::json(&self.0, Method::PATCH, "/v1/catalog/uoms/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `catalog.variants`. Acesso: `fz.catalog().variants()`.
#[derive(Debug, Clone)]
pub struct Variants(pub(crate) Ferrazio);

impl Variants {
    /// `POST /v1/catalog/variants`.
    ///
    /// Cria um SKU novo dentro de um modelo existente. É este id que o `stock` usa
    /// como chave de saldo e o `fiscal` usa para faturar.
    ///
    /// Use quando a combinação nasce sozinha; para preencher um grid inteiro de uma
    /// vez existe `POST /v1/catalog/products/{id}/generate-variants`.
    ///
    /// Rota: `POST /v1/catalog/variants`
    #[inline]
    pub fn create_variant(&self, body: &CreateVariantBody) -> Call<CatalogVariantDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/catalog/variants", &[]);
        call.set_json(body);
        call
    }

    /// `GET /v1/catalog/variants/{id}` - resolve a herança fiscal e traz embalagens.
    ///
    /// Além dos campos da variante, resolve a **herança fiscal**: o que a variante não
    /// declara vem do modelo, e a resposta já entrega o valor efetivo, para que o
    /// cliente não precise reimplementar a regra de precedência.
    ///
    /// Traz também as embalagens cadastradas, com o fator de conversão de cada uma.
    ///
    /// - `id`: ID da variante (Snowflake)
    ///
    /// Rota: `GET /v1/catalog/variants/{id}`
    #[inline]
    pub fn get_variant(&self, id: &str) -> Call<CatalogVariantDto> {
        Call::json(&self.0, Method::GET, "/v1/catalog/variants/{id}", &[&id])
    }

    /// `GET /v1/catalog/variants`.
    ///
    /// Lista SKUs com paginação keyset por cursor opaco. É a listagem que interessa a
    /// quem precisa de saldo, GTIN ou preço, já que essas coisas existem por variante,
    /// não por modelo.
    ///
    /// Rota: `GET /v1/catalog/variants`
    #[inline]
    pub fn list_variants(&self) -> ops::VariantsListVariants {
        ops::VariantsListVariants(Call::json(
            &self.0,
            Method::GET,
            "/v1/catalog/variants",
            &[],
        ))
    }

    /// `DELETE /v1/catalog/variants/{id}/packagings/{uom_id}`.
    ///
    /// Remove a conversão daquela unidade na variante. A unidade em si continua
    /// existindo no catálogo de unidades do tenant, e as outras embalagens da variante
    /// não são afetadas.
    ///
    /// Responde `{ removed: bool }`, então pedir a remoção de algo que já não existe
    /// não é erro.
    ///
    /// - `id`: ID da variante
    /// - `uom_id`: ID da unidade de embalagem
    ///
    /// Rota: `DELETE /v1/catalog/variants/{id}/packagings/{uom_id}`
    #[inline]
    pub fn remove_packaging(&self, id: &str, uom_id: &str) -> Call<CatalogPackagingRemovedDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/catalog/variants/{id}/packagings/{uom_id}",
            &[&id, &uom_id],
        )
    }

    /// `PATCH /v1/catalog/variants/{id}`.
    ///
    /// Atualização parcial do SKU: só os campos presentes mudam.
    ///
    /// Campo removido do corpo não volta a herdar do modelo; para voltar à herança é
    /// preciso limpar o valor explicitamente.
    ///
    /// - `id`: ID da variante (Snowflake)
    ///
    /// Rota: `PATCH /v1/catalog/variants/{id}`
    #[inline]
    pub fn update_variant(&self, id: &str, body: &UpdateVariantBody) -> Call<CatalogVariantDto> {
        let mut call = Call::json(&self.0, Method::PATCH, "/v1/catalog/variants/{id}", &[&id]);
        call.set_json(body);
        call
    }

    /// `PUT /v1/catalog/variants/{id}/packagings/{uom_id}` - cria/atualiza embalagem.
    ///
    /// Embalagem é a unidade de compra ou de venda diferente da unidade base, com o
    /// fator de conversão para ela: caixa com 12, fardo com 6.
    ///
    /// É upsert pela chave `(variante, unidade)`: chamar duas vezes com a mesma
    /// unidade atualiza, não duplica. Os marcadores de padrão de compra e de venda
    /// dizem qual embalagem a tela sugere em cada contexto.
    ///
    /// - `id`: ID da variante
    /// - `uom_id`: ID da unidade de embalagem
    ///
    /// Rota: `PUT /v1/catalog/variants/{id}/packagings/{uom_id}`
    #[inline]
    pub fn upsert_packaging(
        &self,
        id: &str,
        uom_id: &str,
        body: &PackagingBody,
    ) -> Call<CatalogVariantUomDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/catalog/variants/{id}/packagings/{uom_id}",
            &[&id, &uom_id],
        );
        call.set_json(body);
        call
    }
}
