// Gerado por scripts/generate.ts. Não edite.

use crate::harness::{self, Contract};

#[test]
fn types() {
    let mut t = Contract::shapes();
    t.shape::<ferrazio::fiscal::AuthorizerStatusDto>("AuthorizerStatusDto");
    t.shape::<ferrazio::fiscal::CancelDocumentBody>("CancelDocumentBody");
    t.shape::<ferrazio::fiscal::CancelServiceInvoiceBody>("CancelServiceInvoiceBody");
    t.shape::<ferrazio::fiscal::CertificateDto>("CertificateDto");
    t.shape::<ferrazio::fiscal::CertificateLinkDto>("CertificateLinkDto");
    t.shape::<ferrazio::fiscal::CertificateLinksListDto>("CertificateLinksListDto");
    t.shape::<ferrazio::fiscal::CertificatesListDto>("CertificatesListDto");
    t.shape::<ferrazio::fiscal::CorrectDocumentBody>("CorrectDocumentBody");
    t.shape::<ferrazio::fiscal::CreateXmlPackageBody>("CreateXmlPackageBody");
    t.shape::<ferrazio::fiscal::CscInfoDto>("CscInfoDto");
    t.shape::<ferrazio::fiscal::CscStatusDto>("CscStatusDto");
    t.shape::<ferrazio::fiscal::DfeDocumentDto>("DfeDocumentDto");
    t.shape::<ferrazio::fiscal::DfeDocumentWithXmlDto>("DfeDocumentWithXmlDto");
    t.shape::<ferrazio::fiscal::DfeDocumentsListDto>("DfeDocumentsListDto");
    t.shape::<ferrazio::fiscal::DfeDownloadDto>("DfeDownloadDto");
    t.shape::<ferrazio::fiscal::DfeItemDto>("DfeItemDto");
    t.shape::<ferrazio::fiscal::DfeItemLotDto>("DfeItemLotDto");
    t.shape::<ferrazio::fiscal::DfeItemReformDto>("DfeItemReformDto");
    t.shape::<ferrazio::fiscal::DfeItemsDto>("DfeItemsDto");
    t.shape::<ferrazio::fiscal::DfeSyncStateDto>("DfeSyncStateDto");
    t.shape::<ferrazio::fiscal::DocumentEventDto>("DocumentEventDto");
    t.shape::<ferrazio::fiscal::DocumentEventsListDto>("DocumentEventsListDto");
    t.shape::<ferrazio::fiscal::DocumentPayloadDto>("DocumentPayloadDto");
    t.shape::<ferrazio::fiscal::DocumentTaxSnapshotDto>("DocumentTaxSnapshotDto");
    t.shape::<ferrazio::fiscal::EmitterDto>("EmitterDto");
    t.shape::<ferrazio::fiscal::EmittersListDto>("EmittersListDto");
    t.shape::<ferrazio::fiscal::FiscalAuthorizerState>("FiscalAuthorizerState");
    t.shape::<ferrazio::fiscal::FiscalCertificateLinkStatus>("FiscalCertificateLinkStatus");
    t.shape::<ferrazio::fiscal::FiscalDocumentDirection>("FiscalDocumentDirection");
    t.shape::<ferrazio::fiscal::FiscalDocumentDto>("FiscalDocumentDto");
    t.shape::<ferrazio::fiscal::FiscalDocumentStatus>("FiscalDocumentStatus");
    t.shape::<ferrazio::fiscal::FiscalDocumentsListDto>("FiscalDocumentsListDto");
    t.shape::<ferrazio::fiscal::FiscalServiceInvoiceCancelBlock>("FiscalServiceInvoiceCancelBlock");
    t.shape::<ferrazio::fiscal::FiscalServiceInvoiceStatus>("FiscalServiceInvoiceStatus");
    t.shape::<ferrazio::fiscal::FiscalXmlPackageStatus>("FiscalXmlPackageStatus");
    t.shape::<ferrazio::fiscal::IbptTableDto>("IbptTableDto");
    t.shape::<ferrazio::fiscal::IbptTableImportedDto>("IbptTableImportedDto");
    t.shape::<ferrazio::fiscal::IbptTableStatus>("IbptTableStatus");
    t.shape::<ferrazio::fiscal::IbptTablesListDto>("IbptTablesListDto");
    t.shape::<ferrazio::fiscal::IcmsUfRateDto>("IcmsUfRateDto");
    t.shape::<ferrazio::fiscal::IcmsUfRatesListDto>("IcmsUfRatesListDto");
    t.shape::<ferrazio::fiscal::ImportIbptTableBody>("ImportIbptTableBody");
    t.shape::<ferrazio::fiscal::InutilizationRangeDto>("InutilizationRangeDto");
    t.shape::<ferrazio::fiscal::InutilizationsListDto>("InutilizationsListDto");
    t.shape::<ferrazio::fiscal::InutilizeRangeBody>("InutilizeRangeBody");
    t.shape::<ferrazio::fiscal::IssueDocumentBody>("IssueDocumentBody");
    t.shape::<ferrazio::fiscal::IssueServiceInvoiceBody>("IssueServiceInvoiceBody");
    t.shape::<ferrazio::fiscal::ItemTaxResultDto>("ItemTaxResultDto");
    t.shape::<ferrazio::fiscal::LinkCertificateBody>("LinkCertificateBody");
    t.shape::<ferrazio::fiscal::ManifestDfeBody>("ManifestDfeBody");
    t.shape::<ferrazio::fiscal::MunicipalAgreementDto>("MunicipalAgreementDto");
    t.shape::<ferrazio::fiscal::MunicipalAgreementKind>("MunicipalAgreementKind");
    t.shape::<ferrazio::fiscal::MunicipalAgreementStatus>("MunicipalAgreementStatus");
    t.shape::<ferrazio::fiscal::MunicipalParametersDto>("MunicipalParametersDto");
    t.shape::<ferrazio::fiscal::MunicipalRatesStatus>("MunicipalRatesStatus");
    t.shape::<ferrazio::fiscal::MunicipalServiceRateDto>("MunicipalServiceRateDto");
    t.shape::<ferrazio::fiscal::NfeAddress>("NfeAddress");
    t.shape::<ferrazio::fiscal::NfeCard>("NfeCard");
    t.shape::<ferrazio::fiscal::NfeCardBrand>("NfeCardBrand");
    t.shape::<ferrazio::fiscal::NfeCarrier>("NfeCarrier");
    t.shape::<ferrazio::fiscal::NfeDestination>("NfeDestination");
    t.shape::<ferrazio::fiscal::NfeDirection>("NfeDirection");
    t.shape::<ferrazio::fiscal::NfeFcp>("NfeFcp");
    t.shape::<ferrazio::fiscal::NfeFreight>("NfeFreight");
    t.shape::<ferrazio::fiscal::NfeIcms>("NfeIcms");
    t.shape::<ferrazio::fiscal::NfeIcmsUfDest>("NfeIcmsUfDest");
    t.shape::<ferrazio::fiscal::NfeIeIndicator>("NfeIeIndicator");
    t.shape::<ferrazio::fiscal::NfeIntermediary>("NfeIntermediary");
    t.shape::<ferrazio::fiscal::NfeIpi>("NfeIpi");
    t.shape::<ferrazio::fiscal::NfeIpiReturn>("NfeIpiReturn");
    t.shape::<ferrazio::fiscal::NfeIssuePayload>("NfeIssuePayload");
    t.shape::<ferrazio::fiscal::NfeItem>("NfeItem");
    t.shape::<ferrazio::fiscal::NfeItemEntry>("NfeItemEntry");
    t.shape::<ferrazio::fiscal::NfeItemOrigin>("NfeItemOrigin");
    t.shape::<ferrazio::fiscal::NfePayment>("NfePayment");
    t.shape::<ferrazio::fiscal::NfePaymentMethod>("NfePaymentMethod");
    t.shape::<ferrazio::fiscal::NfePresence>("NfePresence");
    t.shape::<ferrazio::fiscal::NfeProfileItemRef>("NfeProfileItemRef");
    t.shape::<ferrazio::fiscal::NfePurpose>("NfePurpose");
    t.shape::<ferrazio::fiscal::NfeRecipient>("NfeRecipient");
    t.shape::<ferrazio::fiscal::NfeReforma>("NfeReforma");
    t.shape::<ferrazio::fiscal::NfeScale>("NfeScale");
    t.shape::<ferrazio::fiscal::NfeSelective>("NfeSelective");
    t.shape::<ferrazio::fiscal::NfeSt>("NfeSt");
    t.shape::<ferrazio::fiscal::NfeTax>("NfeTax");
    t.shape::<ferrazio::fiscal::NfeTaxMode>("NfeTaxMode");
    t.shape::<ferrazio::fiscal::NfeTaxableUnit>("NfeTaxableUnit");
    t.shape::<ferrazio::fiscal::NfeVehicle>("NfeVehicle");
    t.shape::<ferrazio::fiscal::NfseAddress>("NfseAddress");
    t.shape::<ferrazio::fiscal::NfseApproxTotal>("NfseApproxTotal");
    t.shape::<ferrazio::fiscal::NfseFederal>("NfseFederal");
    t.shape::<ferrazio::fiscal::NfseImmunity>("NfseImmunity");
    t.shape::<ferrazio::fiscal::NfseIssqn>("NfseIssqn");
    t.shape::<ferrazio::fiscal::NfseIssuePayload>("NfseIssuePayload");
    t.shape::<ferrazio::fiscal::NfseService>("NfseService");
    t.shape::<ferrazio::fiscal::NfseSubstitutes>("NfseSubstitutes");
    t.shape::<ferrazio::fiscal::NfseTaker>("NfseTaker");
    t.shape::<ferrazio::fiscal::NfseWithholding>("NfseWithholding");
    t.shape::<ferrazio::fiscal::PreviewTaxesBody>("PreviewTaxesBody");
    t.shape::<ferrazio::fiscal::ProductProfileDto>("ProductProfileDto");
    t.shape::<ferrazio::fiscal::ProductProfilesListDto>("ProductProfilesListDto");
    t.shape::<ferrazio::fiscal::ProfileIcmsGroup>("ProfileIcmsGroup");
    t.shape::<ferrazio::fiscal::ProfileIcmsTemplate>("ProfileIcmsTemplate");
    t.shape::<ferrazio::fiscal::ProfileIpiGroup>("ProfileIpiGroup");
    t.shape::<ferrazio::fiscal::ProfileIpiTemplate>("ProfileIpiTemplate");
    t.shape::<ferrazio::fiscal::ProfileTaxGroup>("ProfileTaxGroup");
    t.shape::<ferrazio::fiscal::ProfileTaxTemplate>("ProfileTaxTemplate");
    t.shape::<ferrazio::fiscal::ProvenanceEntryDto>("ProvenanceEntryDto");
    t.shape::<ferrazio::fiscal::PutIcmsUfRateBody>("PutIcmsUfRateBody");
    t.shape::<ferrazio::fiscal::PutTaxSettingsBody>("PutTaxSettingsBody");
    t.shape::<ferrazio::fiscal::ReconcileDocumentDto>("ReconcileDocumentDto");
    t.shape::<ferrazio::fiscal::ReformClassificationDto>("ReformClassificationDto");
    t.shape::<ferrazio::fiscal::ReformClassificationsDto>("ReformClassificationsDto");
    t.shape::<ferrazio::fiscal::ReformLedgerDocumentDto>("ReformLedgerDocumentDto");
    t.shape::<ferrazio::fiscal::ReformLedgerDocumentsDto>("ReformLedgerDocumentsDto");
    t.shape::<ferrazio::fiscal::ReformLedgerDto>("ReformLedgerDto");
    t.shape::<ferrazio::fiscal::ReformLedgerSideDto>("ReformLedgerSideDto");
    t.shape::<ferrazio::fiscal::ReissueDocumentBody>("ReissueDocumentBody");
    t.shape::<ferrazio::fiscal::RiskAcceptanceDto>("RiskAcceptanceDto");
    t.shape::<ferrazio::fiscal::SefazStatusDto>("SefazStatusDto");
    t.shape::<ferrazio::fiscal::SefazStatusRowDto>("SefazStatusRowDto");
    t.shape::<ferrazio::fiscal::SefinMessageDto>("SefinMessageDto");
    t.shape::<ferrazio::fiscal::ServiceInvoiceDto>("ServiceInvoiceDto");
    t.shape::<ferrazio::fiscal::ServiceInvoicesListDto>("ServiceInvoicesListDto");
    t.shape::<ferrazio::fiscal::SetDfeSyncBody>("SetDfeSyncBody");
    t.shape::<ferrazio::fiscal::SupplierReturnBody>("SupplierReturnBody");
    t.shape::<ferrazio::fiscal::SupplierReturnItemBody>("SupplierReturnItemBody");
    t.shape::<ferrazio::fiscal::SyncEmitterBody>("SyncEmitterBody");
    t.shape::<ferrazio::fiscal::TaxCalculationDto>("TaxCalculationDto");
    t.shape::<ferrazio::fiscal::TaxDivergenceDto>("TaxDivergenceDto");
    t.shape::<ferrazio::fiscal::TaxItemBody>("TaxItemBody");
    t.shape::<ferrazio::fiscal::TaxSettingsDto>("TaxSettingsDto");
    t.shape::<ferrazio::fiscal::TaxSettingsRowDto>("TaxSettingsRowDto");
    t.shape::<ferrazio::fiscal::TributeOutcomeDto>("TributeOutcomeDto");
    t.shape::<ferrazio::fiscal::TributeTotalDto>("TributeTotalDto");
    t.shape::<ferrazio::fiscal::UploadCertificateBody>("UploadCertificateBody");
    t.shape::<ferrazio::fiscal::UpsertCscBody>("UpsertCscBody");
    t.shape::<ferrazio::fiscal::UpsertEmitterBody>("UpsertEmitterBody");
    t.shape::<ferrazio::fiscal::UpsertProductProfileBody>("UpsertProductProfileBody");
    t.shape::<ferrazio::fiscal::XmlPackageDto>("XmlPackageDto");
    t.shape::<ferrazio::fiscal::XmlPackagesListDto>("XmlPackagesListDto");
    t.finish();
}

#[tokio::test]
async fn calls_0() {
    let mut t = Contract::calls().await;
    t.call(
        "DELETE",
        "/v1/fiscal/icms-uf-rates/{uf}/{valid_from}",
        "/v1/fiscal/icms-uf-rates/s%201/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .aliquotas_por_uf()
                    .delete_one("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/fiscal/icms-uf-rates",
        "/v1/fiscal/icms-uf-rates",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .aliquotas_por_uf()
                    .list()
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
        "/v1/fiscal/icms-uf-rates",
        "/v1/fiscal/icms-uf-rates",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .aliquotas_por_uf()
                    .put_one(&harness::sample("PutIcmsUfRateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/fiscal/authorizer-status",
        "/v1/fiscal/authorizer-status",
        &["uf=s 1", "environment=s 1", "emitter_cnpj=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .autorizador()
                    .check("s 1", "s 1")
                    .emitter_cnpj("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/fiscal/sefaz-status",
        "/v1/fiscal/sefaz-status",
        &["environment=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .autorizador()
                    .panel("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/fiscal/certificate-links/{id}/check",
        "/v1/fiscal/certificate-links/s%201/check",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .certificados()
                    .check_link("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/fiscal/certificate-links",
        "/v1/fiscal/certificate-links",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .certificados()
                    .link(&harness::sample("LinkCertificateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/fiscal/certificates",
        "/v1/fiscal/certificates",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .certificados()
                    .list()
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
        "/v1/fiscal/certificate-links",
        "/v1/fiscal/certificate-links",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .certificados()
                    .list_links()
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
        "/v1/fiscal/certificate-links/{id}",
        "/v1/fiscal/certificate-links/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .certificados()
                    .unlink("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/fiscal/certificates",
        "/v1/fiscal/certificates",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .certificados()
                    .upload(&harness::sample("UploadCertificateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/fiscal/csc",
        "/v1/fiscal/csc",
        &["emitter_cnpj=s 1", "environment=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .csc()
                    .status("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call("PUT", "/v1/fiscal/csc", "/v1/fiscal/csc", &[], &[], |fz| {
        Box::pin(async move {
            fz.fiscal()
                .csc()
                .upsert(&harness::sample("UpsertCscBody"))
                .send()
                .await
                .map(drop)
        })
    })
    .await;
    t.call(
        "POST",
        "/v1/fiscal/dfe/documents/{id}/download",
        "/v1/fiscal/dfe/documents/s%201/download",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .distribuicao_df_e()
                    .download("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/fiscal/dfe/documents/{id}/items",
        "/v1/fiscal/dfe/documents/s%201/items",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .distribuicao_df_e()
                    .get_items("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/fiscal/dfe/documents/{id}",
        "/v1/fiscal/dfe/documents/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .distribuicao_df_e()
                    .get_one("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/fiscal/dfe/sync",
        "/v1/fiscal/dfe/sync",
        &["cnpj=s 1", "environment=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .distribuicao_df_e()
                    .get_sync("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/fiscal/dfe/documents",
        "/v1/fiscal/dfe/documents",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .distribuicao_df_e()
                    .list()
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
        "/v1/fiscal/dfe/documents/{id}/manifest",
        "/v1/fiscal/dfe/documents/s%201/manifest",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .distribuicao_df_e()
                    .manifest("s 1", &harness::sample("ManifestDfeBody"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/fiscal/dfe/sync",
        "/v1/fiscal/dfe/sync",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .distribuicao_df_e()
                    .set_sync(&harness::sample("SetDfeSyncBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/fiscal/dfe/documents/{id}/return",
        "/v1/fiscal/dfe/documents/s%201/return",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .distribuicao_df_e()
                    .supplier_return("s 1", &harness::sample("SupplierReturnBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/fiscal/documents/{id}/cancel",
        "/v1/fiscal/documents/s%201/cancel",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .documentos()
                    .cancel("s 1", &harness::sample("CancelDocumentBody"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/fiscal/documents/{id}/correction",
        "/v1/fiscal/documents/s%201/correction",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .documentos()
                    .correct("s 1", &harness::sample("CorrectDocumentBody"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/fiscal/xml-packages",
        "/v1/fiscal/xml-packages",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .documentos()
                    .create(&harness::sample("CreateXmlPackageBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/fiscal/documents/{id}",
        "/v1/fiscal/documents/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .documentos()
                    .get_document("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/fiscal/documents/{id}/payload",
        "/v1/fiscal/documents/s%201/payload",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .documentos()
                    .get_payload("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/fiscal/documents/{id}/xml",
        "/v1/fiscal/documents/s%201/xml",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .documentos()
                    .get_xml("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/fiscal/xml-packages/{id}",
        "/v1/fiscal/xml-packages/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .documentos()
                    .get_xml_package("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/fiscal/documents",
        "/v1/fiscal/documents",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .documentos()
                    .issue(&harness::sample("IssueDocumentBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/fiscal/documents",
        "/v1/fiscal/documents",
        &[
            "page_size=7",
            "page_token=s 1",
            "emitter_cnpj=s 1",
            "model=s 1",
            "status=s 1",
            "receivable_ref=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .documentos()
                    .list_documents()
                    .page_size(7)
                    .page_token("s 1")
                    .emitter_cnpj("s 1")
                    .model("s 1")
                    .status("s 1")
                    .receivable_ref("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/fiscal/documents/{id}/events",
        "/v1/fiscal/documents/s%201/events",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .documentos()
                    .list_events("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/fiscal/xml-packages",
        "/v1/fiscal/xml-packages",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .documentos()
                    .list_xml_packages()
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
        "/v1/fiscal/documents/{id}/reconcile",
        "/v1/fiscal/documents/s%201/reconcile",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .documentos()
                    .reconcile("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/fiscal/documents/{id}/reissue",
        "/v1/fiscal/documents/s%201/reissue",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .documentos()
                    .reissue("s 1", &harness::sample("ReissueDocumentBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/fiscal/emitters",
        "/v1/fiscal/emitters",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .emitentes()
                    .list()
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
        "/v1/fiscal/emitters/sync",
        "/v1/fiscal/emitters/sync",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .emitentes()
                    .sync_from_organization(&harness::sample("SyncEmitterBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/fiscal/emitters",
        "/v1/fiscal/emitters",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .emitentes()
                    .upsert(&harness::sample("UpsertEmitterBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/fiscal/inutilizations",
        "/v1/fiscal/inutilizations",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .inutilizacao()
                    .inutilize(&harness::sample("InutilizeRangeBody"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/fiscal/inutilizations",
        "/v1/fiscal/inutilizations",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .inutilizacao()
                    .list()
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
        "/v1/fiscal/service-invoices/{id}/cancel",
        "/v1/fiscal/service-invoices/s%201/cancel",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .nfs_e()
                    .cancel("s 1", &harness::sample("CancelServiceInvoiceBody"))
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
        "GET",
        "/v1/fiscal/service-invoices/{id}/danfse",
        "/v1/fiscal/service-invoices/s%201/danfse",
        &[],
        &[],
        |fz| Box::pin(async move { fz.fiscal().nfs_e().get_danfse("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/fiscal/service-invoices/municipal-parameters",
        "/v1/fiscal/service-invoices/municipal-parameters",
        &[
            "environment=s 1",
            "provider_cnpj=s 1",
            "municipality=s 1",
            "nbs=s 1",
            "competence=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .nfs_e()
                    .get_municipal_parameters("s 1")
                    .provider_cnpj("s 1")
                    .municipality("s 1")
                    .nbs("s 1")
                    .competence("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/fiscal/service-invoices/{id}",
        "/v1/fiscal/service-invoices/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.fiscal().nfs_e().get_one("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/fiscal/service-invoices/{id}/payload",
        "/v1/fiscal/service-invoices/s%201/payload",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .nfs_e()
                    .get_payload("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/fiscal/service-invoices/{id}/xml",
        "/v1/fiscal/service-invoices/s%201/xml",
        &[],
        &[],
        |fz| Box::pin(async move { fz.fiscal().nfs_e().get_xml("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/fiscal/service-invoices",
        "/v1/fiscal/service-invoices",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .nfs_e()
                    .issue(&harness::sample("IssueServiceInvoiceBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/fiscal/service-invoices",
        "/v1/fiscal/service-invoices",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .nfs_e()
                    .list()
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
        "/v1/fiscal/product-profiles/{profile_id}",
        "/v1/fiscal/product-profiles/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .perfis_de_produto()
                    .get_one("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/fiscal/product-profiles",
        "/v1/fiscal/product-profiles",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .perfis_de_produto()
                    .list()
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
        "/v1/fiscal/product-profiles",
        "/v1/fiscal/product-profiles",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .perfis_de_produto()
                    .upsert(&harness::sample("UpsertProductProfileBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/fiscal/tax/ledger",
        "/v1/fiscal/tax/ledger",
        &["month=s 1", "environment=s 1", "emitter_cnpj=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .reforma_tributaria()
                    .get_ledger("s 1", "s 1")
                    .emitter_cnpj("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/fiscal/tax/ledger/documents",
        "/v1/fiscal/tax/ledger/documents",
        &[
            "month=s 1",
            "environment=s 1",
            "source=s 1",
            "emitter_cnpj=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .reforma_tributaria()
                    .list_documents("s 1", "s 1", "s 1")
                    .emitter_cnpj("s 1")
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
        "/v1/fiscal/tax/classifications",
        "/v1/fiscal/tax/classifications",
        &["q=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .reforma_tributaria()
                    .search_classifications()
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
        "POST",
        "/v1/fiscal/tax/ibpt/imports",
        "/v1/fiscal/tax/ibpt/imports",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .tabela_do_ibpt()
                    .import_table(&harness::sample("ImportIbptTableBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/fiscal/tax/ibpt/tables",
        "/v1/fiscal/tax/ibpt/tables",
        &["uf=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .tabela_do_ibpt()
                    .list_tables()
                    .uf("s 1")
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
        "/v1/fiscal/documents/{id}/tax-snapshot",
        "/v1/fiscal/documents/s%201/tax-snapshot",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .tax()
                    .document_snapshot("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/fiscal/tax/settings",
        "/v1/fiscal/tax/settings",
        &[],
        &[],
        |fz| Box::pin(async move { fz.fiscal().tax().get_settings().send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/fiscal/tax/preview",
        "/v1/fiscal/tax/preview",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .tax()
                    .preview(&harness::sample("PreviewTaxesBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/fiscal/tax/settings",
        "/v1/fiscal/tax/settings",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.fiscal()
                    .tax()
                    .put_settings(&harness::sample("PutTaxSettingsBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}
