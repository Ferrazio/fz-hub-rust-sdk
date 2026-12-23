//! Chamadas com parâmetros opcionais do módulo `work`.
// Gerado por scripts/generate.ts. Não edite.

use super::{
    WorkProjectStatus, WorkProjectsPage, WorkServiceOrder, WorkServiceOrderStatus,
    WorkServiceOrdersPage, WorkTask, WorkTaskOwner, WorkTaskSummary, WorkTaskWindow, WorkTasksPage,
    WorkTimeEntriesPage, WorkTimeEntry, WorkTimeEntryStatus, WorkViewsPage,
};
use crate::call::{operation, paginated};
use chrono::{DateTime, NaiveDate, Utc};

operation! {
    /// Chamada de `work().projects().list_projects`.
    ProjectsListProjects -> WorkProjectsPage
}
impl ProjectsListProjects {
    /// A situação. Ausente = qualquer uma.
    #[inline]
    pub fn status(mut self, status: WorkProjectStatus) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Parte do código, do nome ou do cliente.
    #[inline]
    pub fn search(mut self, search: &str) -> Self {
        self.0.set_query("search", &search);
        self
    }

    /// Tamanho da página.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página seguinte.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(ProjectsListProjects, WorkProjectsPage, items);

operation! {
    /// Chamada de `work().service_orders().create_service_order`.
    ServiceOrdersCreateServiceOrder -> WorkServiceOrder
}
impl ServiceOrdersCreateServiceOrder {
    /// Chave de idempotencia; vale o mesmo que `idempotency_key` no corpo, e os dois diferentes dao 422
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `work().service_orders().list_service_orders`.
    ServiceOrdersListServiceOrders -> WorkServiceOrdersPage
}
impl ServiceOrdersListServiceOrders {
    /// A situação.
    #[inline]
    pub fn status(mut self, status: WorkServiceOrderStatus) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// O projeto.
    #[inline]
    pub fn project_id(mut self, project_id: &str) -> Self {
        self.0.set_query("project_id", &project_id);
        self
    }

    /// Um executante (o responsável incluso): "minhas O.S.".
    #[inline]
    pub fn assignee_member_id(mut self, assignee_member_id: &str) -> Self {
        self.0.set_query("assignee_member_id", &assignee_member_id);
        self
    }

    /// Título, cliente ou número (`#12` ou `12`).
    #[inline]
    pub fn search(mut self, search: &str) -> Self {
        self.0.set_query("search", &search);
        self
    }

    /// Tamanho da página.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página seguinte.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(ServiceOrdersListServiceOrders, WorkServiceOrdersPage, items);

operation! {
    /// Chamada de `work().tasks().create_task`.
    TasksCreateTask -> WorkTask
}
impl TasksCreateTask {
    /// Chave de idempotencia; vale o mesmo que `idempotency_key` no corpo, e os dois diferentes dao 422
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `work().tasks().list_tasks`.
    TasksListTasks -> WorkTasksPage
}
impl TasksListTasks {
    /// De quem. Padrão: `mine`.
    #[inline]
    pub fn owner(mut self, owner: WorkTaskOwner) -> Self {
        self.0.set_query("owner", &owner);
        self
    }

    /// O membro, com `owner=member`.
    #[inline]
    pub fn member_id(mut self, member_id: &str) -> Self {
        self.0.set_query("member_id", &member_id);
        self
    }

    /// Situações separadas por vírgula (`open,done`). Padrão: `open`.
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Módulo do registro (`marketing`). Os três andam juntos.
    #[inline]
    pub fn subject_module(mut self, subject_module: &str) -> Self {
        self.0.set_query("subject_module", &subject_module);
        self
    }

    /// Tipo do registro (`lead`).
    #[inline]
    pub fn subject_kind(mut self, subject_kind: &str) -> Self {
        self.0.set_query("subject_kind", &subject_kind);
        self
    }

    /// Id do registro.
    #[inline]
    pub fn subject_id(mut self, subject_id: &str) -> Self {
        self.0.set_query("subject_id", &subject_id);
        self
    }

    /// Janela do prazo. Padrão: `any`.
    #[inline]
    pub fn window(mut self, window: WorkTaskWindow) -> Self {
        self.0.set_query("window", &window);
        self
    }

    /// Começo do dia de quem pergunta (RFC 3339).
    #[inline]
    pub fn day_start(mut self, day_start: DateTime<Utc>) -> Self {
        self.0.set_query("day_start", &day_start);
        self
    }

    /// Fim do dia de quem pergunta (RFC 3339, exclusivo).
    #[inline]
    pub fn day_end(mut self, day_end: DateTime<Utc>) -> Self {
        self.0.set_query("day_end", &day_end);
        self
    }

    /// Tamanho da página. Aparado pelo serviço (padrão 50, teto 200).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página seguinte.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(TasksListTasks, WorkTasksPage, items);

operation! {
    /// Chamada de `work().tasks().summarize_tasks`.
    TasksSummarizeTasks -> WorkTaskSummary
}
impl TasksSummarizeTasks {
    /// De quem. Padrão: `mine`.
    #[inline]
    pub fn owner(mut self, owner: WorkTaskOwner) -> Self {
        self.0.set_query("owner", &owner);
        self
    }

    /// O membro, com `owner=member`.
    #[inline]
    pub fn member_id(mut self, member_id: &str) -> Self {
        self.0.set_query("member_id", &member_id);
        self
    }
}

operation! {
    /// Chamada de `work().timesheet().create_time_entry`.
    TimesheetCreateTimeEntry -> WorkTimeEntry
}
impl TimesheetCreateTimeEntry {
    /// Chave de idempotencia; vale o mesmo que `idempotency_key` no corpo, e os dois diferentes dao 422
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `work().timesheet().list_time_entries`.
    TimesheetListTimeEntries -> WorkTimeEntriesPage
}
impl TimesheetListTimeEntries {
    /// De quem. Ausente = todos, para quem tem `work.timesheet.approve`;
    /// sem ela, sempre só os de quem pede.
    #[inline]
    pub fn member_id(mut self, member_id: &str) -> Self {
        self.0.set_query("member_id", &member_id);
        self
    }

    /// O projeto.
    #[inline]
    pub fn project_id(mut self, project_id: &str) -> Self {
        self.0.set_query("project_id", &project_id);
        self
    }

    /// A ordem de serviço.
    #[inline]
    pub fn service_order_id(mut self, service_order_id: &str) -> Self {
        self.0.set_query("service_order_id", &service_order_id);
        self
    }

    /// A situação.
    #[inline]
    pub fn status(mut self, status: WorkTimeEntryStatus) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Primeiro dia (`YYYY-MM-DD`).
    #[inline]
    pub fn from(mut self, from: NaiveDate) -> Self {
        self.0.set_query("from", &from);
        self
    }

    /// Último dia (`YYYY-MM-DD`). Janela de até 366 dias.
    #[inline]
    pub fn to(mut self, to: NaiveDate) -> Self {
        self.0.set_query("to", &to);
        self
    }

    /// Tamanho da página.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página seguinte.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(TimesheetListTimeEntries, WorkTimeEntriesPage, items);

operation! {
    /// Chamada de `work().views().list_views`.
    ViewsListViews -> WorkViewsPage
}
impl ViewsListViews {
    /// Tamanho da página.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página seguinte.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(ViewsListViews, WorkViewsPage, items);
