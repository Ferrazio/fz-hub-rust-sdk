// Gerado por scripts/generate.ts. Não edite.

use crate::harness::{self, Contract};

#[test]
fn types() {
    let mut t = Contract::shapes();
    t.shape::<ferrazio::catalog::AddCollectionProductsBody>("AddCollectionProductsBody");
    t.shape::<ferrazio::catalog::AddProductMediaBody>("AddProductMediaBody");
    t.shape::<ferrazio::catalog::AssignmentBody>("AssignmentBody");
    t.shape::<ferrazio::catalog::AttributeValueBody>("AttributeValueBody");
    t.shape::<ferrazio::catalog::AxisSelectionBody>("AxisSelectionBody");
    t.shape::<ferrazio::catalog::AxisValueBody>("AxisValueBody");
    t.shape::<ferrazio::catalog::BomLineBody>("BomLineBody");
    t.shape::<ferrazio::catalog::CatalogAllocationCriterion>("CatalogAllocationCriterion");
    t.shape::<ferrazio::catalog::CatalogAttributeAssignmentDto>("CatalogAttributeAssignmentDto");
    t.shape::<ferrazio::catalog::CatalogAttributeDto>("CatalogAttributeDto");
    t.shape::<ferrazio::catalog::CatalogAttributePageDto>("CatalogAttributePageDto");
    t.shape::<ferrazio::catalog::CatalogAttributeValueDto>("CatalogAttributeValueDto");
    t.shape::<ferrazio::catalog::CatalogBomDisposition>("CatalogBomDisposition");
    t.shape::<ferrazio::catalog::CatalogBomDto>("CatalogBomDto");
    t.shape::<ferrazio::catalog::CatalogBomLineDto>("CatalogBomLineDto");
    t.shape::<ferrazio::catalog::CatalogBomPageDto>("CatalogBomPageDto");
    t.shape::<ferrazio::catalog::CatalogBomRole>("CatalogBomRole");
    t.shape::<ferrazio::catalog::CatalogBomStatus>("CatalogBomStatus");
    t.shape::<ferrazio::catalog::CatalogBrandDto>("CatalogBrandDto");
    t.shape::<ferrazio::catalog::CatalogBrandPageDto>("CatalogBrandPageDto");
    t.shape::<ferrazio::catalog::CatalogCategoryDto>("CatalogCategoryDto");
    t.shape::<ferrazio::catalog::CatalogCategoryImageDto>("CatalogCategoryImageDto");
    t.shape::<ferrazio::catalog::CatalogCategoryListDto>("CatalogCategoryListDto");
    t.shape::<ferrazio::catalog::CatalogCategoryPageDto>("CatalogCategoryPageDto");
    t.shape::<ferrazio::catalog::CatalogCollectionMediaFilter>("CatalogCollectionMediaFilter");
    t.shape::<ferrazio::catalog::CatalogCollectionMediaOrder>("CatalogCollectionMediaOrder");
    t.shape::<ferrazio::catalog::CatalogCollectionProductOrder>("CatalogCollectionProductOrder");
    t.shape::<ferrazio::catalog::CatalogCombinationRefDto>("CatalogCombinationRefDto");
    t.shape::<ferrazio::catalog::CatalogCustomFieldDefDto>("CatalogCustomFieldDefDto");
    t.shape::<ferrazio::catalog::CatalogCustomFieldDefPageDto>("CatalogCustomFieldDefPageDto");
    t.shape::<ferrazio::catalog::CatalogCustomFieldOptionDto>("CatalogCustomFieldOptionDto");
    t.shape::<ferrazio::catalog::CatalogCustomValue>("CatalogCustomValue");
    t.shape::<ferrazio::catalog::CatalogCustomValueDto>("CatalogCustomValueDto");
    t.shape::<ferrazio::catalog::CatalogCustomValueType>("CatalogCustomValueType");
    t.shape::<ferrazio::catalog::CatalogCustomValuesDto>("CatalogCustomValuesDto");
    t.shape::<ferrazio::catalog::CatalogFieldDataType>("CatalogFieldDataType");
    t.shape::<ferrazio::catalog::CatalogFieldScope>("CatalogFieldScope");
    t.shape::<ferrazio::catalog::CatalogFiscalDto>("CatalogFiscalDto");
    t.shape::<ferrazio::catalog::CatalogGeneratedVariantsDto>("CatalogGeneratedVariantsDto");
    t.shape::<ferrazio::catalog::CatalogItemMeasuresDto>("CatalogItemMeasuresDto");
    t.shape::<ferrazio::catalog::CatalogKitInvoiceMode>("CatalogKitInvoiceMode");
    t.shape::<ferrazio::catalog::CatalogListingDto>("CatalogListingDto");
    t.shape::<ferrazio::catalog::CatalogMediaKind>("CatalogMediaKind");
    t.shape::<ferrazio::catalog::CatalogPackagingRemovedDto>("CatalogPackagingRemovedDto");
    t.shape::<ferrazio::catalog::CatalogProductArchivedDto>("CatalogProductArchivedDto");
    t.shape::<ferrazio::catalog::CatalogProductAxisDto>("CatalogProductAxisDto");
    t.shape::<ferrazio::catalog::CatalogProductCreatedDto>("CatalogProductCreatedDto");
    t.shape::<ferrazio::catalog::CatalogProductDto>("CatalogProductDto");
    t.shape::<ferrazio::catalog::CatalogProductKind>("CatalogProductKind");
    t.shape::<ferrazio::catalog::CatalogProductPageDto>("CatalogProductPageDto");
    t.shape::<ferrazio::catalog::CatalogProductSummaryDto>("CatalogProductSummaryDto");
    t.shape::<ferrazio::catalog::CatalogResolveDto>("CatalogResolveDto");
    t.shape::<ferrazio::catalog::CatalogResolveMatch>("CatalogResolveMatch");
    t.shape::<ferrazio::catalog::CatalogSaleUnit>("CatalogSaleUnit");
    t.shape::<ferrazio::catalog::CatalogShippingDto>("CatalogShippingDto");
    t.shape::<ferrazio::catalog::CatalogSupplierCodeDto>("CatalogSupplierCodeDto");
    t.shape::<ferrazio::catalog::CatalogSupplierCodePageDto>("CatalogSupplierCodePageDto");
    t.shape::<ferrazio::catalog::CatalogUomDto>("CatalogUomDto");
    t.shape::<ferrazio::catalog::CatalogUomPageDto>("CatalogUomPageDto");
    t.shape::<ferrazio::catalog::CatalogVariantAttributeDto>("CatalogVariantAttributeDto");
    t.shape::<ferrazio::catalog::CatalogVariantDto>("CatalogVariantDto");
    t.shape::<ferrazio::catalog::CatalogVariantPageDto>("CatalogVariantPageDto");
    t.shape::<ferrazio::catalog::CatalogVariantUomDto>("CatalogVariantUomDto");
    t.shape::<ferrazio::catalog::CategoryBody>("CategoryBody");
    t.shape::<ferrazio::catalog::CategoryImageBody>("CategoryImageBody");
    t.shape::<ferrazio::catalog::CollectionBody>("CollectionBody");
    t.shape::<ferrazio::catalog::CollectionDto>("CollectionDto");
    t.shape::<ferrazio::catalog::CollectionPageDto>("CollectionPageDto");
    t.shape::<ferrazio::catalog::CollectionProductDto>("CollectionProductDto");
    t.shape::<ferrazio::catalog::CollectionProductPageDto>("CollectionProductPageDto");
    t.shape::<ferrazio::catalog::CollectionProductsAddedDto>("CollectionProductsAddedDto");
    t.shape::<ferrazio::catalog::ConditionalPriceDto>("ConditionalPriceDto");
    t.shape::<ferrazio::catalog::CreateAttributeBody>("CreateAttributeBody");
    t.shape::<ferrazio::catalog::CreateBomBody>("CreateBomBody");
    t.shape::<ferrazio::catalog::CreateBrandBody>("CreateBrandBody");
    t.shape::<ferrazio::catalog::CreateCustomFieldBody>("CreateCustomFieldBody");
    t.shape::<ferrazio::catalog::CreateProductBody>("CreateProductBody");
    t.shape::<ferrazio::catalog::CreateUomBody>("CreateUomBody");
    t.shape::<ferrazio::catalog::CreateVariantBody>("CreateVariantBody");
    t.shape::<ferrazio::catalog::CustomValueBody>("CustomValueBody");
    t.shape::<ferrazio::catalog::FiscalBody>("FiscalBody");
    t.shape::<ferrazio::catalog::FractionPricingDto>("FractionPricingDto");
    t.shape::<ferrazio::catalog::GenerateKitVariantsBody>("GenerateKitVariantsBody");
    t.shape::<ferrazio::catalog::GenerateVariantsBody>("GenerateVariantsBody");
    t.shape::<ferrazio::catalog::GroupOptionBody>("GroupOptionBody");
    t.shape::<ferrazio::catalog::GroupOptionDto>("GroupOptionDto");
    t.shape::<ferrazio::catalog::ItemBody>("ItemBody");
    t.shape::<ferrazio::catalog::KitAttributeDto>("KitAttributeDto");
    t.shape::<ferrazio::catalog::KitComponentBody>("KitComponentBody");
    t.shape::<ferrazio::catalog::KitComponentDto>("KitComponentDto");
    t.shape::<ferrazio::catalog::KitDto>("KitDto");
    t.shape::<ferrazio::catalog::KitSelectionBody>("KitSelectionBody");
    t.shape::<ferrazio::catalog::KitUsageDto>("KitUsageDto");
    t.shape::<ferrazio::catalog::KitUsagePageDto>("KitUsagePageDto");
    t.shape::<ferrazio::catalog::KitVariantPreviewDto>("KitVariantPreviewDto");
    t.shape::<ferrazio::catalog::KitVariantsBody>("KitVariantsBody");
    t.shape::<ferrazio::catalog::KitVariantsGeneratedDto>("KitVariantsGeneratedDto");
    t.shape::<ferrazio::catalog::KitVariantsPreviewDto>("KitVariantsPreviewDto");
    t.shape::<ferrazio::catalog::LabelElementDto>("LabelElementDto");
    t.shape::<ferrazio::catalog::LabelLayoutDto>("LabelLayoutDto");
    t.shape::<ferrazio::catalog::LabelTemplateDto>("LabelTemplateDto");
    t.shape::<ferrazio::catalog::LabelTemplatePageDto>("LabelTemplatePageDto");
    t.shape::<ferrazio::catalog::ListingBody>("ListingBody");
    t.shape::<ferrazio::catalog::ManagedCollectionBody>("ManagedCollectionBody");
    t.shape::<ferrazio::catalog::ManagedCollectionDto>("ManagedCollectionDto");
    t.shape::<ferrazio::catalog::MigrateToVariantsBody>("MigrateToVariantsBody");
    t.shape::<ferrazio::catalog::OptionAvailabilityBody>("OptionAvailabilityBody");
    t.shape::<ferrazio::catalog::OptionGroupBody>("OptionGroupBody");
    t.shape::<ferrazio::catalog::OptionGroupDto>("OptionGroupDto");
    t.shape::<ferrazio::catalog::OptionGroupPageDto>("OptionGroupPageDto");
    t.shape::<ferrazio::catalog::OptionGroupRoleDto>("OptionGroupRoleDto");
    t.shape::<ferrazio::catalog::PackagingBody>("PackagingBody");
    t.shape::<ferrazio::catalog::ProductConditionWire>("ProductConditionWire");
    t.shape::<ferrazio::catalog::ProductMediaDto>("ProductMediaDto");
    t.shape::<ferrazio::catalog::ProductMediaLimitDto>("ProductMediaLimitDto");
    t.shape::<ferrazio::catalog::ProductMediaListDto>("ProductMediaListDto");
    t.shape::<ferrazio::catalog::ProductOptionGroupLinkDto>("ProductOptionGroupLinkDto");
    t.shape::<ferrazio::catalog::ProductOptionGroupsBody>("ProductOptionGroupsBody");
    t.shape::<ferrazio::catalog::ProductOptionGroupsDto>("ProductOptionGroupsDto");
    t.shape::<ferrazio::catalog::ProductPaymentRuleBody>("ProductPaymentRuleBody");
    t.shape::<ferrazio::catalog::ProductPaymentRuleDto>("ProductPaymentRuleDto");
    t.shape::<ferrazio::catalog::ProductSaleLimitBody>("ProductSaleLimitBody");
    t.shape::<ferrazio::catalog::ProductSaleLimitDto>("ProductSaleLimitDto");
    t.shape::<ferrazio::catalog::RenameUomBody>("RenameUomBody");
    t.shape::<ferrazio::catalog::ReorderCategoriesBody>("ReorderCategoriesBody");
    t.shape::<ferrazio::catalog::ReorderCollectionProductsBody>("ReorderCollectionProductsBody");
    t.shape::<ferrazio::catalog::ReorderProductMediaBody>("ReorderProductMediaBody");
    t.shape::<ferrazio::catalog::SetKitBody>("SetKitBody");
    t.shape::<ferrazio::catalog::SetProductAttributesBody>("SetProductAttributesBody");
    t.shape::<ferrazio::catalog::ShippingBody>("ShippingBody");
    t.shape::<ferrazio::catalog::SupplierCodeBody>("SupplierCodeBody");
    t.shape::<ferrazio::catalog::UpdateBomBody>("UpdateBomBody");
    t.shape::<ferrazio::catalog::UpdateBrandBody>("UpdateBrandBody");
    t.shape::<ferrazio::catalog::UpdateCatalogCategoryBody>("UpdateCatalogCategoryBody");
    t.shape::<ferrazio::catalog::UpdateCollectionBody>("UpdateCollectionBody");
    t.shape::<ferrazio::catalog::UpdateCustomFieldBody>("UpdateCustomFieldBody");
    t.shape::<ferrazio::catalog::UpdateLabelTemplateBody>("UpdateLabelTemplateBody");
    t.shape::<ferrazio::catalog::UpdateOptionGroupBody>("UpdateOptionGroupBody");
    t.shape::<ferrazio::catalog::UpdateProductBody>("UpdateProductBody");
    t.shape::<ferrazio::catalog::UpdateVariantBody>("UpdateVariantBody");
    t.shape::<ferrazio::catalog::VariantDraftBody>("VariantDraftBody");
    t.shape::<ferrazio::catalog::SheetImportBody>("SheetImportBody");
    t.shape::<ferrazio::catalog::SheetImportKeyDto>("SheetImportKeyDto");
    t.shape::<ferrazio::catalog::SheetImportRejectionDto>("SheetImportRejectionDto");
    t.shape::<ferrazio::catalog::SheetImportReportDto>("SheetImportReportDto");
    t.finish();
}

#[tokio::test]
async fn calls_0() {
    let mut t = Contract::calls().await;
    t.call(
        "POST",
        "/v1/catalog/attributes/{id}/values",
        "/v1/catalog/attributes/s%201/values",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .attributes()
                    .add_attribute_value("s 1", &harness::sample("AttributeValueBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/catalog/attributes",
        "/v1/catalog/attributes",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .attributes()
                    .create_attribute(&harness::sample("CreateAttributeBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/catalog/attributes",
        "/v1/catalog/attributes",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .attributes()
                    .list_attributes()
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/catalog/brands",
        "/v1/catalog/brands",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .brands()
                    .create_brand(&harness::sample("CreateBrandBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/catalog/brands/{id}",
        "/v1/catalog/brands/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .brands()
                    .delete_brand("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/catalog/brands",
        "/v1/catalog/brands",
        &["q=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .brands()
                    .list_brands()
                    .q("s 1")
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/catalog/brands/{id}",
        "/v1/catalog/brands/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .brands()
                    .update_brand("s 1", &harness::sample("UpdateBrandBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/catalog/categories/{id}/image",
        "/v1/catalog/categories/s%201/image",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .categories()
                    .clear_category_image("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/catalog/categories",
        "/v1/catalog/categories",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .categories()
                    .create_category(&harness::sample("CategoryBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/catalog/categories/{id}",
        "/v1/catalog/categories/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .categories()
                    .delete_category("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/catalog/categories",
        "/v1/catalog/categories",
        &[
            "parent_id=s 1",
            "show_in_store=true",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .categories()
                    .list_categories()
                    .parent_id("s 1")
                    .show_in_store(true)
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/catalog/categories/{id}",
        "/v1/catalog/categories/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .categories()
                    .rename_category("s 1", &harness::sample("UpdateCatalogCategoryBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/catalog/categories/order",
        "/v1/catalog/categories/order",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .categories()
                    .reorder_categories(&harness::sample("ReorderCategoriesBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/catalog/categories/{id}/image",
        "/v1/catalog/categories/s%201/image",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .categories()
                    .set_category_image("s 1", &harness::sample("CategoryImageBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/catalog/collections/{id}/products",
        "/v1/catalog/collections/s%201/products",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .collections()
                    .add_collection_products("s 1", &harness::sample("AddCollectionProductsBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/catalog/collections",
        "/v1/catalog/collections",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .collections()
                    .create_collection(&harness::sample("CollectionBody"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/catalog/collections/{id}",
        "/v1/catalog/collections/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .collections()
                    .delete_collection("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/catalog/collections/{id}",
        "/v1/catalog/collections/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .collections()
                    .get_collection("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/catalog/collections/{id}/products",
        "/v1/catalog/collections/s%201/products",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .collections()
                    .list_collection_products("s 1")
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/catalog/collections",
        "/v1/catalog/collections",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .collections()
                    .list_collections()
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/catalog/collections/managed/{managed_by}",
        "/v1/catalog/collections/managed/s%201",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .collections()
                    .list_managed_collections("s 1")
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/catalog/collections/managed/{managed_by}/{managed_key}",
        "/v1/catalog/collections/managed/s%201/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .collections()
                    .release_managed_collection("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/catalog/collections/{id}/products/{product_id}",
        "/v1/catalog/collections/s%201/products/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .collections()
                    .remove_collection_product("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/catalog/collections/{id}/products/order",
        "/v1/catalog/collections/s%201/products/order",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .collections()
                    .reorder_collection_products(
                        "s 1",
                        &harness::sample("ReorderCollectionProductsBody"),
                    )
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/catalog/collections/{id}",
        "/v1/catalog/collections/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .collections()
                    .update_collection("s 1", &harness::sample("UpdateCollectionBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/catalog/collections/managed/{managed_by}/{managed_key}",
        "/v1/catalog/collections/managed/s%201/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .collections()
                    .upsert_managed_collection(
                        "s 1",
                        "s 1",
                        &harness::sample("ManagedCollectionBody"),
                    )
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/catalog/custom-fields",
        "/v1/catalog/custom-fields",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .custom_fields()
                    .create_custom_field(&harness::sample("CreateCustomFieldBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/catalog/custom-fields",
        "/v1/catalog/custom-fields",
        &["scope=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .custom_fields()
                    .list_custom_fields()
                    .scope("s 1")
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/catalog/products/{id}/custom-values",
        "/v1/catalog/products/s%201/custom-values",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .custom_fields()
                    .set_product_custom_values("s 1", &[harness::sample("CustomValueBody")])
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/catalog/variants/{id}/custom-values",
        "/v1/catalog/variants/s%201/custom-values",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .custom_fields()
                    .set_variant_custom_values("s 1", &[harness::sample("CustomValueBody")])
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/catalog/custom-fields/{id}",
        "/v1/catalog/custom-fields/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .custom_fields()
                    .update_custom_field("s 1", &harness::sample("UpdateCustomFieldBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/catalog/boms/{id}/archive",
        "/v1/catalog/boms/s%201/archive",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .fichas_tecnicas()
                    .archive_bom("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/catalog/boms",
        "/v1/catalog/boms",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .fichas_tecnicas()
                    .create_bom(&harness::sample("CreateBomBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/catalog/boms/{id}",
        "/v1/catalog/boms/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .fichas_tecnicas()
                    .get_bom("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/catalog/boms",
        "/v1/catalog/boms",
        &[
            "status=s 1",
            "q=s 1",
            "variant_id=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .fichas_tecnicas()
                    .list_boms()
                    .status("s 1")
                    .q("s 1")
                    .variant_id("s 1")
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/catalog/boms/{id}",
        "/v1/catalog/boms/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .fichas_tecnicas()
                    .update_bom("s 1", &harness::sample("UpdateBomBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/catalog/products/{id}/kit/generate",
        "/v1/catalog/products/s%201/kit/generate",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .kits()
                    .generate_kit_variants("s 1", &harness::sample("GenerateKitVariantsBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/catalog/variants/{id}/kit",
        "/v1/catalog/variants/s%201/kit",
        &[],
        &[],
        |fz| Box::pin(async move { fz.catalog().kits().get_kit("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/catalog/variants/{id}/used-in-kits",
        "/v1/catalog/variants/s%201/used-in-kits",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .kits()
                    .list_kits_using("s 1")
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/catalog/products/{id}/kit/preview",
        "/v1/catalog/products/s%201/kit/preview",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .kits()
                    .preview_kit_variants("s 1", &harness::sample("KitVariantsBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}

#[tokio::test]
async fn calls_1() {
    let mut t = Contract::calls().await;
    t.call(
        "PUT",
        "/v1/catalog/variants/{id}/kit",
        "/v1/catalog/variants/s%201/kit",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .kits()
                    .set_kit_components("s 1", &harness::sample("SetKitBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/catalog/label-templates",
        "/v1/catalog/label-templates",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .labels()
                    .create_label_template(&harness::sample("LabelLayoutDto"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/catalog/label-templates/{id}",
        "/v1/catalog/label-templates/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .labels()
                    .delete_label_template("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/catalog/label-templates/{id}",
        "/v1/catalog/label-templates/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .labels()
                    .get_label_template("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/catalog/label-templates",
        "/v1/catalog/label-templates",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .labels()
                    .list_label_templates()
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/catalog/label-templates/{id}",
        "/v1/catalog/label-templates/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .labels()
                    .update_label_template("s 1", &harness::sample("UpdateLabelTemplateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/catalog/option-groups",
        "/v1/catalog/option-groups",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .option_groups()
                    .create_option_group(&harness::sample("OptionGroupBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/catalog/option-groups/{id}",
        "/v1/catalog/option-groups/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .option_groups()
                    .delete_option_group("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/catalog/option-groups/{id}",
        "/v1/catalog/option-groups/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .option_groups()
                    .get_option_group("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/catalog/products/{id}/option-groups",
        "/v1/catalog/products/s%201/option-groups",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .option_groups()
                    .get_product_option_groups("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/catalog/option-groups",
        "/v1/catalog/option-groups",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .option_groups()
                    .list_option_groups()
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/catalog/options/{id}/availability",
        "/v1/catalog/options/s%201/availability",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .option_groups()
                    .set_option_availability("s 1", &harness::sample("OptionAvailabilityBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/catalog/products/{id}/option-groups",
        "/v1/catalog/products/s%201/option-groups",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .option_groups()
                    .set_product_option_groups("s 1", &harness::sample("ProductOptionGroupsBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/catalog/option-groups/{id}",
        "/v1/catalog/option-groups/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .option_groups()
                    .update_option_group("s 1", &harness::sample("UpdateOptionGroupBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/catalog/products/{id}/media",
        "/v1/catalog/products/s%201/media",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .products()
                    .add_product_media("s 1", &harness::sample("AddProductMediaBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/catalog/products/{id}",
        "/v1/catalog/products/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .products()
                    .archive_product("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/catalog/products",
        "/v1/catalog/products",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .products()
                    .create_product(&harness::sample("CreateProductBody"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/catalog/products/{id}/payment-rule",
        "/v1/catalog/products/s%201/payment-rule",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .products()
                    .delete_product_payment_rule("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/catalog/products/{id}/sale-limit",
        "/v1/catalog/products/s%201/sale-limit",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .products()
                    .delete_product_sale_limit("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/catalog/products/{id}/variants/{variant_id}/payment-rule",
        "/v1/catalog/products/s%201/variants/s%201/payment-rule",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .products()
                    .delete_variant_payment_rule("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/catalog/products/{id}/variants/{variant_id}/sale-limit",
        "/v1/catalog/products/s%201/variants/s%201/sale-limit",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .products()
                    .delete_variant_sale_limit("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/catalog/products/{id}/generate-variants",
        "/v1/catalog/products/s%201/generate-variants",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .products()
                    .generate_variants("s 1", &harness::sample("GenerateVariantsBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/catalog/products/{id}",
        "/v1/catalog/products/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .products()
                    .get_product("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/catalog/products/{id}/payment-rule",
        "/v1/catalog/products/s%201/payment-rule",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .products()
                    .get_product_payment_rule("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/catalog/products/{id}/sale-limit",
        "/v1/catalog/products/s%201/sale-limit",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .products()
                    .get_product_sale_limit("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/catalog/products/{id}/variants/{variant_id}/payment-rule",
        "/v1/catalog/products/s%201/variants/s%201/payment-rule",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .products()
                    .get_variant_payment_rule("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/catalog/products/{id}/variants/{variant_id}/sale-limit",
        "/v1/catalog/products/s%201/variants/s%201/sale-limit",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .products()
                    .get_variant_sale_limit("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/catalog/products/import",
        "/v1/catalog/products/import",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .products()
                    .import_products(&harness::sample("SheetImportBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/catalog/products/{id}/media",
        "/v1/catalog/products/s%201/media",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .products()
                    .list_product_media("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/catalog/products",
        "/v1/catalog/products",
        &[
            "q=s 1",
            "category_id=s 1",
            "collection_id=s 1",
            "include_inactive=true",
            "only_inactive=true",
            "has_image=true",
            "has_video=true",
            "min_variants=7",
            "max_variants=7",
            "is_stockable=true",
            "has_stock=true",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .products()
                    .list_products()
                    .q("s 1")
                    .category_id("s 1")
                    .collection_id("s 1")
                    .include_inactive(true)
                    .only_inactive(true)
                    .has_image(true)
                    .has_video(true)
                    .min_variants(7)
                    .max_variants(7)
                    .is_stockable(true)
                    .has_stock(true)
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/catalog/products/{id}/migrate-to-variants",
        "/v1/catalog/products/s%201/migrate-to-variants",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .products()
                    .migrate_product_to_variants("s 1", &harness::sample("MigrateToVariantsBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/catalog/products/{id}/media/{media_id}",
        "/v1/catalog/products/s%201/media/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .products()
                    .remove_product_media("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/catalog/products/{id}/media/order",
        "/v1/catalog/products/s%201/media/order",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .products()
                    .reorder_product_media("s 1", &harness::sample("ReorderProductMediaBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/catalog/products/{id}/attributes",
        "/v1/catalog/products/s%201/attributes",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .products()
                    .set_product_attributes("s 1", &harness::sample("SetProductAttributesBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/catalog/products/{id}/payment-rule",
        "/v1/catalog/products/s%201/payment-rule",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .products()
                    .set_product_payment_rule("s 1", &harness::sample("ProductPaymentRuleBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/catalog/products/{id}/sale-limit",
        "/v1/catalog/products/s%201/sale-limit",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .products()
                    .set_product_sale_limit("s 1", &harness::sample("ProductSaleLimitBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/catalog/products/{id}/variants/{variant_id}/payment-rule",
        "/v1/catalog/products/s%201/variants/s%201/payment-rule",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .products()
                    .set_variant_payment_rule(
                        "s 1",
                        "s 1",
                        &harness::sample("ProductPaymentRuleBody"),
                    )
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/catalog/products/{id}/variants/{variant_id}/sale-limit",
        "/v1/catalog/products/s%201/variants/s%201/sale-limit",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .products()
                    .set_variant_sale_limit("s 1", "s 1", &harness::sample("ProductSaleLimitBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/catalog/products/{id}",
        "/v1/catalog/products/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .products()
                    .update_product("s 1", &harness::sample("UpdateProductBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/catalog/resolve",
        "/v1/catalog/resolve",
        &["code=s 1", "supplier_person_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .resolve()
                    .resolve_item("s 1")
                    .supplier_person_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}

#[tokio::test]
async fn calls_2() {
    let mut t = Contract::calls().await;
    t.call(
        "GET",
        "/v1/catalog/supplier-codes",
        "/v1/catalog/supplier-codes",
        &[
            "supplier_person_id=s 1",
            "variant_id=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .supplier_codes()
                    .list_supplier_codes()
                    .supplier_person_id("s 1")
                    .variant_id("s 1")
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/catalog/supplier-codes",
        "/v1/catalog/supplier-codes",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .supplier_codes()
                    .upsert_supplier_code(&harness::sample("SupplierCodeBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/catalog/uoms",
        "/v1/catalog/uoms",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .uoms()
                    .create_uom(&harness::sample("CreateUomBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/catalog/uoms/{id}",
        "/v1/catalog/uoms/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.catalog().uoms().delete_uom("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/catalog/uoms",
        "/v1/catalog/uoms",
        &["tenant_only=true", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .uoms()
                    .list_uoms()
                    .tenant_only(true)
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/catalog/uoms/{id}",
        "/v1/catalog/uoms/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .uoms()
                    .rename_uom("s 1", &harness::sample("RenameUomBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/catalog/variants",
        "/v1/catalog/variants",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .variants()
                    .create_variant(&harness::sample("CreateVariantBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/catalog/variants/{id}",
        "/v1/catalog/variants/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .variants()
                    .get_variant("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/catalog/variants",
        "/v1/catalog/variants",
        &[
            "product_id=s 1",
            "q=s 1",
            "include_inactive=true",
            "collection_id=s 1",
            "ids=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .variants()
                    .list_variants()
                    .product_id("s 1")
                    .q("s 1")
                    .include_inactive(true)
                    .collection_id("s 1")
                    .ids("s 1")
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/catalog/variants/{id}/packagings/{uom_id}",
        "/v1/catalog/variants/s%201/packagings/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .variants()
                    .remove_packaging("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/catalog/variants/{id}",
        "/v1/catalog/variants/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .variants()
                    .update_variant("s 1", &harness::sample("UpdateVariantBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/catalog/variants/{id}/packagings/{uom_id}",
        "/v1/catalog/variants/s%201/packagings/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.catalog()
                    .variants()
                    .upsert_packaging("s 1", "s 1", &harness::sample("PackagingBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}
