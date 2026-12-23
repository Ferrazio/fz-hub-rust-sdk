// Gerado por scripts/generate.ts. Não edite.

use crate::harness::{self, Contract};

#[test]
fn types() {
    let mut t = Contract::shapes();
    t.shape::<ferrazio::work::WorkBatchItem>("WorkBatchItem");
    t.shape::<ferrazio::work::WorkBatchResult>("WorkBatchResult");
    t.shape::<ferrazio::work::WorkDecideTimeEntries>("WorkDecideTimeEntries");
    t.shape::<ferrazio::work::WorkMemberMinutes>("WorkMemberMinutes");
    t.shape::<ferrazio::work::WorkNewServiceOrder>("WorkNewServiceOrder");
    t.shape::<ferrazio::work::WorkNewTask>("WorkNewTask");
    t.shape::<ferrazio::work::WorkNewTasks>("WorkNewTasks");
    t.shape::<ferrazio::work::WorkNewTimeEntry>("WorkNewTimeEntry");
    t.shape::<ferrazio::work::WorkNewView>("WorkNewView");
    t.shape::<ferrazio::work::WorkProject>("WorkProject");
    t.shape::<ferrazio::work::WorkProjectDraft>("WorkProjectDraft");
    t.shape::<ferrazio::work::WorkProjectStatus>("WorkProjectStatus");
    t.shape::<ferrazio::work::WorkProjectSummary>("WorkProjectSummary");
    t.shape::<ferrazio::work::WorkProjectsPage>("WorkProjectsPage");
    t.shape::<ferrazio::work::WorkQuoteServiceOrder>("WorkQuoteServiceOrder");
    t.shape::<ferrazio::work::WorkSavedView>("WorkSavedView");
    t.shape::<ferrazio::work::WorkServiceOrder>("WorkServiceOrder");
    t.shape::<ferrazio::work::WorkServiceOrderDraft>("WorkServiceOrderDraft");
    t.shape::<ferrazio::work::WorkServiceOrderExecutor>("WorkServiceOrderExecutor");
    t.shape::<ferrazio::work::WorkServiceOrderQuoteLine>("WorkServiceOrderQuoteLine");
    t.shape::<ferrazio::work::WorkServiceOrderStatus>("WorkServiceOrderStatus");
    t.shape::<ferrazio::work::WorkServiceOrderUpdate>("WorkServiceOrderUpdate");
    t.shape::<ferrazio::work::WorkServiceOrdersPage>("WorkServiceOrdersPage");
    t.shape::<ferrazio::work::WorkSetProjectStatus>("WorkSetProjectStatus");
    t.shape::<ferrazio::work::WorkSetServiceOrderStatus>("WorkSetServiceOrderStatus");
    t.shape::<ferrazio::work::WorkSetTaskStatus>("WorkSetTaskStatus");
    t.shape::<ferrazio::work::WorkSubject>("WorkSubject");
    t.shape::<ferrazio::work::WorkSubjectKind>("WorkSubjectKind");
    t.shape::<ferrazio::work::WorkTask>("WorkTask");
    t.shape::<ferrazio::work::WorkTaskDraft>("WorkTaskDraft");
    t.shape::<ferrazio::work::WorkTaskOwner>("WorkTaskOwner");
    t.shape::<ferrazio::work::WorkTaskStatus>("WorkTaskStatus");
    t.shape::<ferrazio::work::WorkTaskSummary>("WorkTaskSummary");
    t.shape::<ferrazio::work::WorkTaskWindow>("WorkTaskWindow");
    t.shape::<ferrazio::work::WorkTasksPage>("WorkTasksPage");
    t.shape::<ferrazio::work::WorkTimeDecision>("WorkTimeDecision");
    t.shape::<ferrazio::work::WorkTimeDecisionResult>("WorkTimeDecisionResult");
    t.shape::<ferrazio::work::WorkTimeEntriesPage>("WorkTimeEntriesPage");
    t.shape::<ferrazio::work::WorkTimeEntry>("WorkTimeEntry");
    t.shape::<ferrazio::work::WorkTimeEntryDraft>("WorkTimeEntryDraft");
    t.shape::<ferrazio::work::WorkTimeEntryStatus>("WorkTimeEntryStatus");
    t.shape::<ferrazio::work::WorkViewUpdate>("WorkViewUpdate");
    t.shape::<ferrazio::work::WorkViewsPage>("WorkViewsPage");
    t.shape::<ferrazio::work::WorkTaskKind>("WorkTaskKind");
    t.finish();
}

#[tokio::test]
async fn calls_0() {
    let mut t = Contract::calls().await;
    t.call(
        "POST",
        "/v1/work/projects",
        "/v1/work/projects",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.work()
                    .projects()
                    .create_project(&harness::sample("WorkProjectDraft"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/work/projects/{id}",
        "/v1/work/projects/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.work()
                    .projects()
                    .get_project("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/work/projects",
        "/v1/work/projects",
        &[
            "status=planned",
            "search=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.work()
                    .projects()
                    .list_projects()
                    .status(ferrazio::work::WorkProjectStatus::from("planned"))
                    .search("s 1")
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
        "/v1/work/projects/{id}/status",
        "/v1/work/projects/s%201/status",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.work()
                    .projects()
                    .set_project_status("s 1", &harness::sample("WorkSetProjectStatus"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/work/projects/{id}/summary",
        "/v1/work/projects/s%201/summary",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.work()
                    .projects()
                    .summarize_project("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/work/projects/{id}",
        "/v1/work/projects/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.work()
                    .projects()
                    .update_project("s 1", &harness::sample("WorkProjectDraft"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/work/service-orders",
        "/v1/work/service-orders",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.work()
                    .service_orders()
                    .create_service_order(&harness::sample("WorkNewServiceOrder"))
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
        "/v1/sales/orders/{id}/service-order",
        "/v1/sales/orders/s%201/service-order",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.work()
                    .service_orders()
                    .create_service_order_from_sale(
                        "s 1",
                        &harness::sample("WorkServiceOrderDraft"),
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
        "/v1/work/service-orders/{id}",
        "/v1/work/service-orders/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.work()
                    .service_orders()
                    .get_service_order("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/work/service-orders",
        "/v1/work/service-orders",
        &[
            "status=open",
            "project_id=s 1",
            "assignee_member_id=s 1",
            "search=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.work()
                    .service_orders()
                    .list_service_orders()
                    .status(ferrazio::work::WorkServiceOrderStatus::from("open"))
                    .project_id("s 1")
                    .assignee_member_id("s 1")
                    .search("s 1")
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
        "/v1/work/service-orders/{id}/quote",
        "/v1/work/service-orders/s%201/quote",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.work()
                    .service_orders()
                    .quote_service_order("s 1", &harness::sample("WorkQuoteServiceOrder"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/work/service-orders/{id}/status",
        "/v1/work/service-orders/s%201/status",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.work()
                    .service_orders()
                    .set_service_order_status("s 1", &harness::sample("WorkSetServiceOrderStatus"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/work/service-orders/{id}",
        "/v1/work/service-orders/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.work()
                    .service_orders()
                    .update_service_order("s 1", &harness::sample("WorkServiceOrderUpdate"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/work/tasks",
        "/v1/work/tasks",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.work()
                    .tasks()
                    .create_task(&harness::sample("WorkNewTask"))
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
        "/v1/work/tasks/batch",
        "/v1/work/tasks/batch",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.work()
                    .tasks()
                    .create_tasks(&harness::sample("WorkNewTasks"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/work/tasks/{id}",
        "/v1/work/tasks/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.work().tasks().get_task("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/work/tasks",
        "/v1/work/tasks",
        &[
            "owner=mine",
            "member_id=s 1",
            "status=s 1",
            "subject_module=s 1",
            "subject_kind=s 1",
            "subject_id=s 1",
            "window=any",
            "day_start=2026-01-02T03:04:05Z",
            "day_end=2026-01-02T03:04:05Z",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.work()
                    .tasks()
                    .list_tasks()
                    .owner(ferrazio::work::WorkTaskOwner::from("mine"))
                    .member_id("s 1")
                    .status("s 1")
                    .subject_module("s 1")
                    .subject_kind("s 1")
                    .subject_id("s 1")
                    .window(ferrazio::work::WorkTaskWindow::from("any"))
                    .day_start(harness::instant())
                    .day_end(harness::instant())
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
        "/v1/work/tasks/{id}/status",
        "/v1/work/tasks/s%201/status",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.work()
                    .tasks()
                    .set_task_status("s 1", &harness::sample("WorkSetTaskStatus"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/work/tasks/summary",
        "/v1/work/tasks/summary",
        &[
            "day_start=2026-01-02T03:04:05Z",
            "day_end=2026-01-02T03:04:05Z",
            "owner=mine",
            "member_id=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.work()
                    .tasks()
                    .summarize_tasks(harness::instant(), harness::instant())
                    .owner(ferrazio::work::WorkTaskOwner::from("mine"))
                    .member_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/work/tasks/{id}",
        "/v1/work/tasks/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.work()
                    .tasks()
                    .update_task("s 1", &harness::sample("WorkTaskDraft"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/work/time-entries",
        "/v1/work/time-entries",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.work()
                    .timesheet()
                    .create_time_entry(&harness::sample("WorkNewTimeEntry"))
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
        "/v1/work/time-entries/decisions",
        "/v1/work/time-entries/decisions",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.work()
                    .timesheet()
                    .decide_time_entries(&harness::sample("WorkDecideTimeEntries"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/work/time-entries/{id}",
        "/v1/work/time-entries/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.work()
                    .timesheet()
                    .delete_time_entry("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/work/time-entries",
        "/v1/work/time-entries",
        &[
            "member_id=s 1",
            "project_id=s 1",
            "service_order_id=s 1",
            "status=submitted",
            "from=2026-01-02",
            "to=2026-01-02",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.work()
                    .timesheet()
                    .list_time_entries()
                    .member_id("s 1")
                    .project_id("s 1")
                    .service_order_id("s 1")
                    .status(ferrazio::work::WorkTimeEntryStatus::from("submitted"))
                    .from(harness::date())
                    .to(harness::date())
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
        "/v1/work/time-entries/{id}",
        "/v1/work/time-entries/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.work()
                    .timesheet()
                    .update_time_entry("s 1", &harness::sample("WorkTimeEntryDraft"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call("POST", "/v1/work/views", "/v1/work/views", &[], &[], |fz| {
        Box::pin(async move {
            fz.work()
                .views()
                .create_view(&harness::sample("WorkNewView"))
                .send()
                .await
                .map(drop)
        })
    })
    .await;
    t.call(
        "DELETE",
        "/v1/work/views/{id}",
        "/v1/work/views/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.work().views().delete_view("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/work/views",
        "/v1/work/views",
        &["route=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.work()
                    .views()
                    .list_views("s 1")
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
        "/v1/work/views/{id}",
        "/v1/work/views/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.work()
                    .views()
                    .update_view("s 1", &harness::sample("WorkViewUpdate"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}
