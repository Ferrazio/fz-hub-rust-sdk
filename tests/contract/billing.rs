// Gerado por scripts/generate.ts. Não edite.

use crate::harness::{self, Contract};

#[test]
fn types() {
    let mut t = Contract::shapes();
    t.shape::<ferrazio::billing::AiUsageBreakdownDto>("AiUsageBreakdownDto");
    t.shape::<ferrazio::billing::AiUsageGroupDto>("AiUsageGroupDto");
    t.shape::<ferrazio::billing::AiUsageSliceDto>("AiUsageSliceDto");
    t.shape::<ferrazio::billing::AssignLicenseBody>("AssignLicenseBody");
    t.shape::<ferrazio::billing::BillingAccountDto>("BillingAccountDto");
    t.shape::<ferrazio::billing::BillingAccountMethod>("BillingAccountMethod");
    t.shape::<ferrazio::billing::BillingAccountStatus>("BillingAccountStatus");
    t.shape::<ferrazio::billing::BillingActivationSource>("BillingActivationSource");
    t.shape::<ferrazio::billing::BillingAgreementStatus>("BillingAgreementStatus");
    t.shape::<ferrazio::billing::BillingCardKeyDto>("BillingCardKeyDto");
    t.shape::<ferrazio::billing::BillingChargeKind>("BillingChargeKind");
    t.shape::<ferrazio::billing::BillingChargeMethod>("BillingChargeMethod");
    t.shape::<ferrazio::billing::BillingCycleDto>("BillingCycleDto");
    t.shape::<ferrazio::billing::BillingEnterpriseTrialStatus>("BillingEnterpriseTrialStatus");
    t.shape::<ferrazio::billing::BillingExtraChargeMethod>("BillingExtraChargeMethod");
    t.shape::<ferrazio::billing::BillingExtraChargeStatus>("BillingExtraChargeStatus");
    t.shape::<ferrazio::billing::BillingInstantMethod>("BillingInstantMethod");
    t.shape::<ferrazio::billing::BillingInvoiceCollection>("BillingInvoiceCollection");
    t.shape::<ferrazio::billing::BillingInvoiceLineKind>("BillingInvoiceLineKind");
    t.shape::<ferrazio::billing::BillingInvoicePayMethod>("BillingInvoicePayMethod");
    t.shape::<ferrazio::billing::BillingInvoiceStatus>("BillingInvoiceStatus");
    t.shape::<ferrazio::billing::BillingLicenseSeatKind>("BillingLicenseSeatKind");
    t.shape::<ferrazio::billing::BillingLicenseSeatState>("BillingLicenseSeatState");
    t.shape::<ferrazio::billing::BillingModulePurchaseKind>("BillingModulePurchaseKind");
    t.shape::<ferrazio::billing::BillingMonthChargeKind>("BillingMonthChargeKind");
    t.shape::<ferrazio::billing::BillingMonthChargeState>("BillingMonthChargeState");
    t.shape::<ferrazio::billing::BillingMonthDto>("BillingMonthDto");
    t.shape::<ferrazio::billing::BillingPayerDto>("BillingPayerDto");
    t.shape::<ferrazio::billing::BillingPixAutomaticStatus>("BillingPixAutomaticStatus");
    t.shape::<ferrazio::billing::BillingQuoteStatus>("BillingQuoteStatus");
    t.shape::<ferrazio::billing::BillingSubscriptionMethod>("BillingSubscriptionMethod");
    t.shape::<ferrazio::billing::BillingSupportStatus>("BillingSupportStatus");
    t.shape::<ferrazio::billing::BillingSupportTargetKind>("BillingSupportTargetKind");
    t.shape::<ferrazio::billing::BillingWalletBonusDto>("BillingWalletBonusDto");
    t.shape::<ferrazio::billing::BillingWalletDto>("BillingWalletDto");
    t.shape::<ferrazio::billing::BillingWalletMovementKind>("BillingWalletMovementKind");
    t.shape::<ferrazio::billing::CatalogDto>("CatalogDto");
    t.shape::<ferrazio::billing::ContractUsageDto>("ContractUsageDto");
    t.shape::<ferrazio::billing::EnterpriseTrialDto>("EnterpriseTrialDto");
    t.shape::<ferrazio::billing::ExtraChargeBalancePaymentDto>("ExtraChargeBalancePaymentDto");
    t.shape::<ferrazio::billing::ExtraChargeDetailDto>("ExtraChargeDetailDto");
    t.shape::<ferrazio::billing::ExtraChargeDto>("ExtraChargeDto");
    t.shape::<ferrazio::billing::ExtraChargeInstallmentDto>("ExtraChargeInstallmentDto");
    t.shape::<ferrazio::billing::ExtraChargeInstrumentDto>("ExtraChargeInstrumentDto");
    t.shape::<ferrazio::billing::ExtraChargePageDto>("ExtraChargePageDto");
    t.shape::<ferrazio::billing::ExtraChargePaymentDto>("ExtraChargePaymentDto");
    t.shape::<ferrazio::billing::InvoiceDto>("InvoiceDto");
    t.shape::<ferrazio::billing::InvoiceLineDto>("InvoiceLineDto");
    t.shape::<ferrazio::billing::InvoicePageDto>("InvoicePageDto");
    t.shape::<ferrazio::billing::InvoiceSupportOpenedDto>("InvoiceSupportOpenedDto");
    t.shape::<ferrazio::billing::InvoiceSupportPageDto>("InvoiceSupportPageDto");
    t.shape::<ferrazio::billing::InvoiceSupportRequestDto>("InvoiceSupportRequestDto");
    t.shape::<ferrazio::billing::LeadPackPairBody>("LeadPackPairBody");
    t.shape::<ferrazio::billing::LicenseActivationDto>("LicenseActivationDto");
    t.shape::<ferrazio::billing::LicenseActivationPageDto>("LicenseActivationPageDto");
    t.shape::<ferrazio::billing::LicenseHolderDto>("LicenseHolderDto");
    t.shape::<ferrazio::billing::LicenseHolderPageDto>("LicenseHolderPageDto");
    t.shape::<ferrazio::billing::LicensePurchaseDto>("LicensePurchaseDto");
    t.shape::<ferrazio::billing::LicensePurchaseResponseDto>("LicensePurchaseResponseDto");
    t.shape::<ferrazio::billing::LicenseSummaryDto>("LicenseSummaryDto");
    t.shape::<ferrazio::billing::ModuleContractDto>("ModuleContractDto");
    t.shape::<ferrazio::billing::ModuleContractsDto>("ModuleContractsDto");
    t.shape::<ferrazio::billing::ModulePlanDto>("ModulePlanDto");
    t.shape::<ferrazio::billing::ModulePriceDto>("ModulePriceDto");
    t.shape::<ferrazio::billing::ModulePurchaseDto>("ModulePurchaseDto");
    t.shape::<ferrazio::billing::ModulePurchaseResponseDto>("ModulePurchaseResponseDto");
    t.shape::<ferrazio::billing::MonthChargeDto>("MonthChargeDto");
    t.shape::<ferrazio::billing::OpenInvoiceSupportBody>("OpenInvoiceSupportBody");
    t.shape::<ferrazio::billing::PackageDto>("PackageDto");
    t.shape::<ferrazio::billing::PayInvoiceBody>("PayInvoiceBody");
    t.shape::<ferrazio::billing::PaymentMethodBody>("PaymentMethodBody");
    t.shape::<ferrazio::billing::PaymentMethodResponseDto>("PaymentMethodResponseDto");
    t.shape::<ferrazio::billing::PixAutomaticStatusDto>("PixAutomaticStatusDto");
    t.shape::<ferrazio::billing::PlanLimitDto>("PlanLimitDto");
    t.shape::<ferrazio::billing::PlanPoliciesDto>("PlanPoliciesDto");
    t.shape::<ferrazio::billing::PlanPolicyDto>("PlanPolicyDto");
    t.shape::<ferrazio::billing::PurchaseEntryDto>("PurchaseEntryDto");
    t.shape::<ferrazio::billing::PurchaseLeadPacksBody>("PurchaseLeadPacksBody");
    t.shape::<ferrazio::billing::PurchaseLicensesBody>("PurchaseLicensesBody");
    t.shape::<ferrazio::billing::PurchaseModuleBody>("PurchaseModuleBody");
    t.shape::<ferrazio::billing::PurchasePageDto>("PurchasePageDto");
    t.shape::<ferrazio::billing::QuoteRequestDto>("QuoteRequestDto");
    t.shape::<ferrazio::billing::ReportsUsageChargeDto>("ReportsUsageChargeDto");
    t.shape::<ferrazio::billing::ReportsUsageCustomReportDto>("ReportsUsageCustomReportDto");
    t.shape::<ferrazio::billing::ReportsUsageDownloadDto>("ReportsUsageDownloadDto");
    t.shape::<ferrazio::billing::ReportsUsageDto>("ReportsUsageDto");
    t.shape::<ferrazio::billing::ReportsUsageExportDto>("ReportsUsageExportDto");
    t.shape::<ferrazio::billing::RequestQuoteBody>("RequestQuoteBody");
    t.shape::<ferrazio::billing::SetPlanPolicyBody>("SetPlanPolicyBody");
    t.shape::<ferrazio::billing::StartTrialBody>("StartTrialBody");
    t.shape::<ferrazio::billing::TopUpWalletBody>("TopUpWalletBody");
    t.shape::<ferrazio::billing::TrialDto>("TrialDto");
    t.shape::<ferrazio::billing::UnitPriceDto>("UnitPriceDto");
    t.shape::<ferrazio::billing::UsageReadingDto>("UsageReadingDto");
    t.shape::<ferrazio::billing::UsageTierDto>("UsageTierDto");
    t.shape::<ferrazio::billing::WalletEntryDto>("WalletEntryDto");
    t.shape::<ferrazio::billing::WalletEntryPageDto>("WalletEntryPageDto");
    t.shape::<ferrazio::billing::WalletTopUpDto>("WalletTopUpDto");
    t.shape::<ferrazio::billing::WalletTopUpResponseDto>("WalletTopUpResponseDto");
    t.shape::<ferrazio::billing::AiUsageTotalsDto>("AiUsageTotalsDto");
    t.shape::<ferrazio::billing::BillingPersonType>("BillingPersonType");
    t.shape::<ferrazio::billing::BillingPurchaseMethod>("BillingPurchaseMethod");
    t.shape::<ferrazio::billing::BillingPurchaseStatus>("BillingPurchaseStatus");
    t.shape::<ferrazio::billing::LeadPackPairDto>("LeadPackPairDto");
    t.shape::<ferrazio::billing::LeadPackPurchaseDto>("LeadPackPurchaseDto");
    t.shape::<ferrazio::billing::LeadPackPurchaseResponseDto>("LeadPackPurchaseResponseDto");
    t.shape::<ferrazio::billing::PayerAddressBody>("PayerAddressBody");
    t.shape::<ferrazio::billing::PurchasePayerBody>("PurchasePayerBody");
    t.finish();
}

#[tokio::test]
async fn calls_0() {
    let mut t = Contract::calls().await;
    t.call(
        "POST",
        "/v1/billing/modules/{module_key}/activate",
        "/v1/billing/modules/s%201/activate",
        &[],
        &[],
        |fz| Box::pin(async move { fz.billing().activate_module("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "PUT",
        "/v1/billing/licenses/holders/{person_id}",
        "/v1/billing/licenses/holders/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.billing()
                    .assign_license("s 1", &harness::sample("AssignLicenseBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/billing/modules/{module_key}/deactivate",
        "/v1/billing/modules/s%201/deactivate",
        &[],
        &[],
        |fz| Box::pin(async move { fz.billing().deactivate_module("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/billing/account",
        "/v1/billing/account",
        &[],
        &[],
        |fz| Box::pin(async move { fz.billing().get_account().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/billing/ai-usage",
        "/v1/billing/ai-usage",
        &[
            "from=2026-01-02",
            "to=2026-01-02",
            "timezone=s 1",
            "group=feature",
            "page_size=7",
            "page_token=s 1",
            "cycle=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.billing()
                    .get_ai_usage_breakdown()
                    .from(harness::date())
                    .to(harness::date())
                    .timezone("s 1")
                    .group(ferrazio::billing::AiUsageGroupDto::from("feature"))
                    .page_size(7)
                    .page_token("s 1")
                    .cycle("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/billing/card-key",
        "/v1/billing/card-key",
        &[],
        &[],
        |fz| Box::pin(async move { fz.billing().get_card_key().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/billing/catalog",
        "/v1/billing/catalog",
        &[],
        &[],
        |fz| Box::pin(async move { fz.billing().get_catalog().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/billing/enterprise-trial",
        "/v1/billing/enterprise-trial",
        &[],
        &[],
        |fz| Box::pin(async move { fz.billing().get_enterprise_trial().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/billing/extra-charges/{id}",
        "/v1/billing/extra-charges/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.billing().get_extra_charge("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/billing/invoices/{invoice_id}",
        "/v1/billing/invoices/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.billing().get_invoice("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/billing/support-requests/{id}",
        "/v1/billing/support-requests/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.billing()
                    .get_invoice_support("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/billing/lead-packs/purchases/{purchase_id}",
        "/v1/billing/lead-packs/purchases/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.billing()
                    .get_lead_pack_purchase("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/billing/licenses/purchases/{purchase_id}",
        "/v1/billing/licenses/purchases/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.billing()
                    .get_license_purchase("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/billing/licenses",
        "/v1/billing/licenses",
        &[],
        &[],
        |fz| Box::pin(async move { fz.billing().get_licenses().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/billing/purchases/{purchase_id}",
        "/v1/billing/purchases/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.billing().get_purchase("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/billing/usage/reports",
        "/v1/billing/usage/reports",
        &["period=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.billing()
                    .get_reports_usage()
                    .period("s 1")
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
        "/v1/billing/wallet",
        "/v1/billing/wallet",
        &[],
        &[],
        |fz| Box::pin(async move { fz.billing().get_wallet().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/billing/wallet/top-ups/{top_up_id}",
        "/v1/billing/wallet/top-ups/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.billing().get_wallet_top_up("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/billing/modules",
        "/v1/billing/modules",
        &[],
        &[],
        |fz| Box::pin(async move { fz.billing().list_contracts().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/billing/extra-charges",
        "/v1/billing/extra-charges",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.billing()
                    .list_extra_charges()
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
        "/v1/billing/invoices",
        "/v1/billing/invoices",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.billing()
                    .list_invoices()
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
        "/v1/billing/support-requests",
        "/v1/billing/support-requests",
        &[
            "target_kind=s 1",
            "target_id=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.billing()
                    .list_invoice_support()
                    .target_kind("s 1")
                    .target_id("s 1")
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
        "/v1/billing/licenses/activations",
        "/v1/billing/licenses/activations",
        &["metric=s 1", "period=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.billing()
                    .list_license_activations()
                    .metric("s 1")
                    .period("s 1")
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
        "/v1/billing/licenses/holders",
        "/v1/billing/licenses/holders",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.billing()
                    .list_license_holders()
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
        "/v1/billing/plan-policies",
        "/v1/billing/plan-policies",
        &[],
        &[],
        |fz| Box::pin(async move { fz.billing().list_plan_policies().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/billing/purchases",
        "/v1/billing/purchases",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.billing()
                    .list_purchases()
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
        "/v1/billing/wallet/entries",
        "/v1/billing/wallet/entries",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.billing()
                    .list_wallet_entries()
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
        "/v1/billing/support-requests",
        "/v1/billing/support-requests",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.billing()
                    .open_invoice_support(&harness::sample("OpenInvoiceSupportBody"), "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/billing/extra-charges/{id}/installments/{installment_id}/pay-with-balance",
        "/v1/billing/extra-charges/s%201/installments/s%201/pay-with-balance",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.billing()
                    .pay_extra_charge_with_balance("s 1", "s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/billing/invoices/{invoice_id}/pay",
        "/v1/billing/invoices/s%201/pay",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.billing()
                    .pay_invoice("s 1", &harness::sample("PayInvoiceBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/billing/lead-packs/purchases",
        "/v1/billing/lead-packs/purchases",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.billing()
                    .purchase_lead_packs(&harness::sample("PurchaseLeadPacksBody"))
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
        "/v1/billing/licenses/purchases",
        "/v1/billing/licenses/purchases",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.billing()
                    .purchase_licenses(&harness::sample("PurchaseLicensesBody"))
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
        "/v1/billing/modules/{module_key}/purchase",
        "/v1/billing/modules/s%201/purchase",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.billing()
                    .purchase_module("s 1", &harness::sample("PurchaseModuleBody"))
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
        "/v1/billing/packages/{package_key}/purchase",
        "/v1/billing/packages/s%201/purchase",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.billing()
                    .purchase_package("s 1", &harness::sample("PurchaseModuleBody"))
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
        "/v1/billing/quotes",
        "/v1/billing/quotes",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.billing()
                    .request_quote(&harness::sample("RequestQuoteBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/billing/account/payment-method",
        "/v1/billing/account/payment-method",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.billing()
                    .set_payment_method(&harness::sample("PaymentMethodBody"))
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
        "/v1/billing/plan-policies/{module_key}/{metric}",
        "/v1/billing/plan-policies/s%201/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.billing()
                    .set_plan_policy("s 1", "s 1", &harness::sample("SetPlanPolicyBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/billing/packages/{package_key}/trial",
        "/v1/billing/packages/s%201/trial",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.billing()
                    .start_trial("s 1", &harness::sample("StartTrialBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/billing/wallet/top-ups",
        "/v1/billing/wallet/top-ups",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.billing()
                    .top_up_wallet(&harness::sample("TopUpWalletBody"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}
