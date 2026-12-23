//! Chamadas com parâmetros opcionais do módulo `catalog`.
// Gerado por scripts/generate.ts. Não edite.

use super::{
    CatalogAttributePageDto, CatalogBomPageDto, CatalogBrandPageDto, CatalogCategoryPageDto,
    CatalogCustomFieldDefPageDto, CatalogProductCreatedDto, CatalogProductPageDto,
    CatalogResolveDto, CatalogSupplierCodePageDto, CatalogUomPageDto, CatalogVariantPageDto,
    CollectionDto, CollectionPageDto, CollectionProductPageDto, KitUsagePageDto,
    LabelTemplatePageDto, OptionGroupPageDto,
};
use crate::call::{operation, paginated};

operation! {
    /// Chamada de `catalog().attributes().list_attributes`.
    AttributesListAttributes -> CatalogAttributePageDto
}
impl AttributesListAttributes {
    /// Tamanho da página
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
paginated!(AttributesListAttributes, CatalogAttributePageDto, items);

operation! {
    /// Chamada de `catalog().brands().list_brands`.
    BrandsListBrands -> CatalogBrandPageDto
}
impl BrandsListBrands {
    /// Trecho do nome, sem caixa
    #[inline]
    pub fn q(mut self, q: &str) -> Self {
        self.0.set_query("q", &q);
        self
    }

    /// Tamanho da página
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor da próxima página
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(BrandsListBrands, CatalogBrandPageDto, items);

operation! {
    /// Chamada de `catalog().categories().list_categories`.
    CategoriesListCategories -> CatalogCategoryPageDto
}
impl CategoriesListCategories {
    /// Filtra pelas subcategorias de um pai
    #[inline]
    pub fn parent_id(mut self, parent_id: &str) -> Self {
        self.0.set_query("parent_id", &parent_id);
        self
    }

    /// `true` traz só as que aparecem na loja virtual (a leitura da loja)
    #[inline]
    pub fn show_in_store(mut self, show_in_store: bool) -> Self {
        self.0.set_query("show_in_store", &show_in_store);
        self
    }

    /// Tamanho da página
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
paginated!(CategoriesListCategories, CatalogCategoryPageDto, items);

operation! {
    /// Chamada de `catalog().collections().create_collection`.
    CollectionsCreateCollection -> CollectionDto
}
impl CollectionsCreateCollection {
    /// Opcional, 1 a 128 caracteres ASCII visíveis. Repetir com a mesma chave devolve a coleção já criada por ela
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `catalog().collections().list_collection_products`.
    CollectionsListCollectionProducts -> CollectionProductPageDto
}
impl CollectionsListCollectionProducts {
    /// Tamanho da página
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
paginated!(
    CollectionsListCollectionProducts,
    CollectionProductPageDto,
    items
);

operation! {
    /// Chamada de `catalog().collections().list_collections`.
    CollectionsListCollections -> CollectionPageDto
}
impl CollectionsListCollections {
    /// Tamanho da página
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
paginated!(CollectionsListCollections, CollectionPageDto, items);

operation! {
    /// Chamada de `catalog().collections().list_managed_collections`.
    CollectionsListManagedCollections -> CollectionPageDto
}
impl CollectionsListManagedCollections {
    /// Tamanho da página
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
paginated!(CollectionsListManagedCollections, CollectionPageDto, items);

operation! {
    /// Chamada de `catalog().custom_fields().list_custom_fields`.
    CustomFieldsListCustomFields -> CatalogCustomFieldDefPageDto
}
impl CustomFieldsListCustomFields {
    /// product | variant; ausente = os dois
    #[inline]
    pub fn scope(mut self, scope: &str) -> Self {
        self.0.set_query("scope", &scope);
        self
    }

    /// Tamanho da página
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
paginated!(
    CustomFieldsListCustomFields,
    CatalogCustomFieldDefPageDto,
    items
);

operation! {
    /// Chamada de `catalog().fichas_tecnicas().list_boms`.
    FichasTecnicasListBoms -> CatalogBomPageDto
}
impl FichasTecnicasListBoms {
    /// active | archived; ausente = os dois
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Casa código e nome
    #[inline]
    pub fn q(mut self, q: &str) -> Self {
        self.0.set_query("q", &q);
        self
    }

    /// Só as fichas que citam esta variante, de qualquer lado
    #[inline]
    pub fn variant_id(mut self, variant_id: &str) -> Self {
        self.0.set_query("variant_id", &variant_id);
        self
    }

    /// Tamanho da página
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
paginated!(FichasTecnicasListBoms, CatalogBomPageDto, items);

operation! {
    /// Chamada de `catalog().kits().list_kits_using`.
    KitsListKitsUsing -> KitUsagePageDto
}
impl KitsListKitsUsing {
    /// Tamanho da página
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
paginated!(KitsListKitsUsing, KitUsagePageDto, items);

operation! {
    /// Chamada de `catalog().labels().list_label_templates`.
    LabelsListLabelTemplates -> LabelTemplatePageDto
}
impl LabelsListLabelTemplates {
    /// Tamanho da página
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
paginated!(LabelsListLabelTemplates, LabelTemplatePageDto, items);

operation! {
    /// Chamada de `catalog().option_groups().list_option_groups`.
    OptionGroupsListOptionGroups -> OptionGroupPageDto
}
impl OptionGroupsListOptionGroups {
    /// Tamanho da página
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
paginated!(OptionGroupsListOptionGroups, OptionGroupPageDto, items);

operation! {
    /// Chamada de `catalog().products().create_product`.
    ProductsCreateProduct -> CatalogProductCreatedDto
}
impl ProductsCreateProduct {
    /// Opcional, 1 a 128 caracteres ASCII visiveis. Repetir com a mesma chave devolve o produto ja criado por ela, sem criar outro
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `catalog().products().list_products`.
    ProductsListProducts -> CatalogProductPageDto
}
impl ProductsListProducts {
    /// Busca por nome/código
    #[inline]
    pub fn q(mut self, q: &str) -> Self {
        self.0.set_query("q", &q);
        self
    }

    /// Filtra por categoria
    #[inline]
    pub fn category_id(mut self, category_id: &str) -> Self {
        self.0.set_query("category_id", &category_id);
        self
    }

    /// Só os produtos desta coleção, combinável com q e category_id. Coleção apagada ou de outro tenant devolve lista vazia
    #[inline]
    pub fn collection_id(mut self, collection_id: &str) -> Self {
        self.0.set_query("collection_id", &collection_id);
        self
    }

    /// Inclui produtos arquivados (default false)
    #[inline]
    pub fn include_inactive(mut self, include_inactive: bool) -> Self {
        self.0.set_query("include_inactive", &include_inactive);
        self
    }

    /// Só os produtos arquivados (default false); dispensa include_inactive
    #[inline]
    pub fn only_inactive(mut self, only_inactive: bool) -> Self {
        self.0.set_query("only_inactive", &only_inactive);
        self
    }

    /// true = só com foto; false = só sem foto
    #[inline]
    pub fn has_image(mut self, has_image: bool) -> Self {
        self.0.set_query("has_image", &has_image);
        self
    }

    /// true = só com vídeo; false = só sem vídeo
    #[inline]
    pub fn has_video(mut self, has_video: bool) -> Self {
        self.0.set_query("has_video", &has_video);
        self
    }

    /// Pelo menos esta quantidade de variantes
    #[inline]
    pub fn min_variants(mut self, min_variants: i32) -> Self {
        self.0.set_query("min_variants", &min_variants);
        self
    }

    /// No máximo esta quantidade de variantes
    #[inline]
    pub fn max_variants(mut self, max_variants: i32) -> Self {
        self.0.set_query("max_variants", &max_variants);
        self
    }

    /// true = só os que controlam estoque; false = só serviços
    #[inline]
    pub fn is_stockable(mut self, is_stockable: bool) -> Self {
        self.0.set_query("is_stockable", &is_stockable);
        self
    }

    /// true = só com saldo disponível em alguma variante; false = controla estoque e está zerado. 412 quando há variantes demais com saldo para filtrar
    #[inline]
    pub fn has_stock(mut self, has_stock: bool) -> Self {
        self.0.set_query("has_stock", &has_stock);
        self
    }

    /// Tamanho da página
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
paginated!(ProductsListProducts, CatalogProductPageDto, items);

operation! {
    /// Chamada de `catalog().resolve().resolve_item`.
    ResolveResolveItem -> CatalogResolveDto
}
impl ResolveResolveItem {
    /// Presente quando a origem é uma nota - habilita o de-para
    #[inline]
    pub fn supplier_person_id(mut self, supplier_person_id: &str) -> Self {
        self.0.set_query("supplier_person_id", &supplier_person_id);
        self
    }
}

operation! {
    /// Chamada de `catalog().supplier_codes().list_supplier_codes`.
    SupplierCodesListSupplierCodes -> CatalogSupplierCodePageDto
}
impl SupplierCodesListSupplierCodes {
    /// Filtra pelo fornecedor
    #[inline]
    pub fn supplier_person_id(mut self, supplier_person_id: &str) -> Self {
        self.0.set_query("supplier_person_id", &supplier_person_id);
        self
    }

    /// Filtra pela variante
    #[inline]
    pub fn variant_id(mut self, variant_id: &str) -> Self {
        self.0.set_query("variant_id", &variant_id);
        self
    }

    /// Tamanho da página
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
paginated!(
    SupplierCodesListSupplierCodes,
    CatalogSupplierCodePageDto,
    items
);

operation! {
    /// Chamada de `catalog().uoms().list_uoms`.
    UomsListUoms -> CatalogUomPageDto
}
impl UomsListUoms {
    /// Só as unidades do tenant (exclui as globais)
    #[inline]
    pub fn tenant_only(mut self, tenant_only: bool) -> Self {
        self.0.set_query("tenant_only", &tenant_only);
        self
    }

    /// Tamanho da página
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
paginated!(UomsListUoms, CatalogUomPageDto, items);

operation! {
    /// Chamada de `catalog().variants().list_variants`.
    VariantsListVariants -> CatalogVariantPageDto
}
impl VariantsListVariants {
    /// Filtra pelas variantes de um produto
    #[inline]
    pub fn product_id(mut self, product_id: &str) -> Self {
        self.0.set_query("product_id", &product_id);
        self
    }

    /// Busca por SKU/nome/GTIN
    #[inline]
    pub fn q(mut self, q: &str) -> Self {
        self.0.set_query("q", &q);
        self
    }

    /// Inclui variantes inativas (default false)
    #[inline]
    pub fn include_inactive(mut self, include_inactive: bool) -> Self {
        self.0.set_query("include_inactive", &include_inactive);
        self
    }

    /// Só variantes dos produtos desta coleção. Coleção apagada ou de outro tenant devolve lista vazia
    #[inline]
    pub fn collection_id(mut self, collection_id: &str) -> Self {
        self.0.set_query("collection_id", &collection_id);
        self
    }

    /// Leitura em lote: ids de variante separados por vírgula, até 100 (acima disso, 400). Id inexistente, apagado ou de outro tenant não volta. Para nomes de itens antigos, combine com include_inactive=true
    #[inline]
    pub fn ids(mut self, ids: &str) -> Self {
        self.0.set_query("ids", &ids);
        self
    }

    /// Tamanho da página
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
paginated!(VariantsListVariants, CatalogVariantPageDto, items);
