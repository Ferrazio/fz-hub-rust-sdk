// Gerado por scripts/generate.ts. Não edite.

use crate::harness::{self, Contract};

#[test]
fn types() {
    let mut t = Contract::shapes();
    t.shape::<ferrazio::support::OnBehalfReportBody>("OnBehalfReportBody");
    t.shape::<ferrazio::support::OnBehalfTicketDto>("OnBehalfTicketDto");
    t.shape::<ferrazio::support::ReplyBody>("ReplyBody");
    t.shape::<ferrazio::support::SupportMessageAuthor>("SupportMessageAuthor");
    t.shape::<ferrazio::support::SupportTicketStatus>("SupportTicketStatus");
    t.shape::<ferrazio::support::TicketDto>("TicketDto");
    t.shape::<ferrazio::support::TicketMessageDto>("TicketMessageDto");
    t.shape::<ferrazio::support::TicketPageDto>("TicketPageDto");
    t.finish();
}

#[tokio::test]
async fn calls_0() {
    let mut t = Contract::calls().await;
    t.call(
        "GET",
        "/v1/support/incidents/{code}",
        "/v1/support/incidents/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.support().get_by_incident("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/support/tickets/on-behalf/{ticket_id}",
        "/v1/support/tickets/on-behalf/s%201",
        &["user_id=s 1", "organization_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.support()
                    .get_on_behalf("s 1", "s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/support/tickets/{id}",
        "/v1/support/tickets/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.support().get_ticket("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/support/tickets",
        "/v1/support/tickets",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.support()
                    .list_tickets()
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
        "/v1/support/tickets/{id}/messages",
        "/v1/support/tickets/s%201/messages",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.support()
                    .reply("s 1", &harness::sample("ReplyBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/support/tickets/on-behalf",
        "/v1/support/tickets/on-behalf",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.support()
                    .report_on_behalf(&harness::sample("OnBehalfReportBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}
