// Gerado por scripts/generate.ts. Não edite.

use crate::harness::{self, Contract};

#[test]
fn types() {
    let mut t = Contract::shapes();
    t.shape::<ferrazio::reports::AlertFilterDto>("AlertFilterDto");
    t.shape::<ferrazio::reports::AlertRuleDto>("AlertRuleDto");
    t.shape::<ferrazio::reports::AlertRuleListDto>("AlertRuleListDto");
    t.shape::<ferrazio::reports::DeleteSavedReportDto>("DeleteSavedReportDto");
    t.shape::<ferrazio::reports::EnqueueReportBody>("EnqueueReportBody");
    t.shape::<ferrazio::reports::OutputColumnDto>("OutputColumnDto");
    t.shape::<ferrazio::reports::ReportFailureCode>("ReportFailureCode");
    t.shape::<ferrazio::reports::ReportJobDto>("ReportJobDto");
    t.shape::<ferrazio::reports::ReportJobPageDto>("ReportJobPageDto");
    t.shape::<ferrazio::reports::ReportPreviewDto>("ReportPreviewDto");
    t.shape::<ferrazio::reports::ReportSpecDto>("ReportSpecDto");
    t.shape::<ferrazio::reports::ReportTemplateDto>("ReportTemplateDto");
    t.shape::<ferrazio::reports::ReportTemplateFilterDto>("ReportTemplateFilterDto");
    t.shape::<ferrazio::reports::ReportTemplateListDto>("ReportTemplateListDto");
    t.shape::<ferrazio::reports::ReportsAlertComparator>("ReportsAlertComparator");
    t.shape::<ferrazio::reports::ReportsAlertState>("ReportsAlertState");
    t.shape::<ferrazio::reports::ReportsAlertWindow>("ReportsAlertWindow");
    t.shape::<ferrazio::reports::ReportsChartHint>("ReportsChartHint");
    t.shape::<ferrazio::reports::ReportsFilterOp>("ReportsFilterOp");
    t.shape::<ferrazio::reports::ReportsJobStatus>("ReportsJobStatus");
    t.shape::<ferrazio::reports::ReportsOrgScope>("ReportsOrgScope");
    t.shape::<ferrazio::reports::ReportsSortDirection>("ReportsSortDirection");
    t.shape::<ferrazio::reports::ReportsSpecShape>("ReportsSpecShape");
    t.shape::<ferrazio::reports::ReportsTemplateShape>("ReportsTemplateShape");
    t.shape::<ferrazio::reports::SaveAlertRuleBody>("SaveAlertRuleBody");
    t.shape::<ferrazio::reports::SaveReportBody>("SaveReportBody");
    t.shape::<ferrazio::reports::SaveTemplateBody>("SaveTemplateBody");
    t.shape::<ferrazio::reports::SavedReportDto>("SavedReportDto");
    t.shape::<ferrazio::reports::SavedReportListDto>("SavedReportListDto");
    t.shape::<ferrazio::reports::SavedTemplateDto>("SavedTemplateDto");
    t.shape::<ferrazio::reports::SavedTemplateListDto>("SavedTemplateListDto");
    t.shape::<ferrazio::reports::SpecColumnDto>("SpecColumnDto");
    t.shape::<ferrazio::reports::SpecSortDto>("SpecSortDto");
    t.shape::<ferrazio::reports::DatasetColumnDto>("DatasetColumnDto");
    t.shape::<ferrazio::reports::DatasetDto>("DatasetDto");
    t.shape::<ferrazio::reports::DatasetListDto>("DatasetListDto");
    t.shape::<ferrazio::reports::ReportsAggregation>("ReportsAggregation");
    t.shape::<ferrazio::reports::ReportsColumnType>("ReportsColumnType");
    t.finish();
}

#[tokio::test]
async fn calls_0() {
    let mut t = Contract::calls().await;
    t.call(
        "POST",
        "/v1/reports/jobs/{id}/cancel",
        "/v1/reports/jobs/s%201/cancel",
        &[],
        &[],
        |fz| Box::pin(async move { fz.reports().cancel_job("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/reports/alerts",
        "/v1/reports/alerts",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.reports()
                    .create_rule(&harness::sample("SaveAlertRuleBody"))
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
        "/v1/reports/saved",
        "/v1/reports/saved",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.reports()
                    .create_saved(&harness::sample("SaveReportBody"))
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
        "/v1/reports/saved-templates",
        "/v1/reports/saved-templates",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.reports()
                    .create_saved_template(&harness::sample("SaveTemplateBody"))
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
        "/v1/reports/alerts/{id}",
        "/v1/reports/alerts/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.reports().delete_rule("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "DELETE",
        "/v1/reports/saved/{id}",
        "/v1/reports/saved/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.reports().delete_saved("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "DELETE",
        "/v1/reports/saved-templates/{id}",
        "/v1/reports/saved-templates/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.reports()
                    .delete_saved_template("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/reports/jobs",
        "/v1/reports/jobs",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.reports()
                    .enqueue_report(&harness::sample("EnqueueReportBody"))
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
        "/v1/reports/jobs/{id}",
        "/v1/reports/jobs/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.reports().get_job("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/reports/jobs/{id}/result",
        "/v1/reports/jobs/s%201/result",
        &["format=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.reports()
                    .get_result("s 1")
                    .format("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/reports/alerts/{id}",
        "/v1/reports/alerts/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.reports().get_rule("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/reports/saved/{id}",
        "/v1/reports/saved/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.reports().get_saved("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/reports/saved-templates/{id}",
        "/v1/reports/saved-templates/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.reports()
                    .get_saved_template("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/reports/datasets",
        "/v1/reports/datasets",
        &[],
        &[],
        |fz| Box::pin(async move { fz.reports().list_datasets().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/reports/jobs",
        "/v1/reports/jobs",
        &["status=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.reports()
                    .list_jobs()
                    .status("s 1")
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
        "/v1/reports/alerts",
        "/v1/reports/alerts",
        &["saved_report_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.reports()
                    .list_rules()
                    .saved_report_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/reports/saved",
        "/v1/reports/saved",
        &[],
        &[],
        |fz| Box::pin(async move { fz.reports().list_saved().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/reports/saved-templates",
        "/v1/reports/saved-templates",
        &[],
        &[],
        |fz| Box::pin(async move { fz.reports().list_saved_templates().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/reports/templates",
        "/v1/reports/templates",
        &[],
        &[],
        |fz| Box::pin(async move { fz.reports().list_templates().send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/reports/preview",
        "/v1/reports/preview",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.reports()
                    .preview_report(&harness::sample("EnqueueReportBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/reports/alerts/{id}",
        "/v1/reports/alerts/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.reports()
                    .update_rule("s 1", &harness::sample("SaveAlertRuleBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/reports/saved/{id}",
        "/v1/reports/saved/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.reports()
                    .update_saved("s 1", &harness::sample("SaveReportBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/reports/saved-templates/{id}",
        "/v1/reports/saved-templates/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.reports()
                    .update_saved_template("s 1", &harness::sample("SaveTemplateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}
