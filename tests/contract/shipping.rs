// Gerado por scripts/generate.ts. Não edite.

use crate::harness::{self, Contract};

#[test]
fn types() {
    let mut t = Contract::shapes();
    t.shape::<ferrazio::shipping::CarrierAuthorizationDto>("CarrierAuthorizationDto");
    t.shape::<ferrazio::shipping::CarrierDto>("CarrierDto");
    t.shape::<ferrazio::shipping::CarrierFailureDto>("CarrierFailureDto");
    t.shape::<ferrazio::shipping::CarriersDto>("CarriersDto");
    t.shape::<ferrazio::shipping::CompleteCarrierAuthorizationBody>(
        "CompleteCarrierAuthorizationBody",
    );
    t.shape::<ferrazio::shipping::CreateRateTableBody>("CreateRateTableBody");
    t.shape::<ferrazio::shipping::DeleteRateTableDto>("DeleteRateTableDto");
    t.shape::<ferrazio::shipping::DisconnectCarrierDto>("DisconnectCarrierDto");
    t.shape::<ferrazio::shipping::PackageBody>("PackageBody");
    t.shape::<ferrazio::shipping::QuoteDto>("QuoteDto");
    t.shape::<ferrazio::shipping::QuoteOptionDto>("QuoteOptionDto");
    t.shape::<ferrazio::shipping::QuoteShipmentBody>("QuoteShipmentBody");
    t.shape::<ferrazio::shipping::RateBandBody>("RateBandBody");
    t.shape::<ferrazio::shipping::RateBandDto>("RateBandDto");
    t.shape::<ferrazio::shipping::RateTableDto>("RateTableDto");
    t.shape::<ferrazio::shipping::RateTablesPageDto>("RateTablesPageDto");
    t.shape::<ferrazio::shipping::ReplaceRateBandsBody>("ReplaceRateBandsBody");
    t.shape::<ferrazio::shipping::ShippingCarrierStatus>("ShippingCarrierStatus");
    t.shape::<ferrazio::shipping::UpdateRateTableBody>("UpdateRateTableBody");
    t.finish();
}

#[tokio::test]
async fn calls_0() {
    let mut t = Contract::calls().await;
    t.call(
        "POST",
        "/v1/shipping/carriers/{code}/authorize/complete",
        "/v1/shipping/carriers/s%201/authorize/complete",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.shipping()
                    .carriers()
                    .complete_carrier_authorization(
                        "s 1",
                        &harness::sample("CompleteCarrierAuthorizationBody"),
                    )
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/shipping/carriers/{code}",
        "/v1/shipping/carriers/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.shipping()
                    .carriers()
                    .disconnect_carrier("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/shipping/carriers",
        "/v1/shipping/carriers",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.shipping()
                    .carriers()
                    .list_carriers()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/shipping/carriers/{code}/authorize",
        "/v1/shipping/carriers/s%201/authorize",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.shipping()
                    .carriers()
                    .start_carrier_authorization("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/shipping/quotes/{id}/options/{option_id}/choose",
        "/v1/shipping/quotes/s%201/options/s%201/choose",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.shipping()
                    .quotes()
                    .choose_quote_option("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/shipping/quotes/{id}",
        "/v1/shipping/quotes/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.shipping()
                    .quotes()
                    .get_quote("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/shipping/quotes",
        "/v1/shipping/quotes",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.shipping()
                    .quotes()
                    .quote_shipment(&harness::sample("QuoteShipmentBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/shipping/rate-tables",
        "/v1/shipping/rate-tables",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.shipping()
                    .rate_tables()
                    .create_rate_table(&harness::sample("CreateRateTableBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/shipping/rate-tables/{id}",
        "/v1/shipping/rate-tables/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.shipping()
                    .rate_tables()
                    .delete_rate_table("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/shipping/rate-tables/{id}",
        "/v1/shipping/rate-tables/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.shipping()
                    .rate_tables()
                    .get_rate_table("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/shipping/rate-tables",
        "/v1/shipping/rate-tables",
        &["include_inactive=true", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.shipping()
                    .rate_tables()
                    .list_rate_tables()
                    .include_inactive(true)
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
        "/v1/shipping/rate-tables/{id}/bands",
        "/v1/shipping/rate-tables/s%201/bands",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.shipping()
                    .rate_tables()
                    .replace_rate_bands("s 1", &harness::sample("ReplaceRateBandsBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/shipping/rate-tables/{id}",
        "/v1/shipping/rate-tables/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.shipping()
                    .rate_tables()
                    .update_rate_table("s 1", &harness::sample("UpdateRateTableBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}
