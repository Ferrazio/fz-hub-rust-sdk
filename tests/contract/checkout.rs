// Gerado por scripts/generate.ts. Não edite.

use crate::harness::{self, Contract};

#[test]
fn types() {
    let mut t = Contract::shapes();
    t.shape::<ferrazio::checkout::CaptureLeadBody>("CaptureLeadBody");
    t.shape::<ferrazio::checkout::CardKeyBody>("CardKeyBody");
    t.shape::<ferrazio::checkout::CheckoutAppearanceDto>("CheckoutAppearanceDto");
    t.shape::<ferrazio::checkout::CheckoutAppearanceSettingDto>("CheckoutAppearanceSettingDto");
    t.shape::<ferrazio::checkout::CheckoutAppearanceTokensBody>("CheckoutAppearanceTokensBody");
    t.shape::<ferrazio::checkout::CheckoutAppearanceTokensDto>("CheckoutAppearanceTokensDto");
    t.shape::<ferrazio::checkout::CheckoutBackground>("CheckoutBackground");
    t.shape::<ferrazio::checkout::CheckoutButtonRadius>("CheckoutButtonRadius");
    t.shape::<ferrazio::checkout::CheckoutButtonText>("CheckoutButtonText");
    t.shape::<ferrazio::checkout::CheckoutCardBody>("CheckoutCardBody");
    t.shape::<ferrazio::checkout::CheckoutCardOperation>("CheckoutCardOperation");
    t.shape::<ferrazio::checkout::CheckoutCodeChannel>("CheckoutCodeChannel");
    t.shape::<ferrazio::checkout::CheckoutCorners>("CheckoutCorners");
    t.shape::<ferrazio::checkout::CheckoutCouponScope>("CheckoutCouponScope");
    t.shape::<ferrazio::checkout::CheckoutCreatePublishableKeyBody>(
        "CheckoutCreatePublishableKeyBody",
    );
    t.shape::<ferrazio::checkout::CheckoutCryptoAsset>("CheckoutCryptoAsset");
    t.shape::<ferrazio::checkout::CheckoutCryptoProgress>("CheckoutCryptoProgress");
    t.shape::<ferrazio::checkout::CheckoutDto>("CheckoutDto");
    t.shape::<ferrazio::checkout::CheckoutFirstCycleKind>("CheckoutFirstCycleKind");
    t.shape::<ferrazio::checkout::CheckoutFont>("CheckoutFont");
    t.shape::<ferrazio::checkout::CheckoutFormFieldBody>("CheckoutFormFieldBody");
    t.shape::<ferrazio::checkout::CheckoutFormFieldDto>("CheckoutFormFieldDto");
    t.shape::<ferrazio::checkout::CheckoutFrequency>("CheckoutFrequency");
    t.shape::<ferrazio::checkout::CheckoutInstallmentOptionDto>("CheckoutInstallmentOptionDto");
    t.shape::<ferrazio::checkout::CheckoutInstallmentQuoteDto>("CheckoutInstallmentQuoteDto");
    t.shape::<ferrazio::checkout::CheckoutItemDto>("CheckoutItemDto");
    t.shape::<ferrazio::checkout::CheckoutItemNature>("CheckoutItemNature");
    t.shape::<ferrazio::checkout::CheckoutLayout>("CheckoutLayout");
    t.shape::<ferrazio::checkout::CheckoutLimitedBy>("CheckoutLimitedBy");
    t.shape::<ferrazio::checkout::CheckoutListEntryDto>("CheckoutListEntryDto");
    t.shape::<ferrazio::checkout::CheckoutLogoDto>("CheckoutLogoDto");
    t.shape::<ferrazio::checkout::CheckoutMethodName>("CheckoutMethodName");
    t.shape::<ferrazio::checkout::CheckoutMethodOfferDto>("CheckoutMethodOfferDto");
    t.shape::<ferrazio::checkout::CheckoutMode>("CheckoutMode");
    t.shape::<ferrazio::checkout::CheckoutPalette>("CheckoutPalette");
    t.shape::<ferrazio::checkout::CheckoutPaymentOfferDto>("CheckoutPaymentOfferDto");
    t.shape::<ferrazio::checkout::CheckoutProjectionState>("CheckoutProjectionState");
    t.shape::<ferrazio::checkout::CheckoutPublishableKeyDto>("CheckoutPublishableKeyDto");
    t.shape::<ferrazio::checkout::CheckoutPublishableKeyListDto>("CheckoutPublishableKeyListDto");
    t.shape::<ferrazio::checkout::CheckoutReturnBody>("CheckoutReturnBody");
    t.shape::<ferrazio::checkout::CheckoutReturnDto>("CheckoutReturnDto");
    t.shape::<ferrazio::checkout::CheckoutReturnStatus>("CheckoutReturnStatus");
    t.shape::<ferrazio::checkout::CheckoutSessionBody>("CheckoutSessionBody");
    t.shape::<ferrazio::checkout::CheckoutSessionDto>("CheckoutSessionDto");
    t.shape::<ferrazio::checkout::CheckoutShippingBody>("CheckoutShippingBody");
    t.shape::<ferrazio::checkout::CheckoutShippingDto>("CheckoutShippingDto");
    t.shape::<ferrazio::checkout::CheckoutSpacing>("CheckoutSpacing");
    t.shape::<ferrazio::checkout::CheckoutStatus>("CheckoutStatus");
    t.shape::<ferrazio::checkout::CheckoutTermsDto>("CheckoutTermsDto");
    t.shape::<ferrazio::checkout::CheckoutTermsListDto>("CheckoutTermsListDto");
    t.shape::<ferrazio::checkout::CheckoutTermsViewDto>("CheckoutTermsViewDto");
    t.shape::<ferrazio::checkout::CheckoutTrackingDto>("CheckoutTrackingDto");
    t.shape::<ferrazio::checkout::CheckoutWebhookEvent>("CheckoutWebhookEvent");
    t.shape::<ferrazio::checkout::CheckoutsPageDto>("CheckoutsPageDto");
    t.shape::<ferrazio::checkout::ChooseShippingBody>("ChooseShippingBody");
    t.shape::<ferrazio::checkout::CodeChannelDto>("CodeChannelDto");
    t.shape::<ferrazio::checkout::CouponPreviewDto>("CouponPreviewDto");
    t.shape::<ferrazio::checkout::CreateCheckoutBody>("CreateCheckoutBody");
    t.shape::<ferrazio::checkout::CreateCheckoutItemBody>("CreateCheckoutItemBody");
    t.shape::<ferrazio::checkout::CreateCheckoutTermsBody>("CreateCheckoutTermsBody");
    t.shape::<ferrazio::checkout::CreateWebhookEndpointBody>("CreateWebhookEndpointBody");
    t.shape::<ferrazio::checkout::ExchangedSessionDto>("ExchangedSessionDto");
    t.shape::<ferrazio::checkout::HandoffTicketDto>("HandoffTicketDto");
    t.shape::<ferrazio::checkout::HostConfigDto>("HostConfigDto");
    t.shape::<ferrazio::checkout::IdentifiedSessionDto>("IdentifiedSessionDto");
    t.shape::<ferrazio::checkout::IdentifyBody>("IdentifyBody");
    t.shape::<ferrazio::checkout::PayPublicCheckoutBody>("PayPublicCheckoutBody");
    t.shape::<ferrazio::checkout::PayerRegistrationBody>("PayerRegistrationBody");
    t.shape::<ferrazio::checkout::PreviewCouponBody>("PreviewCouponBody");
    t.shape::<ferrazio::checkout::PublicCheckoutBumpDto>("PublicCheckoutBumpDto");
    t.shape::<ferrazio::checkout::PublicCheckoutCryptoDto>("PublicCheckoutCryptoDto");
    t.shape::<ferrazio::checkout::PublicCheckoutDto>("PublicCheckoutDto");
    t.shape::<ferrazio::checkout::PublicCheckoutInstrumentDto>("PublicCheckoutInstrumentDto");
    t.shape::<ferrazio::checkout::PublicCheckoutItemDto>("PublicCheckoutItemDto");
    t.shape::<ferrazio::checkout::PublicCheckoutStatus>("PublicCheckoutStatus");
    t.shape::<ferrazio::checkout::PublicPayerDto>("PublicPayerDto");
    t.shape::<ferrazio::checkout::PublicRecurrenceDto>("PublicRecurrenceDto");
    t.shape::<ferrazio::checkout::PublicShippingDto>("PublicShippingDto");
    t.shape::<ferrazio::checkout::PublishableKeyCreatedDto>("PublishableKeyCreatedDto");
    t.shape::<ferrazio::checkout::PublishableKeyMode>("PublishableKeyMode");
    t.shape::<ferrazio::checkout::QuoteInstallmentsBody>("QuoteInstallmentsBody");
    t.shape::<ferrazio::checkout::QuoteShippingBody>("QuoteShippingBody");
    t.shape::<ferrazio::checkout::RegisterDomainBody>("RegisterDomainBody");
    t.shape::<ferrazio::checkout::ReportClientErrorBody>("ReportClientErrorBody");
    t.shape::<ferrazio::checkout::RetryProjectionBody>("RetryProjectionBody");
    t.shape::<ferrazio::checkout::ReturnSecretRotatedDto>("ReturnSecretRotatedDto");
    t.shape::<ferrazio::checkout::ReturnSecretStatusDto>("ReturnSecretStatusDto");
    t.shape::<ferrazio::checkout::RevokeCheckoutBody>("RevokeCheckoutBody");
    t.shape::<ferrazio::checkout::SavedFormBody>("SavedFormBody");
    t.shape::<ferrazio::checkout::SavedFormDto>("SavedFormDto");
    t.shape::<ferrazio::checkout::SavedFormListDto>("SavedFormListDto");
    t.shape::<ferrazio::checkout::SetCheckoutAppearanceBody>("SetCheckoutAppearanceBody");
    t.shape::<ferrazio::checkout::SetCheckoutLogoBody>("SetCheckoutLogoBody");
    t.shape::<ferrazio::checkout::SetCheckoutTrackingBody>("SetCheckoutTrackingBody");
    t.shape::<ferrazio::checkout::SetCodeChannelBody>("SetCodeChannelBody");
    t.shape::<ferrazio::checkout::ShippingOptionDto>("ShippingOptionDto");
    t.shape::<ferrazio::checkout::ShippingQuoteDto>("ShippingQuoteDto");
    t.shape::<ferrazio::checkout::StuckProjectionDto>("StuckProjectionDto");
    t.shape::<ferrazio::checkout::StuckProjectionLineDto>("StuckProjectionLineDto");
    t.shape::<ferrazio::checkout::StuckProjectionsPageDto>("StuckProjectionsPageDto");
    t.shape::<ferrazio::checkout::TenantDomainCheckDto>("TenantDomainCheckDto");
    t.shape::<ferrazio::checkout::TenantDomainCheckOutcome>("TenantDomainCheckOutcome");
    t.shape::<ferrazio::checkout::TenantDomainDto>("TenantDomainDto");
    t.shape::<ferrazio::checkout::TenantDomainListDto>("TenantDomainListDto");
    t.shape::<ferrazio::checkout::TlsAllowDto>("TlsAllowDto");
    t.shape::<ferrazio::checkout::UpdateCheckoutTermsBody>("UpdateCheckoutTermsBody");
    t.shape::<ferrazio::checkout::VerifyIdentityBody>("VerifyIdentityBody");
    t.shape::<ferrazio::checkout::WebhookEndpointCreatedDto>("WebhookEndpointCreatedDto");
    t.shape::<ferrazio::checkout::WebhookEndpointDto>("WebhookEndpointDto");
    t.shape::<ferrazio::checkout::WebhookEndpointListDto>("WebhookEndpointListDto");
    t.shape::<ferrazio::checkout::CardChallengeDto>("CardChallengeDto");
    t.shape::<ferrazio::checkout::CheckoutCardKeyDto>("CheckoutCardKeyDto");
    t.shape::<ferrazio::checkout::IssueSandboxCardTokenBody>("IssueSandboxCardTokenBody");
    t.shape::<ferrazio::checkout::PaySandboxScenario>("PaySandboxScenario");
    t.shape::<ferrazio::checkout::PowChallengeDto>("PowChallengeDto");
    t.shape::<ferrazio::checkout::PowSolutionBody>("PowSolutionBody");
    t.shape::<ferrazio::checkout::SandboxCardTokenDto>("SandboxCardTokenDto");
    t.finish();
}

#[tokio::test]
async fn calls_0() {
    let mut t = Contract::calls().await;
    t.call(
        "DELETE",
        "/v1/checkout/terms/{id}",
        "/v1/checkout/terms/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .archive_checkout_terms("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/checkout/public/checkouts/{token}/lead",
        "/v1/checkout/public/checkouts/s%201/lead",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .capture_lead_public("s 1", &harness::sample("CaptureLeadBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/checkout/public/checkouts/{token}/card-key",
        "/v1/checkout/public/checkouts/s%201/card-key",
        &[],
        &[],
        |fz| Box::pin(async move { fz.checkout().card_key_public("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/checkout/public/checkouts/{token}/card-key",
        "/v1/checkout/public/checkouts/s%201/card-key",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .card_key_routed_public("s 1", &harness::sample("CardKeyBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/checkout/public/tls-allow",
        "/v1/checkout/public/tls-allow",
        &["domain=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .check_tls_allowed("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/checkout/public/checkouts/{token}/shipping/choice",
        "/v1/checkout/public/checkouts/s%201/shipping/choice",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .choose_shipping_public("s 1", &harness::sample("ChooseShippingBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/checkout/appearance",
        "/v1/checkout/appearance",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .clear_checkout_appearance()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/checkout/appearance/logo",
        "/v1/checkout/appearance/logo",
        &[],
        &[],
        |fz| Box::pin(async move { fz.checkout().clear_checkout_logo().send().await.map(drop) }),
    )
    .await;
    t.call(
        "DELETE",
        "/v1/checkout/appearance/tracking",
        "/v1/checkout/appearance/tracking",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .clear_checkout_tracking()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/checkout/checkouts",
        "/v1/checkout/checkouts",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .create(&harness::sample("CreateCheckoutBody"))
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
        "/v1/checkout/terms",
        "/v1/checkout/terms",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .create_checkout_terms(&harness::sample("CreateCheckoutTermsBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/checkout/publishable-keys",
        "/v1/checkout/publishable-keys",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .create_publishable_key(&harness::sample("CheckoutCreatePublishableKeyBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/checkout/forms",
        "/v1/checkout/forms",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .create_saved_form(&harness::sample("SavedFormBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/checkout/webhooks",
        "/v1/checkout/webhooks",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .create_webhook_endpoint(&harness::sample("CreateWebhookEndpointBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/checkout/forms/{id}",
        "/v1/checkout/forms/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .delete_saved_form("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/checkout/webhooks/{id}",
        "/v1/checkout/webhooks/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .delete_webhook_endpoint("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/checkout/handoff/{ticket}",
        "/v1/checkout/handoff/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .exchange_handoff_ticket("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/checkout/appearance",
        "/v1/checkout/appearance",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .get_checkout_appearance()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/checkout/code-channel",
        "/v1/checkout/code-channel",
        &[],
        &[],
        |fz| Box::pin(async move { fz.checkout().get_code_channel().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/checkout/public/host-config",
        "/v1/checkout/public/host-config",
        &["host=s 1"],
        &[],
        |fz| Box::pin(async move { fz.checkout().get_host_config("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/checkout/checkouts/{id}",
        "/v1/checkout/checkouts/s%201",
        &["organization_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .get_one("s 1")
                    .organization_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/checkout/return-secret",
        "/v1/checkout/return-secret",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .get_return_secret_status()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/checkout/forms/{id}",
        "/v1/checkout/forms/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.checkout().get_saved_form("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/checkout/public/checkouts/{token}/identify",
        "/v1/checkout/public/checkouts/s%201/identify",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .identify_public("s 1", &harness::sample("IdentifyBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/checkout/checkouts/{id}/handoff-ticket",
        "/v1/checkout/checkouts/s%201/handoff-ticket",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .issue_handoff_ticket("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/checkout/public/challenge",
        "/v1/checkout/public/challenge",
        &[],
        &[],
        |fz| Box::pin(async move { fz.checkout().issue_pow_challenge().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/checkout/checkouts",
        "/v1/checkout/checkouts",
        &[
            "page_size=7",
            "page_token=s 1",
            "status=s 1",
            "organization_id=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .list()
                    .page_size(7)
                    .page_token("s 1")
                    .status("s 1")
                    .organization_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/checkout/terms",
        "/v1/checkout/terms",
        &[],
        &[],
        |fz| Box::pin(async move { fz.checkout().list_checkout_terms().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/checkout/publishable-keys",
        "/v1/checkout/publishable-keys",
        &[],
        &[],
        |fz| Box::pin(async move { fz.checkout().list_publishable_keys().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/checkout/forms",
        "/v1/checkout/forms",
        &[],
        &[],
        |fz| Box::pin(async move { fz.checkout().list_saved_forms().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/checkout/projections/stuck",
        "/v1/checkout/projections/stuck",
        &["page_size=7", "page_token=s 1", "organization_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .list_stuck_projections()
                    .page_size(7)
                    .page_token("s 1")
                    .organization_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/checkout/domains",
        "/v1/checkout/domains",
        &[],
        &[],
        |fz| Box::pin(async move { fz.checkout().list_tenant_domains().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/checkout/webhooks",
        "/v1/checkout/webhooks",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .list_webhook_endpoints()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/checkout/public/checkouts/{token}/pay",
        "/v1/checkout/public/checkouts/s%201/pay",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .pay_public("s 1", &harness::sample("PayPublicCheckoutBody"))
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
        "/v1/checkout/public/checkouts/{token}/coupon",
        "/v1/checkout/public/checkouts/s%201/coupon",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .preview_coupon_public("s 1", &harness::sample("PreviewCouponBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/checkout/public/checkouts/{token}/installments",
        "/v1/checkout/public/checkouts/s%201/installments",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .quote_installments_public("s 1", &harness::sample("QuoteInstallmentsBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/checkout/public/checkouts/{token}/payment-offer",
        "/v1/checkout/public/checkouts/s%201/payment-offer",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .quote_payment_offer_public("s 1", &harness::sample("QuoteInstallmentsBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/checkout/public/checkouts/{token}/shipping/quotes",
        "/v1/checkout/public/checkouts/s%201/shipping/quotes",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .quote_shipping_public("s 1", &harness::sample("QuoteShippingBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/checkout/domains",
        "/v1/checkout/domains",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .register_tenant_domain(&harness::sample("RegisterDomainBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/checkout/domains/{id}",
        "/v1/checkout/domains/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .remove_tenant_domain("s 1")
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
        "POST",
        "/v1/checkout/public/checkouts/{token}/client-errors",
        "/v1/checkout/public/checkouts/s%201/client-errors",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .report_client_error_public("s 1", &harness::sample("ReportClientErrorBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/checkout/public/sessions",
        "/v1/checkout/public/sessions",
        &[],
        &["origin"],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .resolve_checkout_session(&harness::sample("CheckoutSessionBody"), "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/checkout/public/checkouts/{token}",
        "/v1/checkout/public/checkouts/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.checkout().resolve_public("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/checkout/projections/{id}/retry",
        "/v1/checkout/projections/s%201/retry",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .retry_projection("s 1", &harness::sample("RetryProjectionBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/checkout/checkouts/{id}/revoke",
        "/v1/checkout/checkouts/s%201/revoke",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .revoke("s 1", &harness::sample("RevokeCheckoutBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/checkout/publishable-keys/{id}/revoke",
        "/v1/checkout/publishable-keys/s%201/revoke",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .revoke_publishable_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/checkout/return-secret/rotate",
        "/v1/checkout/return-secret/rotate",
        &[],
        &[],
        |fz| Box::pin(async move { fz.checkout().rotate_return_secret().send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/checkout/public/checkouts/{token}/sandbox-card-token",
        "/v1/checkout/public/checkouts/s%201/sandbox-card-token",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .sandbox_card_token_public("s 1", &harness::sample("IssueSandboxCardTokenBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/checkout/appearance",
        "/v1/checkout/appearance",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .set_checkout_appearance(&harness::sample("SetCheckoutAppearanceBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/checkout/appearance/logo",
        "/v1/checkout/appearance/logo",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .set_checkout_logo(&harness::sample("SetCheckoutLogoBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/checkout/appearance/tracking",
        "/v1/checkout/appearance/tracking",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .set_checkout_tracking(&harness::sample("SetCheckoutTrackingBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/checkout/code-channel",
        "/v1/checkout/code-channel",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .set_code_channel(&harness::sample("SetCodeChannelBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/checkout/terms/{id}/default",
        "/v1/checkout/terms/s%201/default",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .set_default_checkout_terms("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/checkout/public/checkouts/{token}/return",
        "/v1/checkout/public/checkouts/s%201/return",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .sign_checkout_return("s 1", &harness::sample("CheckoutReturnBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/checkout/terms/{id}",
        "/v1/checkout/terms/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .update_checkout_terms("s 1", &harness::sample("UpdateCheckoutTermsBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/checkout/forms/{id}",
        "/v1/checkout/forms/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .update_saved_form("s 1", &harness::sample("SavedFormBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/checkout/public/checkouts/{token}/identify/verify",
        "/v1/checkout/public/checkouts/s%201/identify/verify",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .verify_identity_public("s 1", &harness::sample("VerifyIdentityBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/checkout/domains/{id}/verify",
        "/v1/checkout/domains/s%201/verify",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.checkout()
                    .verify_tenant_domain("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}
