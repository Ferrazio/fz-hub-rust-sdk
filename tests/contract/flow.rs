// Gerado por scripts/generate.ts. Não edite.

use crate::harness::{self, Contract};

#[test]
fn types() {
    let mut t = Contract::shapes();
    t.shape::<ferrazio::flow::CreateFlowBody>("CreateFlowBody");
    t.shape::<ferrazio::flow::DeletedDto>("DeletedDto");
    t.shape::<ferrazio::flow::EtlColumnDto>("EtlColumnDto");
    t.shape::<ferrazio::flow::EtlColumnType>("EtlColumnType");
    t.shape::<ferrazio::flow::EtlConnectionDto>("EtlConnectionDto");
    t.shape::<ferrazio::flow::EtlConnectionListDto>("EtlConnectionListDto");
    t.shape::<ferrazio::flow::EtlCreatePipelineBody>("EtlCreatePipelineBody");
    t.shape::<ferrazio::flow::EtlLocality>("EtlLocality");
    t.shape::<ferrazio::flow::EtlLocalityPolicyBody>("EtlLocalityPolicyBody");
    t.shape::<ferrazio::flow::EtlLocalityPolicyDto>("EtlLocalityPolicyDto");
    t.shape::<ferrazio::flow::EtlPipelineDto>("EtlPipelineDto");
    t.shape::<ferrazio::flow::EtlPipelinePageDto>("EtlPipelinePageDto");
    t.shape::<ferrazio::flow::EtlPipelineStatus>("EtlPipelineStatus");
    t.shape::<ferrazio::flow::EtlPlanCheckDto>("EtlPlanCheckDto");
    t.shape::<ferrazio::flow::EtlPlanIssueDto>("EtlPlanIssueDto");
    t.shape::<ferrazio::flow::EtlPreviewBody>("EtlPreviewBody");
    t.shape::<ferrazio::flow::EtlPreviewDto>("EtlPreviewDto");
    t.shape::<ferrazio::flow::EtlPreviewSampleDto>("EtlPreviewSampleDto");
    t.shape::<ferrazio::flow::EtlRunDto>("EtlRunDto");
    t.shape::<ferrazio::flow::EtlRunInputDto>("EtlRunInputDto");
    t.shape::<ferrazio::flow::EtlRunOutputDto>("EtlRunOutputDto");
    t.shape::<ferrazio::flow::EtlRunPageDto>("EtlRunPageDto");
    t.shape::<ferrazio::flow::EtlRunRejectionDto>("EtlRunRejectionDto");
    t.shape::<ferrazio::flow::EtlRunStatus>("EtlRunStatus");
    t.shape::<ferrazio::flow::EtlRunStepDto>("EtlRunStepDto");
    t.shape::<ferrazio::flow::EtlRunWriteDto>("EtlRunWriteDto");
    t.shape::<ferrazio::flow::EtlRunWriteStatus>("EtlRunWriteStatus");
    t.shape::<ferrazio::flow::EtlScheduleBody>("EtlScheduleBody");
    t.shape::<ferrazio::flow::EtlScheduleDto>("EtlScheduleDto");
    t.shape::<ferrazio::flow::EtlSchedulePageDto>("EtlSchedulePageDto");
    t.shape::<ferrazio::flow::EtlScheduleSourceDto>("EtlScheduleSourceDto");
    t.shape::<ferrazio::flow::EtlServerLocality>("EtlServerLocality");
    t.shape::<ferrazio::flow::EtlSourceDto>("EtlSourceDto");
    t.shape::<ferrazio::flow::EtlStartLocalRunBody>("EtlStartLocalRunBody");
    t.shape::<ferrazio::flow::EtlStartRunBody>("EtlStartRunBody");
    t.shape::<ferrazio::flow::EtlStepPreviewDto>("EtlStepPreviewDto");
    t.shape::<ferrazio::flow::EtlStepSchemaDto>("EtlStepSchemaDto");
    t.shape::<ferrazio::flow::EtlUpdatePipelineBody>("EtlUpdatePipelineBody");
    t.shape::<ferrazio::flow::EtlValidateBody>("EtlValidateBody");
    t.shape::<ferrazio::flow::FlowActionDef>("FlowActionDef");
    t.shape::<ferrazio::flow::FlowActionSupport>("FlowActionSupport");
    t.shape::<ferrazio::flow::FlowActionTarget>("FlowActionTarget");
    t.shape::<ferrazio::flow::FlowConditionOp>("FlowConditionOp");
    t.shape::<ferrazio::flow::FlowDto>("FlowDto");
    t.shape::<ferrazio::flow::FlowHandoffStatus>("FlowHandoffStatus");
    t.shape::<ferrazio::flow::FlowManualRunStatus>("FlowManualRunStatus");
    t.shape::<ferrazio::flow::FlowOption>("FlowOption");
    t.shape::<ferrazio::flow::FlowPresetDto>("FlowPresetDto");
    t.shape::<ferrazio::flow::FlowPresetEntryDto>("FlowPresetEntryDto");
    t.shape::<ferrazio::flow::FlowRecipientKind>("FlowRecipientKind");
    t.shape::<ferrazio::flow::FlowRunDto>("FlowRunDto");
    t.shape::<ferrazio::flow::FlowRunStatDto>("FlowRunStatDto");
    t.shape::<ferrazio::flow::FlowRunStatsDto>("FlowRunStatsDto");
    t.shape::<ferrazio::flow::FlowRunStepDto>("FlowRunStepDto");
    t.shape::<ferrazio::flow::FlowRunStepKind>("FlowRunStepKind");
    t.shape::<ferrazio::flow::FlowRunsPageDto>("FlowRunsPageDto");
    t.shape::<ferrazio::flow::FlowTargetSource>("FlowTargetSource");
    t.shape::<ferrazio::flow::FlowTriggerDef>("FlowTriggerDef");
    t.shape::<ferrazio::flow::FlowTriggerField>("FlowTriggerField");
    t.shape::<ferrazio::flow::FlowTriggerKind>("FlowTriggerKind");
    t.shape::<ferrazio::flow::FlowVersionDto>("FlowVersionDto");
    t.shape::<ferrazio::flow::FlowVersionsPageDto>("FlowVersionsPageDto");
    t.shape::<ferrazio::flow::FlowVocabulary>("FlowVocabulary");
    t.shape::<ferrazio::flow::FlowWaitUnit>("FlowWaitUnit");
    t.shape::<ferrazio::flow::FlowsPageDto>("FlowsPageDto");
    t.shape::<ferrazio::flow::InboundEndpointDto>("InboundEndpointDto");
    t.shape::<ferrazio::flow::InboundReceiptDto>("InboundReceiptDto");
    t.shape::<ferrazio::flow::ManualRunDto>("ManualRunDto");
    t.shape::<ferrazio::flow::ManualRunStartedDto>("ManualRunStartedDto");
    t.shape::<ferrazio::flow::RunFlowBody>("RunFlowBody");
    t.shape::<ferrazio::flow::TestFlowBody>("TestFlowBody");
    t.shape::<ferrazio::flow::UpdateFlowBody>("UpdateFlowBody");
    t.shape::<ferrazio::flow::DatasetColumnDto>("DatasetColumnDto");
    t.shape::<ferrazio::flow::DatasetDto>("DatasetDto");
    t.shape::<ferrazio::flow::DatasetListDto>("DatasetListDto");
    t.shape::<ferrazio::flow::FleetConnectionEngine>("FleetConnectionEngine");
    t.shape::<ferrazio::flow::ReportsAggregation>("ReportsAggregation");
    t.shape::<ferrazio::flow::ReportsColumnType>("ReportsColumnType");
    t.finish();
}

#[tokio::test]
async fn calls_0() {
    let mut t = Contract::calls().await;
    t.call(
        "POST",
        "/v1/flow/etl/pipelines/{id}/archive",
        "/v1/flow/etl/pipelines/s%201/archive",
        &[],
        &[],
        |fz| Box::pin(async move { fz.flow().archive_etl_pipeline("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/flow/etl/runs/{id}/cancel",
        "/v1/flow/etl/runs/s%201/cancel",
        &[],
        &[],
        |fz| Box::pin(async move { fz.flow().cancel_etl_run("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/flow/etl/pipelines",
        "/v1/flow/etl/pipelines",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.flow()
                    .create_etl_pipeline(&harness::sample("EtlCreatePipelineBody"))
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
        "/v1/flow/etl/schedules",
        "/v1/flow/etl/schedules",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.flow()
                    .create_etl_schedule(&harness::sample("EtlScheduleBody"))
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
        "/v1/flow/flows",
        "/v1/flow/flows",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.flow()
                    .create_flow(&harness::sample("CreateFlowBody"))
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
        "/v1/flow/etl/schedules/{id}",
        "/v1/flow/etl/schedules/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.flow().delete_etl_schedule("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "DELETE",
        "/v1/flow/flows/{id}",
        "/v1/flow/flows/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.flow().delete_flow("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/flow/etl/locality-policy",
        "/v1/flow/etl/locality-policy",
        &[],
        &[],
        |fz| Box::pin(async move { fz.flow().get_etl_locality_policy().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/flow/etl/pipelines/{id}",
        "/v1/flow/etl/pipelines/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.flow().get_etl_pipeline("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/flow/etl/runs/{id}",
        "/v1/flow/etl/runs/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.flow().get_etl_run("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/flow/etl/schedules/{id}",
        "/v1/flow/etl/schedules/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.flow().get_etl_schedule("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/flow/flows/{id}",
        "/v1/flow/flows/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.flow().get_flow("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/flow/runs/{id}",
        "/v1/flow/runs/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.flow().get_flow_run("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/flow/flows/{id}/versions/{version}",
        "/v1/flow/flows/s%201/versions/7",
        &[],
        &[],
        |fz| Box::pin(async move { fz.flow().get_flow_version("s 1", 7).send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/flow/flows/{id}/inbound",
        "/v1/flow/flows/s%201/inbound",
        &[],
        &[],
        |fz| Box::pin(async move { fz.flow().get_inbound_endpoint("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/flow/manual-runs/{id}",
        "/v1/flow/manual-runs/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.flow().get_manual_run("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/flow/presets/{key}",
        "/v1/flow/presets/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.flow().get_preset("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/flow/vocabulary",
        "/v1/flow/vocabulary",
        &[],
        &[],
        |fz| Box::pin(async move { fz.flow().get_vocabulary().send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/flow/presets/{key}/install",
        "/v1/flow/presets/s%201/install",
        &[],
        &[],
        |fz| Box::pin(async move { fz.flow().install_preset("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/flow/etl/connections",
        "/v1/flow/etl/connections",
        &[],
        &[],
        |fz| Box::pin(async move { fz.flow().list_etl_connections().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/flow/etl/datasets",
        "/v1/flow/etl/datasets",
        &[],
        &[],
        |fz| Box::pin(async move { fz.flow().list_etl_datasets().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/flow/etl/pipelines",
        "/v1/flow/etl/pipelines",
        &["archived=true", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.flow()
                    .list_etl_pipelines()
                    .archived(true)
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
        "/v1/flow/etl/runs",
        "/v1/flow/etl/runs",
        &["pipeline_id=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.flow()
                    .list_etl_runs()
                    .pipeline_id("s 1")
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
        "/v1/flow/etl/schedules",
        "/v1/flow/etl/schedules",
        &["pipeline_id=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.flow()
                    .list_etl_schedules()
                    .pipeline_id("s 1")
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
        "/v1/flow/flows/{id}/runs",
        "/v1/flow/flows/s%201/runs",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.flow()
                    .list_flow_runs("s 1")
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
        "/v1/flow/flows",
        "/v1/flow/flows",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.flow()
                    .list_flows()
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
        "/v1/flow/flows/{id}/versions",
        "/v1/flow/flows/s%201/versions",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.flow()
                    .list_flow_versions("s 1")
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
        "/v1/flow/runs",
        "/v1/flow/runs",
        &[
            "flow_id=s 1",
            "outcome=s 1",
            "event_type=s 1",
            "event_id=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.flow()
                    .list_runs()
                    .flow_id("s 1")
                    .outcome("s 1")
                    .event_type("s 1")
                    .event_id("s 1")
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
        "/v1/flow/etl/plans/preview",
        "/v1/flow/etl/plans/preview",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.flow()
                    .preview_etl_plan(&harness::sample("EtlPreviewBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/flow/inbound/{token}",
        "/v1/flow/inbound/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.flow()
                    .receive_inbound("s 1", "texto")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/flow/flows/{id}/inbound/rotate",
        "/v1/flow/flows/s%201/inbound/rotate",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.flow()
                    .rotate_inbound_endpoint("s 1")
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
        "/v1/flow/flows/{id}/run",
        "/v1/flow/flows/s%201/run",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.flow()
                    .run_flow_now("s 1", &harness::sample("RunFlowBody"))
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
        "/v1/flow/runs/stats",
        "/v1/flow/runs/stats",
        &["days=7"],
        &[],
        |fz| Box::pin(async move { fz.flow().run_stats().days(7).send().await.map(drop) }),
    )
    .await;
    t.call(
        "PUT",
        "/v1/flow/etl/locality-policy",
        "/v1/flow/etl/locality-policy",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.flow()
                    .set_etl_locality_policy(&harness::sample("EtlLocalityPolicyBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/flow/etl/pipelines/{id}/runs/local",
        "/v1/flow/etl/pipelines/s%201/runs/local",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.flow()
                    .start_etl_local_run("s 1", &harness::sample("EtlStartLocalRunBody"))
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
        "/v1/flow/etl/pipelines/{id}/runs",
        "/v1/flow/etl/pipelines/s%201/runs",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.flow()
                    .start_etl_run("s 1", &harness::sample("EtlStartRunBody"))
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
        "/v1/flow/flows/{id}/test",
        "/v1/flow/flows/s%201/test",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.flow()
                    .test_flow("s 1", &harness::sample("TestFlowBody"))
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
        "/v1/flow/etl/pipelines/{id}",
        "/v1/flow/etl/pipelines/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.flow()
                    .update_etl_pipeline("s 1", &harness::sample("EtlUpdatePipelineBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/flow/etl/schedules/{id}",
        "/v1/flow/etl/schedules/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.flow()
                    .update_etl_schedule("s 1", &harness::sample("EtlScheduleBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/flow/flows/{id}",
        "/v1/flow/flows/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.flow()
                    .update_flow("s 1", &harness::sample("UpdateFlowBody"))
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
        "/v1/flow/etl/plans/validate",
        "/v1/flow/etl/plans/validate",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.flow()
                    .validate_etl_plan(&harness::sample("EtlValidateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}
