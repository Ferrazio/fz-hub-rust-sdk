//! Chamadas com parâmetros opcionais do módulo `hr`.
// Gerado por scripts/generate.ts. Não edite.

use super::{
    HrAbsencesPage, HrApplicationsPage, HrApprovalRules, HrBenefitEnrollmentsPage, HrBenefitPlans,
    HrColleaguesPage, HrCompetenciesPage, HrDevelopmentPlansPage, HrEmployeeDocumentsPage,
    HrEmployment, HrEmploymentSchedule, HrEmploymentsPage, HrEsocialBatchesPage,
    HrEsocialEventsPage, HrFeedback, HrFeedbacksPage, HrGoal, HrGoalCheckInsPage, HrGoalsPage,
    HrHolidays, HrHourBankEntry, HrIndicators, HrJobFamiliesPage, HrJobOpeningsPage, HrJobsPage,
    HrMovementBatchItemsPage, HrMovementBatchesPage, HrMovementReasons, HrMovementsPage,
    HrMySchedule, HrMySurveysPage, HrMyTimeSheet, HrOccupationalExam, HrOccupationalExams,
    HrOccupationalExamsDue, HrOrgChart, HrPayrollEntries, HrPayrollEntry, HrPayrollItems,
    HrPayrollLines, HrPayrollRunsPage, HrPendingTrainingsPage, HrPositionRisks, HrPositionsPage,
    HrPpeDeliveries, HrPpeDelivery, HrReviewCyclesPage, HrReviewSubjectsPage, HrReviewsPage,
    HrSalaryGradesPage, HrSignatureRequest, HrSignatureRequestsPage, HrSurveysPage,
    HrTerminationsPage, HrTimeImportsPage, HrTimeSheet, HrTrainingClassesPage,
    HrTrainingEnrollmentsPage, HrTrainingsPage, HrVacationPeriodsPage, HrVacationRequest,
    HrVacationRequestsPage, HrWorkAccident, HrWorkAccidents, HrWorkSchedules,
};
use crate::call::{operation, paginated};
use chrono::NaiveDate;

operation! {
    /// Chamada de `hr().admissions().create_admission`.
    AdmissionsCreateAdmission -> HrEmployment
}
impl AdmissionsCreateAdmission {
    /// Opcional, 1 a 128 caracteres ASCII visiveis. Repetir o pedido com a mesma chave devolve o registro ja gravado, sem gravar outro
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `hr().benefits().list_benefit_enrollments`.
    BenefitsListBenefitEnrollments -> HrBenefitEnrollmentsPage
}
impl BenefitsListBenefitEnrollments {
    /// Só de um vínculo.
    #[inline]
    pub fn employment_id(mut self, employment_id: &str) -> Self {
        self.0.set_query("employment_id", &employment_id);
        self
    }

    /// Só de um plano.
    #[inline]
    pub fn plan_id(mut self, plan_id: &str) -> Self {
        self.0.set_query("plan_id", &plan_id);
        self
    }

    /// Só numa situação: `active`, `ended` ou `cancelled`.
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(
    BenefitsListBenefitEnrollments,
    HrBenefitEnrollmentsPage,
    items
);

operation! {
    /// Chamada de `hr().benefits().list_benefit_plans`.
    BenefitsListBenefitPlans -> HrBenefitPlans
}
impl BenefitsListBenefitPlans {
    /// Inclui os arquivados (pede `hr.beneficios.plano.manage`).
    #[inline]
    pub fn archived(mut self, archived: bool) -> Self {
        self.0.set_query("archived", &archived);
        self
    }
}

operation! {
    /// Chamada de `hr().climate().list_surveys`.
    ClimateListSurveys -> HrSurveysPage
}
impl ClimateListSurveys {
    /// `draft`, `open` ou `closed`. Ausente = todas.
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(ClimateListSurveys, HrSurveysPage, items);

operation! {
    /// Chamada de `hr().competencies().list_competencies`.
    CompetenciesListCompetencies -> HrCompetenciesPage
}
impl CompetenciesListCompetencies {
    /// `active` ou `archived`. Ausente = todas.
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// `behavioral`, `technical` ou `leadership`. Ausente = todos.
    #[inline]
    pub fn kind(mut self, kind: &str) -> Self {
        self.0.set_query("kind", &kind);
        self
    }

    /// Trecho do nome.
    #[inline]
    pub fn q(mut self, q: &str) -> Self {
        self.0.set_query("q", &q);
        self
    }

    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(CompetenciesListCompetencies, HrCompetenciesPage, items);

operation! {
    /// Chamada de `hr().documents().list_documents`.
    DocumentsListDocuments -> HrEmployeeDocumentsPage
}
impl DocumentsListDocuments {
    /// Só os deste vínculo.
    #[inline]
    pub fn employment_id(mut self, employment_id: &str) -> Self {
        self.0.set_query("employment_id", &employment_id);
        self
    }

    /// Só os que vencem até esta data (`AAAA-MM-DD`): o painel de vencimentos.
    #[inline]
    pub fn expiring_before(mut self, expiring_before: NaiveDate) -> Self {
        self.0.set_query("expiring_before", &expiring_before);
        self
    }

    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(DocumentsListDocuments, HrEmployeeDocumentsPage, items);

operation! {
    /// Chamada de `hr().employments().get_timeline`.
    EmploymentsGetTimeline -> HrMovementsPage
}
impl EmploymentsGetTimeline {
    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(EmploymentsGetTimeline, HrMovementsPage, items);

operation! {
    /// Chamada de `hr().employments().list_employments`.
    EmploymentsListEmployments -> HrEmploymentsPage
}
impl EmploymentsListEmployments {
    /// `draft`, `active`, `on_leave`, `terminated` ou `cancelled`. Ausente = todos.
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Só os desta unidade.
    #[inline]
    pub fn unit_id(mut self, unit_id: &str) -> Self {
        self.0.set_query("unit_id", &unit_id);
        self
    }

    /// Só os deste cargo.
    #[inline]
    pub fn job_id(mut self, job_id: &str) -> Self {
        self.0.set_query("job_id", &job_id);
        self
    }

    /// Busca por nome ou matrícula.
    #[inline]
    pub fn q(mut self, q: &str) -> Self {
        self.0.set_query("q", &q);
        self
    }

    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(EmploymentsListEmployments, HrEmploymentsPage, items);

operation! {
    /// Chamada de `hr().esocial().list_esocial_batches`.
    EsocialListEsocialBatches -> HrEsocialBatchesPage
}
impl EsocialListEsocialBatches {
    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(EsocialListEsocialBatches, HrEsocialBatchesPage, items);

operation! {
    /// Chamada de `hr().esocial().list_esocial_events`.
    EsocialListEsocialEvents -> HrEsocialEventsPage
}
impl EsocialListEsocialEvents {
    /// Só desta situação.
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Só deste tipo (`S-2200`...).
    #[inline]
    pub fn event_type(mut self, event_type: &str) -> Self {
        self.0.set_query("event_type", &event_type);
        self
    }

    /// Só deste vínculo.
    #[inline]
    pub fn employment_id(mut self, employment_id: &str) -> Self {
        self.0.set_query("employment_id", &employment_id);
        self
    }

    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(EsocialListEsocialEvents, HrEsocialEventsPage, items);

operation! {
    /// Chamada de `hr().indicators().get_indicators`.
    IndicatorsGetIndicators -> HrIndicators
}
impl IndicatorsGetIndicators {
    /// Primeiro mês (`AAAA-MM`). Sem ele, cinco meses antes de `to`.
    #[inline]
    pub fn from(mut self, from: &str) -> Self {
        self.0.set_query("from", &from);
        self
    }

    /// Último mês (`AAAA-MM`), no máximo o corrente. Sem ele, o mês corrente.
    #[inline]
    pub fn to(mut self, to: &str) -> Self {
        self.0.set_query("to", &to);
        self
    }
}

operation! {
    /// Chamada de `hr().jobs().list_job_families`.
    JobsListJobFamilies -> HrJobFamiliesPage
}
impl JobsListJobFamilies {
    /// Busca por nome.
    #[inline]
    pub fn q(mut self, q: &str) -> Self {
        self.0.set_query("q", &q);
        self
    }

    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(JobsListJobFamilies, HrJobFamiliesPage, items);

operation! {
    /// Chamada de `hr().jobs().list_jobs`.
    JobsListJobs -> HrJobsPage
}
impl JobsListJobs {
    /// Busca por nome.
    #[inline]
    pub fn q(mut self, q: &str) -> Self {
        self.0.set_query("q", &q);
        self
    }

    /// Só os desta família.
    #[inline]
    pub fn family_id(mut self, family_id: &str) -> Self {
        self.0.set_query("family_id", &family_id);
        self
    }

    /// `active` ou `retired`. Ausente = todos.
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(JobsListJobs, HrJobsPage, items);

operation! {
    /// Chamada de `hr().jobs().list_salary_grades`.
    JobsListSalaryGrades -> HrSalaryGradesPage
}
impl JobsListSalaryGrades {
    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(JobsListSalaryGrades, HrSalaryGradesPage, items);

operation! {
    /// Chamada de `hr().leave().create_vacation_request`.
    LeaveCreateVacationRequest -> HrVacationRequest
}
impl LeaveCreateVacationRequest {
    /// Opcional, 1 a 128 caracteres ASCII visiveis. Repetir o pedido com a mesma chave devolve o registro ja gravado, sem gravar outro
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `hr().leave().list_absences`.
    LeaveListAbsences -> HrAbsencesPage
}
impl LeaveListAbsences {
    /// Só os deste vínculo.
    #[inline]
    pub fn employment_id(mut self, employment_id: &str) -> Self {
        self.0.set_query("employment_id", &employment_id);
        self
    }

    /// Só os deste status.
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(LeaveListAbsences, HrAbsencesPage, items);

operation! {
    /// Chamada de `hr().leave().list_holidays`.
    LeaveListHolidays -> HrHolidays
}
impl LeaveListHolidays {
    /// Só os deste ano. Ausente = todos.
    #[inline]
    pub fn year(mut self, year: i32) -> Self {
        self.0.set_query("year", &year);
        self
    }
}

operation! {
    /// Chamada de `hr().leave().list_vacation_periods`.
    LeaveListVacationPeriods -> HrVacationPeriodsPage
}
impl LeaveListVacationPeriods {
    /// Só os deste vínculo.
    #[inline]
    pub fn employment_id(mut self, employment_id: &str) -> Self {
        self.0.set_query("employment_id", &employment_id);
        self
    }

    /// Só os deste status.
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(LeaveListVacationPeriods, HrVacationPeriodsPage, items);

operation! {
    /// Chamada de `hr().leave().list_vacation_requests`.
    LeaveListVacationRequests -> HrVacationRequestsPage
}
impl LeaveListVacationRequests {
    /// Só os deste vínculo.
    #[inline]
    pub fn employment_id(mut self, employment_id: &str) -> Self {
        self.0.set_query("employment_id", &employment_id);
        self
    }

    /// Só os deste status.
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(LeaveListVacationRequests, HrVacationRequestsPage, items);

operation! {
    /// Chamada de `hr().movements().list_movement_batches`.
    MovementsListMovementBatches -> HrMovementBatchesPage
}
impl MovementsListMovementBatches {
    /// Só os deste status.
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(MovementsListMovementBatches, HrMovementBatchesPage, items);

operation! {
    /// Chamada de `hr().movements().list_movement_batch_items`.
    MovementsListMovementBatchItems -> HrMovementBatchItemsPage
}
impl MovementsListMovementBatchItems {
    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(
    MovementsListMovementBatchItems,
    HrMovementBatchItemsPage,
    items
);

operation! {
    /// Chamada de `hr().movements().list_movements`.
    MovementsListMovements -> HrMovementsPage
}
impl MovementsListMovements {
    /// Só as deste vínculo.
    #[inline]
    pub fn employment_id(mut self, employment_id: &str) -> Self {
        self.0.set_query("employment_id", &employment_id);
        self
    }

    /// Só as deste status (`pending_approval` = fila de aprovação).
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Só as deste tipo.
    #[inline]
    pub fn kind(mut self, kind: &str) -> Self {
        self.0.set_query("kind", &kind);
        self
    }

    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(MovementsListMovements, HrMovementsPage, items);

operation! {
    /// Chamada de `hr().occupational_exams().list_occupational_exams`.
    OccupationalExamsListOccupationalExams -> HrOccupationalExams
}
impl OccupationalExamsListOccupationalExams {
    /// Inclui os cancelados.
    #[inline]
    pub fn cancelled(mut self, cancelled: bool) -> Self {
        self.0.set_query("cancelled", &cancelled);
        self
    }
}

operation! {
    /// Chamada de `hr().occupational_exams().list_occupational_exams_due`.
    OccupationalExamsListOccupationalExamsDue -> HrOccupationalExamsDue
}
impl OccupationalExamsListOccupationalExamsDue {
    /// Dias à frente (padrão 30, até 365).
    #[inline]
    pub fn within_days(mut self, within_days: i32) -> Self {
        self.0.set_query("within_days", &within_days);
        self
    }
}

operation! {
    /// Chamada de `hr().occupational_exams().record_occupational_exam`.
    OccupationalExamsRecordOccupationalExam -> HrOccupationalExam
}
impl OccupationalExamsRecordOccupationalExam {
    /// Opcional, 1 a 128 caracteres ASCII visiveis. Repetir o pedido com a mesma chave devolve o registro ja gravado, sem gravar outro
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `hr().payroll().add_payroll_entry`.
    PayrollAddPayrollEntry -> HrPayrollEntry
}
impl PayrollAddPayrollEntry {
    /// Opcional, 1 a 128 caracteres ASCII visiveis. Repetir o pedido com a mesma chave devolve o registro ja gravado, sem gravar outro
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `hr().payroll().list_payroll_entries`.
    PayrollListPayrollEntries -> HrPayrollEntries
}
impl PayrollListPayrollEntries {
    /// Só deste tipo de folha; sem ele, todos.
    #[inline]
    pub fn run_kind(mut self, run_kind: &str) -> Self {
        self.0.set_query("run_kind", &run_kind);
        self
    }

    /// Só deste vínculo; sem ele, todos.
    #[inline]
    pub fn employment_id(mut self, employment_id: &str) -> Self {
        self.0.set_query("employment_id", &employment_id);
        self
    }
}

operation! {
    /// Chamada de `hr().payroll().list_payroll_items`.
    PayrollListPayrollItems -> HrPayrollItems
}
impl PayrollListPayrollItems {
    /// Inclui as arquivadas.
    #[inline]
    pub fn archived(mut self, archived: bool) -> Self {
        self.0.set_query("archived", &archived);
        self
    }
}

operation! {
    /// Chamada de `hr().payroll().list_payroll_lines`.
    PayrollListPayrollLines -> HrPayrollLines
}
impl PayrollListPayrollLines {
    /// Só as linhas deste vínculo; sem ele, todas.
    #[inline]
    pub fn employment_id(mut self, employment_id: &str) -> Self {
        self.0.set_query("employment_id", &employment_id);
        self
    }

    /// Tamanho da página. Aparado pelo serviço (padrão 50, teto 200).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(PayrollListPayrollLines, HrPayrollLines, items);

operation! {
    /// Chamada de `hr().payroll().list_payroll_runs`.
    PayrollListPayrollRuns -> HrPayrollRunsPage
}
impl PayrollListPayrollRuns {
    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(PayrollListPayrollRuns, HrPayrollRunsPage, items);

operation! {
    /// Chamada de `hr().performance().create_goal`.
    PerformanceCreateGoal -> HrGoal
}
impl PerformanceCreateGoal {
    /// Opcional, 1 a 128 caracteres ASCII visiveis. Repetir o pedido com a mesma chave devolve o registro ja gravado, sem gravar outro
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `hr().performance().list_development_plans`.
    PerformanceListDevelopmentPlans -> HrDevelopmentPlansPage
}
impl PerformanceListDevelopmentPlans {
    /// Só os deste vínculo.
    #[inline]
    pub fn employment_id(mut self, employment_id: &str) -> Self {
        self.0.set_query("employment_id", &employment_id);
        self
    }

    /// `active`, `completed` ou `cancelled`. Ausente = todos.
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(
    PerformanceListDevelopmentPlans,
    HrDevelopmentPlansPage,
    items
);

operation! {
    /// Chamada de `hr().performance().list_feedbacks`.
    PerformanceListFeedbacks -> HrFeedbacksPage
}
impl PerformanceListFeedbacks {
    /// Só os recebidos por este vínculo.
    #[inline]
    pub fn employment_id(mut self, employment_id: &str) -> Self {
        self.0.set_query("employment_id", &employment_id);
        self
    }

    /// `praise` ou `improvement`. Ausente = os dois.
    #[inline]
    pub fn kind(mut self, kind: &str) -> Self {
        self.0.set_query("kind", &kind);
        self
    }

    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(PerformanceListFeedbacks, HrFeedbacksPage, items);

operation! {
    /// Chamada de `hr().performance().list_goal_check_ins`.
    PerformanceListGoalCheckIns -> HrGoalCheckInsPage
}
impl PerformanceListGoalCheckIns {
    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(PerformanceListGoalCheckIns, HrGoalCheckInsPage, items);

operation! {
    /// Chamada de `hr().performance().list_goals`.
    PerformanceListGoals -> HrGoalsPage
}
impl PerformanceListGoals {
    /// Só as deste vínculo.
    #[inline]
    pub fn employment_id(mut self, employment_id: &str) -> Self {
        self.0.set_query("employment_id", &employment_id);
        self
    }

    /// `active`, `achieved`, `missed` ou `cancelled`. Ausente = todas.
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(PerformanceListGoals, HrGoalsPage, items);

operation! {
    /// Chamada de `hr().portal().create_my_goal`.
    PortalCreateMyGoal -> HrGoal
}
impl PortalCreateMyGoal {
    /// Opcional, 1 a 128 caracteres ASCII visiveis. Repetir o pedido com a mesma chave devolve o registro ja gravado, sem gravar outro
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `hr().portal().create_my_vacation_request`.
    PortalCreateMyVacationRequest -> HrVacationRequest
}
impl PortalCreateMyVacationRequest {
    /// Opcional, 1 a 128 caracteres ASCII visiveis. Repetir o pedido com a mesma chave devolve o registro ja gravado, sem gravar outro
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `hr().portal().get_my_schedule`.
    PortalGetMySchedule -> HrMySchedule
}
impl PortalGetMySchedule {
    /// Primeiro dia (`AAAA-MM-DD`). Ausente = hoje.
    #[inline]
    pub fn from(mut self, from: NaiveDate) -> Self {
        self.0.set_query("from", &from);
        self
    }

    /// Último dia (`AAAA-MM-DD`), até 62 dias de intervalo. Ausente = treze
    /// dias depois do primeiro.
    #[inline]
    pub fn to(mut self, to: NaiveDate) -> Self {
        self.0.set_query("to", &to);
        self
    }
}

operation! {
    /// Chamada de `hr().portal().get_my_time_sheet`.
    PortalGetMyTimeSheet -> HrMyTimeSheet
}
impl PortalGetMyTimeSheet {
    /// O primeiro dia (`AAAA-MM-DD`); sem ele, o primeiro do mês corrente.
    #[inline]
    pub fn from(mut self, from: NaiveDate) -> Self {
        self.0.set_query("from", &from);
        self
    }

    /// O último dia (`AAAA-MM-DD`); sem ele, o último do mês de `from`. Até
    /// 62 dias.
    #[inline]
    pub fn to(mut self, to: NaiveDate) -> Self {
        self.0.set_query("to", &to);
        self
    }
}

operation! {
    /// Chamada de `hr().portal().give_feedback`.
    PortalGiveFeedback -> HrFeedback
}
impl PortalGiveFeedback {
    /// Opcional, 1 a 128 caracteres ASCII visiveis. Repetir o pedido com a mesma chave devolve o registro ja gravado, sem gravar outro
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `hr().portal().list_colleagues`.
    PortalListColleagues -> HrColleaguesPage
}
impl PortalListColleagues {
    /// Só os desta unidade.
    #[inline]
    pub fn unit_id(mut self, unit_id: &str) -> Self {
        self.0.set_query("unit_id", &unit_id);
        self
    }

    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(PortalListColleagues, HrColleaguesPage, items);

operation! {
    /// Chamada de `hr().portal().list_my_absences`.
    PortalListMyAbsences -> HrAbsencesPage
}
impl PortalListMyAbsences {
    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(PortalListMyAbsences, HrAbsencesPage, items);

operation! {
    /// Chamada de `hr().portal().list_my_development_plans`.
    PortalListMyDevelopmentPlans -> HrDevelopmentPlansPage
}
impl PortalListMyDevelopmentPlans {
    /// `active`, `completed` ou `cancelled`. Ausente = todos.
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(PortalListMyDevelopmentPlans, HrDevelopmentPlansPage, items);

operation! {
    /// Chamada de `hr().portal().list_my_documents`.
    PortalListMyDocuments -> HrEmployeeDocumentsPage
}
impl PortalListMyDocuments {
    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(PortalListMyDocuments, HrEmployeeDocumentsPage, items);

operation! {
    /// Chamada de `hr().portal().list_my_employments`.
    PortalListMyEmployments -> HrEmploymentsPage
}
impl PortalListMyEmployments {
    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(PortalListMyEmployments, HrEmploymentsPage, items);

operation! {
    /// Chamada de `hr().portal().list_my_feedbacks`.
    PortalListMyFeedbacks -> HrFeedbacksPage
}
impl PortalListMyFeedbacks {
    /// `received` (padrão), `given` ou `public` (o mural).
    #[inline]
    pub fn r#box(mut self, r#box: &str) -> Self {
        self.0.set_query("box", &r#box);
        self
    }

    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(PortalListMyFeedbacks, HrFeedbacksPage, items);

operation! {
    /// Chamada de `hr().portal().list_my_goal_check_ins`.
    PortalListMyGoalCheckIns -> HrGoalCheckInsPage
}
impl PortalListMyGoalCheckIns {
    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(PortalListMyGoalCheckIns, HrGoalCheckInsPage, items);

operation! {
    /// Chamada de `hr().portal().list_my_goals`.
    PortalListMyGoals -> HrGoalsPage
}
impl PortalListMyGoals {
    /// `active`, `achieved`, `missed` ou `cancelled`. Ausente = todas.
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(PortalListMyGoals, HrGoalsPage, items);

operation! {
    /// Chamada de `hr().portal().list_my_review_results`.
    PortalListMyReviewResults -> HrReviewSubjectsPage
}
impl PortalListMyReviewResults {
    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(PortalListMyReviewResults, HrReviewSubjectsPage, items);

operation! {
    /// Chamada de `hr().portal().list_my_reviews`.
    PortalListMyReviews -> HrReviewsPage
}
impl PortalListMyReviews {
    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(PortalListMyReviews, HrReviewsPage, items);

operation! {
    /// Chamada de `hr().portal().list_my_surveys`.
    PortalListMySurveys -> HrMySurveysPage
}
impl PortalListMySurveys {
    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(PortalListMySurveys, HrMySurveysPage, items);

operation! {
    /// Chamada de `hr().portal().list_my_team`.
    PortalListMyTeam -> HrEmploymentsPage
}
impl PortalListMyTeam {
    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(PortalListMyTeam, HrEmploymentsPage, items);

operation! {
    /// Chamada de `hr().portal().list_my_vacation_periods`.
    PortalListMyVacationPeriods -> HrVacationPeriodsPage
}
impl PortalListMyVacationPeriods {
    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(PortalListMyVacationPeriods, HrVacationPeriodsPage, items);

operation! {
    /// Chamada de `hr().portal().list_my_vacation_requests`.
    PortalListMyVacationRequests -> HrVacationRequestsPage
}
impl PortalListMyVacationRequests {
    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(PortalListMyVacationRequests, HrVacationRequestsPage, items);

operation! {
    /// Chamada de `hr().positions().get_org_chart`.
    PositionsGetOrgChart -> HrOrgChart
}
impl PositionsGetOrgChart {
    /// Posição raiz do recorte. Ausente = as raízes (posições sem superior).
    #[inline]
    pub fn root_position_id(mut self, root_position_id: &str) -> Self {
        self.0.set_query("root_position_id", &root_position_id);
        self
    }

    /// Só as posições desta unidade.
    #[inline]
    pub fn unit_id(mut self, unit_id: &str) -> Self {
        self.0.set_query("unit_id", &unit_id);
        self
    }

    /// Níveis abaixo da raiz. Ausente ou 0 = sem limite (teto 20).
    #[inline]
    pub fn depth(mut self, depth: i32) -> Self {
        self.0.set_query("depth", &depth);
        self
    }

    /// Nós por página. Aparado pelo serviço (padrão 200, teto 500).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(PositionsGetOrgChart, HrOrgChart, items);

operation! {
    /// Chamada de `hr().positions().list_positions`.
    PositionsListPositions -> HrPositionsPage
}
impl PositionsListPositions {
    /// Só as desta unidade.
    #[inline]
    pub fn unit_id(mut self, unit_id: &str) -> Self {
        self.0.set_query("unit_id", &unit_id);
        self
    }

    /// `open`, `filled`, `frozen` ou `closed`. Ausente = todas.
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Só as deste cargo.
    #[inline]
    pub fn job_id(mut self, job_id: &str) -> Self {
        self.0.set_query("job_id", &job_id);
        self
    }

    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(PositionsListPositions, HrPositionsPage, items);

operation! {
    /// Chamada de `hr().recruitment().list_applications`.
    RecruitmentListApplications -> HrApplicationsPage
}
impl RecruitmentListApplications {
    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(RecruitmentListApplications, HrApplicationsPage, items);

operation! {
    /// Chamada de `hr().recruitment().list_job_openings`.
    RecruitmentListJobOpenings -> HrJobOpeningsPage
}
impl RecruitmentListJobOpenings {
    /// `open`, `paused`, `filled` ou `cancelled`. Ausente = todas.
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Trecho do título.
    #[inline]
    pub fn q(mut self, q: &str) -> Self {
        self.0.set_query("q", &q);
        self
    }

    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(RecruitmentListJobOpenings, HrJobOpeningsPage, items);

operation! {
    /// Chamada de `hr().reviews().list_review_cycles`.
    ReviewsListReviewCycles -> HrReviewCyclesPage
}
impl ReviewsListReviewCycles {
    /// `draft`, `open`, `calibration` ou `closed`. Ausente = todos.
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(ReviewsListReviewCycles, HrReviewCyclesPage, items);

operation! {
    /// Chamada de `hr().reviews().list_review_subjects`.
    ReviewsListReviewSubjects -> HrReviewSubjectsPage
}
impl ReviewsListReviewSubjects {
    /// Só a unidade (da abertura).
    #[inline]
    pub fn unit_id(mut self, unit_id: &str) -> Self {
        self.0.set_query("unit_id", &unit_id);
        self
    }

    /// Só quem ainda não tem nota final.
    #[inline]
    pub fn unrated(mut self, unrated: bool) -> Self {
        self.0.set_query("unrated", &unrated);
        self
    }

    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(ReviewsListReviewSubjects, HrReviewSubjectsPage, items);

operation! {
    /// Chamada de `hr().schedules().get_employment_schedule`.
    SchedulesGetEmploymentSchedule -> HrEmploymentSchedule
}
impl SchedulesGetEmploymentSchedule {
    /// Primeiro dia (`AAAA-MM-DD`). Ausente = hoje.
    #[inline]
    pub fn from(mut self, from: NaiveDate) -> Self {
        self.0.set_query("from", &from);
        self
    }

    /// Último dia (`AAAA-MM-DD`), até 62 dias de intervalo. Ausente = treze
    /// dias depois do primeiro.
    #[inline]
    pub fn to(mut self, to: NaiveDate) -> Self {
        self.0.set_query("to", &to);
        self
    }
}

operation! {
    /// Chamada de `hr().schedules().list_work_schedules`.
    SchedulesListWorkSchedules -> HrWorkSchedules
}
impl SchedulesListWorkSchedules {
    /// `true` traz também as arquivadas.
    #[inline]
    pub fn archived(mut self, archived: bool) -> Self {
        self.0.set_query("archived", &archived);
        self
    }
}

operation! {
    /// Chamada de `hr().settings().list_approval_rules`.
    SettingsListApprovalRules -> HrApprovalRules
}
impl SettingsListApprovalRules {
    /// Só as deste alvo (`movement`, `vacation`, `absence`, `admission`).
    /// Ausente = todas.
    #[inline]
    pub fn target_kind(mut self, target_kind: &str) -> Self {
        self.0.set_query("target_kind", &target_kind);
        self
    }
}

operation! {
    /// Chamada de `hr().settings().list_movement_reasons`.
    SettingsListMovementReasons -> HrMovementReasons
}
impl SettingsListMovementReasons {
    /// Só os deste tipo de movimentação. Ausente = todos.
    #[inline]
    pub fn kind(mut self, kind: &str) -> Self {
        self.0.set_query("kind", &kind);
        self
    }
}

operation! {
    /// Chamada de `hr().signatures().create_signature_request`.
    SignaturesCreateSignatureRequest -> HrSignatureRequest
}
impl SignaturesCreateSignatureRequest {
    /// Opcional, 1 a 128 caracteres ASCII visiveis. Repetir o pedido com a mesma chave devolve o registro ja gravado, sem gravar outro
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `hr().signatures().list_signature_requests`.
    SignaturesListSignatureRequests -> HrSignatureRequestsPage
}
impl SignaturesListSignatureRequests {
    /// Só os deste vínculo.
    #[inline]
    pub fn employment_id(mut self, employment_id: &str) -> Self {
        self.0.set_query("employment_id", &employment_id);
        self
    }

    /// Só os deste estado.
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(
    SignaturesListSignatureRequests,
    HrSignatureRequestsPage,
    items
);

operation! {
    /// Chamada de `hr().sst().list_position_risks`.
    SstListPositionRisks -> HrPositionRisks
}
impl SstListPositionRisks {
    /// Só a posição; vazio traz todas do alcance.
    #[inline]
    pub fn position_id(mut self, position_id: &str) -> Self {
        self.0.set_query("position_id", &position_id);
        self
    }

    /// Inclui os encerrados.
    #[inline]
    pub fn ended(mut self, ended: bool) -> Self {
        self.0.set_query("ended", &ended);
        self
    }
}

operation! {
    /// Chamada de `hr().sst().list_ppe_deliveries`.
    SstListPpeDeliveries -> HrPpeDeliveries
}
impl SstListPpeDeliveries {
    /// Só o vínculo; vazio traz o alcance inteiro.
    #[inline]
    pub fn employment_id(mut self, employment_id: &str) -> Self {
        self.0.set_query("employment_id", &employment_id);
        self
    }

    /// Só as que estão com o colaborador e trocam até N dias à frente
    /// (1 a 365).
    #[inline]
    pub fn due_within_days(mut self, due_within_days: i32) -> Self {
        self.0.set_query("due_within_days", &due_within_days);
        self
    }

    /// Inclui devolvidas e canceladas.
    #[inline]
    pub fn closed(mut self, closed: bool) -> Self {
        self.0.set_query("closed", &closed);
        self
    }
}

operation! {
    /// Chamada de `hr().sst().list_work_accidents`.
    SstListWorkAccidents -> HrWorkAccidents
}
impl SstListWorkAccidents {
    /// Só o vínculo; vazio traz o alcance inteiro.
    #[inline]
    pub fn employment_id(mut self, employment_id: &str) -> Self {
        self.0.set_query("employment_id", &employment_id);
        self
    }

    /// Inclui os cancelados.
    #[inline]
    pub fn cancelled(mut self, cancelled: bool) -> Self {
        self.0.set_query("cancelled", &cancelled);
        self
    }
}

operation! {
    /// Chamada de `hr().sst().record_ppe_delivery`.
    SstRecordPpeDelivery -> HrPpeDelivery
}
impl SstRecordPpeDelivery {
    /// Opcional, 1 a 128 caracteres ASCII visiveis. Repetir o pedido com a mesma chave devolve o registro ja gravado, sem gravar outro
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `hr().sst().record_work_accident`.
    SstRecordWorkAccident -> HrWorkAccident
}
impl SstRecordWorkAccident {
    /// Opcional, 1 a 128 caracteres ASCII visiveis. Repetir o pedido com a mesma chave devolve o registro ja gravado, sem gravar outro
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `hr().terminations().list_terminations`.
    TerminationsListTerminations -> HrTerminationsPage
}
impl TerminationsListTerminations {
    /// Só os deste vínculo.
    #[inline]
    pub fn employment_id(mut self, employment_id: &str) -> Self {
        self.0.set_query("employment_id", &employment_id);
        self
    }

    /// Só os deste status.
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(TerminationsListTerminations, HrTerminationsPage, items);

operation! {
    /// Chamada de `hr().time().add_hour_bank_entry`.
    TimeAddHourBankEntry -> HrHourBankEntry
}
impl TimeAddHourBankEntry {
    /// Opcional, 1 a 128 caracteres ASCII visiveis. Repetir o pedido com a mesma chave devolve o registro ja gravado, sem gravar outro
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `hr().time().get_time_sheet`.
    TimeGetTimeSheet -> HrTimeSheet
}
impl TimeGetTimeSheet {
    /// O primeiro dia (`AAAA-MM-DD`); sem ele, o primeiro do mês corrente.
    #[inline]
    pub fn from(mut self, from: NaiveDate) -> Self {
        self.0.set_query("from", &from);
        self
    }

    /// O último dia (`AAAA-MM-DD`); sem ele, o último do mês de `from`. Até
    /// 62 dias.
    #[inline]
    pub fn to(mut self, to: NaiveDate) -> Self {
        self.0.set_query("to", &to);
        self
    }
}

operation! {
    /// Chamada de `hr().time().list_time_imports`.
    TimeListTimeImports -> HrTimeImportsPage
}
impl TimeListTimeImports {
    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(TimeListTimeImports, HrTimeImportsPage, items);

operation! {
    /// Chamada de `hr().trainings().list_training_classes`.
    TrainingsListTrainingClasses -> HrTrainingClassesPage
}
impl TrainingsListTrainingClasses {
    /// Só as turmas deste treinamento.
    #[inline]
    pub fn training_id(mut self, training_id: &str) -> Self {
        self.0.set_query("training_id", &training_id);
        self
    }

    /// `scheduled`, `completed` ou `cancelled`. Ausente = todas.
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(TrainingsListTrainingClasses, HrTrainingClassesPage, items);

operation! {
    /// Chamada de `hr().trainings().list_training_enrollments`.
    TrainingsListTrainingEnrollments -> HrTrainingEnrollmentsPage
}
impl TrainingsListTrainingEnrollments {
    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(
    TrainingsListTrainingEnrollments,
    HrTrainingEnrollmentsPage,
    items
);

operation! {
    /// Chamada de `hr().trainings().list_training_pending`.
    TrainingsListTrainingPending -> HrPendingTrainingsPage
}
impl TrainingsListTrainingPending {
    /// Só os vínculos desta unidade.
    #[inline]
    pub fn unit_id(mut self, unit_id: &str) -> Self {
        self.0.set_query("unit_id", &unit_id);
        self
    }

    /// `expiring`, `expired` ou `missing`. Ausente = as três.
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Só este treinamento.
    #[inline]
    pub fn training_id(mut self, training_id: &str) -> Self {
        self.0.set_query("training_id", &training_id);
        self
    }

    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(TrainingsListTrainingPending, HrPendingTrainingsPage, items);

operation! {
    /// Chamada de `hr().trainings().list_trainings`.
    TrainingsListTrainings -> HrTrainingsPage
}
impl TrainingsListTrainings {
    /// `active` ou `archived`. Ausente = todos.
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Trecho do nome.
    #[inline]
    pub fn q(mut self, q: &str) -> Self {
        self.0.set_query("q", &q);
        self
    }

    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(TrainingsListTrainings, HrTrainingsPage, items);
