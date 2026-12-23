//! Rotas do módulo `work`.
// Gerado por scripts/generate.ts. Não edite.

use super::ops;
use super::{
    WorkBatchResult, WorkDecideTimeEntries, WorkNewServiceOrder, WorkNewTask, WorkNewTasks,
    WorkNewTimeEntry, WorkNewView, WorkProject, WorkProjectDraft, WorkProjectSummary,
    WorkQuoteServiceOrder, WorkSavedView, WorkServiceOrder, WorkServiceOrderDraft,
    WorkServiceOrderUpdate, WorkSetProjectStatus, WorkSetServiceOrderStatus, WorkSetTaskStatus,
    WorkTask, WorkTaskDraft, WorkTimeDecisionResult, WorkTimeEntry, WorkTimeEntryDraft,
    WorkViewUpdate,
};
use crate::{Call, Ferrazio};
use chrono::{DateTime, Utc};
use reqwest::Method;

/// Rotas de `work`. Acesso: `fz.work()`.
#[derive(Debug, Clone)]
pub struct Work(pub(crate) Ferrazio);

impl Work {
    /// Rotas de `work.projects`.
    pub fn projects(&self) -> Projects {
        Projects(self.0.clone())
    }

    /// Rotas de `work.service_orders`.
    pub fn service_orders(&self) -> ServiceOrders {
        ServiceOrders(self.0.clone())
    }

    /// Rotas de `work.tasks`.
    pub fn tasks(&self) -> Tasks {
        Tasks(self.0.clone())
    }

    /// Rotas de `work.timesheet`.
    pub fn timesheet(&self) -> Timesheet {
        Timesheet(self.0.clone())
    }

    /// Rotas de `work.views`.
    pub fn views(&self) -> Views {
        Views(self.0.clone())
    }
}

/// Rotas de `work.projects`. Acesso: `fz.work().projects()`.
#[derive(Debug, Clone)]
pub struct Projects(pub(crate) Ferrazio);

impl Projects {
    /// `POST /v1/work/projects` - cria um projeto em `planned`.
    ///
    /// O código é único na organização, sem diferença de maiúscula. O gerente,
    /// quando informado, precisa ser membro ativo. Horas orçadas são opcionais e
    /// são a base do orçado contra aprovado do resumo.
    ///
    /// Rota: `POST /v1/work/projects`
    #[inline]
    pub fn create_project(&self, body: &WorkProjectDraft) -> Call<WorkProject> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/work/projects", &[]);
        call.set_json(body);
        call
    }

    /// `GET /v1/work/projects/{id}` - um projeto.
    ///
    /// Projeto de outra organização responde 404, como se não existisse.
    ///
    /// - `id`: ID do projeto (Snowflake)
    ///
    /// Rota: `GET /v1/work/projects/{id}`
    #[inline]
    pub fn get_project(&self, id: &str) -> Call<WorkProject> {
        Call::json(&self.0, Method::GET, "/v1/work/projects/{id}", &[&id])
    }

    /// `GET /v1/work/projects` - lista os projetos da organização (keyset).
    ///
    /// Filtra pela situação (`planned`, `active`, `on_hold`, `done`, `canceled`) e
    /// por parte do código, do nome ou do cliente. As horas somadas de cada projeto
    /// saem do resumo, em `GET /v1/work/projects/{id}/summary`.
    ///
    /// Rota: `GET /v1/work/projects`
    #[inline]
    pub fn list_projects(&self) -> ops::ProjectsListProjects {
        ops::ProjectsListProjects(Call::json(&self.0, Method::GET, "/v1/work/projects", &[]))
    }

    /// `POST /v1/work/projects/{id}/status` - muda a situação.
    ///
    /// Transições permitidas: `planned` para `active` ou `canceled`; `active` para
    /// `on_hold`, `done` ou `canceled`; `on_hold` para `active`, `done` ou
    /// `canceled`; `done` volta a `active`. Cancelado é final. Só projeto `active`
    /// recebe horas.
    ///
    /// - `id`: ID do projeto (Snowflake)
    ///
    /// Rota: `POST /v1/work/projects/{id}/status`
    #[inline]
    pub fn set_project_status(&self, id: &str, body: &WorkSetProjectStatus) -> Call<WorkProject> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/work/projects/{id}/status",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `GET /v1/work/projects/{id}/summary` - o projeto com as horas somadas.
    ///
    /// Soma os minutos por situação do apontamento (aprovado, enviado, recusado),
    /// os aprovados faturáveis, os minutos por pessoa e as ordens de serviço
    /// abertas e concluídas, para a tela comparar orçado contra aprovado.
    ///
    /// - `id`: ID do projeto (Snowflake)
    ///
    /// Rota: `GET /v1/work/projects/{id}/summary`
    #[inline]
    pub fn summarize_project(&self, id: &str) -> Call<WorkProjectSummary> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/work/projects/{id}/summary",
            &[&id],
        )
    }

    /// `PUT /v1/work/projects/{id}` - troca os campos editáveis.
    ///
    /// A situação não muda por aqui, e sim em `POST /v1/work/projects/{id}/status`.
    /// Projeto cancelado não aceita edição.
    ///
    /// - `id`: ID do projeto (Snowflake)
    ///
    /// Rota: `PUT /v1/work/projects/{id}`
    #[inline]
    pub fn update_project(&self, id: &str, body: &WorkProjectDraft) -> Call<WorkProject> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/work/projects/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `work.service_orders`. Acesso: `fz.work().service_orders()`.
#[derive(Debug, Clone)]
pub struct ServiceOrders(pub(crate) Ferrazio);

impl ServiceOrders {
    /// `POST /v1/work/service-orders` - abre uma ordem de serviço.
    ///
    /// A ordem nasce `open`, com número sequencial por organização. Projeto e
    /// responsável são opcionais; o responsável precisa ser membro ativo e o
    /// projeto não pode estar cancelado. Com `idempotency_key` no corpo ou o
    /// cabeçalho `Idempotency-Key` (iguais, se vierem os dois), repetir o pedido
    /// devolve a mesma ordem: o clique duplo e a repetição depois de um 503 não
    /// abrem outra.
    ///
    /// Rota: `POST /v1/work/service-orders`
    #[inline]
    pub fn create_service_order(
        &self,
        body: &WorkNewServiceOrder,
    ) -> ops::ServiceOrdersCreateServiceOrder {
        let mut call = Call::json(&self.0, Method::POST, "/v1/work/service-orders", &[]);
        call.set_json(body);
        ops::ServiceOrdersCreateServiceOrder(call)
    }

    /// `POST /v1/sales/orders/{id}/service-order` - "Gerar O.S." do orçamento ou
    /// do pedido.
    ///
    /// A ordem nasce ligada ao documento e com o cliente dele; os executantes vão
    /// para o documento como participantes. Um documento tem uma ordem só:
    /// repetir devolve a mesma. Cobra `sales.update` e `work.service_orders.write`,
    /// e os módulos `sales` e `services`.
    ///
    /// - `id`: ID do orcamento ou do pedido de venda (Snowflake)
    ///
    /// Rota: `POST /v1/sales/orders/{id}/service-order`
    #[inline]
    pub fn create_service_order_from_sale(
        &self,
        id: &str,
        body: &WorkServiceOrderDraft,
    ) -> Call<WorkServiceOrder> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/sales/orders/{id}/service-order",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `GET /v1/work/service-orders/{id}` - uma ordem.
    ///
    /// Ordem de outra organização responde 404, como se não existisse.
    ///
    /// - `id`: ID da ordem (Snowflake)
    ///
    /// Rota: `GET /v1/work/service-orders/{id}`
    #[inline]
    pub fn get_service_order(&self, id: &str) -> Call<WorkServiceOrder> {
        Call::json(&self.0, Method::GET, "/v1/work/service-orders/{id}", &[&id])
    }

    /// `GET /v1/work/service-orders` - lista as ordens da organização (keyset).
    ///
    /// Situações: `open`, `in_progress`, `done` e `canceled`. Cada ordem traz os
    /// minutos apontados nela, todos e os aprovados.
    ///
    /// Rota: `GET /v1/work/service-orders`
    #[inline]
    pub fn list_service_orders(&self) -> ops::ServiceOrdersListServiceOrders {
        ops::ServiceOrdersListServiceOrders(Call::json(
            &self.0,
            Method::GET,
            "/v1/work/service-orders",
            &[],
        ))
    }

    /// `POST /v1/work/service-orders/{id}/quote` - "Orçar".
    ///
    /// Pede ao módulo de vendas o orçamento com as linhas, o cliente do cadastro
    /// da ordem e os executantes, e liga a ordem a ele. Repetir devolve a ordem
    /// já ligada, com o mesmo orçamento. Faturar é confirmar esse orçamento pelas
    /// rotas de Vendas. Cobra `sales.create` e `work.service_orders.write`, e os
    /// módulos `services` e `sales`.
    ///
    /// - `id`: ID da ordem (Snowflake)
    ///
    /// Rota: `POST /v1/work/service-orders/{id}/quote`
    #[inline]
    pub fn quote_service_order(
        &self,
        id: &str,
        body: &WorkQuoteServiceOrder,
    ) -> Call<WorkServiceOrder> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/work/service-orders/{id}/quote",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/work/service-orders/{id}/status` - muda a situação.
    ///
    /// Transições permitidas: `open` para `in_progress` ou `canceled`;
    /// `in_progress` para `open`, `done` ou `canceled`; `done` volta a
    /// `in_progress` só com `work.service_orders.manage`. Concluir exige a
    /// resolução, e cancelada é final.
    ///
    /// - `id`: ID da ordem (Snowflake)
    ///
    /// Rota: `POST /v1/work/service-orders/{id}/status`
    #[inline]
    pub fn set_service_order_status(
        &self,
        id: &str,
        body: &WorkSetServiceOrderStatus,
    ) -> Call<WorkServiceOrder> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/work/service-orders/{id}/status",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PUT /v1/work/service-orders/{id}` - troca os campos de uma ordem viva.
    ///
    /// Ordem concluída ou cancelada não edita. Mexer na ordem de outra pessoa exige
    /// `work.service_orders.manage`.
    ///
    /// - `id`: ID da ordem (Snowflake)
    ///
    /// Rota: `PUT /v1/work/service-orders/{id}`
    #[inline]
    pub fn update_service_order(
        &self,
        id: &str,
        body: &WorkServiceOrderUpdate,
    ) -> Call<WorkServiceOrder> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/work/service-orders/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `work.tasks`. Acesso: `fz.work().tasks()`.
#[derive(Debug, Clone)]
pub struct Tasks(pub(crate) Ferrazio);

impl Tasks {
    /// `POST /v1/work/tasks` - cria uma tarefa.
    ///
    /// Com `idempotency_key`, repetir o pedido devolve a mesma tarefa: o clique
    /// duplo em "Salvar" não cria duas ligações para o mesmo lead.
    ///
    /// Rota: `POST /v1/work/tasks`
    #[inline]
    pub fn create_task(&self, body: &WorkNewTask) -> ops::TasksCreateTask {
        let mut call = Call::json(&self.0, Method::POST, "/v1/work/tasks", &[]);
        call.set_json(body);
        ops::TasksCreateTask(call)
    }

    /// `POST /v1/work/tasks/batch` - uma tarefa por registro, numa transação.
    ///
    /// Tudo ou nada: um item recusado recusa o lote inteiro.
    ///
    /// Rota: `POST /v1/work/tasks/batch`
    #[inline]
    pub fn create_tasks(&self, body: &WorkNewTasks) -> Call<WorkBatchResult> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/work/tasks/batch", &[]);
        call.set_json(body);
        call
    }

    /// `GET /v1/work/tasks/{id}` - uma tarefa (o link do lembrete abre aqui).
    ///
    /// Qualquer tarefa da organização, com `work.tasks.read`: quem recebe o link
    /// de uma tarefa da equipe precisa conseguir abri-la. `404` quando não existe
    /// nesta organização.
    ///
    /// - `id`: ID da tarefa (Snowflake)
    ///
    /// Rota: `GET /v1/work/tasks/{id}`
    #[inline]
    pub fn get_task(&self, id: &str) -> Call<WorkTask> {
        Call::json(&self.0, Method::GET, "/v1/work/tasks/{id}", &[&id])
    }

    /// `GET /v1/work/tasks` - lista pelo filtro (keyset).
    ///
    /// Sem registro, quem não tem `work.tasks.manage` vê só as próprias: pedir as
    /// de todos é `403`, e não uma lista que parece vazia. Com registro
    /// (`subject_*`) e `owner=all`, qualquer um vê as daquele registro: a gaveta do
    /// lead mostra o que a equipe combinou com ele.
    ///
    /// Rota: `GET /v1/work/tasks`
    #[inline]
    pub fn list_tasks(&self) -> ops::TasksListTasks {
        ops::TasksListTasks(Call::json(&self.0, Method::GET, "/v1/work/tasks", &[]))
    }

    /// `POST /v1/work/tasks/{id}/status` - conclui, reabre ou cancela.
    ///
    /// Pedir a situação que ela já tem devolve a tarefa, sem erro e sem resumo
    /// novo para o dono do registro. Concluir entra na linha do tempo do registro.
    ///
    /// - `id`: ID da tarefa (Snowflake)
    ///
    /// Rota: `POST /v1/work/tasks/{id}/status`
    #[inline]
    pub fn set_task_status(&self, id: &str, body: &WorkSetTaskStatus) -> Call<WorkTask> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/work/tasks/{id}/status", &[&id]);
        call.set_json(body);
        call
    }

    /// `GET /v1/work/tasks/summary` - as contagens de "Minhas tarefas".
    ///
    /// Só as abertas, em quatro janelas: vencidas, de hoje, próximas e sem prazo.
    /// `day_start` e `day_end` são obrigatórios: "hoje" é o do fuso de quem
    /// pergunta, e o servidor não sabe qual é.
    ///
    /// Rota: `GET /v1/work/tasks/summary`
    #[inline]
    pub fn summarize_tasks(
        &self,
        day_start: DateTime<Utc>,
        day_end: DateTime<Utc>,
    ) -> ops::TasksSummarizeTasks {
        let mut call = Call::json(&self.0, Method::GET, "/v1/work/tasks/summary", &[]);
        call.set_query("day_start", &day_start);
        call.set_query("day_end", &day_end);
        ops::TasksSummarizeTasks(call)
    }

    /// `PUT /v1/work/tasks/{id}` - substitui os campos editáveis.
    ///
    /// Mexe quem tem a tarefa, quem a criou, ou quem tem `work.tasks.manage`.
    ///
    /// - `id`: ID da tarefa (Snowflake)
    ///
    /// Rota: `PUT /v1/work/tasks/{id}`
    #[inline]
    pub fn update_task(&self, id: &str, body: &WorkTaskDraft) -> Call<WorkTask> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/work/tasks/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `work.timesheet`. Acesso: `fz.work().timesheet()`.
#[derive(Debug, Clone)]
pub struct Timesheet(pub(crate) Ferrazio);

impl Timesheet {
    /// `POST /v1/work/time-entries` - lança horas.
    ///
    /// Cada lançamento leva projeto, ordem de serviço ou os dois, a data e de 1 a
    /// 1440 minutos. A soma não recusada da pessoa no dia não passa de 1440, só
    /// projeto `active` dentro das datas recebe hora, e a data vai até o dia
    /// seguinte ao de hoje em UTC (a folga do fuso, item 4; além
    /// disso é 422). O
    /// lançamento nasce `submitted`. Para outra pessoa exige
    /// `work.timesheet.approve`. Com `idempotency_key` no corpo ou o cabeçalho
    /// `Idempotency-Key` (iguais, se vierem os dois), repetir o pedido devolve o
    /// mesmo lançamento, sem somar a hora de novo.
    ///
    /// Rota: `POST /v1/work/time-entries`
    #[inline]
    pub fn create_time_entry(&self, body: &WorkNewTimeEntry) -> ops::TimesheetCreateTimeEntry {
        let mut call = Call::json(&self.0, Method::POST, "/v1/work/time-entries", &[]);
        call.set_json(body);
        ops::TimesheetCreateTimeEntry(call)
    }

    /// `POST /v1/work/time-entries/decisions` - aprova, recusa ou reabre um lote.
    ///
    /// A tabela de rotas já exige `work.timesheet.approve`; o `approver` vai
    /// junto para o serviço conferir de novo.
    ///
    /// Rota: `POST /v1/work/time-entries/decisions`
    #[inline]
    pub fn decide_time_entries(
        &self,
        body: &WorkDecideTimeEntries,
    ) -> Call<WorkTimeDecisionResult> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/work/time-entries/decisions",
            &[],
        );
        call.set_json(body);
        call
    }

    /// `DELETE /v1/work/time-entries/{id}` - apaga um apontamento não aprovado.
    ///
    /// Vale para `submitted` e `rejected`. Hora de outra pessoa exige
    /// `work.timesheet.approve`.
    ///
    /// - `id`: ID do apontamento (Snowflake)
    ///
    /// Rota: `DELETE /v1/work/time-entries/{id}`
    #[inline]
    pub fn delete_time_entry(&self, id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/work/time-entries/{id}",
            &[&id],
        )
    }

    /// `GET /v1/work/time-entries` - lista os apontamentos (keyset).
    ///
    /// Sem `work.timesheet.approve`, só os de quem pede: pedir os de outra pessoa
    /// é `403`, e não uma lista que parece vazia.
    ///
    /// Rota: `GET /v1/work/time-entries`
    #[inline]
    pub fn list_time_entries(&self) -> ops::TimesheetListTimeEntries {
        ops::TimesheetListTimeEntries(Call::json(
            &self.0,
            Method::GET,
            "/v1/work/time-entries",
            &[],
        ))
    }

    /// `PUT /v1/work/time-entries/{id}` - edita um apontamento.
    ///
    /// Aprovado fica congelado e só volta a `submitted` pela reabertura de quem
    /// aprova. Editar um recusado o devolve a `submitted`, passando de novo pelo
    /// teto do dia.
    ///
    /// - `id`: ID do apontamento (Snowflake)
    ///
    /// Rota: `PUT /v1/work/time-entries/{id}`
    #[inline]
    pub fn update_time_entry(&self, id: &str, body: &WorkTimeEntryDraft) -> Call<WorkTimeEntry> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/work/time-entries/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `work.views`. Acesso: `fz.work().views()`.
#[derive(Debug, Clone)]
pub struct Views(pub(crate) Ferrazio);

impl Views {
    /// `POST /v1/work/views` - guarda o filtro de uma lista.
    ///
    /// A visão é a rota da lista e a query dela. `shared` (da organização) pede
    /// `work.views.manage`; nome repetido na mesma lista é `409`.
    ///
    /// Rota: `POST /v1/work/views`
    #[inline]
    pub fn create_view(&self, body: &WorkNewView) -> Call<WorkSavedView> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/work/views", &[]);
        call.set_json(body);
        call
    }

    /// `DELETE /v1/work/views/{id}` - apaga uma visão salva.
    ///
    /// Apagar a que já não existe é `204`: o segundo clique não vira erro.
    ///
    /// - `id`: ID da visao (Snowflake)
    ///
    /// Rota: `DELETE /v1/work/views/{id}`
    #[inline]
    pub fn delete_view(&self, id: &str) -> Call<()> {
        Call::empty(&self.0, Method::DELETE, "/v1/work/views/{id}", &[&id])
    }

    /// `GET /v1/work/views?route=/marketing/leads` - as visões de uma lista.
    ///
    /// As da organização e as suas, com `editable` dizendo quais quem pede pode
    /// trocar e apagar.
    ///
    /// Rota: `GET /v1/work/views`
    #[inline]
    pub fn list_views(&self, route: &str) -> ops::ViewsListViews {
        let mut call = Call::json(&self.0, Method::GET, "/v1/work/views", &[]);
        call.set_query("route", &route);
        ops::ViewsListViews(call)
    }

    /// `PUT /v1/work/views/{id}` - troca query, nome e alcance.
    ///
    /// Troca quem a salvou; a da organização pede `work.views.manage`.
    ///
    /// - `id`: ID da visao (Snowflake)
    ///
    /// Rota: `PUT /v1/work/views/{id}`
    #[inline]
    pub fn update_view(&self, id: &str, body: &WorkViewUpdate) -> Call<WorkSavedView> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/work/views/{id}", &[&id]);
        call.set_json(body);
        call
    }
}
