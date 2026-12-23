//! Tipos do módulo `work`.
// Gerado por scripts/generate.ts. Não edite.

use crate::generated::shared::WorkTaskKind;
use crate::types::{Nullable, string_enum};
use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

/// Um item do lote.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WorkBatchItem {
    /// Os campos da tarefa.
    pub draft: WorkTaskDraft,
    /// O registro.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub subject: Nullable<WorkSubject>,
    /// O nome do registro na hora.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject_label: Option<String>,
}

impl WorkBatchItem {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(draft: WorkTaskDraft) -> Self {
        Self {
            draft,
            subject: Nullable::Absent,
            subject_label: None,
        }
    }

    /// Preenche `subject`.
    #[must_use]
    #[inline]
    pub fn subject(mut self, subject: impl Into<Nullable<WorkSubject>>) -> Self {
        self.subject = subject.into();
        self
    }

    /// Preenche `subject_label`.
    #[must_use]
    #[inline]
    pub fn subject_label(mut self, subject_label: impl Into<String>) -> Self {
        self.subject_label = Some(subject_label.into());
        self
    }
}

/// O resultado do lote.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WorkBatchResult {
    /// Criadas agora.
    pub created: i32,
    /// Já existiam (lote reenviado).
    pub repeated: i32,
}

/// Aprova, recusa ou reabre um lote.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WorkDecideTimeEntries {
    /// A decisão.
    pub action: WorkTimeDecision,
    /// Até 200 apontamentos. Tudo ou nada.
    pub ids: Vec<String>,
    /// O motivo, obrigatório na recusa.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

impl WorkDecideTimeEntries {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(action: WorkTimeDecision, ids: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            action,
            ids: ids.into_iter().map(Into::into).collect(),
            reason: None,
        }
    }

    /// Preenche `reason`.
    #[must_use]
    #[inline]
    pub fn reason(mut self, reason: impl Into<String>) -> Self {
        self.reason = Some(reason.into());
        self
    }
}

/// As horas de uma pessoa no projeto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WorkMemberMinutes {
    /// Minutos aprovados.
    #[serde(with = "crate::wire::exact")]
    pub approved_minutes: i64,
    /// O membro.
    pub member_id: String,
    /// O nome.
    pub member_name: String,
    /// Minutos esperando decisão.
    #[serde(with = "crate::wire::exact")]
    pub submitted_minutes: i64,
}

/// Uma ordem de serviço avulsa nova: os campos da ordem, no mesmo nível, e a
/// chave da tentativa. Só o `POST /v1/work/service-orders` a
/// aceita; a edição usa `UpdateServiceOrderBody` e o "Gerar O.S." segue
/// com `ServiceOrderDraftBody`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WorkNewServiceOrder {
    /// O responsável (membro ativo). Vai para a frente dos executantes.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub assignee_member_id: Nullable<String>,
    /// Para quem, como texto livre.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub customer_label: Option<String>,
    /// O cliente do cadastro, para faturar.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub customer_person_id: Nullable<String>,
    /// O pedido em detalhe.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// A lista inteira de executantes (membros ativos), na ordem da tela.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub executor_member_ids: Option<Vec<String>>,
    /// Chave da tentativa de abrir (UUID). Repetir devolve a mesma ordem,
    /// sem abrir outra nem gastar número.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub idempotency_key: Nullable<String>,
    /// O projeto, quando a ordem é de um.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub project_id: Nullable<String>,
    /// O dia combinado (`YYYY-MM-DD`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub scheduled_on: Nullable<NaiveDate>,
    /// O que fazer, numa linha.
    pub title: String,
}

impl WorkNewServiceOrder {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            assignee_member_id: Nullable::Absent,
            customer_label: None,
            customer_person_id: Nullable::Absent,
            description: None,
            executor_member_ids: None,
            idempotency_key: Nullable::Absent,
            project_id: Nullable::Absent,
            scheduled_on: Nullable::Absent,
        }
    }

    /// Preenche `assignee_member_id`.
    #[must_use]
    #[inline]
    pub fn assignee_member_id(mut self, assignee_member_id: impl Into<Nullable<String>>) -> Self {
        self.assignee_member_id = assignee_member_id.into();
        self
    }

    /// Preenche `customer_label`.
    #[must_use]
    #[inline]
    pub fn customer_label(mut self, customer_label: impl Into<String>) -> Self {
        self.customer_label = Some(customer_label.into());
        self
    }

    /// Preenche `customer_person_id`.
    #[must_use]
    #[inline]
    pub fn customer_person_id(mut self, customer_person_id: impl Into<Nullable<String>>) -> Self {
        self.customer_person_id = customer_person_id.into();
        self
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Preenche `executor_member_ids`.
    #[must_use]
    #[inline]
    pub fn executor_member_ids(
        mut self,
        executor_member_ids: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.executor_member_ids = Some(executor_member_ids.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `idempotency_key`.
    #[must_use]
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<Nullable<String>>) -> Self {
        self.idempotency_key = idempotency_key.into();
        self
    }

    /// Preenche `project_id`.
    #[must_use]
    #[inline]
    pub fn project_id(mut self, project_id: impl Into<Nullable<String>>) -> Self {
        self.project_id = project_id.into();
        self
    }

    /// Preenche `scheduled_on`.
    #[must_use]
    #[inline]
    pub fn scheduled_on(mut self, scheduled_on: impl Into<Nullable<NaiveDate>>) -> Self {
        self.scheduled_on = scheduled_on.into();
        self
    }
}

/// Uma tarefa nova.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WorkNewTask {
    /// Os campos da tarefa.
    pub draft: WorkTaskDraft,
    /// Chave da tentativa de salvar (UUID). Repetir devolve a mesma tarefa.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub idempotency_key: Nullable<String>,
    /// O registro para o qual ela aponta. Ausente = tarefa solta.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub subject: Nullable<WorkSubject>,
    /// O nome do registro na hora ("Amplie Marketing").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject_label: Option<String>,
}

impl WorkNewTask {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(draft: WorkTaskDraft) -> Self {
        Self {
            draft,
            idempotency_key: Nullable::Absent,
            subject: Nullable::Absent,
            subject_label: None,
        }
    }

    /// Preenche `idempotency_key`.
    #[must_use]
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<Nullable<String>>) -> Self {
        self.idempotency_key = idempotency_key.into();
        self
    }

    /// Preenche `subject`.
    #[must_use]
    #[inline]
    pub fn subject(mut self, subject: impl Into<Nullable<WorkSubject>>) -> Self {
        self.subject = subject.into();
        self
    }

    /// Preenche `subject_label`.
    #[must_use]
    #[inline]
    pub fn subject_label(mut self, subject_label: impl Into<String>) -> Self {
        self.subject_label = Some(subject_label.into());
        self
    }
}

/// Uma tarefa por registro, numa transação (o lote "próxima ação").
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WorkNewTasks {
    /// Chave do lote (UUID). Reenviar o lote não duplica ninguém.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub batch_key: Nullable<String>,
    /// Até 500.
    pub items: Vec<WorkBatchItem>,
}

impl WorkNewTasks {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(items: impl IntoIterator<Item = impl Into<WorkBatchItem>>) -> Self {
        Self {
            items: items.into_iter().map(Into::into).collect(),
            batch_key: Nullable::Absent,
        }
    }

    /// Preenche `batch_key`.
    #[must_use]
    #[inline]
    pub fn batch_key(mut self, batch_key: impl Into<Nullable<String>>) -> Self {
        self.batch_key = batch_key.into();
        self
    }
}

/// Um apontamento novo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WorkNewTimeEntry {
    /// Os campos.
    pub draft: WorkTimeEntryDraft,
    /// Chave da tentativa de lançar (UUID). Repetir devolve o
    /// mesmo lançamento, sem somar a hora de novo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub idempotency_key: Nullable<String>,
    /// Para quem. Ausente = quem pede; outra pessoa pede
    /// `work.timesheet.approve`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub member_id: Nullable<String>,
}

impl WorkNewTimeEntry {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(draft: WorkTimeEntryDraft) -> Self {
        Self {
            draft,
            idempotency_key: Nullable::Absent,
            member_id: Nullable::Absent,
        }
    }

    /// Preenche `idempotency_key`.
    #[must_use]
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<Nullable<String>>) -> Self {
        self.idempotency_key = idempotency_key.into();
        self
    }

    /// Preenche `member_id`.
    #[must_use]
    #[inline]
    pub fn member_id(mut self, member_id: impl Into<Nullable<String>>) -> Self {
        self.member_id = member_id.into();
        self
    }
}

/// Uma visão nova.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WorkNewView {
    /// O nome (1 a 80 caracteres).
    pub name: String,
    /// A query da lista, com ou sem `?` (`cidade=Goiania&etapa=12`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
    /// A rota da lista (`/marketing/leads`).
    pub route: String,
    /// Da organização (pede `work.views.manage`) ou só minha.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shared: Option<bool>,
}

impl WorkNewView {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>, route: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            route: route.into(),
            query: None,
            shared: None,
        }
    }

    /// Preenche `query`.
    #[must_use]
    #[inline]
    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = Some(query.into());
        self
    }

    /// Preenche `shared`.
    #[must_use]
    #[inline]
    pub fn shared(mut self, shared: bool) -> Self {
        self.shared = Some(shared);
        self
    }
}

/// Um projeto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WorkProject {
    /// Orçamento em minutos.
    #[serde(default, with = "crate::wire::exact")]
    pub budget_minutes: Option<i64>,
    /// Para quem é.
    pub client_label: String,
    /// Código único na organização.
    pub code: String,
    /// Quando criou.
    pub created_at: DateTime<Utc>,
    /// Quem criou.
    pub created_by_member_id: String,
    /// Fim previsto.
    pub ends_on: Option<NaiveDate>,
    /// Id (Snowflake).
    pub id: String,
    /// O gerente.
    pub manager_member_id: Option<String>,
    /// O nome do gerente na hora da gravação.
    pub manager_name: Option<String>,
    /// O nome.
    pub name: String,
    /// Anotação livre.
    pub notes: String,
    /// Começo (`YYYY-MM-DD`).
    pub starts_on: NaiveDate,
    /// `planned`, `active`, `on_hold`, `done` ou `canceled`.
    pub status: WorkProjectStatus,
    /// Última mudança.
    pub updated_at: DateTime<Utc>,
}

/// Os campos de um projeto: o corpo do `POST` e do `PUT`.
///
/// O `PUT` substitui TODOS os campos: o ausente não é "manter",
/// é o padrão. `ends_on`, `budget_minutes` e `manager_member_id` ausentes
/// tiram o fim, o orçamento e o gerente; `client_label` e `notes` ausentes
/// apagam o texto. Quem muda um campo só manda o projeto inteiro como o leu.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WorkProjectDraft {
    /// Orçamento em minutos. Ausente = sem orçamento.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub budget_minutes: Nullable<i64>,
    /// Para quem é o projeto, como texto livre.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_label: Option<String>,
    /// Código curto, único na organização.
    pub code: String,
    /// Fim previsto (`YYYY-MM-DD`). Ausente = sem fim.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub ends_on: Nullable<NaiveDate>,
    /// O gerente (membro ativo).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub manager_member_id: Nullable<String>,
    /// O nome.
    pub name: String,
    /// Anotação livre.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// Começo (`YYYY-MM-DD`).
    pub starts_on: NaiveDate,
}

impl WorkProjectDraft {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(code: impl Into<String>, name: impl Into<String>, starts_on: NaiveDate) -> Self {
        Self {
            code: code.into(),
            name: name.into(),
            starts_on,
            budget_minutes: Nullable::Absent,
            client_label: None,
            ends_on: Nullable::Absent,
            manager_member_id: Nullable::Absent,
            notes: None,
        }
    }

    /// Preenche `budget_minutes`.
    #[must_use]
    #[inline]
    pub fn budget_minutes(mut self, budget_minutes: impl Into<Nullable<i64>>) -> Self {
        self.budget_minutes = budget_minutes.into();
        self
    }

    /// Preenche `client_label`.
    #[must_use]
    #[inline]
    pub fn client_label(mut self, client_label: impl Into<String>) -> Self {
        self.client_label = Some(client_label.into());
        self
    }

    /// Preenche `ends_on`.
    #[must_use]
    #[inline]
    pub fn ends_on(mut self, ends_on: impl Into<Nullable<NaiveDate>>) -> Self {
        self.ends_on = ends_on.into();
        self
    }

    /// Preenche `manager_member_id`.
    #[must_use]
    #[inline]
    pub fn manager_member_id(mut self, manager_member_id: impl Into<Nullable<String>>) -> Self {
        self.manager_member_id = manager_member_id.into();
        self
    }

    /// Preenche `notes`.
    #[must_use]
    #[inline]
    pub fn notes(mut self, notes: impl Into<String>) -> Self {
        self.notes = Some(notes.into());
        self
    }
}

string_enum! {
    /// A situação do projeto.
    pub enum WorkProjectStatus {
        Planned = "planned",
        Active = "active",
        OnHold = "on_hold",
        Done = "done",
        Canceled = "canceled",
    }
}

/// O projeto com as horas somadas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WorkProjectSummary {
    /// Minutos aprovados.
    #[serde(with = "crate::wire::exact")]
    pub approved_minutes: i64,
    /// Minutos aprovados que entram na cobrança.
    #[serde(with = "crate::wire::exact")]
    pub billable_approved_minutes: i64,
    /// Por pessoa, as recusadas fora. Até 200.
    pub members: Vec<WorkMemberMinutes>,
    /// O projeto.
    pub project: WorkProject,
    /// Minutos recusados.
    #[serde(with = "crate::wire::exact")]
    pub rejected_minutes: i64,
    /// Ordens concluídas.
    #[serde(with = "crate::wire::exact")]
    pub service_orders_done: i64,
    /// Ordens abertas ou em execução.
    #[serde(with = "crate::wire::exact")]
    pub service_orders_open: i64,
    /// Minutos esperando decisão.
    #[serde(with = "crate::wire::exact")]
    pub submitted_minutes: i64,
}

/// Uma página de projetos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WorkProjectsPage {
    /// Os projetos, código em ordem.
    pub items: Vec<WorkProject>,
    /// Cursor opaco da página seguinte. Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for WorkProjectsPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for WorkProjectsPage {
    type Item = WorkProject;
    fn into_items(self) -> Vec<WorkProject> {
        self.items
    }
}

/// O "Orçar" da ordem: as linhas do orçamento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WorkQuoteServiceOrder {
    /// De 1 a 100 linhas.
    pub lines: Vec<WorkServiceOrderQuoteLine>,
}

impl WorkQuoteServiceOrder {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(lines: impl IntoIterator<Item = impl Into<WorkServiceOrderQuoteLine>>) -> Self {
        Self {
            lines: lines.into_iter().map(Into::into).collect(),
        }
    }
}

/// Uma visão salva.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WorkSavedView {
    /// Criação.
    pub created_at: DateTime<Utc>,
    /// Quem pede pode trocar e apagar.
    pub editable: bool,
    /// Id (Snowflake).
    pub id: String,
    /// O nome.
    pub name: String,
    /// Quem salvou.
    pub owner_member_id: String,
    /// A query, sem o `?`.
    pub query: String,
    /// A rota da lista.
    pub route: String,
    /// Da organização.
    pub shared: bool,
    /// Última mudança.
    pub updated_at: DateTime<Utc>,
}

/// Uma ordem de serviço.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WorkServiceOrder {
    /// Minutos aprovados.
    #[serde(with = "crate::wire::exact")]
    pub approved_minutes: i64,
    /// O responsável.
    pub assignee_member_id: Option<String>,
    /// O nome do responsável na hora da gravação.
    pub assignee_name: Option<String>,
    /// Quando abriu.
    pub created_at: DateTime<Utc>,
    /// Quem abriu.
    pub created_by_member_id: String,
    /// Para quem.
    pub customer_label: String,
    /// O cliente do cadastro.
    pub customer_person_id: Option<String>,
    /// O pedido em detalhe.
    pub description: String,
    /// Quando concluiu.
    pub done_at: Option<DateTime<Utc>>,
    /// Os executantes; o primeiro é o responsável.
    pub executors: Vec<WorkServiceOrderExecutor>,
    /// Id (Snowflake).
    pub id: String,
    /// Minutos apontados, recusados fora.
    #[serde(with = "crate::wire::exact")]
    pub logged_minutes: i64,
    /// Número sequencial na organização.
    #[serde(with = "crate::wire::exact")]
    pub number: i64,
    /// O código do projeto.
    pub project_code: Option<String>,
    /// O projeto.
    pub project_id: Option<String>,
    /// O que foi feito.
    pub resolution: Option<String>,
    /// O documento de venda ligado (orçamento ou pedido): faturar é
    /// confirmá-lo pelas rotas de Vendas.
    pub sales_order_id: Option<String>,
    /// O número do documento de venda ligado.
    #[serde(default, with = "crate::wire::exact")]
    pub sales_order_number: Option<i64>,
    /// O dia combinado.
    pub scheduled_on: Option<NaiveDate>,
    /// `open`, `in_progress`, `done` ou `canceled`.
    pub status: WorkServiceOrderStatus,
    /// O que fazer.
    pub title: String,
    /// Última mudança.
    pub updated_at: DateTime<Utc>,
}

/// Os campos de uma ordem de serviço: o corpo do "Gerar O.S." do documento de
/// venda, que só precisa do título (o resto tem padrão ou vem da venda).
///
/// A edição (`PUT`) usa `UpdateServiceOrderBody`, que exige os executantes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WorkServiceOrderDraft {
    /// O responsável (membro ativo). Vai para a frente dos executantes.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub assignee_member_id: Nullable<String>,
    /// Para quem, como texto livre.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub customer_label: Option<String>,
    /// O cliente do cadastro, para faturar. Na ordem ligada a uma venda é o
    /// do documento, e este campo é ignorado.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub customer_person_id: Nullable<String>,
    /// O pedido em detalhe.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// A lista inteira de executantes (membros ativos), na ordem da tela.
    /// Troca a de antes; na ordem ligada a uma venda vai também para o
    /// pedido, e cada um precisa estar na equipe comercial ativa.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub executor_member_ids: Option<Vec<String>>,
    /// O projeto, quando a ordem é de um.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub project_id: Nullable<String>,
    /// O dia combinado (`YYYY-MM-DD`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub scheduled_on: Nullable<NaiveDate>,
    /// O que fazer, numa linha.
    pub title: String,
}

impl WorkServiceOrderDraft {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            assignee_member_id: Nullable::Absent,
            customer_label: None,
            customer_person_id: Nullable::Absent,
            description: None,
            executor_member_ids: None,
            project_id: Nullable::Absent,
            scheduled_on: Nullable::Absent,
        }
    }

    /// Preenche `assignee_member_id`.
    #[must_use]
    #[inline]
    pub fn assignee_member_id(mut self, assignee_member_id: impl Into<Nullable<String>>) -> Self {
        self.assignee_member_id = assignee_member_id.into();
        self
    }

    /// Preenche `customer_label`.
    #[must_use]
    #[inline]
    pub fn customer_label(mut self, customer_label: impl Into<String>) -> Self {
        self.customer_label = Some(customer_label.into());
        self
    }

    /// Preenche `customer_person_id`.
    #[must_use]
    #[inline]
    pub fn customer_person_id(mut self, customer_person_id: impl Into<Nullable<String>>) -> Self {
        self.customer_person_id = customer_person_id.into();
        self
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Preenche `executor_member_ids`.
    #[must_use]
    #[inline]
    pub fn executor_member_ids(
        mut self,
        executor_member_ids: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.executor_member_ids = Some(executor_member_ids.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `project_id`.
    #[must_use]
    #[inline]
    pub fn project_id(mut self, project_id: impl Into<Nullable<String>>) -> Self {
        self.project_id = project_id.into();
        self
    }

    /// Preenche `scheduled_on`.
    #[must_use]
    #[inline]
    pub fn scheduled_on(mut self, scheduled_on: impl Into<Nullable<NaiveDate>>) -> Self {
        self.scheduled_on = scheduled_on.into();
        self
    }
}

/// Um executante da ordem.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WorkServiceOrderExecutor {
    /// O membro.
    pub member_id: String,
    /// O nome na hora da gravação.
    pub name: String,
}

/// Uma linha do orçamento que a ordem pede.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WorkServiceOrderQuoteLine {
    /// Vazio = o nome da variante.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Quantidade, decimal em string, maior que zero.
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Preço negociado, decimal em string. Ausente = o da lista de preço.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub unit_price: Nullable<Decimal>,
    /// A variante do catálogo (o serviço ou o material).
    pub variant_id: String,
}

impl WorkServiceOrderQuoteLine {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(quantity: Decimal, variant_id: impl Into<String>) -> Self {
        Self {
            quantity,
            variant_id: variant_id.into(),
            description: None,
            unit_price: Nullable::Absent,
        }
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Preenche `unit_price`.
    #[must_use]
    #[inline]
    pub fn unit_price(mut self, unit_price: impl Into<Nullable<Decimal>>) -> Self {
        self.unit_price = unit_price.into();
        self
    }
}

string_enum! {
    /// A situação da ordem de serviço.
    pub enum WorkServiceOrderStatus {
        Open = "open",
        InProgress = "in_progress",
        Done = "done",
        Canceled = "canceled",
    }
}

/// A edição de uma ordem de serviço: o corpo do `PUT`.
///
/// O `PUT` substitui TODOS os campos: `project_id`,
/// `assignee_member_id`, `scheduled_on` e `customer_person_id` ausentes tiram
/// o vínculo, e os textos ausentes são apagados. `executor_member_ids` é
/// obrigatório: a lista ausente esvaziava a equipe da ordem e, na ordem
/// ligada a uma venda, era empurrada vazia para o pedido. Para tirar todos,
/// mande `[]`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WorkServiceOrderUpdate {
    /// O responsável (membro ativo). Ausente deixa a ordem sem responsável.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub assignee_member_id: Nullable<String>,
    /// Para quem, como texto livre. Ausente apaga.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub customer_label: Option<String>,
    /// O cliente do cadastro, para faturar. Na ordem ligada a uma venda é o
    /// do documento, e este campo é ignorado.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub customer_person_id: Nullable<String>,
    /// O pedido em detalhe. Ausente apaga.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// A lista inteira de executantes (membros ativos), na ordem da tela.
    /// Obrigatória: troca a de antes, e `[]` tira todos. Na ordem ligada a uma
    /// venda vai também para o pedido, e cada um precisa estar na equipe
    /// comercial ativa.
    pub executor_member_ids: Vec<String>,
    /// O projeto, quando a ordem é de um. Ausente desliga do projeto.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub project_id: Nullable<String>,
    /// O dia combinado (`YYYY-MM-DD`). Ausente tira o dia.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub scheduled_on: Nullable<NaiveDate>,
    /// O que fazer, numa linha.
    pub title: String,
}

impl WorkServiceOrderUpdate {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        executor_member_ids: impl IntoIterator<Item = impl Into<String>>,
        title: impl Into<String>,
    ) -> Self {
        Self {
            executor_member_ids: executor_member_ids.into_iter().map(Into::into).collect(),
            title: title.into(),
            assignee_member_id: Nullable::Absent,
            customer_label: None,
            customer_person_id: Nullable::Absent,
            description: None,
            project_id: Nullable::Absent,
            scheduled_on: Nullable::Absent,
        }
    }

    /// Preenche `assignee_member_id`.
    #[must_use]
    #[inline]
    pub fn assignee_member_id(mut self, assignee_member_id: impl Into<Nullable<String>>) -> Self {
        self.assignee_member_id = assignee_member_id.into();
        self
    }

    /// Preenche `customer_label`.
    #[must_use]
    #[inline]
    pub fn customer_label(mut self, customer_label: impl Into<String>) -> Self {
        self.customer_label = Some(customer_label.into());
        self
    }

    /// Preenche `customer_person_id`.
    #[must_use]
    #[inline]
    pub fn customer_person_id(mut self, customer_person_id: impl Into<Nullable<String>>) -> Self {
        self.customer_person_id = customer_person_id.into();
        self
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Preenche `project_id`.
    #[must_use]
    #[inline]
    pub fn project_id(mut self, project_id: impl Into<Nullable<String>>) -> Self {
        self.project_id = project_id.into();
        self
    }

    /// Preenche `scheduled_on`.
    #[must_use]
    #[inline]
    pub fn scheduled_on(mut self, scheduled_on: impl Into<Nullable<NaiveDate>>) -> Self {
        self.scheduled_on = scheduled_on.into();
        self
    }
}

/// Uma página de ordens de serviço.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WorkServiceOrdersPage {
    /// As ordens, número maior primeiro.
    pub items: Vec<WorkServiceOrder>,
    /// Cursor opaco da página seguinte. Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for WorkServiceOrdersPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for WorkServiceOrdersPage {
    type Item = WorkServiceOrder;
    fn into_items(self) -> Vec<WorkServiceOrder> {
        self.items
    }
}

/// Muda a situação do projeto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WorkSetProjectStatus {
    /// A situação pedida.
    pub status: WorkProjectStatus,
}

impl WorkSetProjectStatus {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(status: WorkProjectStatus) -> Self {
        Self { status }
    }
}

/// Muda a situação da ordem.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WorkSetServiceOrderStatus {
    /// O que foi feito, obrigatório para concluir.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resolution: Option<String>,
    /// A situação pedida.
    pub status: WorkServiceOrderStatus,
}

impl WorkSetServiceOrderStatus {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(status: WorkServiceOrderStatus) -> Self {
        Self {
            status,
            resolution: None,
        }
    }

    /// Preenche `resolution`.
    #[must_use]
    #[inline]
    pub fn resolution(mut self, resolution: impl Into<String>) -> Self {
        self.resolution = Some(resolution.into());
        self
    }
}

/// Conclui, reabre ou cancela.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WorkSetTaskStatus {
    /// A situação pedida.
    pub status: WorkTaskStatus,
}

impl WorkSetTaskStatus {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(status: WorkTaskStatus) -> Self {
        Self { status }
    }
}

/// O registro para o qual a tarefa aponta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WorkSubject {
    /// Id do registro.
    pub id: String,
    /// Tipo do registro no módulo: `lead` (`marketing`), `employment` ou
    /// `application` (`hr`).
    pub kind: WorkSubjectKind,
    /// Módulo dono do registro (`marketing`).
    pub module: String,
}

impl WorkSubject {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(id: impl Into<String>, kind: WorkSubjectKind, module: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            kind,
            module: module.into(),
        }
    }
}

string_enum! {
    /// Tipo do registro de uma tarefa: só documenta os valores, o fio
    /// é texto. `lead` com `module = marketing`; `employment` e `application` com
    /// `module = hr`.
    pub enum WorkSubjectKind {
        Lead = "lead",
        Employment = "employment",
        Application = "application",
    }
}

/// Uma tarefa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WorkTask {
    /// Vale o dia, e não a hora.
    pub all_day: bool,
    /// Com quem fica.
    pub assignee_member_id: Option<String>,
    /// O nome do responsável na hora da gravação.
    pub assignee_name: Option<String>,
    /// Criação.
    pub created_at: DateTime<Utc>,
    /// Quem criou.
    pub created_by_member_id: String,
    /// Quando foi feita.
    pub done_at: Option<DateTime<Utc>>,
    /// Quem a deu por feita.
    pub done_by_member_id: Option<String>,
    /// Até quando.
    pub due_at: Option<DateTime<Utc>>,
    /// Id (Snowflake).
    pub id: String,
    /// `todo`, `call`, `message`, `email`, `meeting` ou `visit`.
    pub kind: WorkTaskKind,
    /// Anotação.
    pub note: String,
    /// Quando o lembrete saiu.
    pub reminded_at: Option<DateTime<Utc>>,
    /// `open`, `done` ou `canceled`.
    pub status: WorkTaskStatus,
    /// O registro.
    pub subject: Option<WorkSubject>,
    /// O nome do registro gravado na criação.
    pub subject_label: Option<String>,
    /// O que fazer.
    pub title: String,
    /// Última mudança.
    pub updated_at: DateTime<Utc>,
}

/// Os campos editáveis de uma tarefa: o corpo do `PUT`.
///
/// O `PUT` substitui TODOS os campos: o ausente não é "manter",
/// é o padrão. Prazo ausente tira o prazo, responsável ausente deixa a tarefa
/// sem responsável, `kind` ausente volta a `todo`, `note` ausente apaga a
/// anotação e `all_day` ausente é `false`. Quem quer mudar um campo só manda
/// a tarefa inteira como a leu.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WorkTaskDraft {
    /// Vale o dia, e não a hora. Pede `due_at`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub all_day: Option<bool>,
    /// Com quem fica (membro ativo da organização).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub assignee_member_id: Nullable<String>,
    /// Até quando (RFC 3339). No dia inteiro, o começo do dia no fuso de quem
    /// grava.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub due_at: Nullable<DateTime<Utc>>,
    /// O tipo. Padrão: `todo` (no `PUT`, o ausente troca o tipo atual por
    /// `todo`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub kind: Nullable<WorkTaskKind>,
    /// Anotação livre (até 2000 caracteres).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// O que fazer (1 a 200 caracteres, uma linha).
    pub title: String,
}

impl WorkTaskDraft {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            all_day: None,
            assignee_member_id: Nullable::Absent,
            due_at: Nullable::Absent,
            kind: Nullable::Absent,
            note: None,
        }
    }

    /// Preenche `all_day`.
    #[must_use]
    #[inline]
    pub fn all_day(mut self, all_day: bool) -> Self {
        self.all_day = Some(all_day);
        self
    }

    /// Preenche `assignee_member_id`.
    #[must_use]
    #[inline]
    pub fn assignee_member_id(mut self, assignee_member_id: impl Into<Nullable<String>>) -> Self {
        self.assignee_member_id = assignee_member_id.into();
        self
    }

    /// Preenche `due_at`.
    #[must_use]
    #[inline]
    pub fn due_at(mut self, due_at: impl Into<Nullable<DateTime<Utc>>>) -> Self {
        self.due_at = due_at.into();
        self
    }

    /// Preenche `kind`.
    #[must_use]
    #[inline]
    pub fn kind(mut self, kind: impl Into<Nullable<WorkTaskKind>>) -> Self {
        self.kind = kind.into();
        self
    }

    /// Preenche `note`.
    #[must_use]
    #[inline]
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }
}

string_enum! {
    /// De quem são as tarefas pedidas.
    pub enum WorkTaskOwner {
        Mine = "mine",
        All = "all",
        Member = "member",
    }
}

string_enum! {
    /// A situação da tarefa.
    pub enum WorkTaskStatus {
        Open = "open",
        Done = "done",
        Canceled = "canceled",
    }
}

/// As contagens de "Minhas tarefas" (só as abertas).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WorkTaskSummary {
    /// Sem prazo.
    pub no_date: i32,
    /// Prazo passado.
    pub overdue: i32,
    /// Vence hoje.
    pub today: i32,
    /// Vence depois.
    pub upcoming: i32,
}

string_enum! {
    /// A janela do prazo, no dia de quem pergunta.
    pub enum WorkTaskWindow {
        Any = "any",
        Overdue = "overdue",
        Today = "today",
        Upcoming = "upcoming",
        NoDate = "no_date",
    }
}

/// Página de tarefas: prazo mais perto primeiro, sem prazo por último.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WorkTasksPage {
    /// As tarefas.
    pub items: Vec<WorkTask>,
    /// Cursor opaco da página seguinte. Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for WorkTasksPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for WorkTasksPage {
    type Item = WorkTask;
    fn into_items(self) -> Vec<WorkTask> {
        self.items
    }
}

string_enum! {
    /// A decisão sobre um lote de horas.
    pub enum WorkTimeDecision {
        Approve = "approve",
        Reject = "reject",
        Reopen = "reopen",
    }
}

/// O lote decidido.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WorkTimeDecisionResult {
    /// Os apontamentos como ficaram.
    pub items: Vec<WorkTimeEntry>,
}

/// Uma página de apontamentos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WorkTimeEntriesPage {
    /// Os apontamentos, dia mais recente primeiro.
    pub items: Vec<WorkTimeEntry>,
    /// Cursor opaco da página seguinte. Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for WorkTimeEntriesPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for WorkTimeEntriesPage {
    type Item = WorkTimeEntry;
    fn into_items(self) -> Vec<WorkTimeEntry> {
        self.items
    }
}

/// Um apontamento de horas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WorkTimeEntry {
    /// Entra na cobrança.
    pub billable: bool,
    /// Quando lançou.
    pub created_at: DateTime<Utc>,
    /// Quem lançou.
    pub created_by_member_id: String,
    /// Quando decidiu.
    pub decided_at: Option<DateTime<Utc>>,
    /// Quem decidiu.
    pub decided_by_member_id: Option<String>,
    /// O que foi feito.
    pub description: String,
    /// Id (Snowflake).
    pub id: String,
    /// De quem são as horas.
    pub member_id: String,
    /// O nome.
    pub member_name: String,
    /// Minutos.
    pub minutes: i32,
    /// O código do projeto.
    pub project_code: Option<String>,
    /// O projeto.
    pub project_id: Option<String>,
    /// O motivo da recusa.
    pub reject_reason: Option<String>,
    /// A ordem de serviço.
    pub service_order_id: Option<String>,
    /// O número da ordem.
    #[serde(default, with = "crate::wire::exact")]
    pub service_order_number: Option<i64>,
    /// `submitted`, `approved` ou `rejected`.
    pub status: WorkTimeEntryStatus,
    /// Última mudança.
    pub updated_at: DateTime<Utc>,
    /// O dia (`YYYY-MM-DD`).
    pub work_date: NaiveDate,
}

/// Os campos de um apontamento: o corpo do `PUT`, e do `POST` junto da chave.
///
/// O `PUT` substitui TODOS os campos: `project_id` e
/// `service_order_id` ausentes desligam o apontamento do projeto e da ordem,
/// `billable` ausente é `false` e `description` ausente apaga o texto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WorkTimeEntryDraft {
    /// Entra na cobrança do cliente.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub billable: Option<bool>,
    /// O que foi feito.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Minutos (1 a 1440). O dia da pessoa soma no máximo 1440.
    pub minutes: i32,
    /// O projeto. Ao menos este ou `service_order_id`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub project_id: Nullable<String>,
    /// A ordem de serviço. Só com ela, vale o projeto dela.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub service_order_id: Nullable<String>,
    /// O dia trabalhado (`YYYY-MM-DD`). Aceita até o dia seguinte ao de hoje
    /// em UTC (folga do fuso de quem está à frente de UTC, item
    /// 4); depois disso é 422.
    pub work_date: NaiveDate,
}

impl WorkTimeEntryDraft {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(minutes: i32, work_date: NaiveDate) -> Self {
        Self {
            minutes,
            work_date,
            billable: None,
            description: None,
            project_id: Nullable::Absent,
            service_order_id: Nullable::Absent,
        }
    }

    /// Preenche `billable`.
    #[must_use]
    #[inline]
    pub fn billable(mut self, billable: bool) -> Self {
        self.billable = Some(billable);
        self
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Preenche `project_id`.
    #[must_use]
    #[inline]
    pub fn project_id(mut self, project_id: impl Into<Nullable<String>>) -> Self {
        self.project_id = project_id.into();
        self
    }

    /// Preenche `service_order_id`.
    #[must_use]
    #[inline]
    pub fn service_order_id(mut self, service_order_id: impl Into<Nullable<String>>) -> Self {
        self.service_order_id = service_order_id.into();
        self
    }
}

string_enum! {
    /// A situação do apontamento.
    pub enum WorkTimeEntryStatus {
        Submitted = "submitted",
        Approved = "approved",
        Rejected = "rejected",
    }
}

/// Troca query, nome e alcance de uma visão.
///
/// O `PUT` substitui os três campos, e os três são obrigatórios
/// : `shared` ausente tornava privada, sem aviso, uma visão da
/// organização, e `query` ausente apagava o filtro. Para limpar o filtro,
/// mande `query: ""`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WorkViewUpdate {
    /// O nome.
    pub name: String,
    /// A query nova (substitui a anterior; `""` limpa o filtro).
    pub query: String,
    /// Da organização ou só minha. Obrigatório: tirar da organização é
    /// mandar `false`, nunca omitir.
    pub shared: bool,
}

impl WorkViewUpdate {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>, query: impl Into<String>, shared: bool) -> Self {
        Self {
            name: name.into(),
            query: query.into(),
            shared,
        }
    }
}

/// Página de visões.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WorkViewsPage {
    /// As visões.
    pub items: Vec<WorkSavedView>,
    /// Cursor opaco da página seguinte. Vazio = última página.
    pub next_page_token: String,
}

impl crate::Page for WorkViewsPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for WorkViewsPage {
    type Item = WorkSavedView;
    fn into_items(self) -> Vec<WorkSavedView> {
        self.items
    }
}
