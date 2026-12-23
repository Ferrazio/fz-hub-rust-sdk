// Gerado por scripts/generate.ts. Não edite.

use crate::harness::{self, Contract};

#[test]
fn types() {
    let mut t = Contract::shapes();
    t.shape::<ferrazio::mailer::AccountTemplateDto>("AccountTemplateDto");
    t.shape::<ferrazio::mailer::AccountTemplatesListDto>("AccountTemplatesListDto");
    t.shape::<ferrazio::mailer::ActivateStandardTemplateVersionBody>(
        "ActivateStandardTemplateVersionBody",
    );
    t.shape::<ferrazio::mailer::ActivateStandardTemplateVersionDto>(
        "ActivateStandardTemplateVersionDto",
    );
    t.shape::<ferrazio::mailer::AddEmailSuppressionBody>("AddEmailSuppressionBody");
    t.shape::<ferrazio::mailer::CreateTemplateBody>("CreateTemplateBody");
    t.shape::<ferrazio::mailer::DeleteSenderConfigResultDto>("DeleteSenderConfigResultDto");
    t.shape::<ferrazio::mailer::DeleteTemplateResultDto>("DeleteTemplateResultDto");
    t.shape::<ferrazio::mailer::DeliveriesListDto>("DeliveriesListDto");
    t.shape::<ferrazio::mailer::DeliveryDto>("DeliveryDto");
    t.shape::<ferrazio::mailer::EmailQueuedDto>("EmailQueuedDto");
    t.shape::<ferrazio::mailer::EmailReadinessDto>("EmailReadinessDto");
    t.shape::<ferrazio::mailer::EmailSuppressionDto>("EmailSuppressionDto");
    t.shape::<ferrazio::mailer::EmailSuppressionsListDto>("EmailSuppressionsListDto");
    t.shape::<ferrazio::mailer::GetSenderConfigDto>("GetSenderConfigDto");
    t.shape::<ferrazio::mailer::ListSenderConfigsDto>("ListSenderConfigsDto");
    t.shape::<ferrazio::mailer::MailerDeliveryStatus>("MailerDeliveryStatus");
    t.shape::<ferrazio::mailer::MailerMailgunRegion>("MailerMailgunRegion");
    t.shape::<ferrazio::mailer::MailerReadinessReason>("MailerReadinessReason");
    t.shape::<ferrazio::mailer::MailerScope>("MailerScope");
    t.shape::<ferrazio::mailer::MailerSenderProvider>("MailerSenderProvider");
    t.shape::<ferrazio::mailer::MailerSmtpTls>("MailerSmtpTls");
    t.shape::<ferrazio::mailer::MailerStandardCategory>("MailerStandardCategory");
    t.shape::<ferrazio::mailer::MailerStandardVariableKind>("MailerStandardVariableKind");
    t.shape::<ferrazio::mailer::PreviewResultDto>("PreviewResultDto");
    t.shape::<ferrazio::mailer::PreviewTemplateBody>("PreviewTemplateBody");
    t.shape::<ferrazio::mailer::RemoveEmailSuppressionResultDto>("RemoveEmailSuppressionResultDto");
    t.shape::<ferrazio::mailer::SaveStandardTemplateVersionBody>("SaveStandardTemplateVersionBody");
    t.shape::<ferrazio::mailer::SendEmailBody>("SendEmailBody");
    t.shape::<ferrazio::mailer::SendTestBody>("SendTestBody");
    t.shape::<ferrazio::mailer::SendTestResultDto>("SendTestResultDto");
    t.shape::<ferrazio::mailer::SenderConfigDto>("SenderConfigDto");
    t.shape::<ferrazio::mailer::SetSenderConfigBody>("SetSenderConfigBody");
    t.shape::<ferrazio::mailer::StandardTemplateKeyDto>("StandardTemplateKeyDto");
    t.shape::<ferrazio::mailer::StandardTemplateVariableDto>("StandardTemplateVariableDto");
    t.shape::<ferrazio::mailer::StandardTemplateVersionDto>("StandardTemplateVersionDto");
    t.shape::<ferrazio::mailer::StandardTemplateVersionsListDto>("StandardTemplateVersionsListDto");
    t.shape::<ferrazio::mailer::StandardTemplatesListDto>("StandardTemplatesListDto");
    t.shape::<ferrazio::mailer::TemplateDto>("TemplateDto");
    t.shape::<ferrazio::mailer::TemplatesListDto>("TemplatesListDto");
    t.shape::<ferrazio::mailer::UpdateTemplateBody>("UpdateTemplateBody");
    t.finish();
}

#[tokio::test]
async fn calls_0() {
    let mut t = Contract::calls().await;
    t.call(
        "GET",
        "/v1/mailer/deliveries",
        "/v1/mailer/deliveries",
        &[
            "template_key=s 1",
            "recipient=s 1",
            "status=s 1",
            "created_from=s 1",
            "created_to=s 1",
            "send_id=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.mailer()
                    .deliveries()
                    .list()
                    .template_key("s 1")
                    .recipient("s 1")
                    .status("s 1")
                    .created_from("s 1")
                    .created_to("s 1")
                    .send_id("s 1")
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
        "/v1/mailer/emails/readiness",
        "/v1/mailer/emails/readiness",
        &["sender_key=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.mailer()
                    .emails()
                    .readiness()
                    .sender_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/mailer/emails",
        "/v1/mailer/emails",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.mailer()
                    .emails()
                    .send(&harness::sample("SendEmailBody"))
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
        "/v1/mailer/senders/{sender_key}",
        "/v1/mailer/senders/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.mailer()
                    .sender_config()
                    .delete_by_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/mailer/sender-config",
        "/v1/mailer/sender-config",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.mailer()
                    .sender_config()
                    .delete_one()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/mailer/senders/{sender_key}",
        "/v1/mailer/senders/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.mailer()
                    .sender_config()
                    .get_by_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/mailer/sender-config",
        "/v1/mailer/sender-config",
        &[],
        &[],
        |fz| Box::pin(async move { fz.mailer().sender_config().get_one().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/mailer/senders",
        "/v1/mailer/senders",
        &[],
        &[],
        |fz| Box::pin(async move { fz.mailer().sender_config().list().send().await.map(drop) }),
    )
    .await;
    t.call(
        "PUT",
        "/v1/mailer/sender-config",
        "/v1/mailer/sender-config",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.mailer()
                    .sender_config()
                    .set(&harness::sample("SetSenderConfigBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/mailer/senders/{sender_key}",
        "/v1/mailer/senders/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.mailer()
                    .sender_config()
                    .set_by_key("s 1", &harness::sample("SetSenderConfigBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/mailer/suppressions",
        "/v1/mailer/suppressions",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.mailer()
                    .suppressions()
                    .add(&harness::sample("AddEmailSuppressionBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/mailer/suppressions",
        "/v1/mailer/suppressions",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.mailer()
                    .suppressions()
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
        "DELETE",
        "/v1/mailer/suppressions/{email}",
        "/v1/mailer/suppressions/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.mailer()
                    .suppressions()
                    .remove("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/mailer/templates",
        "/v1/mailer/templates",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.mailer()
                    .templates()
                    .create(&harness::sample("CreateTemplateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/mailer/templates/{id}",
        "/v1/mailer/templates/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.mailer()
                    .templates()
                    .delete_one("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/mailer/templates/{id}",
        "/v1/mailer/templates/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.mailer()
                    .templates()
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
        "/v1/mailer/templates",
        "/v1/mailer/templates",
        &[
            "organization_id=s 1",
            "page_size=7",
            "page_token=s 1",
            "summary=true",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.mailer()
                    .templates()
                    .list()
                    .organization_id("s 1")
                    .page_size(7)
                    .page_token("s 1")
                    .summary(true)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/mailer/account-templates",
        "/v1/mailer/account-templates",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.mailer()
                    .templates()
                    .list_account()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/mailer/templates/preview",
        "/v1/mailer/templates/preview",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.mailer()
                    .templates()
                    .preview(&harness::sample("PreviewTemplateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/mailer/templates/{key}/test",
        "/v1/mailer/templates/s%201/test",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.mailer()
                    .templates()
                    .send_test("s 1", &harness::sample("SendTestBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/mailer/standard-templates",
        "/v1/mailer/standard-templates",
        &["organization_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.mailer()
                    .templates()
                    .standard_list()
                    .organization_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/mailer/standard-templates/{key}/versions/{version}/activate",
        "/v1/mailer/standard-templates/s%201/versions/7/activate",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.mailer()
                    .templates()
                    .standard_version_activate(
                        "s 1",
                        7,
                        &harness::sample("ActivateStandardTemplateVersionBody"),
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
        "/v1/mailer/standard-templates/{key}/versions",
        "/v1/mailer/standard-templates/s%201/versions",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.mailer()
                    .templates()
                    .standard_version_save(
                        "s 1",
                        &harness::sample("SaveStandardTemplateVersionBody"),
                    )
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/mailer/standard-templates/{key}/versions",
        "/v1/mailer/standard-templates/s%201/versions",
        &["organization_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.mailer()
                    .templates()
                    .standard_versions_list("s 1")
                    .organization_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/mailer/templates/{id}",
        "/v1/mailer/templates/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.mailer()
                    .templates()
                    .update("s 1", &harness::sample("UpdateTemplateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}
