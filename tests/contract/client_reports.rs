// Gerado por scripts/generate.ts. Não edite.

use crate::harness::{self, Contract};

#[test]
fn types() {
    let mut t = Contract::shapes();
    t.shape::<ferrazio::client_reports::ClientReport>("ClientReport");
    t.shape::<ferrazio::client_reports::ClientReportApp>("ClientReportApp");
    t.shape::<ferrazio::client_reports::ClientReportCrumb>("ClientReportCrumb");
    t.shape::<ferrazio::client_reports::ClientReportsBody>("ClientReportsBody");
    t.shape::<ferrazio::client_reports::CrumbKind>("CrumbKind");
    t.shape::<ferrazio::client_reports::CrumbMethod>("CrumbMethod");
    t.shape::<ferrazio::client_reports::ReportKind>("ReportKind");
    t.shape::<ferrazio::client_reports::ReportSource>("ReportSource");
    t.finish();
}

#[tokio::test]
async fn calls_0() {
    let mut t = Contract::calls().await;
    t.call(
        "POST",
        "/v1/client-reports",
        "/v1/client-reports",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.client_reports()
                    .submit_client_reports(&harness::sample("ClientReportsBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}
