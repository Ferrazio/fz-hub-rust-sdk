//! Rotas do módulo `hr`.
// Gerado por scripts/generate.ts. Não edite.

use super::ops;
use super::{
    HrAbsence, HrAbsenceHealth, HrAbsenceInput, HrAbsenceType, HrAbsenceTypeInput, HrAbsenceTypes,
    HrAccessGranted, HrAdmissionInput, HrApplication, HrApplicationHireInput, HrApplicationInput,
    HrApplicationMoveInput, HrApplicationMoves, HrApprovalRule, HrApprovalRuleInput, HrBankAccount,
    HrBankAccountInput, HrBenefitCancelInput, HrBenefitEndInput, HrBenefitEnrollment,
    HrBenefitEnrollmentInput, HrBenefitMonth, HrBenefitPlan, HrBenefitPlanInput, HrCareerMatrix,
    HrChecklist, HrCompensation, HrCompetency, HrCompetencyInput, HrCompetencyStatusInput,
    HrDashboard, HrDecision, HrDeleted, HrDependent, HrDependentInput, HrDependents,
    HrDevelopmentActionInput, HrDevelopmentActionStatusInput, HrDevelopmentPlan,
    HrDevelopmentPlanCloseInput, HrDevelopmentPlanInput, HrDiversity, HrDiversityInput,
    HrDocumentType, HrDocumentTypeInput, HrDocumentTypes, HrEmployeeDocument,
    HrEmployeeDocumentInput, HrEmployment, HrEmploymentTrainings, HrEmploymentsPage,
    HrEsocialEvent, HrEsocialEventDetail, HrEsocialGenerateInput, HrEsocialGenerated,
    HrEsocialOverview, HrEsocialSettings, HrEsocialSettlement, HrEsocialSettlementDispatch,
    HrFeedbackInput, HrGoal, HrGoalCheckInInput, HrGoalCloseInput, HrGoalInput, HrGrantAccessInput,
    HrHiredApplication, HrHoliday, HrHolidayInput, HrHourBank, HrHourBankAgreement,
    HrHourBankAgreementEndInput, HrHourBankAgreementInput, HrHourBankEntryInput, HrJob,
    HrJobCompetencies, HrJobCompetenciesInput, HrJobFamily, HrJobFamilyInput, HrJobInput,
    HrJobOpening, HrJobOpeningInput, HrJobOpeningStatusInput, HrJobTrainings, HrJobTrainingsInput,
    HrLaborData, HrLaborDataInput, HrMovement, HrMovementBatch, HrMovementBatchInput,
    HrMovementBatchSubmitInput, HrMovementBatchView, HrMovementInput, HrMovementReason,
    HrMovementReasonInput, HrMovementReasonUpdate, HrMyBenefits, HrMyCompetencies, HrMyHourBank,
    HrMyPayslips, HrMySurvey, HrMyTrainings, HrOccupationalExam, HrOccupationalExamCancelInput,
    HrOccupationalExamInput, HrOccupationalExamRestrictions, HrOccupationalExams,
    HrOpenedReviewCycle, HrPayrollCalculated, HrPayrollCalculationInput, HrPayrollDispatch,
    HrPayrollEntryInput, HrPayrollImportInput, HrPayrollItem, HrPayrollItemInput,
    HrPayrollItemVersionInput, HrPayrollRun, HrPayrollRunDetail, HrPayrollSettings,
    HrPayrollTables, HrPayrollVersionInput, HrPosition, HrPositionInput, HrPositionRisk,
    HrPositionRiskEnd, HrPositionRiskInput, HrPositionRiskUpdate, HrPositionStatusInput,
    HrPpeDeliveries, HrPpeDelivery, HrPpeDeliveryInput, HrPpeReturnInput, HrRecruitmentFunnel,
    HrRecruitmentFunnelInput, HrReportingLine, HrReview, HrReviewAnswerInput,
    HrReviewCalibrationInput, HrReviewCycle, HrReviewCycleInput, HrReviewCycleOpenInput,
    HrReviewCycleStepInput, HrReviewPeerInput, HrReviewProposalInput, HrReviewResult,
    HrReviewSubject, HrSalaryGrade, HrSalaryGradeInput, HrSalaryRange, HrSalaryRangeInput,
    HrSalaryRanges, HrScheduleAssignInput, HrScheduleAssignment, HrSetManagerInput, HrSettings,
    HrSettingsInput, HrSignatureCancelInput, HrSignatureFields, HrSignatureRequest,
    HrSignatureRequestInput, HrSstCancelInput, HrSurvey, HrSurveyCloseInput, HrSurveyInput,
    HrSurveyOpenInput, HrSurveyResponseInput, HrSurveyResults, HrTermination, HrTerminationInput,
    HrTimeClosing, HrTimeClosingInput, HrTimeClosingList, HrTimeClosingOutcome,
    HrTimeClosingReopenInput, HrTimeImport, HrTimeImportInput, HrTimePunch,
    HrTimePunchDisregardInput, HrTimePunchInput, HrTraining, HrTrainingAttendanceInput,
    HrTrainingCertificateInput, HrTrainingClass, HrTrainingClassInput, HrTrainingClassVersionInput,
    HrTrainingEnrollInput, HrTrainingEnrollment, HrTrainingInput, HrTrainingStatusInput,
    HrVacationRequest, HrVacationRequestInput, HrWorkAccident, HrWorkAccidentDetails,
    HrWorkAccidentEsocialInput, HrWorkAccidentInput, HrWorkAccidentIssueInput, HrWorkSchedule,
    HrWorkScheduleInput, HrWorkSchedules,
};
use crate::{Call, Ferrazio, RawResponse};
use reqwest::Method;

/// Rotas de `hr`. Acesso: `fz.hr()`.
#[derive(Debug, Clone)]
pub struct Hr(pub(crate) Ferrazio);

impl Hr {
    /// Rotas de `hr.admissions`.
    pub fn admissions(&self) -> Admissions {
        Admissions(self.0.clone())
    }

    /// Rotas de `hr.benefits`.
    pub fn benefits(&self) -> Benefits {
        Benefits(self.0.clone())
    }

    /// Rotas de `hr.climate`.
    pub fn climate(&self) -> Climate {
        Climate(self.0.clone())
    }

    /// Rotas de `hr.competencies`.
    pub fn competencies(&self) -> Competencies {
        Competencies(self.0.clone())
    }

    /// Rotas de `hr.dashboard`.
    pub fn dashboard(&self) -> Dashboard {
        Dashboard(self.0.clone())
    }

    /// Rotas de `hr.documents`.
    pub fn documents(&self) -> Documents {
        Documents(self.0.clone())
    }

    /// Rotas de `hr.employments`.
    pub fn employments(&self) -> Employments {
        Employments(self.0.clone())
    }

    /// Rotas de `hr.esocial`.
    pub fn esocial(&self) -> Esocial {
        Esocial(self.0.clone())
    }

    /// Rotas de `hr.indicators`.
    pub fn indicators(&self) -> Indicators {
        Indicators(self.0.clone())
    }

    /// Rotas de `hr.jobs`.
    pub fn jobs(&self) -> Jobs {
        Jobs(self.0.clone())
    }

    /// Rotas de `hr.leave`.
    pub fn leave(&self) -> Leave {
        Leave(self.0.clone())
    }

    /// Rotas de `hr.movements`.
    pub fn movements(&self) -> Movements {
        Movements(self.0.clone())
    }

    /// Rotas de `hr.occupational_exams`.
    pub fn occupational_exams(&self) -> OccupationalExams {
        OccupationalExams(self.0.clone())
    }

    /// Rotas de `hr.payroll`.
    pub fn payroll(&self) -> Payroll {
        Payroll(self.0.clone())
    }

    /// Rotas de `hr.performance`.
    pub fn performance(&self) -> Performance {
        Performance(self.0.clone())
    }

    /// Rotas de `hr.portal`.
    pub fn portal(&self) -> Portal {
        Portal(self.0.clone())
    }

    /// Rotas de `hr.positions`.
    pub fn positions(&self) -> Positions {
        Positions(self.0.clone())
    }

    /// Rotas de `hr.recruitment`.
    pub fn recruitment(&self) -> Recruitment {
        Recruitment(self.0.clone())
    }

    /// Rotas de `hr.reviews`.
    pub fn reviews(&self) -> Reviews {
        Reviews(self.0.clone())
    }

    /// Rotas de `hr.schedules`.
    pub fn schedules(&self) -> Schedules {
        Schedules(self.0.clone())
    }

    /// Rotas de `hr.settings`.
    pub fn settings(&self) -> Settings {
        Settings(self.0.clone())
    }

    /// Rotas de `hr.signatures`.
    pub fn signatures(&self) -> Signatures {
        Signatures(self.0.clone())
    }

    /// Rotas de `hr.sst`.
    pub fn sst(&self) -> Sst {
        Sst(self.0.clone())
    }

    /// Rotas de `hr.terminations`.
    pub fn terminations(&self) -> Terminations {
        Terminations(self.0.clone())
    }

    /// Rotas de `hr.time`.
    pub fn time(&self) -> Time {
        Time(self.0.clone())
    }

    /// Rotas de `hr.trainings`.
    pub fn trainings(&self) -> Trainings {
        Trainings(self.0.clone())
    }
}

/// Rotas de `hr.admissions`. Acesso: `fz.hr().admissions()`.
#[derive(Debug, Clone)]
pub struct Admissions(pub(crate) Ferrazio);

impl Admissions {
    /// `DELETE /v1/hr/admissions/{id}`: cancela a admissão.
    ///
    /// O rascunho vira `cancelled` (o registro fica, para auditoria).
    ///
    /// - `id`: Id do vínculo em rascunho
    ///
    /// Rota: `DELETE /v1/hr/admissions/{id}`
    #[inline]
    pub fn cancel_admission(&self, id: &str) -> Call<HrEmployment> {
        Call::json(&self.0, Method::DELETE, "/v1/hr/admissions/{id}", &[&id])
    }

    /// `POST /v1/hr/admissions/{id}/confirm`: confirma a admissão.
    ///
    /// O vínculo vira `active` e a movimentação de admissão entra na linha do tempo.
    ///
    /// - `id`: Id do vínculo em rascunho
    ///
    /// Rota: `POST /v1/hr/admissions/{id}/confirm`
    #[inline]
    pub fn confirm_admission(&self, id: &str) -> Call<HrEmployment> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/admissions/{id}/confirm",
            &[&id],
        )
    }

    /// `POST /v1/hr/admissions`: abre uma admissão (rascunho).
    ///
    /// O vínculo nasce `draft` e só vira `active` no `confirm`. Salário fora da
    /// faixa do grau pede `out_of_range_reason` e vira aprovação.
    ///
    /// Rota: `POST /v1/hr/admissions`
    #[inline]
    pub fn create_admission(&self, body: &HrAdmissionInput) -> ops::AdmissionsCreateAdmission {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hr/admissions", &[]);
        call.set_json(body);
        ops::AdmissionsCreateAdmission(call)
    }

    /// `POST /v1/hr/admissions/{id}/grant-access`: concede acesso ao sistema.
    ///
    /// Faz da pessoa um membro ativo da organização, dá o perfil escolhido e manda
    /// o convite para ela criar a própria senha; ninguém define a senha de outra
    /// pessoa. Repetir reenvia o convite. Exige `member.create` aqui e
    /// `hr.admissao.admissao.manage` no `hr`; o perfil exige `member.update`,
    /// conferido pelo IAM. Vai pelo canal de streaming com
    /// `GRANT_ACCESS_BUDGET`.
    ///
    /// - `id`: Id do vínculo (rascunho, ativo ou afastado)
    ///
    /// Rota: `POST /v1/hr/admissions/{id}/grant-access`
    #[inline]
    pub fn grant_access(&self, id: &str, body: &HrGrantAccessInput) -> Call<HrAccessGranted> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/admissions/{id}/grant-access",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PATCH /v1/hr/admissions/{id}`: edita o rascunho de admissão.
    ///
    /// Manda o registro inteiro com a `version` lida; versão velha responde `409`.
    ///
    /// - `id`: Id do vínculo em rascunho
    ///
    /// Rota: `PATCH /v1/hr/admissions/{id}`
    #[inline]
    pub fn update_admission(&self, id: &str, body: &HrAdmissionInput) -> Call<HrEmployment> {
        let mut call = Call::json(&self.0, Method::PATCH, "/v1/hr/admissions/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `hr.benefits`. Acesso: `fz.hr().benefits()`.
#[derive(Debug, Clone)]
pub struct Benefits(pub(crate) Ferrazio);

impl Benefits {
    /// `DELETE /v1/hr/benefit-plans/{id}`: arquiva o plano.
    ///
    /// Sai do catálogo e não recebe adesão nova; as adesões terminadas seguem no
    /// histórico.
    ///
    /// - `id`: Id do plano
    ///
    /// Rota: `DELETE /v1/hr/benefit-plans/{id}`
    #[inline]
    pub fn archive_benefit_plan(&self, id: &str) -> Call<HrDeleted> {
        Call::json(&self.0, Method::DELETE, "/v1/hr/benefit-plans/{id}", &[&id])
    }

    /// `POST /v1/hr/benefit-enrollments/{id}/cancel`: cancela a adesão que ainda
    /// não começou.
    ///
    /// A cancelada não entra na conta de mês nenhum e não emite evento. Depois do
    /// primeiro dia, só terminar.
    ///
    /// - `id`: Id da adesão
    ///
    /// Rota: `POST /v1/hr/benefit-enrollments/{id}/cancel`
    #[inline]
    pub fn cancel_benefit_enrollment(
        &self,
        id: &str,
        body: &HrBenefitCancelInput,
    ) -> Call<HrBenefitEnrollment> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/benefit-enrollments/{id}/cancel",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/benefit-plans`: cria um plano de benefício.
    ///
    /// O tipo decide o teto legal do desconto e se aceita dependente; o nome é
    /// único entre os planos vivos da organização. Só auditoria, sem evento.
    ///
    /// Rota: `POST /v1/hr/benefit-plans`
    #[inline]
    pub fn create_benefit_plan(&self, body: &HrBenefitPlanInput) -> Call<HrBenefitPlan> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hr/benefit-plans", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/benefit-enrollments/{id}/end`: termina a adesão num dia.
    ///
    /// Emite `hr.benefit.ended`. O desligamento termina as adesões ativas sozinho,
    /// no último dia de trabalho.
    ///
    /// - `id`: Id da adesão
    ///
    /// Rota: `POST /v1/hr/benefit-enrollments/{id}/end`
    #[inline]
    pub fn end_benefit_enrollment(
        &self,
        id: &str,
        body: &HrBenefitEndInput,
    ) -> Call<HrBenefitEnrollment> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/benefit-enrollments/{id}/end",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/benefit-enrollments`: adere o vínculo a um plano.
    ///
    /// Emite `hr.benefit.enrolled`.
    ///
    /// Rota: `POST /v1/hr/benefit-enrollments`
    #[inline]
    pub fn enroll_benefit(&self, body: &HrBenefitEnrollmentInput) -> Call<HrBenefitEnrollment> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hr/benefit-enrollments", &[]);
        call.set_json(body);
        call
    }

    /// `GET /v1/hr/benefits/month`: a conta dos benefícios no mês.
    ///
    /// Por adesão: custo, desconto do colaborador e parte da empresa,
    /// proporcionais aos dias cobertos e com os tetos legais. É a estimativa com
    /// os valores de hoje do plano e do salário; a folha congela a dela.
    ///
    /// Rota: `GET /v1/hr/benefits/month`
    #[inline]
    pub fn get_benefit_month(&self, month: &str) -> Call<HrBenefitMonth> {
        let mut call = Call::json(&self.0, Method::GET, "/v1/hr/benefits/month", &[]);
        call.set_query("month", &month);
        call
    }

    /// `GET /v1/hr/benefit-enrollments`: as adesões dos vínculos do escopo.
    ///
    /// Da mais nova para a mais velha. O gestor vê as do time.
    ///
    /// Rota: `GET /v1/hr/benefit-enrollments`
    #[inline]
    pub fn list_benefit_enrollments(&self) -> ops::BenefitsListBenefitEnrollments {
        ops::BenefitsListBenefitEnrollments(Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/benefit-enrollments",
            &[],
        ))
    }

    /// `GET /v1/hr/benefit-plans`: o catálogo de benefícios da organização.
    ///
    /// Por tipo e nome, com a contagem de adesões ativas. Com `archived=true` os
    /// arquivados vêm no fim.
    ///
    /// Rota: `GET /v1/hr/benefit-plans`
    #[inline]
    pub fn list_benefit_plans(&self) -> ops::BenefitsListBenefitPlans {
        ops::BenefitsListBenefitPlans(Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/benefit-plans",
            &[],
        ))
    }

    /// `PUT /v1/hr/benefit-plans/{id}`: altera o plano.
    ///
    /// Valor e regra mudam a conta dos meses daqui para a frente e a estimativa
    /// dos passados (a folha congela o valor do mês dela).
    ///
    /// - `id`: Id do plano
    ///
    /// Rota: `PUT /v1/hr/benefit-plans/{id}`
    #[inline]
    pub fn update_benefit_plan(&self, id: &str, body: &HrBenefitPlanInput) -> Call<HrBenefitPlan> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/hr/benefit-plans/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `hr.climate`. Acesso: `fz.hr().climate()`.
#[derive(Debug, Clone)]
pub struct Climate(pub(crate) Ferrazio);

impl Climate {
    /// `POST /v1/hr/surveys/{id}/close`: fecha a pesquisa antes do prazo.
    ///
    /// No dia seguinte à data de fechamento ela fecha sozinha. Sai
    /// `hr.survey.closed`.
    ///
    /// - `id`: Id da pesquisa
    ///
    /// Rota: `POST /v1/hr/surveys/{id}/close`
    #[inline]
    pub fn close_survey(&self, id: &str, body: &HrSurveyCloseInput) -> Call<HrSurvey> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hr/surveys/{id}/close", &[&id]);
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/surveys`: cria uma pesquisa em rascunho.
    ///
    /// Perguntas `scale` (1 a 5) e no máximo uma `enps` (0 a 10). Sem texto
    /// livre nesta fase.
    ///
    /// Rota: `POST /v1/hr/surveys`
    #[inline]
    pub fn create_survey(&self, body: &HrSurveyInput) -> Call<HrSurvey> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hr/surveys", &[]);
        call.set_json(body);
        call
    }

    /// `DELETE /v1/hr/surveys/{id}`: descarta o rascunho.
    ///
    /// Só rascunho: a pesquisa aberta ou fechada fica para o histórico.
    ///
    /// - `id`: Id da pesquisa
    ///
    /// Rota: `DELETE /v1/hr/surveys/{id}`
    #[inline]
    pub fn discard_survey(&self, id: &str, version: i64) -> Call<HrDeleted> {
        let mut call = Call::json(&self.0, Method::DELETE, "/v1/hr/surveys/{id}", &[&id]);
        call.set_query("version", &version);
        call
    }

    /// `GET /v1/hr/surveys/{id}`: uma pesquisa com as perguntas.
    ///
    /// Nunca traz resposta: o resultado agregado fica em `/results`.
    ///
    /// - `id`: Id da pesquisa
    ///
    /// Rota: `GET /v1/hr/surveys/{id}`
    #[inline]
    pub fn get_survey(&self, id: &str) -> Call<HrSurvey> {
        Call::json(&self.0, Method::GET, "/v1/hr/surveys/{id}", &[&id])
    }

    /// `GET /v1/hr/surveys/{id}/results`: o resultado da pesquisa fechada.
    ///
    /// Média e distribuição por pergunta, eNPS, por recorte: a organização e as
    /// unidades com pelo menos 5 respostas, sem deixar uma unidade pequena sair
    /// por subtração. Nenhuma resposta individual.
    ///
    /// - `id`: Id da pesquisa
    ///
    /// Rota: `GET /v1/hr/surveys/{id}/results`
    #[inline]
    pub fn get_survey_results(&self, id: &str) -> Call<HrSurveyResults> {
        Call::json(&self.0, Method::GET, "/v1/hr/surveys/{id}/results", &[&id])
    }

    /// `GET /v1/hr/surveys`: as pesquisas de clima da organização.
    ///
    /// Cada item traz a situação, o público da abertura e quantas pessoas já
    /// responderam; as perguntas só vêm no detalhe.
    ///
    /// Rota: `GET /v1/hr/surveys`
    #[inline]
    pub fn list_surveys(&self) -> ops::ClimateListSurveys {
        ops::ClimateListSurveys(Call::json(&self.0, Method::GET, "/v1/hr/surveys", &[]))
    }

    /// `POST /v1/hr/surveys/{id}/open`: abre a pesquisa até `close_date`.
    ///
    /// Conta o público (pessoas com vínculo ativo ou afastado) e recusa abaixo de
    /// 5, porque nenhum recorte chegaria ao mínimo. Sai `hr.survey.opened`.
    ///
    /// - `id`: Id da pesquisa
    ///
    /// Rota: `POST /v1/hr/surveys/{id}/open`
    #[inline]
    pub fn open_survey(&self, id: &str, body: &HrSurveyOpenInput) -> Call<HrSurvey> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hr/surveys/{id}/open", &[&id]);
        call.set_json(body);
        call
    }

    /// `PUT /v1/hr/surveys/{id}`: edita o rascunho.
    ///
    /// Manda o registro inteiro, com a lista de perguntas na ordem nova. Depois
    /// de aberta, a pesquisa não muda mais.
    ///
    /// - `id`: Id da pesquisa
    ///
    /// Rota: `PUT /v1/hr/surveys/{id}`
    #[inline]
    pub fn update_survey(&self, id: &str, body: &HrSurveyInput) -> Call<HrSurvey> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/hr/surveys/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `hr.competencies`. Acesso: `fz.hr().competencies()`.
#[derive(Debug, Clone)]
pub struct Competencies(pub(crate) Ferrazio);

impl Competencies {
    /// `POST /v1/hr/competencies`: cria uma competência.
    ///
    /// Nasce ativa no catálogo da organização. O nome é único na organização,
    /// sem diferença de maiúsculas e contando as arquivadas (409 se repetir).
    ///
    /// Rota: `POST /v1/hr/competencies`
    #[inline]
    pub fn create_competency(&self, body: &HrCompetencyInput) -> Call<HrCompetency> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hr/competencies", &[]);
        call.set_json(body);
        call
    }

    /// `GET /v1/hr/job-families/{id}/career-matrix`: a matriz de carreira da
    /// família.
    ///
    /// Os cargos ativos da família do grau mais baixo ao mais alto, com o nível
    /// esperado de cada competência.
    ///
    /// - `id`: Id da família de cargos
    ///
    /// Rota: `GET /v1/hr/job-families/{id}/career-matrix`
    #[inline]
    pub fn get_career_matrix(&self, id: &str) -> Call<HrCareerMatrix> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/job-families/{id}/career-matrix",
            &[&id],
        )
    }

    /// `GET /v1/hr/competencies/{id}`: uma competência.
    ///
    /// Ativa ou arquivada, da organização ativa (404 fora dela).
    ///
    /// - `id`: Id da competência
    ///
    /// Rota: `GET /v1/hr/competencies/{id}`
    #[inline]
    pub fn get_competency(&self, id: &str) -> Call<HrCompetency> {
        Call::json(&self.0, Method::GET, "/v1/hr/competencies/{id}", &[&id])
    }

    /// `GET /v1/hr/jobs/{id}/competencies`: o que se espera de quem ocupa o
    /// cargo.
    ///
    /// As competências ligadas ao cargo com o nível esperado de 1 a 5. É a régua
    /// que o ciclo de avaliação copia ao abrir.
    ///
    /// - `id`: Id do cargo
    ///
    /// Rota: `GET /v1/hr/jobs/{id}/competencies`
    #[inline]
    pub fn get_job_competencies(&self, id: &str) -> Call<HrJobCompetencies> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/jobs/{id}/competencies",
            &[&id],
        )
    }

    /// `GET /v1/hr/competencies`: o catálogo de competências da organização.
    ///
    /// Cada item diz quantos cargos a pedem.
    ///
    /// Rota: `GET /v1/hr/competencies`
    #[inline]
    pub fn list_competencies(&self) -> ops::CompetenciesListCompetencies {
        ops::CompetenciesListCompetencies(Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/competencies",
            &[],
        ))
    }

    /// `POST /v1/hr/competencies/{id}/status`: arquiva ou reativa.
    ///
    /// Arquivada some das escolhas e dos ciclos novos; os cargos que já a pediam
    /// continuam pedindo.
    ///
    /// - `id`: Id da competência
    ///
    /// Rota: `POST /v1/hr/competencies/{id}/status`
    #[inline]
    pub fn set_competency_status(
        &self,
        id: &str,
        body: &HrCompetencyStatusInput,
    ) -> Call<HrCompetency> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/competencies/{id}/status",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PUT /v1/hr/jobs/{id}/competencies`: troca a lista inteira do cargo.
    ///
    /// Avaliação já aberta não muda: ela copiou a régua na abertura.
    ///
    /// - `id`: Id do cargo
    ///
    /// Rota: `PUT /v1/hr/jobs/{id}/competencies`
    #[inline]
    pub fn set_job_competencies(
        &self,
        id: &str,
        body: &HrJobCompetenciesInput,
    ) -> Call<HrJobCompetencies> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/hr/jobs/{id}/competencies",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PATCH /v1/hr/competencies/{id}`: altera nome, descrição e tipo.
    ///
    /// Manda o registro inteiro: campo ausente é gravado vazio. Os cargos e as
    /// avaliações que a usam passam a mostrar o nome novo.
    ///
    /// - `id`: Id da competência
    ///
    /// Rota: `PATCH /v1/hr/competencies/{id}`
    #[inline]
    pub fn update_competency(&self, id: &str, body: &HrCompetencyInput) -> Call<HrCompetency> {
        let mut call = Call::json(&self.0, Method::PATCH, "/v1/hr/competencies/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `hr.dashboard`. Acesso: `fz.hr().dashboard()`.
#[derive(Debug, Clone)]
pub struct Dashboard(pub(crate) Ferrazio);

impl Dashboard {
    /// `GET /v1/hr/dashboard`: o painel do RH (tela 26.1).
    ///
    /// As contagens que pedem atenção (vínculos, desligamentos, férias e
    /// ausências, documentos, movimentações), cada bloco no alcance da ação de
    /// leitura da área dele, o mesmo das listas: o gestor de equipe vê os
    /// números da equipe. Bloco sem a ação vem `null`.
    ///
    /// Rota: `GET /v1/hr/dashboard`
    #[inline]
    pub fn get_dashboard(&self) -> Call<HrDashboard> {
        Call::json(&self.0, Method::GET, "/v1/hr/dashboard", &[])
    }
}

/// Rotas de `hr.documents`. Acesso: `fz.hr().documents()`.
#[derive(Debug, Clone)]
pub struct Documents(pub(crate) Ferrazio);

impl Documents {
    /// `POST /v1/hr/employments/{id}/documents`: anexa um documento ao vínculo.
    ///
    /// O arquivo vai antes pelo upload, de preferência com `scope=owner`; aqui o
    /// RH o adota: lê com a sessão de quem anexa (essa leitura é a autorização) e
    /// guarda uma cópia que só ele abre. O documento aponta para a cópia. Por
    /// isso a chamada vai pelo canal de fluxo, com prazo próprio
    /// (`ADD_DOCUMENT_BUDGET`).
    ///
    /// - `id`: Id do vínculo
    ///
    /// Rota: `POST /v1/hr/employments/{id}/documents`
    #[inline]
    pub fn add_document(
        &self,
        id: &str,
        body: &HrEmployeeDocumentInput,
    ) -> Call<HrEmployeeDocument> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/employments/{id}/documents",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `GET /v1/hr/documents/{id}/file`: o arquivo de um documento.
    ///
    /// Quem autoriza é o RH: a leitura ou a gestão de documento no alcance do
    /// vínculo (o tipo médico pede também `hr.colaboradores.saude.read`), ou o
    /// portal para o próprio vínculo. Cada abertura grava `READ_DOCUMENT` na
    /// auditoria. Os bytes saem em fluxo, pelo mesmo laço do download do cofre.
    ///
    /// - `id`: Id do documento
    ///
    /// Rota: `GET /v1/hr/documents/{id}/file`
    #[inline]
    pub fn download_document_file(&self, id: &str) -> Call<RawResponse> {
        Call::raw(&self.0, Method::GET, "/v1/hr/documents/{id}/file", &[&id])
    }

    /// `GET /v1/hr/documents`: os documentos dos colaboradores.
    ///
    /// Com `expiring_before`, é o painel de vencimentos.
    ///
    /// Rota: `GET /v1/hr/documents`
    #[inline]
    pub fn list_documents(&self) -> ops::DocumentsListDocuments {
        ops::DocumentsListDocuments(Call::json(&self.0, Method::GET, "/v1/hr/documents", &[]))
    }
}

/// Rotas de `hr.employments`. Acesso: `fz.hr().employments()`.
#[derive(Debug, Clone)]
pub struct Employments(pub(crate) Ferrazio);

impl Employments {
    /// `POST /v1/hr/employments/{id}/dependents`: inclui um dependente.
    ///
    /// Exige `hr.colaboradores.dependente.manage`.
    ///
    /// - `id`: Id do vínculo
    ///
    /// Rota: `POST /v1/hr/employments/{id}/dependents`
    #[inline]
    pub fn create_dependent(&self, id: &str, body: &HrDependentInput) -> Call<HrDependent> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/employments/{id}/dependents",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `GET /v1/hr/employments/{id}/bank-account`: a conta bancária do vínculo.
    ///
    /// Dado sensível: exige `hr.colaboradores.conta.read`.
    ///
    /// - `id`: Id do vínculo
    ///
    /// Rota: `GET /v1/hr/employments/{id}/bank-account`
    #[inline]
    pub fn get_bank_account(&self, id: &str) -> Call<HrBankAccount> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/employments/{id}/bank-account",
            &[&id],
        )
    }

    /// `GET /v1/hr/employments/{id}/checklist`: o checklist do vínculo.
    ///
    /// Cada etapa é uma tarefa do `work` com o vínculo como assunto: concluir
    /// a tarefa conclui a etapa. Exige `hr.admissao.checklist.read`.
    ///
    /// - `id`: Id do vínculo
    ///
    /// Rota: `GET /v1/hr/employments/{id}/checklist`
    #[inline]
    pub fn get_checklist(&self, id: &str) -> Call<HrChecklist> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/employments/{id}/checklist",
            &[&id],
        )
    }

    /// `GET /v1/hr/employments/{id}/compensation`: a remuneração do vínculo.
    ///
    /// Salário atual, a faixa vigente do grau do cargo, o compa-ratio (salário
    /// sobre o ponto médio) e se o salário está abaixo, dentro ou acima da faixa.
    /// O salário muda por movimentação (`POST /v1/hr/movements`).
    ///
    /// - `id`: Id do vínculo
    ///
    /// Rota: `GET /v1/hr/employments/{id}/compensation`
    #[inline]
    pub fn get_compensation(&self, id: &str) -> Call<HrCompensation> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/employments/{id}/compensation",
            &[&id],
        )
    }

    /// `GET /v1/hr/employments/{id}/diversity`: os dados de diversidade.
    ///
    /// Dado sensível: exige `hr.colaboradores.diversidade.read`.
    ///
    /// - `id`: Id do vínculo
    ///
    /// Rota: `GET /v1/hr/employments/{id}/diversity`
    #[inline]
    pub fn get_diversity(&self, id: &str) -> Call<HrDiversity> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/employments/{id}/diversity",
            &[&id],
        )
    }

    /// `GET /v1/hr/employments/{id}`: um vínculo.
    ///
    /// Vínculo fora do alcance responde `404`, como se não existisse.
    ///
    /// - `id`: Id do vínculo
    ///
    /// Rota: `GET /v1/hr/employments/{id}`
    #[inline]
    pub fn get_employment(&self, id: &str) -> Call<HrEmployment> {
        Call::json(&self.0, Method::GET, "/v1/hr/employments/{id}", &[&id])
    }

    /// `GET /v1/hr/employments/{id}/labor-data`: os dados trabalhistas.
    ///
    /// CTPS, PIS/NIS, título de eleitor, reservista, escolaridade e primeiro emprego.
    ///
    /// - `id`: Id do vínculo
    ///
    /// Rota: `GET /v1/hr/employments/{id}/labor-data`
    #[inline]
    pub fn get_labor_data(&self, id: &str) -> Call<HrLaborData> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/employments/{id}/labor-data",
            &[&id],
        )
    }

    /// `GET /v1/hr/employments/{id}/timeline`: a linha do tempo do vínculo.
    ///
    /// As movimentações (admissão, mudança de salário, cargo, unidade...). Sem
    /// `hr.colaboradores.remuneracao.read`, os campos de salário saem removidos do
    /// `payload_json`.
    ///
    /// - `id`: Id do vínculo
    ///
    /// Rota: `GET /v1/hr/employments/{id}/timeline`
    #[inline]
    pub fn get_timeline(&self, id: &str) -> ops::EmploymentsGetTimeline {
        ops::EmploymentsGetTimeline(Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/employments/{id}/timeline",
            &[&id],
        ))
    }

    /// `GET /v1/hr/employments/{id}/dependents`: os dependentes.
    ///
    /// Exige `hr.colaboradores.dependente.read`.
    ///
    /// - `id`: Id do vínculo
    ///
    /// Rota: `GET /v1/hr/employments/{id}/dependents`
    #[inline]
    pub fn list_dependents(&self, id: &str) -> Call<HrDependents> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/employments/{id}/dependents",
            &[&id],
        )
    }

    /// `GET /v1/hr/employments`: os vínculos.
    ///
    /// O escopo de `hr.colaboradores.vinculo.read` decide o alcance (`all`, `team`,
    /// `own`). Sem `hr.colaboradores.remuneracao.read`, o salário sai `null`.
    ///
    /// Rota: `GET /v1/hr/employments`
    #[inline]
    pub fn list_employments(&self) -> ops::EmploymentsListEmployments {
        ops::EmploymentsListEmployments(Call::json(&self.0, Method::GET, "/v1/hr/employments", &[]))
    }

    /// `GET /v1/hr/persons/{person_id}/employments`: os vínculos de uma pessoa.
    ///
    /// Usado pelo detalhe de pessoa do cadastro. Lista sem paginação:
    /// `next_page_token` vem sempre vazio.
    ///
    /// - `person_id`: Id da pessoa do cadastro
    ///
    /// Rota: `GET /v1/hr/persons/{person_id}/employments`
    #[inline]
    pub fn list_employments_by_person(&self, person_id: &str) -> Call<HrEmploymentsPage> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/persons/{person_id}/employments",
            &[&person_id],
        )
    }

    /// `PUT /v1/hr/employments/{id}/bank-account`: grava a conta bancária.
    ///
    /// Substitui a conta inteira. Dado sensível: exige `hr.colaboradores.conta.manage`.
    ///
    /// - `id`: Id do vínculo
    ///
    /// Rota: `PUT /v1/hr/employments/{id}/bank-account`
    #[inline]
    pub fn set_bank_account(&self, id: &str, body: &HrBankAccountInput) -> Call<HrBankAccount> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/hr/employments/{id}/bank-account",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PUT /v1/hr/employments/{id}/diversity`: grava os dados de diversidade.
    ///
    /// Substitui a declaração inteira. Dado sensível: exige
    /// `hr.colaboradores.diversidade.manage`.
    ///
    /// - `id`: Id do vínculo
    ///
    /// Rota: `PUT /v1/hr/employments/{id}/diversity`
    #[inline]
    pub fn set_diversity(&self, id: &str, body: &HrDiversityInput) -> Call<HrDiversity> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/hr/employments/{id}/diversity",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PATCH /v1/hr/employments/{id}/dependents/{dependent_id}`: edita um dependente.
    ///
    /// Manda o registro inteiro com a `version` lida; versão velha responde `409`.
    ///
    /// - `id`: Id do vínculo
    /// - `dependent_id`: Id do dependente
    ///
    /// Rota: `PATCH /v1/hr/employments/{id}/dependents/{dependent_id}`
    #[inline]
    pub fn update_dependent(
        &self,
        id: &str,
        dependent_id: &str,
        body: &HrDependentInput,
    ) -> Call<HrDependent> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/hr/employments/{id}/dependents/{dependent_id}",
            &[&id, &dependent_id],
        );
        call.set_json(body);
        call
    }

    /// `PATCH /v1/hr/employments/{id}/labor-data`: grava os dados trabalhistas.
    ///
    /// Manda o registro inteiro: campo ausente é gravado vazio.
    ///
    /// - `id`: Id do vínculo
    ///
    /// Rota: `PATCH /v1/hr/employments/{id}/labor-data`
    #[inline]
    pub fn update_labor_data(&self, id: &str, body: &HrLaborDataInput) -> Call<HrLaborData> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/hr/employments/{id}/labor-data",
            &[&id],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `hr.esocial`. Acesso: `fz.hr().esocial()`.
#[derive(Debug, Clone)]
pub struct Esocial(pub(crate) Ferrazio);

impl Esocial {
    /// `POST /v1/hr/esocial/events/{id}/cancel`: descarta o evento.
    ///
    /// Só o que ainda não foi para a Receita (inválido, pronto ou recusado). O
    /// assunto fica livre para gerar de novo.
    ///
    /// - `id`: Id do evento
    ///
    /// Rota: `POST /v1/hr/esocial/events/{id}/cancel`
    #[inline]
    pub fn cancel_esocial_event(
        &self,
        id: &str,
        body: &HrPayrollVersionInput,
    ) -> Call<HrEsocialEvent> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/esocial/events/{id}/cancel",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/esocial/settlements/{period}/dispatch`: lança as diferenças.
    ///
    /// Cada recolhimento que o governo apurou a maior vira um título
    /// complementar no financeiro, com o credor e a carteira da configuração da
    /// folha. Repetir é seguro: o título que já existe volta o mesmo, e o
    /// recusado tenta de novo. A diferença a menor não vira título.
    ///
    /// - `period`: `AAAA-MM`, ou `AAAA` no 13º
    ///
    /// Rota: `POST /v1/hr/esocial/settlements/{period}/dispatch`
    #[inline]
    pub fn dispatch_esocial_settlement(&self, period: &str) -> Call<HrEsocialSettlementDispatch> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/esocial/settlements/{period}/dispatch",
            &[&period],
        )
    }

    /// `POST /v1/hr/esocial/events/{id}/exclude`: pede a exclusão do evento.
    ///
    /// Gera o S-3000 que tira da Receita um evento de pessoa já aceito. O
    /// evento segue aceito até a Receita aceitar a exclusão; aí vira `excluded`
    /// e o assunto fica livre para mandar de novo, certo. A admissão só sai
    /// depois de excluídos os eventos que vieram depois dela no vínculo.
    ///
    /// - `id`: Id do evento aceito
    ///
    /// Rota: `POST /v1/hr/esocial/events/{id}/exclude`
    #[inline]
    pub fn exclude_esocial_event(
        &self,
        id: &str,
        body: &HrPayrollVersionInput,
    ) -> Call<HrEsocialEvent> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/esocial/events/{id}/exclude",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/esocial/generate`: gera os eventos que faltam.
    ///
    /// Um por assunto sem evento vivo. Cada um sai `ready`, assinado, ou
    /// `invalid` com o que corrigir no cadastro; o laço manda os prontos.
    ///
    /// Rota: `POST /v1/hr/esocial/generate`
    #[inline]
    pub fn generate_esocial_events(
        &self,
        body: &HrEsocialGenerateInput,
    ) -> Call<HrEsocialGenerated> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hr/esocial/generate", &[]);
        call.set_json(body);
        call
    }

    /// `GET /v1/hr/esocial/events/{id}`: o evento com o XML.
    ///
    /// O XML leva CPF, endereço, raça e dependentes: pede a gestão da folha e a
    /// abertura fica na auditoria.
    ///
    /// - `id`: Id do evento
    ///
    /// Rota: `GET /v1/hr/esocial/events/{id}`
    #[inline]
    pub fn get_esocial_event(&self, id: &str) -> Call<HrEsocialEventDetail> {
        Call::json(&self.0, Method::GET, "/v1/hr/esocial/events/{id}", &[&id])
    }

    /// `GET /v1/hr/esocial/overview`: o resumo do eSocial.
    ///
    /// Os eventos por situação, se as tabelas já foram aceitas e quantas
    /// admissões e desligamentos ainda não têm evento.
    ///
    /// Rota: `GET /v1/hr/esocial/overview`
    #[inline]
    pub fn get_esocial_overview(&self) -> Call<HrEsocialOverview> {
        Call::json(&self.0, Method::GET, "/v1/hr/esocial/overview", &[])
    }

    /// `GET /v1/hr/esocial/settings`: a configuração do eSocial.
    ///
    /// O ambiente, o mês de início e os códigos do empregador que vão no
    /// S-1000 e no S-1005.
    ///
    /// Rota: `GET /v1/hr/esocial/settings`
    #[inline]
    pub fn get_esocial_settings(&self) -> Call<HrEsocialSettings> {
        Call::json(&self.0, Method::GET, "/v1/hr/esocial/settings", &[])
    }

    /// `GET /v1/hr/esocial/settlements/{period}`: a conferência das guias.
    ///
    /// Aceito o fechamento (S-1299), o governo devolve os totalizadores do
    /// contribuinte: S-5011 (contribuições sociais), S-5012 (IRRF) e S-5013
    /// (FGTS). Cada recolhimento mostra o apurado, o que a folha calculou e a
    /// diferença. Com o período aberto, só a coluna da folha vem preenchida.
    ///
    /// - `period`: `AAAA-MM`, ou `AAAA` no 13º
    ///
    /// Rota: `GET /v1/hr/esocial/settlements/{period}`
    #[inline]
    pub fn get_esocial_settlement(&self, period: &str) -> Call<HrEsocialSettlement> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/esocial/settlements/{period}",
            &[&period],
        )
    }

    /// `GET /v1/hr/esocial/batches`: os lotes, do mais novo.
    ///
    /// Com o protocolo, a última resposta da Receita e a próxima tentativa.
    ///
    /// Rota: `GET /v1/hr/esocial/batches`
    #[inline]
    pub fn list_esocial_batches(&self) -> ops::EsocialListEsocialBatches {
        ops::EsocialListEsocialBatches(Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/esocial/batches",
            &[],
        ))
    }

    /// `GET /v1/hr/esocial/events`: os eventos, do mais novo.
    ///
    /// Com as mensagens de cada um: o que faltou no cadastro ou o que a Receita
    /// devolveu. Sem o XML.
    ///
    /// Rota: `GET /v1/hr/esocial/events`
    #[inline]
    pub fn list_esocial_events(&self) -> ops::EsocialListEsocialEvents {
        ops::EsocialListEsocialEvents(Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/esocial/events",
            &[],
        ))
    }

    /// `PUT /v1/hr/esocial/settings`: grava a configuração do eSocial.
    ///
    /// Ligar exige o CNPJ do empregador na configuração da folha, a
    /// classificação tributária, o CNAE, a lotação, o FPAS, terceiros e o mês
    /// de início.
    ///
    /// Rota: `PUT /v1/hr/esocial/settings`
    #[inline]
    pub fn put_esocial_settings(&self, body: &HrEsocialSettings) -> Call<HrEsocialSettings> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/hr/esocial/settings", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/esocial/events/{id}/regenerate`: gera de novo.
    ///
    /// Depois de corrigir o cadastro: o evento inválido ou recusado ganha um
    /// `Id` novo, o XML com os dados de agora e volta para a fila.
    ///
    /// - `id`: Id do evento
    ///
    /// Rota: `POST /v1/hr/esocial/events/{id}/regenerate`
    #[inline]
    pub fn regenerate_esocial_event(
        &self,
        id: &str,
        body: &HrPayrollVersionInput,
    ) -> Call<HrEsocialEvent> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/esocial/events/{id}/regenerate",
            &[&id],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `hr.indicators`. Acesso: `fz.hr().indicators()`.
#[derive(Debug, Clone)]
pub struct Indicators(pub(crate) Ferrazio);

impl Indicators {
    /// `GET /v1/hr/indicators`: os indicadores do RH (tela 26.19).
    ///
    /// Turnover e absenteísmo mês a mês, custo das folhas fechadas por centro de
    /// custo e por unidade, compa-ratio de hoje por unidade. Cada bloco no
    /// alcance da ação de leitura da área dele (vínculo, férias e ausências,
    /// folha, remuneração); bloco sem a ação vem `null`. Custo e compa-ratio só
    /// mostram grupo com 5 ou mais vínculos: os menores vêm juntos em "outros", e
    /// com menos de 5 no total nada aparece (`hidden`).
    ///
    /// Rota: `GET /v1/hr/indicators`
    #[inline]
    pub fn get_indicators(&self) -> ops::IndicatorsGetIndicators {
        ops::IndicatorsGetIndicators(Call::json(&self.0, Method::GET, "/v1/hr/indicators", &[]))
    }
}

/// Rotas de `hr.jobs`. Acesso: `fz.hr().jobs()`.
#[derive(Debug, Clone)]
pub struct Jobs(pub(crate) Ferrazio);

impl Jobs {
    /// `POST /v1/hr/jobs`: cria um cargo.
    ///
    /// Nome, nível, família e grau salarial; o grau liga o cargo à faixa.
    ///
    /// Rota: `POST /v1/hr/jobs`
    #[inline]
    pub fn create_job(&self, body: &HrJobInput) -> Call<HrJob> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hr/jobs", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/job-families`: cria uma família de cargos.
    ///
    /// Família agrupa cargos afins para a tela e os relatórios.
    ///
    /// Rota: `POST /v1/hr/job-families`
    #[inline]
    pub fn create_job_family(&self, body: &HrJobFamilyInput) -> Call<HrJobFamily> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hr/job-families", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/salary-grades`: cria um grau salarial.
    ///
    /// O grau nasce sem faixa; a faixa entra por `POST.../ranges`.
    ///
    /// Rota: `POST /v1/hr/salary-grades`
    #[inline]
    pub fn create_salary_grade(&self, body: &HrSalaryGradeInput) -> Call<HrSalaryGrade> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hr/salary-grades", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/salary-grades/{id}/ranges`: abre uma faixa nova no grau.
    ///
    /// Abre uma nova vigência a partir de `valid_from`. Faixa não tem edição:
    /// a mudança é outra vigência.
    ///
    /// - `id`: Id do grau
    ///
    /// Rota: `POST /v1/hr/salary-grades/{id}/ranges`
    #[inline]
    pub fn create_salary_range(&self, id: &str, body: &HrSalaryRangeInput) -> Call<HrSalaryRange> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/salary-grades/{id}/ranges",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `DELETE /v1/hr/jobs/{id}`: remove um cargo.
    ///
    /// Para tirar de uso sem apagar, mude `status` para `retired`.
    ///
    /// - `id`: Id do cargo
    ///
    /// Rota: `DELETE /v1/hr/jobs/{id}`
    #[inline]
    pub fn delete_job(&self, id: &str) -> Call<HrDeleted> {
        Call::json(&self.0, Method::DELETE, "/v1/hr/jobs/{id}", &[&id])
    }

    /// `DELETE /v1/hr/job-families/{id}`: remove uma família de cargos.
    ///
    /// Remoção definitiva. Família em uso é recusada pelo serviço com `409`.
    ///
    /// - `id`: Id da família
    ///
    /// Rota: `DELETE /v1/hr/job-families/{id}`
    #[inline]
    pub fn delete_job_family(&self, id: &str) -> Call<HrDeleted> {
        Call::json(&self.0, Method::DELETE, "/v1/hr/job-families/{id}", &[&id])
    }

    /// `GET /v1/hr/jobs/{id}`: um cargo.
    ///
    /// O registro completo, com a `version` para a edição.
    ///
    /// - `id`: Id do cargo
    ///
    /// Rota: `GET /v1/hr/jobs/{id}`
    #[inline]
    pub fn get_job(&self, id: &str) -> Call<HrJob> {
        Call::json(&self.0, Method::GET, "/v1/hr/jobs/{id}", &[&id])
    }

    /// `GET /v1/hr/job-families`: as famílias de cargos.
    ///
    /// Lista paginada, com busca por nome.
    ///
    /// Rota: `GET /v1/hr/job-families`
    #[inline]
    pub fn list_job_families(&self) -> ops::JobsListJobFamilies {
        ops::JobsListJobFamilies(Call::json(&self.0, Method::GET, "/v1/hr/job-families", &[]))
    }

    /// `GET /v1/hr/jobs`: os cargos.
    ///
    /// Filtra por família e situação, com busca por nome.
    ///
    /// Rota: `GET /v1/hr/jobs`
    #[inline]
    pub fn list_jobs(&self) -> ops::JobsListJobs {
        ops::JobsListJobs(Call::json(&self.0, Method::GET, "/v1/hr/jobs", &[]))
    }

    /// `GET /v1/hr/salary-grades`: os graus salariais.
    ///
    /// Cada grau vem com a faixa vigente hoje, se houver.
    ///
    /// Rota: `GET /v1/hr/salary-grades`
    #[inline]
    pub fn list_salary_grades(&self) -> ops::JobsListSalaryGrades {
        ops::JobsListSalaryGrades(Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/salary-grades",
            &[],
        ))
    }

    /// `GET /v1/hr/salary-grades/{id}/ranges`: as faixas de um grau.
    ///
    /// Todo o histórico de vigências, a vigente incluída.
    ///
    /// - `id`: Id do grau
    ///
    /// Rota: `GET /v1/hr/salary-grades/{id}/ranges`
    #[inline]
    pub fn list_salary_ranges(&self, id: &str) -> Call<HrSalaryRanges> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/salary-grades/{id}/ranges",
            &[&id],
        )
    }

    /// `PATCH /v1/hr/jobs/{id}`: edita um cargo.
    ///
    /// Manda o registro inteiro com a `version` lida; versão velha responde `409`.
    /// Aposentar é mudar `status` para `retired`.
    ///
    /// - `id`: Id do cargo
    ///
    /// Rota: `PATCH /v1/hr/jobs/{id}`
    #[inline]
    pub fn update_job(&self, id: &str, body: &HrJobInput) -> Call<HrJob> {
        let mut call = Call::json(&self.0, Method::PATCH, "/v1/hr/jobs/{id}", &[&id]);
        call.set_json(body);
        call
    }

    /// `PATCH /v1/hr/job-families/{id}`: edita uma família de cargos.
    ///
    /// Manda o registro inteiro com a `version` lida; versão velha responde `409`.
    ///
    /// - `id`: Id da família
    ///
    /// Rota: `PATCH /v1/hr/job-families/{id}`
    #[inline]
    pub fn update_job_family(&self, id: &str, body: &HrJobFamilyInput) -> Call<HrJobFamily> {
        let mut call = Call::json(&self.0, Method::PATCH, "/v1/hr/job-families/{id}", &[&id]);
        call.set_json(body);
        call
    }

    /// `PATCH /v1/hr/salary-grades/{id}`: edita um grau salarial.
    ///
    /// Manda o registro inteiro com a `version` lida; versão velha responde `409`.
    ///
    /// - `id`: Id do grau
    ///
    /// Rota: `PATCH /v1/hr/salary-grades/{id}`
    #[inline]
    pub fn update_salary_grade(&self, id: &str, body: &HrSalaryGradeInput) -> Call<HrSalaryGrade> {
        let mut call = Call::json(&self.0, Method::PATCH, "/v1/hr/salary-grades/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `hr.leave`. Acesso: `fz.hr().leave()`.
#[derive(Debug, Clone)]
pub struct Leave(pub(crate) Ferrazio);

impl Leave {
    /// `POST /v1/hr/vacation-requests/{id}/cancel`: cancela uma solicitação.
    ///
    /// Os dias voltam ao saldo do período.
    ///
    /// - `id`: Id da solicitação
    ///
    /// Rota: `POST /v1/hr/vacation-requests/{id}/cancel`
    #[inline]
    pub fn cancel_vacation_request(&self, id: &str) -> Call<HrVacationRequest> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/vacation-requests/{id}/cancel",
            &[&id],
        )
    }

    /// `POST /v1/hr/absences`: registra uma ausência para um vínculo.
    ///
    /// O próprio colaborador usa `POST /v1/me/hr/absences`.
    ///
    /// Rota: `POST /v1/hr/absences`
    #[inline]
    pub fn create_absence(&self, body: &HrAbsenceInput) -> Call<HrAbsence> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hr/absences", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/holidays`: cadastra um feriado.
    ///
    /// Sem `unit_id` vale para a organização toda.
    ///
    /// Rota: `POST /v1/hr/holidays`
    #[inline]
    pub fn create_holiday(&self, body: &HrHolidayInput) -> Call<HrHoliday> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hr/holidays", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/vacation-requests`: solicita férias para um vínculo.
    ///
    /// O RH ou o gestor pedindo em nome do colaborador. O próprio colaborador usa
    /// `POST /v1/me/hr/vacation-requests`.
    ///
    /// Rota: `POST /v1/hr/vacation-requests`
    #[inline]
    pub fn create_vacation_request(
        &self,
        body: &HrVacationRequestInput,
    ) -> ops::LeaveCreateVacationRequest {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hr/vacation-requests", &[]);
        call.set_json(body);
        ops::LeaveCreateVacationRequest(call)
    }

    /// `POST /v1/hr/absences/{id}/decide`: aprova ou recusa uma ausência.
    ///
    /// `decision` é `approve` ou `reject`.
    ///
    /// - `id`: Id da ausência
    ///
    /// Rota: `POST /v1/hr/absences/{id}/decide`
    #[inline]
    pub fn decide_absence(&self, id: &str, body: &HrDecision) -> Call<HrAbsence> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hr/absences/{id}/decide", &[&id]);
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/vacation-requests/{id}/decide`: aprova ou recusa férias.
    ///
    /// `decision` é `approve` ou `reject`.
    ///
    /// - `id`: Id da solicitação
    ///
    /// Rota: `POST /v1/hr/vacation-requests/{id}/decide`
    #[inline]
    pub fn decide_vacation_request(&self, id: &str, body: &HrDecision) -> Call<HrVacationRequest> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/vacation-requests/{id}/decide",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `DELETE /v1/hr/holidays/{id}`: remove um feriado.
    ///
    /// Devolve o id removido.
    ///
    /// - `id`: Id do feriado
    ///
    /// Rota: `DELETE /v1/hr/holidays/{id}`
    #[inline]
    pub fn delete_holiday(&self, id: &str) -> Call<HrDeleted> {
        Call::json(&self.0, Method::DELETE, "/v1/hr/holidays/{id}", &[&id])
    }

    /// `GET /v1/hr/absences/{id}/health`: o dado de saúde de uma ausência.
    ///
    /// Dado sensível: exige `hr.colaboradores.saude.read` e cada leitura é auditada
    /// pelo serviço.
    ///
    /// - `id`: Id da ausência
    ///
    /// Rota: `GET /v1/hr/absences/{id}/health`
    #[inline]
    pub fn get_absence_health(&self, id: &str) -> Call<HrAbsenceHealth> {
        Call::json(&self.0, Method::GET, "/v1/hr/absences/{id}/health", &[&id])
    }

    /// `GET /v1/hr/absences`: as ausências.
    ///
    /// O CID nunca sai aqui; `has_cid` diz se existe.
    ///
    /// Rota: `GET /v1/hr/absences`
    #[inline]
    pub fn list_absences(&self) -> ops::LeaveListAbsences {
        ops::LeaveListAbsences(Call::json(&self.0, Method::GET, "/v1/hr/absences", &[]))
    }

    /// `GET /v1/hr/holidays`: os feriados da organização e das unidades.
    ///
    /// Com `year`, só os daquele ano.
    ///
    /// Rota: `GET /v1/hr/holidays`
    #[inline]
    pub fn list_holidays(&self) -> ops::LeaveListHolidays {
        ops::LeaveListHolidays(Call::json(&self.0, Method::GET, "/v1/hr/holidays", &[]))
    }

    /// `GET /v1/hr/vacation-periods`: os períodos aquisitivos.
    ///
    /// Saldo de dias de cada período, no alcance de quem pede.
    ///
    /// Rota: `GET /v1/hr/vacation-periods`
    #[inline]
    pub fn list_vacation_periods(&self) -> ops::LeaveListVacationPeriods {
        ops::LeaveListVacationPeriods(Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/vacation-periods",
            &[],
        ))
    }

    /// `GET /v1/hr/vacation-requests`: as solicitações de férias.
    ///
    /// Filtradas por vínculo e status.
    ///
    /// Rota: `GET /v1/hr/vacation-requests`
    #[inline]
    pub fn list_vacation_requests(&self) -> ops::LeaveListVacationRequests {
        ops::LeaveListVacationRequests(Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/vacation-requests",
            &[],
        ))
    }
}

/// Rotas de `hr.movements`. Acesso: `fz.hr().movements()`.
#[derive(Debug, Clone)]
pub struct Movements(pub(crate) Ferrazio);

impl Movements {
    /// `POST /v1/hr/movement-batches/{id}/cancel`: descarta o lote ainda não
    /// decidido.
    ///
    /// Vale para o rascunho e para o enviado à espera de decisão; nenhuma
    /// movimentação é lançada e o lote fica na lista como descartado.
    ///
    /// - `id`: Id do lote
    ///
    /// Rota: `POST /v1/hr/movement-batches/{id}/cancel`
    #[inline]
    pub fn cancel_movement_batch(&self, id: &str) -> Call<HrMovementBatch> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/movement-batches/{id}/cancel",
            &[&id],
        )
    }

    /// `POST /v1/hr/movements`: registra uma movimentação.
    ///
    /// Sai `pending_approval` quando uma regra de aprovação pega o caso; senão é aplicada
    /// na data de efeito.
    ///
    /// Rota: `POST /v1/hr/movements`
    #[inline]
    pub fn create_movement(&self, body: &HrMovementInput) -> Call<HrMovement> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hr/movements", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/movement-batches`: cria o rascunho de um lote.
    ///
    /// Nada muda até o envio e a aprovação; a prévia mostra quem entra.
    ///
    /// Rota: `POST /v1/hr/movement-batches`
    #[inline]
    pub fn create_movement_batch(&self, body: &HrMovementBatchInput) -> Call<HrMovementBatch> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hr/movement-batches", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/movements/{id}/decide`: aprova ou recusa uma movimentação.
    ///
    /// `decision` é `approve` ou `reject`.
    ///
    /// - `id`: Id da movimentação
    ///
    /// Rota: `POST /v1/hr/movements/{id}/decide`
    #[inline]
    pub fn decide_movement(&self, id: &str, body: &HrDecision) -> Call<HrMovement> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/movements/{id}/decide",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/movement-batches/{id}/decide`: aprova ou recusa o lote de
    /// uma vez.
    ///
    /// Aprovar lança uma movimentação `salary_change` aprovada por pessoa (as de
    /// vigência já chegada aplicam na hora), pula quem mudou de salário ou saiu
    /// desde o envio e publica `hr.movement_batch.approved`. Recusar pede
    /// comentário.
    ///
    /// - `id`: Id do lote
    ///
    /// Rota: `POST /v1/hr/movement-batches/{id}/decide`
    #[inline]
    pub fn decide_movement_batch(&self, id: &str, body: &HrDecision) -> Call<HrMovementBatch> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/movement-batches/{id}/decide",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `GET /v1/hr/movement-batches/{id}`: o lote com os totais.
    ///
    /// No rascunho os totais são a prévia, calculada na hora sobre os vínculos de
    /// agora; depois do envio são os congelados.
    ///
    /// - `id`: Id do lote
    ///
    /// Rota: `GET /v1/hr/movement-batches/{id}`
    #[inline]
    pub fn get_movement_batch(&self, id: &str) -> Call<HrMovementBatchView> {
        Call::json(&self.0, Method::GET, "/v1/hr/movement-batches/{id}", &[&id])
    }

    /// `GET /v1/hr/movement-batches`: os lotes de reajuste da organização.
    ///
    /// Do mais novo para o mais antigo. Sem valor de salário: os totais estão no
    /// lote, que pede a leitura de remuneração.
    ///
    /// Rota: `GET /v1/hr/movement-batches`
    #[inline]
    pub fn list_movement_batches(&self) -> ops::MovementsListMovementBatches {
        ops::MovementsListMovementBatches(Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/movement-batches",
            &[],
        ))
    }

    /// `GET /v1/hr/movement-batches/{id}/items`: as pessoas do lote.
    ///
    /// A prévia no rascunho, as congeladas depois do envio, com o salário de
    /// antes, o de depois, o compa-ratio e por que alguém fica de fora.
    ///
    /// - `id`: Id do lote
    ///
    /// Rota: `GET /v1/hr/movement-batches/{id}/items`
    #[inline]
    pub fn list_movement_batch_items(&self, id: &str) -> ops::MovementsListMovementBatchItems {
        ops::MovementsListMovementBatchItems(Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/movement-batches/{id}/items",
            &[&id],
        ))
    }

    /// `GET /v1/hr/movements`: as movimentações.
    ///
    /// Com `status=pending_approval` é a fila de aprovação.
    ///
    /// Rota: `GET /v1/hr/movements`
    #[inline]
    pub fn list_movements(&self) -> ops::MovementsListMovements {
        ops::MovementsListMovements(Call::json(&self.0, Method::GET, "/v1/hr/movements", &[]))
    }

    /// `POST /v1/hr/movement-batches/{id}/submit`: envia o lote para aprovação.
    ///
    /// As pessoas e os valores congelam: quem aprova vê exatamente o que vai
    /// sair.
    ///
    /// - `id`: Id do lote
    ///
    /// Rota: `POST /v1/hr/movement-batches/{id}/submit`
    #[inline]
    pub fn submit_movement_batch(
        &self,
        id: &str,
        body: &HrMovementBatchSubmitInput,
    ) -> Call<HrMovementBatch> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/movement-batches/{id}/submit",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PUT /v1/hr/movement-batches/{id}`: troca o rascunho inteiro.
    ///
    /// Só rascunho; a versão lida vai junto e a prévia é refeita com os filtros
    /// novos. Depois do envio o lote congela e só se descarta.
    ///
    /// - `id`: Id do lote
    ///
    /// Rota: `PUT /v1/hr/movement-batches/{id}`
    #[inline]
    pub fn update_movement_batch(
        &self,
        id: &str,
        body: &HrMovementBatchInput,
    ) -> Call<HrMovementBatch> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/hr/movement-batches/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `hr.occupational_exams`. Acesso: `fz.hr().occupational_exams()`.
#[derive(Debug, Clone)]
pub struct OccupationalExams(pub(crate) Ferrazio);

impl OccupationalExams {
    /// `POST /v1/hr/occupational-exams/{id}/cancel`: cancela um ASO lançado
    /// errado.
    ///
    /// O exame certo é um registro novo. O cancelado sai do vencimento e não
    /// emite evento.
    ///
    /// - `id`: Id do exame
    ///
    /// Rota: `POST /v1/hr/occupational-exams/{id}/cancel`
    #[inline]
    pub fn cancel_occupational_exam(
        &self,
        id: &str,
        body: &HrOccupationalExamCancelInput,
    ) -> Call<HrOccupationalExam> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/occupational-exams/{id}/cancel",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `GET /v1/hr/occupational-exams/{id}/restrictions`: abre a restrição do
    /// apto com restrição.
    ///
    /// Cada leitura grava `READ_HEALTH` na auditoria, com quem leu e quando.
    ///
    /// - `id`: Id do exame
    ///
    /// Rota: `GET /v1/hr/occupational-exams/{id}/restrictions`
    #[inline]
    pub fn get_occupational_exam_restrictions(
        &self,
        id: &str,
    ) -> Call<HrOccupationalExamRestrictions> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/occupational-exams/{id}/restrictions",
            &[&id],
        )
    }

    /// `GET /v1/hr/employments/{id}/occupational-exams`: os ASOs do vínculo.
    ///
    /// Do mais novo para o mais velho. A restrição não vem; só a indicação de
    /// que há uma.
    ///
    /// - `id`: Id do vínculo
    ///
    /// Rota: `GET /v1/hr/employments/{id}/occupational-exams`
    #[inline]
    pub fn list_occupational_exams(&self, id: &str) -> ops::OccupationalExamsListOccupationalExams {
        ops::OccupationalExamsListOccupationalExams(Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/employments/{id}/occupational-exams",
            &[&id],
        ))
    }

    /// `GET /v1/hr/occupational-exams/upcoming`: quem está sem ASO, com ele vencido
    /// ou vencendo.
    ///
    /// Só vínculos ativos ou afastados da CLT, aprendizes e temporários. O
    /// gestor vê os do time.
    ///
    /// Rota: `GET /v1/hr/occupational-exams/upcoming`
    #[inline]
    pub fn list_occupational_exams_due(&self) -> ops::OccupationalExamsListOccupationalExamsDue {
        ops::OccupationalExamsListOccupationalExamsDue(Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/occupational-exams/upcoming",
            &[],
        ))
    }

    /// `POST /v1/hr/occupational-exams`: registra um ASO.
    ///
    /// Emite `hr.occupational_exam.recorded` (sem a conclusão e sem a
    /// restrição).
    ///
    /// Rota: `POST /v1/hr/occupational-exams`
    #[inline]
    pub fn record_occupational_exam(
        &self,
        body: &HrOccupationalExamInput,
    ) -> ops::OccupationalExamsRecordOccupationalExam {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hr/occupational-exams", &[]);
        call.set_json(body);
        ops::OccupationalExamsRecordOccupationalExam(call)
    }
}

/// Rotas de `hr.payroll`. Acesso: `fz.hr().payroll()`.
#[derive(Debug, Clone)]
pub struct Payroll(pub(crate) Ferrazio);

impl Payroll {
    /// `POST /v1/hr/payroll-entries`: lança uma rubrica para um vínculo.
    ///
    /// Entra no próximo cálculo daquele tipo de folha na competência, com as
    /// incidências da rubrica. Não emite evento.
    ///
    /// Rota: `POST /v1/hr/payroll-entries`
    #[inline]
    pub fn add_payroll_entry(&self, body: &HrPayrollEntryInput) -> ops::PayrollAddPayrollEntry {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hr/payroll-entries", &[]);
        call.set_json(body);
        ops::PayrollAddPayrollEntry(call)
    }

    /// `POST /v1/hr/payroll-items/{id}/archive`: arquiva uma rubrica.
    ///
    /// Arquivada não recebe lançamento novo; os lançamentos que já tem seguem
    /// entrando no cálculo.
    ///
    /// - `id`: Id da rubrica
    ///
    /// Rota: `POST /v1/hr/payroll-items/{id}/archive`
    #[inline]
    pub fn archive_payroll_item(
        &self,
        id: &str,
        body: &HrPayrollItemVersionInput,
    ) -> Call<HrPayrollItem> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/payroll-items/{id}/archive",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/payroll-calculations`: calcula a folha da competência.
    ///
    /// Usa as tabelas legais da competência e o que o sistema sabe de cada
    /// vínculo, mais os lançamentos. Grava uma folha comum em rascunho
    /// (`source_system` = `Ferrazio`), que segue a conferência e o fechamento de
    /// sempre; a resposta diz quem ficou fora e por quê. Não emite evento.
    ///
    /// Rota: `POST /v1/hr/payroll-calculations`
    #[inline]
    pub fn calculate_payroll_run(
        &self,
        body: &HrPayrollCalculationInput,
    ) -> Call<HrPayrollCalculated> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hr/payroll-calculations", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/payroll-runs/{id}/close`: fecha a folha.
    ///
    /// Grava os títulos (o líquido de cada vínculo e uma guia por recolhimento,
    /// com rateio por centro de custo) e um holerite por vínculo, emite
    /// `hr.payroll.closed` e, com o envio ligado, manda os títulos ao
    /// financeiro com o contexto de quem fecha (que precisa poder criar título
    /// a pagar). O que não chega fica pendente para o reenvio. Fechada não
    /// reabre.
    ///
    /// - `id`: Id da folha
    ///
    /// Rota: `POST /v1/hr/payroll-runs/{id}/close`
    #[inline]
    pub fn close_payroll_run(
        &self,
        id: &str,
        body: &HrPayrollVersionInput,
    ) -> Call<HrPayrollDispatch> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/payroll-runs/{id}/close",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/payroll-items`: cria uma rubrica da organização.
    ///
    /// O código vira maiúsculas e não pode ser um dos do sistema (`1001` a
    /// `9003`). Informativo não incide em base nenhuma.
    ///
    /// Rota: `POST /v1/hr/payroll-items`
    #[inline]
    pub fn create_payroll_item(&self, body: &HrPayrollItemInput) -> Call<HrPayrollItem> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hr/payroll-items", &[]);
        call.set_json(body);
        call
    }

    /// `DELETE /v1/hr/payroll-entries/{id}`: apaga um lançamento.
    ///
    /// A folha já calculada guarda o que entrou; descarte o rascunho e calcule
    /// de novo para tirar o valor dela.
    ///
    /// - `id`: Id do lançamento
    ///
    /// Rota: `DELETE /v1/hr/payroll-entries/{id}`
    #[inline]
    pub fn delete_payroll_entry(&self, id: &str) -> Call<HrDeleted> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/hr/payroll-entries/{id}",
            &[&id],
        )
    }

    /// `POST /v1/hr/payroll-runs/{id}/discard`: descarta o rascunho.
    ///
    /// Para o arquivo errado: libera a competência para importar de novo. Folha
    /// fechada não descarta.
    ///
    /// - `id`: Id da folha
    ///
    /// Rota: `POST /v1/hr/payroll-runs/{id}/discard`
    #[inline]
    pub fn discard_payroll_run(
        &self,
        id: &str,
        body: &HrPayrollVersionInput,
    ) -> Call<HrPayrollRun> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/payroll-runs/{id}/discard",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/payroll-runs/{id}/dispatch`: reenvia ao financeiro.
    ///
    /// Só os títulos que não chegaram. Repetir é seguro: a chave de
    /// idempotência devolve o título que já existe.
    ///
    /// - `id`: Id da folha
    ///
    /// Rota: `POST /v1/hr/payroll-runs/{id}/dispatch`
    #[inline]
    pub fn dispatch_payroll_run(&self, id: &str) -> Call<HrPayrollDispatch> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/payroll-runs/{id}/dispatch",
            &[&id],
        )
    }

    /// `GET /v1/hr/payslips/{id}/file`: o PDF do holerite de qualquer vínculo.
    ///
    /// Cada abertura grava `READ_PAYSLIP` na auditoria.
    ///
    /// - `id`: Id do holerite
    ///
    /// Rota: `GET /v1/hr/payslips/{id}/file`
    #[inline]
    pub fn download_payslip(&self, id: &str) -> Call<RawResponse> {
        Call::raw(&self.0, Method::GET, "/v1/hr/payslips/{id}/file", &[&id])
    }

    /// `GET /v1/hr/payroll-runs/{id}`: a conferência da folha.
    ///
    /// Os vínculos com as somas e o holerite, as linhas que não entraram, os
    /// avisos do rascunho da mensal (ativo fora do arquivo, espelho de ponto sem
    /// fechamento) e os títulos no financeiro.
    ///
    /// - `id`: Id da folha
    ///
    /// Rota: `GET /v1/hr/payroll-runs/{id}`
    #[inline]
    pub fn get_payroll_run(&self, id: &str) -> Call<HrPayrollRunDetail> {
        Call::json(&self.0, Method::GET, "/v1/hr/payroll-runs/{id}", &[&id])
    }

    /// `GET /v1/hr/payroll-settings`: o envio ao financeiro e o cabeçalho do
    /// holerite.
    ///
    /// A carteira, a categoria ou a conta contábil, os credores das guias, o dia
    /// útil do pagamento e o nome e o documento do empregador.
    ///
    /// Rota: `GET /v1/hr/payroll-settings`
    #[inline]
    pub fn get_payroll_settings(&self) -> Call<HrPayrollSettings> {
        Call::json(&self.0, Method::GET, "/v1/hr/payroll-settings", &[])
    }

    /// `POST /v1/hr/payroll-runs`: importa a folha de uma competência.
    ///
    /// Cada linha é casada com o vínculo pela matrícula ou pelo CPF; a que não
    /// casa vira erro gravado e o rascunho com erro não fecha. Os valores são os
    /// do arquivo: a Ferrazio não recalcula nada. Não emite evento.
    ///
    /// Rota: `POST /v1/hr/payroll-runs`
    #[inline]
    pub fn import_payroll_run(&self, body: &HrPayrollImportInput) -> Call<HrPayrollRun> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hr/payroll-runs", &[]);
        call.set_json(body);
        call
    }

    /// `GET /v1/hr/payroll-entries`: os lançamentos de uma competência.
    ///
    /// De um tipo de folha ou de todos, de um vínculo ou de todos, com o nome
    /// de cada pessoa.
    ///
    /// Rota: `GET /v1/hr/payroll-entries`
    #[inline]
    pub fn list_payroll_entries(&self, competence: &str) -> ops::PayrollListPayrollEntries {
        let mut call = Call::json(&self.0, Method::GET, "/v1/hr/payroll-entries", &[]);
        call.set_query("competence", &competence);
        ops::PayrollListPayrollEntries(call)
    }

    /// `GET /v1/hr/payroll-items`: o catálogo de rubricas da organização.
    ///
    /// Comissão, prêmio, desconto de empréstimo: o que o RH lança à mão, com as
    /// incidências de cada uma. Sem `archived`, só as ativas.
    ///
    /// Rota: `GET /v1/hr/payroll-items`
    #[inline]
    pub fn list_payroll_items(&self) -> ops::PayrollListPayrollItems {
        ops::PayrollListPayrollItems(Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/payroll-items",
            &[],
        ))
    }

    /// `GET /v1/hr/payroll-runs/{id}/lines`: as rubricas da folha, de um
    /// vínculo ou de todos.
    ///
    /// Como vieram do arquivo, na ordem dele: código, descrição, tipo, guia,
    /// referência e valor.
    ///
    /// - `id`: Id da folha
    ///
    /// Rota: `GET /v1/hr/payroll-runs/{id}/lines`
    #[inline]
    pub fn list_payroll_lines(&self, id: &str) -> ops::PayrollListPayrollLines {
        ops::PayrollListPayrollLines(Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/payroll-runs/{id}/lines",
            &[&id],
        ))
    }

    /// `GET /v1/hr/payroll-runs`: as folhas, da importação mais nova.
    ///
    /// Rascunho, fechada e descartada, com as somas e a contagem de erros de
    /// cada uma.
    ///
    /// Rota: `GET /v1/hr/payroll-runs`
    #[inline]
    pub fn list_payroll_runs(&self) -> ops::PayrollListPayrollRuns {
        ops::PayrollListPayrollRuns(Call::json(&self.0, Method::GET, "/v1/hr/payroll-runs", &[]))
    }

    /// `GET /v1/hr/payroll-tables`: as tabelas que o cálculo usa.
    ///
    /// INSS, IRRF (com a redução de 2026), salário-família e FGTS por vigência,
    /// com a fonte de cada versão, e as rubricas que o motor escreve. Só
    /// leitura: as tabelas mudam com a lei, numa versão nova do sistema.
    ///
    /// Rota: `GET /v1/hr/payroll-tables`
    #[inline]
    pub fn list_payroll_tables(&self) -> Call<HrPayrollTables> {
        Call::json(&self.0, Method::GET, "/v1/hr/payroll-tables", &[])
    }

    /// `PUT /v1/hr/payroll-settings`: grava a configuração da folha.
    ///
    /// Vale para as folhas fechadas daqui em diante; a já fechada não muda.
    ///
    /// Rota: `PUT /v1/hr/payroll-settings`
    #[inline]
    pub fn put_payroll_settings(&self, body: &HrPayrollSettings) -> Call<HrPayrollSettings> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/hr/payroll-settings", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/payroll-items/{id}/restore`: reativa uma rubrica.
    ///
    /// Volta a aceitar lançamento.
    ///
    /// - `id`: Id da rubrica
    ///
    /// Rota: `POST /v1/hr/payroll-items/{id}/restore`
    #[inline]
    pub fn restore_payroll_item(
        &self,
        id: &str,
        body: &HrPayrollItemVersionInput,
    ) -> Call<HrPayrollItem> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/payroll-items/{id}/restore",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PUT /v1/hr/payroll-items/{id}`: muda uma rubrica na versão lida.
    ///
    /// O lançamento já feito guarda o valor; a incidência nova vale no próximo
    /// cálculo. A folha já calculada não muda.
    ///
    /// - `id`: Id da rubrica
    ///
    /// Rota: `PUT /v1/hr/payroll-items/{id}`
    #[inline]
    pub fn update_payroll_item(&self, id: &str, body: &HrPayrollItemInput) -> Call<HrPayrollItem> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/hr/payroll-items/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `hr.performance`. Acesso: `fz.hr().performance()`.
#[derive(Debug, Clone)]
pub struct Performance(pub(crate) Ferrazio);

impl Performance {
    /// `POST /v1/hr/development-plans/{id}/actions`: acrescenta uma ação.
    ///
    /// O prazo cai dentro do período do PDI; a meta, quando vem, é da mesma
    /// pessoa.
    ///
    /// - `id`: Id do PDI
    ///
    /// Rota: `POST /v1/hr/development-plans/{id}/actions`
    #[inline]
    pub fn add_development_action(
        &self,
        id: &str,
        body: &HrDevelopmentActionInput,
    ) -> Call<HrDevelopmentPlan> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/development-plans/{id}/actions",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/goals/{id}/check-ins`: registra um acompanhamento.
    ///
    /// Grava o valor do dia, a confiança e uma nota; o valor atual da meta passa a
    /// ser este. O histórico é append-only.
    ///
    /// - `id`: Id da meta
    ///
    /// Rota: `POST /v1/hr/goals/{id}/check-ins`
    #[inline]
    pub fn check_in_goal(&self, id: &str, body: &HrGoalCheckInInput) -> Call<HrGoal> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hr/goals/{id}/check-ins", &[&id]);
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/development-plans/{id}/close`: encerra um PDI.
    ///
    /// Resultado `completed` ou `cancelled`, com a `version` lida. As ações ficam
    /// como estão; o PDI encerrado não aceita mais mudança. Sai
    /// `hr.development.plan.closed`.
    ///
    /// - `id`: Id do PDI
    ///
    /// Rota: `POST /v1/hr/development-plans/{id}/close`
    #[inline]
    pub fn close_development_plan(
        &self,
        id: &str,
        body: &HrDevelopmentPlanCloseInput,
    ) -> Call<HrDevelopmentPlan> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/development-plans/{id}/close",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/goals/{id}/close`: encerra uma meta.
    ///
    /// Resultado `achieved`, `missed` ou `cancelled`, com a `version` lida. Meta
    /// encerrada não aceita mais edição nem acompanhamento.
    ///
    /// - `id`: Id da meta
    ///
    /// Rota: `POST /v1/hr/goals/{id}/close`
    #[inline]
    pub fn close_goal(&self, id: &str, body: &HrGoalCloseInput) -> Call<HrGoal> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hr/goals/{id}/close", &[&id]);
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/development-plans`: abre o PDI de um colaborador.
    ///
    /// Um PDI ativo por vínculo: o próximo espera o atual encerrar. Sai
    /// `hr.development.plan.created`.
    ///
    /// Rota: `POST /v1/hr/development-plans`
    #[inline]
    pub fn create_development_plan(
        &self,
        body: &HrDevelopmentPlanInput,
    ) -> Call<HrDevelopmentPlan> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hr/development-plans", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/goals`: dá uma meta a um colaborador.
    ///
    /// Sem `employment_id`, a meta é de quem pede. A métrica (`number`, `percent`,
    /// `done`) não muda depois; a 7 dias do prazo sai `hr.goal.due`.
    ///
    /// Rota: `POST /v1/hr/goals`
    #[inline]
    pub fn create_goal(&self, body: &HrGoalInput) -> ops::PerformanceCreateGoal {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hr/goals", &[]);
        call.set_json(body);
        ops::PerformanceCreateGoal(call)
    }

    /// `DELETE /v1/hr/feedbacks/{id}`: modera (retira) um feedback.
    ///
    /// Retira o feedback de outra pessoa sobre um vínculo do escopo. A retirada é
    /// lógica e auditada; o texto some das leituras.
    ///
    /// - `id`: Id do feedback
    ///
    /// Rota: `DELETE /v1/hr/feedbacks/{id}`
    #[inline]
    pub fn delete_feedback(&self, id: &str) -> Call<HrDeleted> {
        Call::json(&self.0, Method::DELETE, "/v1/hr/feedbacks/{id}", &[&id])
    }

    /// `GET /v1/hr/development-plans/{id}`: um PDI com as ações.
    ///
    /// As ações vêm por prazo, com a situação e a meta a que servem.
    ///
    /// - `id`: Id do PDI
    ///
    /// Rota: `GET /v1/hr/development-plans/{id}`
    #[inline]
    pub fn get_development_plan(&self, id: &str) -> Call<HrDevelopmentPlan> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/development-plans/{id}",
            &[&id],
        )
    }

    /// `GET /v1/hr/goals/{id}`: uma meta.
    ///
    /// Com partida, alvo, valor atual, progresso calculado e a última confiança.
    ///
    /// - `id`: Id da meta
    ///
    /// Rota: `GET /v1/hr/goals/{id}`
    #[inline]
    pub fn get_goal(&self, id: &str) -> Call<HrGoal> {
        Call::json(&self.0, Method::GET, "/v1/hr/goals/{id}", &[&id])
    }

    /// `GET /v1/hr/employments/{id}/reporting-line`: a linha de reporte.
    ///
    /// Quem está acima (o gestor direto), ao lado (quem responde ao mesmo gestor)
    /// e abaixo (a equipe direta), com nome, cargo e unidade.
    ///
    /// - `id`: Id do vínculo
    ///
    /// Rota: `GET /v1/hr/employments/{id}/reporting-line`
    #[inline]
    pub fn get_reporting_line(&self, id: &str) -> Call<HrReportingLine> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/employments/{id}/reporting-line",
            &[&id],
        )
    }

    /// `GET /v1/hr/development-plans`: os PDIs da equipe ou da organização.
    ///
    /// Filtra por vínculo e situação. Cada item traz as contagens e o progresso,
    /// sem as ações.
    ///
    /// Rota: `GET /v1/hr/development-plans`
    #[inline]
    pub fn list_development_plans(&self) -> ops::PerformanceListDevelopmentPlans {
        ops::PerformanceListDevelopmentPlans(Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/development-plans",
            &[],
        ))
    }

    /// `GET /v1/hr/feedbacks`: os feedbacks da equipe ou da organização.
    ///
    /// Inclui os privados dos vínculos que o escopo alcança.
    ///
    /// Rota: `GET /v1/hr/feedbacks`
    #[inline]
    pub fn list_feedbacks(&self) -> ops::PerformanceListFeedbacks {
        ops::PerformanceListFeedbacks(Call::json(&self.0, Method::GET, "/v1/hr/feedbacks", &[]))
    }

    /// `GET /v1/hr/goals/{id}/check-ins`: o histórico de acompanhamentos.
    ///
    /// Do mais novo para o mais velho, com o nome de quem registrou.
    ///
    /// - `id`: Id da meta
    ///
    /// Rota: `GET /v1/hr/goals/{id}/check-ins`
    #[inline]
    pub fn list_goal_check_ins(&self, id: &str) -> ops::PerformanceListGoalCheckIns {
        ops::PerformanceListGoalCheckIns(Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/goals/{id}/check-ins",
            &[&id],
        ))
    }

    /// `GET /v1/hr/goals`: as metas da equipe ou da organização.
    ///
    /// Filtra por vínculo e situação. O progresso vem calculado, de 0 a 100.
    ///
    /// Rota: `GET /v1/hr/goals`
    #[inline]
    pub fn list_goals(&self) -> ops::PerformanceListGoals {
        ops::PerformanceListGoals(Call::json(&self.0, Method::GET, "/v1/hr/goals", &[]))
    }

    /// `POST /v1/hr/development-plans/{id}/actions/{action_id}/status`: muda a
    /// situação de uma ação.
    ///
    /// Concluir e cancelar valem para a ação em aberto; começar reabre a
    /// concluída; voltar a planejada restaura a cancelada. Concluir sai
    /// `hr.development.action.completed`.
    ///
    /// - `id`: Id do PDI
    /// - `action_id`: Id da ação
    ///
    /// Rota: `POST /v1/hr/development-plans/{id}/actions/{action_id}/status`
    #[inline]
    pub fn set_development_action_status(
        &self,
        id: &str,
        action_id: &str,
        body: &HrDevelopmentActionStatusInput,
    ) -> Call<HrDevelopmentPlan> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/development-plans/{id}/actions/{action_id}/status",
            &[&id, &action_id],
        );
        call.set_json(body);
        call
    }

    /// `PUT /v1/hr/employments/{id}/manager`: troca o gestor direto.
    ///
    /// A posição do vínculo passa a responder à posição do gestor; sem gestor,
    /// vira raiz. Posição compartilhada por mais de uma pessoa muda pela posição.
    ///
    /// - `id`: Id do vínculo
    ///
    /// Rota: `PUT /v1/hr/employments/{id}/manager`
    #[inline]
    pub fn set_manager(&self, id: &str, body: &HrSetManagerInput) -> Call<HrReportingLine> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/hr/employments/{id}/manager",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PATCH /v1/hr/development-plans/{id}/actions/{action_id}`: edita uma ação.
    ///
    /// Manda a ação inteira com a `version` lida dela. Mudar o prazo rearma o
    /// aviso de 7 dias.
    ///
    /// - `id`: Id do PDI
    /// - `action_id`: Id da ação
    ///
    /// Rota: `PATCH /v1/hr/development-plans/{id}/actions/{action_id}`
    #[inline]
    pub fn update_development_action(
        &self,
        id: &str,
        action_id: &str,
        body: &HrDevelopmentActionInput,
    ) -> Call<HrDevelopmentPlan> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/hr/development-plans/{id}/actions/{action_id}",
            &[&id, &action_id],
        );
        call.set_json(body);
        call
    }

    /// `PATCH /v1/hr/development-plans/{id}`: edita um PDI ativo.
    ///
    /// Manda o registro inteiro com a `version` lida. O período novo precisa
    /// conter o prazo de toda ação em aberto.
    ///
    /// - `id`: Id do PDI
    ///
    /// Rota: `PATCH /v1/hr/development-plans/{id}`
    #[inline]
    pub fn update_development_plan(
        &self,
        id: &str,
        body: &HrDevelopmentPlanInput,
    ) -> Call<HrDevelopmentPlan> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/hr/development-plans/{id}",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PATCH /v1/hr/goals/{id}`: edita uma meta ativa.
    ///
    /// Manda o registro inteiro com a `version` lida. A métrica não muda.
    ///
    /// - `id`: Id da meta
    ///
    /// Rota: `PATCH /v1/hr/goals/{id}`
    #[inline]
    pub fn update_goal(&self, id: &str, body: &HrGoalInput) -> Call<HrGoal> {
        let mut call = Call::json(&self.0, Method::PATCH, "/v1/hr/goals/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `hr.portal`. Acesso: `fz.hr().portal()`.
#[derive(Debug, Clone)]
pub struct Portal(pub(crate) Ferrazio);

impl Portal {
    /// `POST /v1/me/hr/ppe-deliveries/{id}/acknowledge`: confirmo que recebi o
    /// EPI.
    ///
    /// É a ficha de EPI da NR-6 assinada pelo clique, com o dia e a hora.
    /// Confirmar de novo devolve a entrega como está.
    ///
    /// - `id`: Id da entrega
    ///
    /// Rota: `POST /v1/me/hr/ppe-deliveries/{id}/acknowledge`
    #[inline]
    pub fn acknowledge_my_ppe_delivery(&self, id: &str) -> Call<HrPpeDelivery> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/me/hr/ppe-deliveries/{id}/acknowledge",
            &[&id],
        )
    }

    /// `POST /v1/me/hr/development-plans/{id}/actions`: acrescento uma ação ao meu
    /// PDI.
    ///
    /// Vale também no PDI que o gestor abriu: o plano é construído a dois.
    ///
    /// - `id`: Id do PDI
    ///
    /// Rota: `POST /v1/me/hr/development-plans/{id}/actions`
    #[inline]
    pub fn add_my_development_action(
        &self,
        id: &str,
        body: &HrDevelopmentActionInput,
    ) -> Call<HrDevelopmentPlan> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/me/hr/development-plans/{id}/actions",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/me/hr/vacation-requests/{id}/cancel`: cancelo o meu pedido de férias.
    ///
    /// Vale para pedido pendente, ou aprovado que ainda não começou; os dias voltam
    /// ao saldo do período. Pedido de outra pessoa responde 404.
    ///
    /// - `id`: Id da solicitação
    ///
    /// Rota: `POST /v1/me/hr/vacation-requests/{id}/cancel`
    #[inline]
    pub fn cancel_my_vacation_request(&self, id: &str) -> Call<HrVacationRequest> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/me/hr/vacation-requests/{id}/cancel",
            &[&id],
        )
    }

    /// `POST /v1/me/hr/goals/{id}/check-ins`: informo como está a minha meta.
    ///
    /// Vale também para a meta que outra pessoa me deu: o dono sempre acompanha.
    ///
    /// - `id`: Id da meta
    ///
    /// Rota: `POST /v1/me/hr/goals/{id}/check-ins`
    #[inline]
    pub fn check_in_my_goal(&self, id: &str, body: &HrGoalCheckInInput) -> Call<HrGoal> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/me/hr/goals/{id}/check-ins",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/me/hr/development-plans/{id}/close`: encerro um PDI que abri.
    ///
    /// O PDI que o gestor abriu para mim só ele encerra (403).
    ///
    /// - `id`: Id do PDI
    ///
    /// Rota: `POST /v1/me/hr/development-plans/{id}/close`
    #[inline]
    pub fn close_my_development_plan(
        &self,
        id: &str,
        body: &HrDevelopmentPlanCloseInput,
    ) -> Call<HrDevelopmentPlan> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/me/hr/development-plans/{id}/close",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/me/hr/goals/{id}/close`: encerro uma meta que criei para mim.
    ///
    /// A meta que outra pessoa me deu só quem a deu encerra (403).
    ///
    /// - `id`: Id da meta
    ///
    /// Rota: `POST /v1/me/hr/goals/{id}/close`
    #[inline]
    pub fn close_my_goal(&self, id: &str, body: &HrGoalCloseInput) -> Call<HrGoal> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/me/hr/goals/{id}/close", &[&id]);
        call.set_json(body);
        call
    }

    /// `POST /v1/me/hr/absences`: registro uma ausência.
    ///
    /// Vale o vínculo de quem pede; o comprovante sobe antes pelo upload de arquivo.
    ///
    /// Rota: `POST /v1/me/hr/absences`
    #[inline]
    pub fn create_my_absence(&self, body: &HrAbsenceInput) -> Call<HrAbsence> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/me/hr/absences", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/me/hr/development-plans`: abro um PDI para mim.
    ///
    /// Vale o vínculo de quem pede; o `employment_id` do corpo é ignorado.
    ///
    /// Rota: `POST /v1/me/hr/development-plans`
    #[inline]
    pub fn create_my_development_plan(
        &self,
        body: &HrDevelopmentPlanInput,
    ) -> Call<HrDevelopmentPlan> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/me/hr/development-plans", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/me/hr/goals`: crio uma meta para mim.
    ///
    /// Vale o vínculo de quem pede; o `employment_id` do corpo é ignorado.
    ///
    /// Rota: `POST /v1/me/hr/goals`
    #[inline]
    pub fn create_my_goal(&self, body: &HrGoalInput) -> ops::PortalCreateMyGoal {
        let mut call = Call::json(&self.0, Method::POST, "/v1/me/hr/goals", &[]);
        call.set_json(body);
        ops::PortalCreateMyGoal(call)
    }

    /// `POST /v1/me/hr/vacation-requests`: peço férias.
    ///
    /// Vale o vínculo de quem pede; a regra de aprovação decide se espera o gestor.
    ///
    /// Rota: `POST /v1/me/hr/vacation-requests`
    #[inline]
    pub fn create_my_vacation_request(
        &self,
        body: &HrVacationRequestInput,
    ) -> ops::PortalCreateMyVacationRequest {
        let mut call = Call::json(&self.0, Method::POST, "/v1/me/hr/vacation-requests", &[]);
        call.set_json(body);
        ops::PortalCreateMyVacationRequest(call)
    }

    /// `DELETE /v1/me/hr/feedbacks/{id}`: retiro um feedback que dei.
    ///
    /// Só o autor retira o seu por aqui; feedback não se edita. A retirada é
    /// lógica e auditada.
    ///
    /// - `id`: Id do feedback
    ///
    /// Rota: `DELETE /v1/me/hr/feedbacks/{id}`
    #[inline]
    pub fn delete_my_feedback(&self, id: &str) -> Call<HrDeleted> {
        Call::json(&self.0, Method::DELETE, "/v1/me/hr/feedbacks/{id}", &[&id])
    }

    /// `GET /v1/me/hr/payslips/{id}/file`: baixa o meu holerite.
    ///
    /// O PDF guardado no Files. O de outra pessoa responde 404, como se não
    /// existisse.
    ///
    /// - `id`: Id do meu holerite
    ///
    /// Rota: `GET /v1/me/hr/payslips/{id}/file`
    #[inline]
    pub fn download_my_payslip(&self, id: &str) -> Call<RawResponse> {
        Call::raw(&self.0, Method::GET, "/v1/me/hr/payslips/{id}/file", &[&id])
    }

    /// `GET /v1/me/hr/training-enrollments/{id}/certificate`: baixa o meu certificado.
    ///
    /// Só a própria inscrição: a de outra pessoa responde 404, como se não
    /// existisse.
    ///
    /// - `id`: Id da própria inscrição
    ///
    /// Rota: `GET /v1/me/hr/training-enrollments/{id}/certificate`
    #[inline]
    pub fn download_my_training_certificate(&self, id: &str) -> Call<RawResponse> {
        Call::raw(
            &self.0,
            Method::GET,
            "/v1/me/hr/training-enrollments/{id}/certificate",
            &[&id],
        )
    }

    /// `GET /v1/me/hr/benefits`: os meus benefícios.
    ///
    /// As adesões ativas e as que terminaram neste mês, com o desconto estimado
    /// do mês corrente. Sem vínculo ativo, a lista vem vazia.
    ///
    /// Rota: `GET /v1/me/hr/benefits`
    #[inline]
    pub fn get_my_benefits(&self) -> Call<HrMyBenefits> {
        Call::json(&self.0, Method::GET, "/v1/me/hr/benefits", &[])
    }

    /// `GET /v1/me/hr/competencies`: o que se espera do próprio cargo.
    ///
    /// As competências do cargo do vínculo ativo da pessoa, com o nível
    /// esperado; vazio sem vínculo ativo ou sem cargo. Pede só o portal.
    ///
    /// Rota: `GET /v1/me/hr/competencies`
    #[inline]
    pub fn get_my_competencies(&self) -> Call<HrMyCompetencies> {
        Call::json(&self.0, Method::GET, "/v1/me/hr/competencies", &[])
    }

    /// `GET /v1/me/hr/development-plans/{id}`: um dos meus PDIs.
    ///
    /// PDI de outra pessoa responde 404, como se não existisse.
    ///
    /// - `id`: Id do PDI
    ///
    /// Rota: `GET /v1/me/hr/development-plans/{id}`
    #[inline]
    pub fn get_my_development_plan(&self, id: &str) -> Call<HrDevelopmentPlan> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/me/hr/development-plans/{id}",
            &[&id],
        )
    }

    /// `GET /v1/me/hr/goals/{id}`: uma das minhas metas.
    ///
    /// Meta de outra pessoa responde 404, como se não existisse.
    ///
    /// - `id`: Id da meta
    ///
    /// Rota: `GET /v1/me/hr/goals/{id}`
    #[inline]
    pub fn get_my_goal(&self, id: &str) -> Call<HrGoal> {
        Call::json(&self.0, Method::GET, "/v1/me/hr/goals/{id}", &[&id])
    }

    /// `GET /v1/me/hr/hour-bank`: o banco de horas de quem está logado.
    ///
    /// O mesmo conteúdo da tela do RH, só do próprio vínculo. Sem vínculo de pé
    /// o banco vem vazio.
    ///
    /// Rota: `GET /v1/me/hr/hour-bank`
    #[inline]
    pub fn get_my_hour_bank(&self) -> Call<HrMyHourBank> {
        Call::json(&self.0, Method::GET, "/v1/me/hr/hour-bank", &[])
    }

    /// `GET /v1/me/hr/occupational-exams`: os meus ASOs.
    ///
    /// O tipo, o dia, a conclusão e o próximo vencimento. O texto da restrição
    /// está na via do ASO que o colaborador recebe da clínica. Sem vínculo ativo,
    /// a lista vem vazia.
    ///
    /// Rota: `GET /v1/me/hr/occupational-exams`
    #[inline]
    pub fn get_my_occupational_exams(&self) -> Call<HrOccupationalExams> {
        Call::json(&self.0, Method::GET, "/v1/me/hr/occupational-exams", &[])
    }

    /// `GET /v1/me/hr/payslips`: os meus holerites, do mais novo.
    ///
    /// Só de folha fechada; o que ainda está sendo gerado vem como `pending`.
    ///
    /// Rota: `GET /v1/me/hr/payslips`
    #[inline]
    pub fn get_my_payslips(&self) -> Call<HrMyPayslips> {
        Call::json(&self.0, Method::GET, "/v1/me/hr/payslips", &[])
    }

    /// `GET /v1/me/hr/ppe-deliveries`: os EPIs que recebi.
    ///
    /// As entregas válidas do vínculo em vigor, com a troca e se já confirmei.
    /// Sem vínculo ativo, a lista vem vazia.
    ///
    /// Rota: `GET /v1/me/hr/ppe-deliveries`
    #[inline]
    pub fn get_my_ppe_deliveries(&self) -> Call<HrPpeDeliveries> {
        Call::json(&self.0, Method::GET, "/v1/me/hr/ppe-deliveries", &[])
    }

    /// `GET /v1/me/hr/reporting-line`: o meu gestor, os meus pares e a minha equipe.
    ///
    /// A partir do vínculo ativo de quem pede. Sem vínculo ativo na organização,
    /// a recusa é de pré-condição.
    ///
    /// Rota: `GET /v1/me/hr/reporting-line`
    #[inline]
    pub fn get_my_reporting_line(&self) -> Call<HrReportingLine> {
        Call::json(&self.0, Method::GET, "/v1/me/hr/reporting-line", &[])
    }

    /// `GET /v1/me/hr/reviews/{id}`: uma avaliação que eu faço.
    ///
    /// Com a régua copiada na abertura e o que já foi salvo. 404 para a avaliação
    /// de outra pessoa.
    ///
    /// - `id`: Id da avaliação
    ///
    /// Rota: `GET /v1/me/hr/reviews/{id}`
    #[inline]
    pub fn get_my_review(&self, id: &str) -> Call<HrReview> {
        Call::json(&self.0, Method::GET, "/v1/me/hr/reviews/{id}", &[&id])
    }

    /// `GET /v1/me/hr/review-results/{id}`: um resultado meu.
    ///
    /// Sem quem avaliou: pares e liderados só como média, com pelo menos 3.
    ///
    /// - `id`: Id da pessoa avaliada (o meu resultado)
    ///
    /// Rota: `GET /v1/me/hr/review-results/{id}`
    #[inline]
    pub fn get_my_review_result(&self, id: &str) -> Call<HrReviewResult> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/me/hr/review-results/{id}",
            &[&id],
        )
    }

    /// `GET /v1/me/hr/schedule`: a minha escala.
    ///
    /// A escala que vale hoje, a próxima e os dias previstos do intervalo. Sem
    /// vínculo ativo, `has_employment` vem falso.
    ///
    /// Rota: `GET /v1/me/hr/schedule`
    #[inline]
    pub fn get_my_schedule(&self) -> ops::PortalGetMySchedule {
        ops::PortalGetMySchedule(Call::json(&self.0, Method::GET, "/v1/me/hr/schedule", &[]))
    }

    /// `GET /v1/me/hr/surveys/{id}`: uma pesquisa para responder.
    ///
    /// Traz as perguntas e se eu já respondi; nunca a minha resposta, que não
    /// fica ligada a mim.
    ///
    /// - `id`: Id da pesquisa
    ///
    /// Rota: `GET /v1/me/hr/surveys/{id}`
    #[inline]
    pub fn get_my_survey(&self, id: &str) -> Call<HrMySurvey> {
        Call::json(&self.0, Method::GET, "/v1/me/hr/surveys/{id}", &[&id])
    }

    /// `GET /v1/me/hr/time-sheet`: o meu espelho de ponto.
    ///
    /// Sem vínculo ativo, `sheet` vem `null`.
    ///
    /// Rota: `GET /v1/me/hr/time-sheet`
    #[inline]
    pub fn get_my_time_sheet(&self) -> ops::PortalGetMyTimeSheet {
        ops::PortalGetMyTimeSheet(Call::json(
            &self.0,
            Method::GET,
            "/v1/me/hr/time-sheet",
            &[],
        ))
    }

    /// `GET /v1/me/hr/trainings`: os meus treinamentos.
    ///
    /// Os obrigatórios do meu cargo com a situação e as minhas inscrições. Sem
    /// vínculo ativo, `has_employment` vem falso.
    ///
    /// Rota: `GET /v1/me/hr/trainings`
    #[inline]
    pub fn get_my_trainings(&self) -> Call<HrMyTrainings> {
        Call::json(&self.0, Method::GET, "/v1/me/hr/trainings", &[])
    }

    /// `POST /v1/me/hr/feedbacks`: dou um feedback a um colega.
    ///
    /// Privado: só quem recebe, quem deu, o gestor e o RH leem. Público: vai
    /// para o mural da organização.
    ///
    /// Rota: `POST /v1/me/hr/feedbacks`
    #[inline]
    pub fn give_feedback(&self, body: &HrFeedbackInput) -> ops::PortalGiveFeedback {
        let mut call = Call::json(&self.0, Method::POST, "/v1/me/hr/feedbacks", &[]);
        call.set_json(body);
        ops::PortalGiveFeedback(call)
    }

    /// `GET /v1/me/hr/colleagues`: o diretório da organização.
    ///
    /// Só identificação (nome, cargo, unidade): serve para escolher a quem dar
    /// feedback e para o organograma do portal.
    ///
    /// Rota: `GET /v1/me/hr/colleagues`
    #[inline]
    pub fn list_colleagues(&self) -> ops::PortalListColleagues {
        ops::PortalListColleagues(Call::json(
            &self.0,
            Method::GET,
            "/v1/me/hr/colleagues",
            &[],
        ))
    }

    /// `GET /v1/me/hr/absences`: as minhas ausências.
    ///
    /// Da mais recente para a mais antiga, com o status de cada uma. O CID nunca sai
    /// aqui: só `has_cid`.
    ///
    /// Rota: `GET /v1/me/hr/absences`
    #[inline]
    pub fn list_my_absences(&self) -> ops::PortalListMyAbsences {
        ops::PortalListMyAbsences(Call::json(&self.0, Method::GET, "/v1/me/hr/absences", &[]))
    }

    /// `GET /v1/me/hr/absence-types`: os tipos de ausência que posso registrar.
    ///
    /// A mesma lista da configuração, inativos inclusive (`active = false`); o
    /// formulário do portal oferece só os ativos.
    ///
    /// Rota: `GET /v1/me/hr/absence-types`
    #[inline]
    pub fn list_my_absence_types(&self) -> Call<HrAbsenceTypes> {
        Call::json(&self.0, Method::GET, "/v1/me/hr/absence-types", &[])
    }

    /// `GET /v1/me/hr/development-plans`: os meus PDIs.
    ///
    /// Os que abri e os que o gestor abriu para mim, do mais novo ao mais velho.
    ///
    /// Rota: `GET /v1/me/hr/development-plans`
    #[inline]
    pub fn list_my_development_plans(&self) -> ops::PortalListMyDevelopmentPlans {
        ops::PortalListMyDevelopmentPlans(Call::json(
            &self.0,
            Method::GET,
            "/v1/me/hr/development-plans",
            &[],
        ))
    }

    /// `GET /v1/me/hr/documents`: os meus documentos.
    ///
    /// Os documentos dos vínculos de quem pede, com o vencimento de cada um.
    ///
    /// Rota: `GET /v1/me/hr/documents`
    #[inline]
    pub fn list_my_documents(&self) -> ops::PortalListMyDocuments {
        ops::PortalListMyDocuments(Call::json(&self.0, Method::GET, "/v1/me/hr/documents", &[]))
    }

    /// `GET /v1/me/hr/employments`: os meus vínculos.
    ///
    /// Todos os vínculos da pessoa autenticada na organização, inclusive os
    /// encerrados.
    ///
    /// Rota: `GET /v1/me/hr/employments`
    #[inline]
    pub fn list_my_employments(&self) -> ops::PortalListMyEmployments {
        ops::PortalListMyEmployments(Call::json(
            &self.0,
            Method::GET,
            "/v1/me/hr/employments",
            &[],
        ))
    }

    /// `GET /v1/me/hr/feedbacks`: os que recebi, os que dei ou o mural.
    ///
    /// `box=received` (padrão), `given` ou `public`. O mural traz os públicos da
    /// organização inteira.
    ///
    /// Rota: `GET /v1/me/hr/feedbacks`
    #[inline]
    pub fn list_my_feedbacks(&self) -> ops::PortalListMyFeedbacks {
        ops::PortalListMyFeedbacks(Call::json(&self.0, Method::GET, "/v1/me/hr/feedbacks", &[]))
    }

    /// `GET /v1/me/hr/goals/{id}/check-ins`: o histórico de uma das minhas metas.
    ///
    /// Do mais novo para o mais velho, com o nome de quem registrou.
    ///
    /// - `id`: Id da meta
    ///
    /// Rota: `GET /v1/me/hr/goals/{id}/check-ins`
    #[inline]
    pub fn list_my_goal_check_ins(&self, id: &str) -> ops::PortalListMyGoalCheckIns {
        ops::PortalListMyGoalCheckIns(Call::json(
            &self.0,
            Method::GET,
            "/v1/me/hr/goals/{id}/check-ins",
            &[&id],
        ))
    }

    /// `GET /v1/me/hr/goals`: as minhas metas, as que criei e as que recebi.
    ///
    /// Filtra por situação. As que outra pessoa deu (`self_assigned = false`) só
    /// aceitam acompanhamento.
    ///
    /// Rota: `GET /v1/me/hr/goals`
    #[inline]
    pub fn list_my_goals(&self) -> ops::PortalListMyGoals {
        ops::PortalListMyGoals(Call::json(&self.0, Method::GET, "/v1/me/hr/goals", &[]))
    }

    /// `GET /v1/me/hr/review-results`: os meus resultados.
    ///
    /// Só de ciclos fechados, com a nota final; nunca a proposta nem a nota
    /// interna.
    ///
    /// Rota: `GET /v1/me/hr/review-results`
    #[inline]
    pub fn list_my_review_results(&self) -> ops::PortalListMyReviewResults {
        ops::PortalListMyReviewResults(Call::json(
            &self.0,
            Method::GET,
            "/v1/me/hr/review-results",
            &[],
        ))
    }

    /// `GET /v1/me/hr/reviews`: as avaliações que tenho a fazer.
    ///
    /// Só dos ciclos abertos, sem a régua nem os níveis (vêm no detalhe).
    ///
    /// Rota: `GET /v1/me/hr/reviews`
    #[inline]
    pub fn list_my_reviews(&self) -> ops::PortalListMyReviews {
        ops::PortalListMyReviews(Call::json(&self.0, Method::GET, "/v1/me/hr/reviews", &[]))
    }

    /// `GET /v1/me/hr/surveys`: as pesquisas de clima abertas para mim.
    ///
    /// Cada item diz se eu já respondi.
    ///
    /// Rota: `GET /v1/me/hr/surveys`
    #[inline]
    pub fn list_my_surveys(&self) -> ops::PortalListMySurveys {
        ops::PortalListMySurveys(Call::json(&self.0, Method::GET, "/v1/me/hr/surveys", &[]))
    }

    /// `GET /v1/me/hr/team`: o meu time.
    ///
    /// Os vínculos das posições que respondem à posição do gestor que pede.
    ///
    /// Rota: `GET /v1/me/hr/team`
    #[inline]
    pub fn list_my_team(&self) -> ops::PortalListMyTeam {
        ops::PortalListMyTeam(Call::json(&self.0, Method::GET, "/v1/me/hr/team", &[]))
    }

    /// `GET /v1/me/hr/vacation-periods`: os meus períodos aquisitivos.
    ///
    /// Com o saldo de dias e o prazo de concessão de cada período.
    ///
    /// Rota: `GET /v1/me/hr/vacation-periods`
    #[inline]
    pub fn list_my_vacation_periods(&self) -> ops::PortalListMyVacationPeriods {
        ops::PortalListMyVacationPeriods(Call::json(
            &self.0,
            Method::GET,
            "/v1/me/hr/vacation-periods",
            &[],
        ))
    }

    /// `GET /v1/me/hr/vacation-requests`: as minhas solicitações de férias.
    ///
    /// Da mais recente para a mais antiga, com o status de cada uma.
    ///
    /// Rota: `GET /v1/me/hr/vacation-requests`
    #[inline]
    pub fn list_my_vacation_requests(&self) -> ops::PortalListMyVacationRequests {
        ops::PortalListMyVacationRequests(Call::json(
            &self.0,
            Method::GET,
            "/v1/me/hr/vacation-requests",
            &[],
        ))
    }

    /// `POST /v1/me/hr/surveys/{id}/responses`: responde a pesquisa.
    ///
    /// Uma vez por pessoa. A resposta guarda só a unidade do vínculo, sem pessoa
    /// e sem data; não grava auditoria nem evento.
    ///
    /// - `id`: Id da pesquisa
    ///
    /// Rota: `POST /v1/me/hr/surveys/{id}/responses`
    #[inline]
    pub fn respond_survey(&self, id: &str, body: &HrSurveyResponseInput) -> Call<HrMySurvey> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/me/hr/surveys/{id}/responses",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PUT /v1/me/hr/reviews/{id}`: grava o rascunho ou envia.
    ///
    /// Par e liderado não escrevem texto (identificaria quem avaliou). Enviada
    /// não muda.
    ///
    /// - `id`: Id da avaliação
    ///
    /// Rota: `PUT /v1/me/hr/reviews/{id}`
    #[inline]
    pub fn save_my_review(&self, id: &str, body: &HrReviewAnswerInput) -> Call<HrReview> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/me/hr/reviews/{id}", &[&id]);
        call.set_json(body);
        call
    }

    /// `POST /v1/me/hr/development-plans/{id}/actions/{action_id}/status`: mudo a
    /// situação de uma ação do meu PDI.
    ///
    /// Começar e concluir valem para qualquer ação do meu PDI; cancelar a que o
    /// gestor pôs, só ele (403).
    ///
    /// - `id`: Id do PDI
    /// - `action_id`: Id da ação
    ///
    /// Rota: `POST /v1/me/hr/development-plans/{id}/actions/{action_id}/status`
    #[inline]
    pub fn set_my_development_action_status(
        &self,
        id: &str,
        action_id: &str,
        body: &HrDevelopmentActionStatusInput,
    ) -> Call<HrDevelopmentPlan> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/me/hr/development-plans/{id}/actions/{action_id}/status",
            &[&id, &action_id],
        );
        call.set_json(body);
        call
    }

    /// `PATCH /v1/me/hr/development-plans/{id}/actions/{action_id}`: edito uma ação
    /// que pus no meu PDI.
    ///
    /// A ação que o gestor pôs só ele edita (403).
    ///
    /// - `id`: Id do PDI
    /// - `action_id`: Id da ação
    ///
    /// Rota: `PATCH /v1/me/hr/development-plans/{id}/actions/{action_id}`
    #[inline]
    pub fn update_my_development_action(
        &self,
        id: &str,
        action_id: &str,
        body: &HrDevelopmentActionInput,
    ) -> Call<HrDevelopmentPlan> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/me/hr/development-plans/{id}/actions/{action_id}",
            &[&id, &action_id],
        );
        call.set_json(body);
        call
    }

    /// `PATCH /v1/me/hr/development-plans/{id}`: edito um PDI que abri.
    ///
    /// O PDI que o gestor abriu para mim só ele edita (403).
    ///
    /// - `id`: Id do PDI
    ///
    /// Rota: `PATCH /v1/me/hr/development-plans/{id}`
    #[inline]
    pub fn update_my_development_plan(
        &self,
        id: &str,
        body: &HrDevelopmentPlanInput,
    ) -> Call<HrDevelopmentPlan> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/me/hr/development-plans/{id}",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PATCH /v1/me/hr/goals/{id}`: edito uma meta que criei para mim.
    ///
    /// Manda o registro inteiro com a `version` lida. A meta que outra pessoa me
    /// deu só quem a deu edita (403).
    ///
    /// - `id`: Id da meta
    ///
    /// Rota: `PATCH /v1/me/hr/goals/{id}`
    #[inline]
    pub fn update_my_goal(&self, id: &str, body: &HrGoalInput) -> Call<HrGoal> {
        let mut call = Call::json(&self.0, Method::PATCH, "/v1/me/hr/goals/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `hr.positions`. Acesso: `fz.hr().positions()`.
#[derive(Debug, Clone)]
pub struct Positions(pub(crate) Ferrazio);

impl Positions {
    /// `POST /v1/hr/positions/{id}/close`: extingue uma posição.
    ///
    /// Extinção é definitiva; a posição sai do organograma vivo.
    ///
    /// - `id`: Id da posição
    ///
    /// Rota: `POST /v1/hr/positions/{id}/close`
    #[inline]
    pub fn close_position(&self, id: &str, body: &HrPositionStatusInput) -> Call<HrPosition> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hr/positions/{id}/close", &[&id]);
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/positions`: cria uma posição.
    ///
    /// A posição liga um cargo a uma unidade e a um superior no organograma.
    ///
    /// Rota: `POST /v1/hr/positions`
    #[inline]
    pub fn create_position(&self, body: &HrPositionInput) -> Call<HrPosition> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hr/positions", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/positions/{id}/freeze`: congela uma posição.
    ///
    /// Congelar suspende a posição sem extingui-la; `unfreeze` desfaz.
    ///
    /// - `id`: Id da posição
    ///
    /// Rota: `POST /v1/hr/positions/{id}/freeze`
    #[inline]
    pub fn freeze_position(&self, id: &str, body: &HrPositionStatusInput) -> Call<HrPosition> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/positions/{id}/freeze",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `GET /v1/hr/org-chart`: o organograma.
    ///
    /// Posições com os ocupantes, em pré-ordem (pai antes dos filhos), a partir da
    /// raiz pedida ou de todas as raízes.
    ///
    /// Rota: `GET /v1/hr/org-chart`
    #[inline]
    pub fn get_org_chart(&self) -> ops::PositionsGetOrgChart {
        ops::PositionsGetOrgChart(Call::json(&self.0, Method::GET, "/v1/hr/org-chart", &[]))
    }

    /// `GET /v1/hr/positions/{id}`: uma posição.
    ///
    /// O registro completo, com a `version` para a edição e as ações de situação.
    ///
    /// - `id`: Id da posição
    ///
    /// Rota: `GET /v1/hr/positions/{id}`
    #[inline]
    pub fn get_position(&self, id: &str) -> Call<HrPosition> {
        Call::json(&self.0, Method::GET, "/v1/hr/positions/{id}", &[&id])
    }

    /// `GET /v1/hr/positions`: as posições.
    ///
    /// Filtra por unidade, situação e cargo.
    ///
    /// Rota: `GET /v1/hr/positions`
    #[inline]
    pub fn list_positions(&self) -> ops::PositionsListPositions {
        ops::PositionsListPositions(Call::json(&self.0, Method::GET, "/v1/hr/positions", &[]))
    }

    /// `POST /v1/hr/positions/{id}/unfreeze`: descongela uma posição.
    ///
    /// Desfaz o `freeze`: a situação volta a refletir a ocupação.
    ///
    /// - `id`: Id da posição
    ///
    /// Rota: `POST /v1/hr/positions/{id}/unfreeze`
    #[inline]
    pub fn unfreeze_position(&self, id: &str, body: &HrPositionStatusInput) -> Call<HrPosition> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/positions/{id}/unfreeze",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PATCH /v1/hr/positions/{id}`: edita uma posição.
    ///
    /// Manda o registro inteiro com a `version` lida; versão velha responde `409`.
    /// A situação muda pelas ações `freeze`, `unfreeze` e `close`.
    ///
    /// - `id`: Id da posição
    ///
    /// Rota: `PATCH /v1/hr/positions/{id}`
    #[inline]
    pub fn update_position(&self, id: &str, body: &HrPositionInput) -> Call<HrPosition> {
        let mut call = Call::json(&self.0, Method::PATCH, "/v1/hr/positions/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `hr.recruitment`. Acesso: `fz.hr().recruitment()`.
#[derive(Debug, Clone)]
pub struct Recruitment(pub(crate) Ferrazio);

impl Recruitment {
    /// `POST /v1/hr/openings/{id}/applications`: cadastra um candidato na vaga.
    ///
    /// O candidato é uma pessoa do cadastro (`/v1/people`). Entra na primeira
    /// etapa do funil, publica `hr.application.received` e ganha um cartão no
    /// quadro; com o quadro fora, `card_placed` volta falso e o cartão chega em
    /// seguida.
    ///
    /// - `id`: Id da vaga
    ///
    /// Rota: `POST /v1/hr/openings/{id}/applications`
    #[inline]
    pub fn create_application(&self, id: &str, body: &HrApplicationInput) -> Call<HrApplication> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/openings/{id}/applications",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/openings`: abre uma vaga para uma posição do quadro.
    ///
    /// Nasce aberta e publica `hr.opening.opened`. Uma posição tem no máximo uma
    /// vaga viva: contratar mais gente para ela é aumentar as cadeiras.
    ///
    /// Rota: `POST /v1/hr/openings`
    #[inline]
    pub fn create_job_opening(&self, body: &HrJobOpeningInput) -> Call<HrJobOpening> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hr/openings", &[]);
        call.set_json(body);
        call
    }

    /// `GET /v1/hr/applications/{id}`: uma candidatura.
    ///
    /// Com a vaga, a etapa, o motivo e a admissão, quando houve contratação.
    ///
    /// - `id`: Id da candidatura
    ///
    /// Rota: `GET /v1/hr/applications/{id}`
    #[inline]
    pub fn get_application(&self, id: &str) -> Call<HrApplication> {
        Call::json(&self.0, Method::GET, "/v1/hr/applications/{id}", &[&id])
    }

    /// `GET /v1/hr/openings/{id}`: uma vaga.
    ///
    /// Em qualquer situação, da organização ativa (404 fora dela).
    ///
    /// - `id`: Id da vaga
    ///
    /// Rota: `GET /v1/hr/openings/{id}`
    #[inline]
    pub fn get_job_opening(&self, id: &str) -> Call<HrJobOpening> {
        Call::json(&self.0, Method::GET, "/v1/hr/openings/{id}", &[&id])
    }

    /// `GET /v1/hr/recruitment/funnel`: as etapas e os motivos do recrutamento.
    ///
    /// O funil nasce com as etapas e os motivos padrão na primeira leitura. É o
    /// mesmo desenho do quadro `hr.application` no módulo de Quadros: o id da
    /// etapa é o id da coluna.
    ///
    /// Rota: `GET /v1/hr/recruitment/funnel`
    #[inline]
    pub fn get_recruitment_funnel(&self) -> Call<HrRecruitmentFunnel> {
        Call::json(&self.0, Method::GET, "/v1/hr/recruitment/funnel", &[])
    }

    /// `POST /v1/hr/applications/{id}/hire`: contrata o candidato.
    ///
    /// Abre a admissão em rascunho da pessoa na posição da vaga, move a
    /// candidatura para a etapa de contratação e publica `hr.application.hired`.
    /// Na última cadeira a vaga passa a `filled`. A admissão segue o caminho
    /// normal em `/v1/hr/admissions/{id}`.
    ///
    /// - `id`: Id da candidatura
    ///
    /// Rota: `POST /v1/hr/applications/{id}/hire`
    #[inline]
    pub fn hire_application(
        &self,
        id: &str,
        body: &HrApplicationHireInput,
    ) -> Call<HrHiredApplication> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/applications/{id}/hire",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `GET /v1/hr/applications/{id}/moves`: o histórico de uma candidatura.
    ///
    /// Do mais novo para o mais antigo, com os movimentos recusados pelo quadro
    /// e os feitos na tela dele (`from_board`).
    ///
    /// - `id`: Id da candidatura
    ///
    /// Rota: `GET /v1/hr/applications/{id}/moves`
    #[inline]
    pub fn list_application_moves(&self, id: &str) -> Call<HrApplicationMoves> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/applications/{id}/moves",
            &[&id],
        )
    }

    /// `GET /v1/hr/openings/{id}/applications`: as candidaturas de uma vaga.
    ///
    /// Da mais antiga para a mais nova, com o nome da pessoa e a etapa em que
    /// cada uma está.
    ///
    /// - `id`: Id da vaga
    ///
    /// Rota: `GET /v1/hr/openings/{id}/applications`
    #[inline]
    pub fn list_applications(&self, id: &str) -> ops::RecruitmentListApplications {
        ops::RecruitmentListApplications(Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/openings/{id}/applications",
            &[&id],
        ))
    }

    /// `GET /v1/hr/openings`: as vagas da organização.
    ///
    /// Da mais nova para a mais antiga, com a contagem de candidaturas de cada
    /// uma.
    ///
    /// Rota: `GET /v1/hr/openings`
    #[inline]
    pub fn list_job_openings(&self) -> ops::RecruitmentListJobOpenings {
        ops::RecruitmentListJobOpenings(Call::json(&self.0, Method::GET, "/v1/hr/openings", &[]))
    }

    /// `POST /v1/hr/applications/{id}/move`: move a candidatura de etapa.
    ///
    /// Para uma etapa em andamento, ou para a de quem não seguiu, com o motivo
    /// (publica `hr.application.rejected`). Quem não seguiu pode voltar ao
    /// processo. A etapa de contratação é só por `hire`.
    ///
    /// - `id`: Id da candidatura
    ///
    /// Rota: `POST /v1/hr/applications/{id}/move`
    #[inline]
    pub fn move_application(&self, id: &str, body: &HrApplicationMoveInput) -> Call<HrApplication> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/applications/{id}/move",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/openings/{id}/status`: pausa, retoma ou cancela uma vaga.
    ///
    /// Pausada não recebe candidato nem contrata. Cancelada e preenchida são
    /// finais e liberam a posição para outra vaga; as candidaturas ficam como
    /// estavam.
    ///
    /// - `id`: Id da vaga
    ///
    /// Rota: `POST /v1/hr/openings/{id}/status`
    #[inline]
    pub fn set_job_opening_status(
        &self,
        id: &str,
        body: &HrJobOpeningStatusInput,
    ) -> Call<HrJobOpening> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hr/openings/{id}/status", &[&id]);
        call.set_json(body);
        call
    }

    /// `PATCH /v1/hr/applications/{id}`: altera origem, link e anotação.
    ///
    /// Manda o registro inteiro: campo ausente é gravado vazio. A pessoa e a vaga
    /// não mudam. A etapa muda por `move` e `hire`.
    ///
    /// - `id`: Id da candidatura
    ///
    /// Rota: `PATCH /v1/hr/applications/{id}`
    #[inline]
    pub fn update_application(&self, id: &str, body: &HrApplicationInput) -> Call<HrApplication> {
        let mut call = Call::json(&self.0, Method::PATCH, "/v1/hr/applications/{id}", &[&id]);
        call.set_json(body);
        call
    }

    /// `PATCH /v1/hr/openings/{id}`: altera título, descrição, cadeiras e data.
    ///
    /// Manda o registro inteiro: campo ausente é gravado vazio. Só a vaga aberta
    /// ou pausada. A posição não muda: vaga para outra posição é outra vaga.
    ///
    /// - `id`: Id da vaga
    ///
    /// Rota: `PATCH /v1/hr/openings/{id}`
    #[inline]
    pub fn update_job_opening(&self, id: &str, body: &HrJobOpeningInput) -> Call<HrJobOpening> {
        let mut call = Call::json(&self.0, Method::PATCH, "/v1/hr/openings/{id}", &[&id]);
        call.set_json(body);
        call
    }

    /// `PUT /v1/hr/recruitment/funnel`: redesenha as etapas e os motivos.
    ///
    /// Vem o funil inteiro, na ordem: renomeia, recolore, reordena, cria (id
    /// vazio) e tira o que não vier. Só sai etapa vazia, sem candidatura nem
    /// movimento à espera; a etapa de contratado é sempre a mesma e nenhuma etapa
    /// troca de tipo, porque a situação de quem está nela mudaria por baixo. O
    /// motivo que sai deixa de ser oferecido, e quem já o recebeu continua com
    /// ele. O quadro do módulo de Quadros recebe o desenho novo na hora, ou na
    /// próxima volta do laço quando não responde (`synced` falso até lá).
    ///
    /// Rota: `PUT /v1/hr/recruitment/funnel`
    #[inline]
    pub fn update_recruitment_funnel(
        &self,
        body: &HrRecruitmentFunnelInput,
    ) -> Call<HrRecruitmentFunnel> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/hr/recruitment/funnel", &[]);
        call.set_json(body);
        call
    }
}

/// Rotas de `hr.reviews`. Acesso: `fz.hr().reviews()`.
#[derive(Debug, Clone)]
pub struct Reviews(pub(crate) Ferrazio);

impl Reviews {
    /// `POST /v1/hr/review-subjects/{id}/calibration`: o RH grava a nota final.
    ///
    /// A nota interna fica só para quem calibra: não vai para a pessoa, para a
    /// auditoria nem para evento.
    ///
    /// - `id`: Id da pessoa avaliada
    ///
    /// Rota: `POST /v1/hr/review-subjects/{id}/calibration`
    #[inline]
    pub fn calibrate_review(
        &self,
        id: &str,
        body: &HrReviewCalibrationInput,
    ) -> Call<HrReviewSubject> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/review-subjects/{id}/calibration",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/review-cycles/{id}/close`: fecha e libera o resultado.
    ///
    /// Cada pessoa avaliada passa a ler o próprio resultado no portal. Sai
    /// `hr.review.cycle.closed` e um `hr.review.result.released` por pessoa.
    ///
    /// - `id`: Id do ciclo
    ///
    /// Rota: `POST /v1/hr/review-cycles/{id}/close`
    #[inline]
    pub fn close_review_cycle(
        &self,
        id: &str,
        body: &HrReviewCycleStepInput,
    ) -> Call<HrReviewCycle> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/review-cycles/{id}/close",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/review-cycles`: cria um ciclo em rascunho.
    ///
    /// O tipo diz quem avalia: `90` só o gestor, `180` a própria pessoa e o
    /// gestor, `360` também pares e liderados.
    ///
    /// Rota: `POST /v1/hr/review-cycles`
    #[inline]
    pub fn create_review_cycle(&self, body: &HrReviewCycleInput) -> Call<HrReviewCycle> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hr/review-cycles", &[]);
        call.set_json(body);
        call
    }

    /// `DELETE /v1/hr/review-cycles/{id}`: descarta o rascunho.
    ///
    /// Só rascunho: o ciclo aberto fica para o histórico.
    ///
    /// - `id`: Id do ciclo
    ///
    /// Rota: `DELETE /v1/hr/review-cycles/{id}`
    #[inline]
    pub fn discard_review_cycle(&self, id: &str, version: i64) -> Call<HrDeleted> {
        let mut call = Call::json(&self.0, Method::DELETE, "/v1/hr/review-cycles/{id}", &[&id]);
        call.set_query("version", &version);
        call
    }

    /// `GET /v1/hr/review-cycles/{id}`: um ciclo com as contagens.
    ///
    /// O público, as avaliações criadas e enviadas e a distribuição das notas
    /// finais. Nunca o conteúdo de uma avaliação.
    ///
    /// - `id`: Id do ciclo
    ///
    /// Rota: `GET /v1/hr/review-cycles/{id}`
    #[inline]
    pub fn get_review_cycle(&self, id: &str) -> Call<HrReviewCycle> {
        Call::json(&self.0, Method::GET, "/v1/hr/review-cycles/{id}", &[&id])
    }

    /// `GET /v1/hr/review-subjects/{id}`: o resultado até aqui de uma pessoa.
    ///
    /// Pares e liderados só como média, com pelo menos 3 enviadas.
    ///
    /// - `id`: Id da pessoa avaliada
    ///
    /// Rota: `GET /v1/hr/review-subjects/{id}`
    #[inline]
    pub fn get_review_subject(&self, id: &str) -> Call<HrReviewResult> {
        Call::json(&self.0, Method::GET, "/v1/hr/review-subjects/{id}", &[&id])
    }

    /// `GET /v1/hr/review-cycles`: os ciclos de avaliação da organização.
    ///
    /// Cada item traz o público, a adesão (pedidas e enviadas) e a distribuição
    /// das notas finais.
    ///
    /// Rota: `GET /v1/hr/review-cycles`
    #[inline]
    pub fn list_review_cycles(&self) -> ops::ReviewsListReviewCycles {
        ops::ReviewsListReviewCycles(Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/review-cycles",
            &[],
        ))
    }

    /// `GET /v1/hr/review-cycles/{id}/subjects`: as pessoas avaliadas.
    ///
    /// O gestor vê a equipe. Cada item traz a adesão por relação (pedidas e
    /// enviadas, nunca quem) e as notas; a nota interna só para quem calibra.
    ///
    /// - `id`: Id do ciclo
    ///
    /// Rota: `GET /v1/hr/review-cycles/{id}/subjects`
    #[inline]
    pub fn list_review_subjects(&self, id: &str) -> ops::ReviewsListReviewSubjects {
        ops::ReviewsListReviewSubjects(Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/review-cycles/{id}/subjects",
            &[&id],
        ))
    }

    /// `POST /v1/hr/review-subjects/{id}/peers`: indica um par (ciclo 360).
    ///
    /// Até 5 pares por pessoa; o par precisa ter acesso ao sistema.
    ///
    /// - `id`: Id da pessoa avaliada
    ///
    /// Rota: `POST /v1/hr/review-subjects/{id}/peers`
    #[inline]
    pub fn nominate_review_peer(&self, id: &str, body: &HrReviewPeerInput) -> Call<HrReviewResult> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/review-subjects/{id}/peers",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/review-cycles/{id}/open`: abre o ciclo até `due_date`.
    ///
    /// Cria uma pessoa avaliada por vínculo ativo ou afastado do público (com o
    /// gestor, a unidade e o cargo do momento), copia a régua do cargo e cria as
    /// avaliações que o tipo pede. Sai `hr.review.cycle.opened`.
    ///
    /// - `id`: Id do ciclo
    ///
    /// Rota: `POST /v1/hr/review-cycles/{id}/open`
    #[inline]
    pub fn open_review_cycle(
        &self,
        id: &str,
        body: &HrReviewCycleOpenInput,
    ) -> Call<HrOpenedReviewCycle> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/review-cycles/{id}/open",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/review-subjects/{id}/proposal`: o gestor propõe a nota final.
    ///
    /// Só com o ciclo em calibração, de 1 a 5, para a conversa de calibração. A
    /// nota final é do RH (`calibration`).
    ///
    /// - `id`: Id da pessoa avaliada
    ///
    /// Rota: `POST /v1/hr/review-subjects/{id}/proposal`
    #[inline]
    pub fn propose_review_rating(
        &self,
        id: &str,
        body: &HrReviewProposalInput,
    ) -> Call<HrReviewSubject> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/review-subjects/{id}/proposal",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `DELETE /v1/hr/review-subjects/{id}/peers/{review_id}`: tira um par.
    ///
    /// Só com o ciclo 360 aberto e só o par que ainda não enviou (412 se já
    /// enviou).
    ///
    /// - `id`: Id da pessoa avaliada
    /// - `review_id`: A avaliação do par
    ///
    /// Rota: `DELETE /v1/hr/review-subjects/{id}/peers/{review_id}`
    #[inline]
    pub fn remove_review_peer(&self, id: &str, review_id: &str) -> Call<HrReviewResult> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/hr/review-subjects/{id}/peers/{review_id}",
            &[&id, &review_id],
        )
    }

    /// `POST /v1/hr/review-cycles/{id}/calibration`: manda para calibração antes
    /// do prazo.
    ///
    /// O que não foi enviado expira. No dia seguinte ao prazo o ciclo vai sozinho.
    ///
    /// - `id`: Id do ciclo
    ///
    /// Rota: `POST /v1/hr/review-cycles/{id}/calibration`
    #[inline]
    pub fn start_review_calibration(
        &self,
        id: &str,
        body: &HrReviewCycleStepInput,
    ) -> Call<HrReviewCycle> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/review-cycles/{id}/calibration",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PATCH /v1/hr/review-cycles/{id}`: edita o rascunho.
    ///
    /// Manda o registro inteiro. Depois de aberto, o ciclo não muda mais.
    ///
    /// - `id`: Id do ciclo
    ///
    /// Rota: `PATCH /v1/hr/review-cycles/{id}`
    #[inline]
    pub fn update_review_cycle(&self, id: &str, body: &HrReviewCycleInput) -> Call<HrReviewCycle> {
        let mut call = Call::json(&self.0, Method::PATCH, "/v1/hr/review-cycles/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `hr.schedules`. Acesso: `fz.hr().schedules()`.
#[derive(Debug, Clone)]
pub struct Schedules(pub(crate) Ferrazio);

impl Schedules {
    /// `PUT /v1/hr/employments/{id}/schedule`: atribui uma escala ao vínculo.
    ///
    /// Vale a partir de `starts_on` e publica `hr.schedule.assigned`. Atribuir de
    /// novo no mesmo dia troca a escala; a jornada contratada não muda.
    ///
    /// - `id`: Id do vínculo
    ///
    /// Rota: `PUT /v1/hr/employments/{id}/schedule`
    #[inline]
    pub fn assign_work_schedule(
        &self,
        id: &str,
        body: &HrScheduleAssignInput,
    ) -> Call<HrScheduleAssignment> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/hr/employments/{id}/schedule",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/work-schedules`: cria uma escala.
    ///
    /// As horas por semana saem do desenho e não passam de 60. Cada turno tem
    /// até 12 horas trabalhadas.
    ///
    /// Rota: `POST /v1/hr/work-schedules`
    #[inline]
    pub fn create_work_schedule(&self, body: &HrWorkScheduleInput) -> Call<HrWorkSchedule> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hr/work-schedules", &[]);
        call.set_json(body);
        call
    }

    /// `DELETE /v1/hr/work-schedules/{id}`: arquiva uma escala.
    ///
    /// Ela some do catálogo e segue valendo para quem já a tem.
    ///
    /// - `id`: Id da escala
    ///
    /// Rota: `DELETE /v1/hr/work-schedules/{id}`
    #[inline]
    pub fn delete_work_schedule(&self, id: &str) -> Call<HrDeleted> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/hr/work-schedules/{id}",
            &[&id],
        )
    }

    /// `GET /v1/hr/employments/{id}/schedule`: a escala do vínculo.
    ///
    /// A atribuição que vale hoje, a próxima e um item por dia do intervalo, com
    /// o turno, os minutos esperados e o feriado. Dia fora do vínculo vem sem
    /// escala.
    ///
    /// - `id`: Id do vínculo
    ///
    /// Rota: `GET /v1/hr/employments/{id}/schedule`
    #[inline]
    pub fn get_employment_schedule(&self, id: &str) -> ops::SchedulesGetEmploymentSchedule {
        ops::SchedulesGetEmploymentSchedule(Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/employments/{id}/schedule",
            &[&id],
        ))
    }

    /// `GET /v1/hr/work-schedule-options`: as escalas que podem ser atribuídas.
    ///
    /// O mesmo catálogo sem as arquivadas, para quem atribui escala a um vínculo
    /// sem ter a configuração do RH.
    ///
    /// Rota: `GET /v1/hr/work-schedule-options`
    #[inline]
    pub fn list_work_schedule_options(&self) -> Call<HrWorkSchedules> {
        Call::json(&self.0, Method::GET, "/v1/hr/work-schedule-options", &[])
    }

    /// `GET /v1/hr/work-schedules`: o catálogo de escalas da organização.
    ///
    /// Por nome, com a contagem de atribuições de cada uma. Com `archived=true`
    /// as arquivadas vêm no fim.
    ///
    /// Rota: `GET /v1/hr/work-schedules`
    #[inline]
    pub fn list_work_schedules(&self) -> ops::SchedulesListWorkSchedules {
        ops::SchedulesListWorkSchedules(Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/work-schedules",
            &[],
        ))
    }

    /// `PUT /v1/hr/work-schedules/{id}`: altera uma escala.
    ///
    /// Depois da primeira atribuição só o nome muda: desenho novo é escala nova.
    ///
    /// - `id`: Id da escala
    ///
    /// Rota: `PUT /v1/hr/work-schedules/{id}`
    #[inline]
    pub fn update_work_schedule(
        &self,
        id: &str,
        body: &HrWorkScheduleInput,
    ) -> Call<HrWorkSchedule> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/hr/work-schedules/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `hr.settings`. Acesso: `fz.hr().settings()`.
#[derive(Debug, Clone)]
pub struct Settings(pub(crate) Ferrazio);

impl Settings {
    /// `POST /v1/hr/absence-types`: cadastra um tipo de ausência.
    ///
    /// O `effect` diz como a ausência pesa no salário e no período de férias.
    ///
    /// Rota: `POST /v1/hr/absence-types`
    #[inline]
    pub fn create_absence_type(&self, body: &HrAbsenceTypeInput) -> Call<HrAbsenceType> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hr/absence-types", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/approval-rules`: cadastra uma regra de aprovação.
    ///
    /// A regra decide quando uma movimentação, férias, ausência ou admissão espera
    /// aprovação, e de quem.
    ///
    /// Rota: `POST /v1/hr/approval-rules`
    #[inline]
    pub fn create_approval_rule(&self, body: &HrApprovalRuleInput) -> Call<HrApprovalRule> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hr/approval-rules", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/document-types`: cadastra um tipo de documento.
    ///
    /// `required_for_kinds` marca o documento como obrigatório na admissão daqueles
    /// tipos de vínculo.
    ///
    /// Rota: `POST /v1/hr/document-types`
    #[inline]
    pub fn create_document_type(&self, body: &HrDocumentTypeInput) -> Call<HrDocumentType> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hr/document-types", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/movement-reasons`: cadastra um motivo de movimentação.
    ///
    /// O motivo fica disponível para o tipo de movimentação informado.
    ///
    /// Rota: `POST /v1/hr/movement-reasons`
    #[inline]
    pub fn create_movement_reason(&self, body: &HrMovementReasonInput) -> Call<HrMovementReason> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hr/movement-reasons", &[]);
        call.set_json(body);
        call
    }

    /// `DELETE /v1/hr/approval-rules/{id}`: remove uma regra de aprovação.
    ///
    /// Aprovações já abertas pela regra seguem o fluxo em que estão.
    ///
    /// - `id`: Id da regra
    ///
    /// Rota: `DELETE /v1/hr/approval-rules/{id}`
    #[inline]
    pub fn delete_approval_rule(&self, id: &str) -> Call<HrDeleted> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/hr/approval-rules/{id}",
            &[&id],
        )
    }

    /// `DELETE /v1/hr/movement-reasons/{id}`: exclui um motivo de movimentação.
    ///
    /// Exclusão lógica: some da lista; a movimentação que já o usa fica como está.
    ///
    /// - `id`: Id do motivo
    ///
    /// Rota: `DELETE /v1/hr/movement-reasons/{id}`
    #[inline]
    pub fn delete_movement_reason(&self, id: &str) -> Call<HrDeleted> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/hr/movement-reasons/{id}",
            &[&id],
        )
    }

    /// `GET /v1/hr/settings`: a configuração do RH.
    ///
    /// Matrícula automática, aviso prévio, uso de posições e os prazos de guarda
    /// do dado sensível por tipo (conta bancária, diversidade, dependentes e CID
    /// de ausência), contados do fim do vínculo.
    ///
    /// Rota: `GET /v1/hr/settings`
    #[inline]
    pub fn get_settings(&self) -> Call<HrSettings> {
        Call::json(&self.0, Method::GET, "/v1/hr/settings", &[])
    }

    /// `GET /v1/hr/absence-types`: os tipos de ausência.
    ///
    /// Inclui os inativos (`active = false`).
    ///
    /// Rota: `GET /v1/hr/absence-types`
    #[inline]
    pub fn list_absence_types(&self) -> Call<HrAbsenceTypes> {
        Call::json(&self.0, Method::GET, "/v1/hr/absence-types", &[])
    }

    /// `GET /v1/hr/approval-rules`: as regras de aprovação.
    ///
    /// Com `target_kind`, só as daquele alvo.
    ///
    /// Rota: `GET /v1/hr/approval-rules`
    #[inline]
    pub fn list_approval_rules(&self) -> ops::SettingsListApprovalRules {
        ops::SettingsListApprovalRules(Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/approval-rules",
            &[],
        ))
    }

    /// `GET /v1/hr/document-types`: os tipos de documento.
    ///
    /// Inclui os inativos (`active = false`).
    ///
    /// Rota: `GET /v1/hr/document-types`
    #[inline]
    pub fn list_document_types(&self) -> Call<HrDocumentTypes> {
        Call::json(&self.0, Method::GET, "/v1/hr/document-types", &[])
    }

    /// `GET /v1/hr/movement-reasons`: os motivos de movimentação.
    ///
    /// Com `kind`, só os daquele tipo de movimentação.
    ///
    /// Rota: `GET /v1/hr/movement-reasons`
    #[inline]
    pub fn list_movement_reasons(&self) -> ops::SettingsListMovementReasons {
        ops::SettingsListMovementReasons(Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/movement-reasons",
            &[],
        ))
    }

    /// `PATCH /v1/hr/absence-types/{id}`: edita um tipo de ausência.
    ///
    /// Manda o registro inteiro; `active = false` desliga o tipo sem apagar.
    ///
    /// - `id`: Id do tipo de ausência
    ///
    /// Rota: `PATCH /v1/hr/absence-types/{id}`
    #[inline]
    pub fn update_absence_type(&self, id: &str, body: &HrAbsenceTypeInput) -> Call<HrAbsenceType> {
        let mut call = Call::json(&self.0, Method::PATCH, "/v1/hr/absence-types/{id}", &[&id]);
        call.set_json(body);
        call
    }

    /// `PATCH /v1/hr/approval-rules/{id}`: edita uma regra de aprovação.
    ///
    /// Manda o registro inteiro.
    ///
    /// - `id`: Id da regra
    ///
    /// Rota: `PATCH /v1/hr/approval-rules/{id}`
    #[inline]
    pub fn update_approval_rule(
        &self,
        id: &str,
        body: &HrApprovalRuleInput,
    ) -> Call<HrApprovalRule> {
        let mut call = Call::json(&self.0, Method::PATCH, "/v1/hr/approval-rules/{id}", &[&id]);
        call.set_json(body);
        call
    }

    /// `PATCH /v1/hr/document-types/{id}`: edita um tipo de documento.
    ///
    /// Manda o registro inteiro; `active = false` desliga o tipo sem apagar.
    ///
    /// - `id`: Id do tipo de documento
    ///
    /// Rota: `PATCH /v1/hr/document-types/{id}`
    #[inline]
    pub fn update_document_type(
        &self,
        id: &str,
        body: &HrDocumentTypeInput,
    ) -> Call<HrDocumentType> {
        let mut call = Call::json(&self.0, Method::PATCH, "/v1/hr/document-types/{id}", &[&id]);
        call.set_json(body);
        call
    }

    /// `PUT /v1/hr/movement-reasons/{id}`: altera nome e código do eSocial.
    ///
    /// O tipo de movimentação do motivo fica como está.
    ///
    /// - `id`: Id do motivo
    ///
    /// Rota: `PUT /v1/hr/movement-reasons/{id}`
    #[inline]
    pub fn update_movement_reason(
        &self,
        id: &str,
        body: &HrMovementReasonUpdate,
    ) -> Call<HrMovementReason> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/hr/movement-reasons/{id}", &[&id]);
        call.set_json(body);
        call
    }

    /// `PUT /v1/hr/settings`: grava a configuração do RH.
    ///
    /// Manda o registro inteiro com a `version` lida; versão velha responde `409`.
    /// Vencido o prazo de guarda de um tipo, o serviço apaga o dado dos vínculos
    /// encerrados na volta seguinte do laço de prazos, e a purga não tem volta.
    ///
    /// Rota: `PUT /v1/hr/settings`
    #[inline]
    pub fn update_settings(&self, body: &HrSettingsInput) -> Call<HrSettings> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/hr/settings", &[]);
        call.set_json(body);
        call
    }
}

/// Rotas de `hr.signatures`. Acesso: `fz.hr().signatures()`.
#[derive(Debug, Clone)]
pub struct Signatures(pub(crate) Ferrazio);

impl Signatures {
    /// `POST /v1/hr/signature-requests/{id}/cancel`: cancela o envelope no
    /// Assinador.
    ///
    /// O motivo vai para quem ainda não assinou e o pedido fica `cancelled`.
    /// Pedido ainda sem envelope ou já fechado responde 412.
    ///
    /// - `id`: Id do pedido
    ///
    /// Rota: `POST /v1/hr/signature-requests/{id}/cancel`
    #[inline]
    pub fn cancel_signature_request(
        &self,
        id: &str,
        body: &HrSignatureCancelInput,
    ) -> Call<HrSignatureRequest> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/signature-requests/{id}/cancel",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/signature-requests`: manda um documento do RH assinar.
    ///
    /// Quem pede é o remetente no Assinador. O colaborador assina primeiro, com o
    /// CPF conferido; os outros seguem na ordem dada.
    ///
    /// Rota: `POST /v1/hr/signature-requests`
    #[inline]
    pub fn create_signature_request(
        &self,
        body: &HrSignatureRequestInput,
    ) -> ops::SignaturesCreateSignatureRequest {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hr/signature-requests", &[]);
        call.set_json(body);
        ops::SignaturesCreateSignatureRequest(call)
    }

    /// `GET /v1/hr/signature-requests/{id}`: um pedido de assinatura.
    ///
    /// Pedido de vínculo fora do alcance de quem pede responde 404, como
    /// inexistente.
    ///
    /// - `id`: Id do pedido
    ///
    /// Rota: `GET /v1/hr/signature-requests/{id}`
    #[inline]
    pub fn get_signature_request(&self, id: &str) -> Call<HrSignatureRequest> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/signature-requests/{id}",
            &[&id],
        )
    }

    /// `GET /v1/hr/signature-fields`: as lacunas que o RH preenche.
    ///
    /// Um modelo do Assinador com lacuna de chave igual a uma destas recebe o
    /// valor do registro; as outras a tela pede a quem envia.
    ///
    /// Rota: `GET /v1/hr/signature-fields`
    #[inline]
    pub fn list_signature_fields(&self) -> Call<HrSignatureFields> {
        Call::json(&self.0, Method::GET, "/v1/hr/signature-fields", &[])
    }

    /// `GET /v1/hr/signature-requests`: os pedidos de assinatura.
    ///
    /// Do mais novo para o mais velho, no alcance de quem pede, filtrados por
    /// vínculo e por situação. Cada pedido traz o estado do envelope no
    /// Assinador e o do arquivamento do PDF assinado.
    ///
    /// Rota: `GET /v1/hr/signature-requests`
    #[inline]
    pub fn list_signature_requests(&self) -> ops::SignaturesListSignatureRequests {
        ops::SignaturesListSignatureRequests(Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/signature-requests",
            &[],
        ))
    }
}

/// Rotas de `hr.sst`. Acesso: `fz.hr().sst()`.
#[derive(Debug, Clone)]
pub struct Sst(pub(crate) Ferrazio);

impl Sst {
    /// `POST /v1/hr/ppe-deliveries/{id}/cancel`: cancela uma entrega lançada
    /// errado.
    ///
    /// O motivo fica no histórico; a entrega cancelada não volta e não gera
    /// aviso de troca. Pede `hr.sst.epi.manage` no alcance.
    ///
    /// - `id`: Id da entrega
    ///
    /// Rota: `POST /v1/hr/ppe-deliveries/{id}/cancel`
    #[inline]
    pub fn cancel_ppe_delivery(&self, id: &str, body: &HrSstCancelInput) -> Call<HrPpeDelivery> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/ppe-deliveries/{id}/cancel",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/work-accidents/{id}/cancel`: cancela um acidente lançado
    /// errado.
    ///
    /// O cancelado sai do aviso de CAT atrasada e não emite evento.
    ///
    /// - `id`: Id do acidente
    ///
    /// Rota: `POST /v1/hr/work-accidents/{id}/cancel`
    #[inline]
    pub fn cancel_work_accident(&self, id: &str, body: &HrSstCancelInput) -> Call<HrWorkAccident> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/work-accidents/{id}/cancel",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/position-risks/{id}/end`: encerra o risco no último dia de
    /// exposição.
    ///
    /// O histórico fica: é ele que diz a que o colaborador esteve exposto em
    /// cada período.
    ///
    /// - `id`: Id do risco
    ///
    /// Rota: `POST /v1/hr/position-risks/{id}/end`
    #[inline]
    pub fn end_position_risk(&self, id: &str, body: &HrPositionRiskEnd) -> Call<HrPositionRisk> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/position-risks/{id}/end",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `GET /v1/hr/work-accidents/{id}/details`: abre o relato, a lesão e o
    /// CID.
    ///
    /// Cada leitura grava `READ_HEALTH` na auditoria. Depois da guarda de
    /// saúde, os campos vêm vazios.
    ///
    /// - `id`: Id do acidente
    ///
    /// Rota: `GET /v1/hr/work-accidents/{id}/details`
    #[inline]
    pub fn get_work_accident_details(&self, id: &str) -> Call<HrWorkAccidentDetails> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/work-accidents/{id}/details",
            &[&id],
        )
    }

    /// `POST /v1/hr/work-accidents/{id}/issue`: guarda o número do recibo da
    /// CAT emitida no INSS.
    ///
    /// Só um acidente registrado recebe o número; o dia da emissão fica entre
    /// o acidente e hoje, e a CAT deixa de contar como atrasada. Pede
    /// `hr.colaboradores.saude.manage` no alcance.
    ///
    /// - `id`: Id do acidente
    ///
    /// Rota: `POST /v1/hr/work-accidents/{id}/issue`
    #[inline]
    pub fn issue_work_accident_cat(
        &self,
        id: &str,
        body: &HrWorkAccidentIssueInput,
    ) -> Call<HrWorkAccident> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/work-accidents/{id}/issue",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `GET /v1/hr/position-risks`: o inventário de riscos (PGR) das posições.
    ///
    /// Só as posições das unidades que o leitor alcança. Sem `ended`, só os
    /// riscos em vigor.
    ///
    /// Rota: `GET /v1/hr/position-risks`
    #[inline]
    pub fn list_position_risks(&self) -> ops::SstListPositionRisks {
        ops::SstListPositionRisks(Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/position-risks",
            &[],
        ))
    }

    /// `GET /v1/hr/ppe-deliveries`: as entregas de EPI do alcance.
    ///
    /// Sem filtro, só as que estão com o colaborador. Com `due_within_days`, as
    /// que trocam até lá, de quem ainda está na casa.
    ///
    /// Rota: `GET /v1/hr/ppe-deliveries`
    #[inline]
    pub fn list_ppe_deliveries(&self) -> ops::SstListPpeDeliveries {
        ops::SstListPpeDeliveries(Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/ppe-deliveries",
            &[],
        ))
    }

    /// `GET /v1/hr/work-accidents`: os acidentes de trabalho do alcance.
    ///
    /// O relato, a lesão e o CID não vêm; só a indicação de que há.
    ///
    /// Rota: `GET /v1/hr/work-accidents`
    #[inline]
    pub fn list_work_accidents(&self) -> ops::SstListWorkAccidents {
        ops::SstListWorkAccidents(Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/work-accidents",
            &[],
        ))
    }

    /// `POST /v1/hr/position-risks`: grava um risco na posição.
    ///
    /// O quantitativo pede a intensidade e o limite; o código da tabela 24 só
    /// vale para físico, químico e biológico (os que vão ao eSocial).
    ///
    /// Rota: `POST /v1/hr/position-risks`
    #[inline]
    pub fn record_position_risk(&self, body: &HrPositionRiskInput) -> Call<HrPositionRisk> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hr/position-risks", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/ppe-deliveries`: registra uma entrega de EPI.
    ///
    /// Emite `hr.ppe.delivered`. Com a troca periódica, o laço de prazos emite
    /// `hr.ppe.replacement_due` 7 dias antes do dia da troca.
    ///
    /// Rota: `POST /v1/hr/ppe-deliveries`
    #[inline]
    pub fn record_ppe_delivery(&self, body: &HrPpeDeliveryInput) -> ops::SstRecordPpeDelivery {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hr/ppe-deliveries", &[]);
        call.set_json(body);
        ops::SstRecordPpeDelivery(call)
    }

    /// `POST /v1/hr/work-accidents`: registra o acidente e calcula o prazo da
    /// CAT.
    ///
    /// Emite `hr.work_accident.recorded` (sem o relato). Se a CAT não for
    /// marcada como emitida até o prazo, o laço emite
    /// `hr.work_accident.cat_overdue` uma vez.
    ///
    /// Rota: `POST /v1/hr/work-accidents`
    #[inline]
    pub fn record_work_accident(&self, body: &HrWorkAccidentInput) -> ops::SstRecordWorkAccident {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hr/work-accidents", &[]);
        call.set_json(body);
        ops::SstRecordWorkAccident(call)
    }

    /// `POST /v1/hr/ppe-deliveries/{id}/return`: marca a devolução do EPI.
    ///
    /// O dia fica entre a entrega e hoje; a entrega sai da lista de trocas e
    /// não gera mais aviso. Pede `hr.sst.epi.manage` no alcance.
    ///
    /// - `id`: Id da entrega
    ///
    /// Rota: `POST /v1/hr/ppe-deliveries/{id}/return`
    #[inline]
    pub fn return_ppe_delivery(&self, id: &str, body: &HrPpeReturnInput) -> Call<HrPpeDelivery> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/ppe-deliveries/{id}/return",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PUT /v1/hr/work-accidents/{id}/esocial`: grava o que o S-2210 pede
    /// além do registro.
    ///
    /// O endereço do local, a situação geradora e o agente causador ficam no
    /// acidente; o atestado (parte do corpo, lesão, atendimento, quem emitiu)
    /// é dado de saúde e vai cifrado no envelope dos detalhes. Nada é
    /// obrigatório aqui: a geração do eSocial (`what: "sst"`) diz o que falta.
    /// Ler o envelope para juntar grava a leitura de saúde na trilha. Pede
    /// `hr.colaboradores.saude.manage` no alcance.
    ///
    /// - `id`: Id do acidente
    ///
    /// Rota: `PUT /v1/hr/work-accidents/{id}/esocial`
    #[inline]
    pub fn set_work_accident_esocial(
        &self,
        id: &str,
        body: &HrWorkAccidentEsocialInput,
    ) -> Call<HrWorkAccident> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/hr/work-accidents/{id}/esocial",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PUT /v1/hr/position-risks/{id}`: corrige o risco em vigor.
    ///
    /// O risco encerrado não muda: a exposição nova é um registro novo.
    ///
    /// - `id`: Id do risco
    ///
    /// Rota: `PUT /v1/hr/position-risks/{id}`
    #[inline]
    pub fn update_position_risk(
        &self,
        id: &str,
        body: &HrPositionRiskUpdate,
    ) -> Call<HrPositionRisk> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/hr/position-risks/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `hr.terminations`. Acesso: `fz.hr().terminations()`.
#[derive(Debug, Clone)]
pub struct Terminations(pub(crate) Ferrazio);

impl Terminations {
    /// `POST /v1/hr/terminations/{id}/cancel`: cancela o desligamento.
    ///
    /// Só rascunho cancela; o vínculo segue como estava.
    ///
    /// - `id`: Id do desligamento
    ///
    /// Rota: `POST /v1/hr/terminations/{id}/cancel`
    #[inline]
    pub fn cancel_termination(&self, id: &str) -> Call<HrTermination> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/terminations/{id}/cancel",
            &[&id],
        )
    }

    /// `POST /v1/hr/terminations/{id}/confirm`: efetiva o desligamento.
    ///
    /// Acesso e posição seguem o que o desligamento pediu.
    ///
    /// - `id`: Id do desligamento
    ///
    /// Rota: `POST /v1/hr/terminations/{id}/confirm`
    #[inline]
    pub fn confirm_termination(&self, id: &str) -> Call<HrTermination> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/terminations/{id}/confirm",
            &[&id],
        )
    }

    /// `POST /v1/hr/terminations`: abre um desligamento (rascunho).
    ///
    /// O vínculo só encerra no `confirm`.
    ///
    /// Rota: `POST /v1/hr/terminations`
    #[inline]
    pub fn create_termination(&self, body: &HrTerminationInput) -> Call<HrTermination> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hr/terminations", &[]);
        call.set_json(body);
        call
    }

    /// `GET /v1/hr/terminations`: os desligamentos.
    ///
    /// Rascunhos, efetivados e cancelados, conforme o filtro.
    ///
    /// Rota: `GET /v1/hr/terminations`
    #[inline]
    pub fn list_terminations(&self) -> ops::TerminationsListTerminations {
        ops::TerminationsListTerminations(Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/terminations",
            &[],
        ))
    }
}

/// Rotas de `hr.time`. Acesso: `fz.hr().time()`.
#[derive(Debug, Clone)]
pub struct Time(pub(crate) Ferrazio);

impl Time {
    /// `POST /v1/hr/employments/{id}/hour-bank/agreements`: registra o acordo.
    ///
    /// Um em vigor de cada vez: o novo começa depois do fim do anterior. Vale
    /// para os meses fechados a partir dele.
    ///
    /// - `id`: Id do vínculo
    ///
    /// Rota: `POST /v1/hr/employments/{id}/hour-bank/agreements`
    #[inline]
    pub fn add_hour_bank_agreement(
        &self,
        id: &str,
        body: &HrHourBankAgreementInput,
    ) -> Call<HrHourBankAgreement> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/employments/{id}/hour-bank/agreements",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/employments/{id}/hour-bank/entries`: lança à mão.
    ///
    /// O crédito ganha o prazo do acordo do dia; a folga e o débito usam
    /// primeiro o crédito que vence antes; o pagamento não passa do saldo.
    ///
    /// - `id`: Id do vínculo
    ///
    /// Rota: `POST /v1/hr/employments/{id}/hour-bank/entries`
    #[inline]
    pub fn add_hour_bank_entry(
        &self,
        id: &str,
        body: &HrHourBankEntryInput,
    ) -> ops::TimeAddHourBankEntry {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/employments/{id}/hour-bank/entries",
            &[&id],
        );
        call.set_json(body);
        ops::TimeAddHourBankEntry(call)
    }

    /// `POST /v1/hr/employments/{id}/punches`: inclui uma marcação à mão.
    ///
    /// Emite `hr.time_punch.adjusted` (`adjustment = included`).
    ///
    /// - `id`: Id do vínculo
    ///
    /// Rota: `POST /v1/hr/employments/{id}/punches`
    #[inline]
    pub fn add_time_punch(&self, id: &str, body: &HrTimePunchInput) -> Call<HrTimePunch> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/employments/{id}/punches",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/time-closings`: fecha o mês do espelho.
    ///
    /// Com acordo em vigor no último dia, a diferença entre extra e atraso vai
    /// para o banco; sem acordo, o extra fica a pagar e o atraso a descontar.
    /// As marcações do mês fechado não aceitam inclusão nem desconsideração.
    /// Emite `hr.time_sheet.closed` por vínculo.
    ///
    /// Rota: `POST /v1/hr/time-closings`
    #[inline]
    pub fn close_time_sheets(&self, body: &HrTimeClosingInput) -> Call<HrTimeClosingOutcome> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hr/time-closings", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/punches/{id}/disregard`: desconsidera uma marcação.
    ///
    /// Ela continua no espelho, riscada, com quem e por quê. Emite
    /// `hr.time_punch.adjusted` (`adjustment = disregarded`).
    ///
    /// - `id`: Id da marcação
    ///
    /// Rota: `POST /v1/hr/punches/{id}/disregard`
    #[inline]
    pub fn disregard_time_punch(
        &self,
        id: &str,
        body: &HrTimePunchDisregardInput,
    ) -> Call<HrTimePunch> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/punches/{id}/disregard",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/hour-bank/agreements/{id}/end`: encerra o acordo.
    ///
    /// Os créditos já lançados seguem com o prazo que tinham.
    ///
    /// - `id`: Id do acordo
    ///
    /// Rota: `POST /v1/hr/hour-bank/agreements/{id}/end`
    #[inline]
    pub fn end_hour_bank_agreement(
        &self,
        id: &str,
        body: &HrHourBankAgreementEndInput,
    ) -> Call<HrHourBankAgreement> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/hour-bank/agreements/{id}/end",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `GET /v1/hr/employments/{id}/hour-bank`: o banco de horas do vínculo.
    ///
    /// O acordo em vigor, o saldo em minutos e os lançamentos com a validade de
    /// cada crédito. O auxiliar só vê o vínculo do próprio time.
    ///
    /// - `id`: Id do vínculo
    ///
    /// Rota: `GET /v1/hr/employments/{id}/hour-bank`
    #[inline]
    pub fn get_hour_bank(&self, id: &str) -> Call<HrHourBank> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/employments/{id}/hour-bank",
            &[&id],
        )
    }

    /// `GET /v1/hr/employments/{id}/time-sheet`: o espelho de ponto.
    ///
    /// Um dia por linha, com o turno previsto, as marcações, o trabalhado, a
    /// hora extra, a falta, o noturno e o descanso entre jornadas.
    ///
    /// - `id`: Id do vínculo
    ///
    /// Rota: `GET /v1/hr/employments/{id}/time-sheet`
    #[inline]
    pub fn get_time_sheet(&self, id: &str) -> ops::TimeGetTimeSheet {
        ops::TimeGetTimeSheet(Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/employments/{id}/time-sheet",
            &[&id],
        ))
    }

    /// `POST /v1/hr/time-imports`: importa o AFD do relógio.
    ///
    /// Cada CPF é procurado uma vez no cadastro e casado com o vínculo em vigor
    /// no dia da marcação. Mandar o mesmo arquivo de novo não duplica: conta
    /// como `duplicate`. Não emite evento (a marcação do relógio é o normal).
    ///
    /// Rota: `POST /v1/hr/time-imports`
    #[inline]
    pub fn import_time_file(&self, body: &HrTimeImportInput) -> Call<HrTimeImport> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hr/time-imports", &[]);
        call.set_json(body);
        call
    }

    /// `GET /v1/hr/time-closings`: o painel de fechamentos do mês.
    ///
    /// Quem já teve o espelho fechado na competência, com o destino de cada
    /// diferença (banco ou folha), e quantos vínculos ainda faltam fechar.
    ///
    /// Rota: `GET /v1/hr/time-closings`
    #[inline]
    pub fn list_time_closings(&self, month: &str) -> Call<HrTimeClosingList> {
        let mut call = Call::json(&self.0, Method::GET, "/v1/hr/time-closings", &[]);
        call.set_query("month", &month);
        call
    }

    /// `GET /v1/hr/time-imports`: as importações, da mais nova para a mais
    /// velha.
    ///
    /// Cada uma traz o que entrou, o que já existia, os CPFs sem vínculo (só os
    /// quatro últimos dígitos) e as linhas que não se leram, para a conferência
    /// do arquivo do relógio.
    ///
    /// Rota: `GET /v1/hr/time-imports`
    #[inline]
    pub fn list_time_imports(&self) -> ops::TimeListTimeImports {
        ops::TimeListTimeImports(Call::json(&self.0, Method::GET, "/v1/hr/time-imports", &[]))
    }

    /// `POST /v1/hr/time-closings/{id}/reopen`: reabre o mês.
    ///
    /// Os lançamentos do mês saem do saldo (ficam no histórico, riscados) e as
    /// marcações voltam a aceitar inclusão e desconsideração. Sem evento: fica a
    /// linha na auditoria.
    ///
    /// - `id`: Id do fechamento
    ///
    /// Rota: `POST /v1/hr/time-closings/{id}/reopen`
    #[inline]
    pub fn reopen_time_closing(
        &self,
        id: &str,
        body: &HrTimeClosingReopenInput,
    ) -> Call<HrTimeClosing> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/time-closings/{id}/reopen",
            &[&id],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `hr.trainings`. Acesso: `fz.hr().trainings()`.
#[derive(Debug, Clone)]
pub struct Trainings(pub(crate) Ferrazio);

impl Trainings {
    /// `POST /v1/hr/training-classes/{id}/cancel`: cancela uma turma agendada.
    ///
    /// As inscrições da turma são canceladas junto. Não tem volta: para refazer,
    /// abra outra turma.
    ///
    /// - `id`: Id da turma
    ///
    /// Rota: `POST /v1/hr/training-classes/{id}/cancel`
    #[inline]
    pub fn cancel_training_class(
        &self,
        id: &str,
        body: &HrTrainingClassVersionInput,
    ) -> Call<HrTrainingClass> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/training-classes/{id}/cancel",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/training-enrollments/{id}/cancel`: cancela uma inscrição.
    ///
    /// Libera a vaga, e a pessoa pode ser inscrita de novo na mesma turma.
    /// Repetir o cancelamento devolve a inscrição como está.
    ///
    /// - `id`: Id da inscrição
    ///
    /// Rota: `POST /v1/hr/training-enrollments/{id}/cancel`
    #[inline]
    pub fn cancel_training_enrollment(&self, id: &str) -> Call<HrTrainingEnrollment> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/training-enrollments/{id}/cancel",
            &[&id],
        )
    }

    /// `POST /v1/hr/training-classes/{id}/complete`: conclui a turma.
    ///
    /// Quem esteve presente ganha a conclusão no último dia da turma e, quando o
    /// treinamento tem validade, o dia do vencimento. Publica um
    /// `hr.training.completed` por pessoa presente.
    ///
    /// - `id`: Id da turma
    ///
    /// Rota: `POST /v1/hr/training-classes/{id}/complete`
    #[inline]
    pub fn complete_training_class(
        &self,
        id: &str,
        body: &HrTrainingClassVersionInput,
    ) -> Call<HrTrainingClass> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/training-classes/{id}/complete",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/trainings`: cria um treinamento no catálogo.
    ///
    /// Nasce ativo. O nome é único na organização, sem diferença de maiúsculas e
    /// contando os arquivados (409 se repetir).
    ///
    /// Rota: `POST /v1/hr/trainings`
    #[inline]
    pub fn create_training(&self, body: &HrTrainingInput) -> Call<HrTraining> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hr/trainings", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/training-classes`: abre uma turma de um treinamento ativo.
    ///
    /// Nasce agendada. O fim não vem antes do início e a turma dura até 366 dias.
    ///
    /// Rota: `POST /v1/hr/training-classes`
    #[inline]
    pub fn create_training_class(&self, body: &HrTrainingClassInput) -> Call<HrTrainingClass> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hr/training-classes", &[]);
        call.set_json(body);
        call
    }

    /// `GET /v1/hr/training-enrollments/{id}/certificate`: baixa o certificado.
    ///
    /// Quem autoriza é o RH: a leitura de treinamento no alcance do vínculo, ou o
    /// portal para a própria inscrição. Os bytes saem em fluxo, pelo mesmo laço
    /// do download do cofre.
    ///
    /// - `id`: Id da inscrição
    ///
    /// Rota: `GET /v1/hr/training-enrollments/{id}/certificate`
    #[inline]
    pub fn download_training_certificate(&self, id: &str) -> Call<RawResponse> {
        Call::raw(
            &self.0,
            Method::GET,
            "/v1/hr/training-enrollments/{id}/certificate",
            &[&id],
        )
    }

    /// `POST /v1/hr/training-classes/{id}/enrollments`: inscreve uma pessoa.
    ///
    /// O vínculo precisa estar ativo ou afastado. O gestor inscreve quem é da
    /// equipe; o RH, qualquer um. Publica `hr.training.enrolled`.
    ///
    /// - `id`: Id da turma
    ///
    /// Rota: `POST /v1/hr/training-classes/{id}/enrollments`
    #[inline]
    pub fn enroll_in_training(
        &self,
        id: &str,
        body: &HrTrainingEnrollInput,
    ) -> Call<HrTrainingEnrollment> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/training-classes/{id}/enrollments",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `GET /v1/hr/employments/{id}/trainings`: os treinamentos de um vínculo.
    ///
    /// Os obrigatórios do cargo atual, cada um com a situação pela conclusão mais
    /// nova (`ok`, `expiring`, `expired` ou `missing`), e as inscrições da pessoa.
    ///
    /// - `id`: Id do vínculo
    ///
    /// Rota: `GET /v1/hr/employments/{id}/trainings`
    #[inline]
    pub fn get_employment_trainings(&self, id: &str) -> Call<HrEmploymentTrainings> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/employments/{id}/trainings",
            &[&id],
        )
    }

    /// `GET /v1/hr/jobs/{id}/trainings`: os treinamentos obrigatórios de um cargo.
    ///
    /// Na ordem gravada. O arquivado que o cargo já exigia aparece com a situação
    /// `archived` e não entra na conta das pendências.
    ///
    /// - `id`: Id do cargo
    ///
    /// Rota: `GET /v1/hr/jobs/{id}/trainings`
    #[inline]
    pub fn get_job_trainings(&self, id: &str) -> Call<HrJobTrainings> {
        Call::json(&self.0, Method::GET, "/v1/hr/jobs/{id}/trainings", &[&id])
    }

    /// `GET /v1/hr/trainings/{id}`: um treinamento.
    ///
    /// Ativo ou arquivado, da organização ativa (404 fora dela).
    ///
    /// - `id`: Id do treinamento
    ///
    /// Rota: `GET /v1/hr/trainings/{id}`
    #[inline]
    pub fn get_training(&self, id: &str) -> Call<HrTraining> {
        Call::json(&self.0, Method::GET, "/v1/hr/trainings/{id}", &[&id])
    }

    /// `GET /v1/hr/training-classes/{id}`: uma turma.
    ///
    /// Com o treinamento e as contagens. As pessoas saem em
    /// `GET /v1/hr/training-classes/{id}/enrollments`.
    ///
    /// - `id`: Id da turma
    ///
    /// Rota: `GET /v1/hr/training-classes/{id}`
    #[inline]
    pub fn get_training_class(&self, id: &str) -> Call<HrTrainingClass> {
        Call::json(&self.0, Method::GET, "/v1/hr/training-classes/{id}", &[&id])
    }

    /// `GET /v1/hr/training-classes`: as turmas da organização.
    ///
    /// Da mais nova para a mais antiga, com as contagens de inscritos, presentes
    /// e de quem ainda está sem presença lançada.
    ///
    /// Rota: `GET /v1/hr/training-classes`
    #[inline]
    pub fn list_training_classes(&self) -> ops::TrainingsListTrainingClasses {
        ops::TrainingsListTrainingClasses(Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/training-classes",
            &[],
        ))
    }

    /// `GET /v1/hr/training-classes/{id}/enrollments`: as pessoas da turma.
    ///
    /// O RH vê todas; o gestor vê as da equipe. As canceladas também saem, com a
    /// situação `cancelled`.
    ///
    /// - `id`: Id da turma
    ///
    /// Rota: `GET /v1/hr/training-classes/{id}/enrollments`
    #[inline]
    pub fn list_training_enrollments(&self, id: &str) -> ops::TrainingsListTrainingEnrollments {
        ops::TrainingsListTrainingEnrollments(Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/training-classes/{id}/enrollments",
            &[&id],
        ))
    }

    /// `GET /v1/hr/training-pending`: os obrigatórios que não estão em dia.
    ///
    /// Uma linha por vínculo ativo e treinamento obrigatório do cargo que nunca
    /// foi concluído, venceu ou vence em até 30 dias, no alcance de quem pede.
    ///
    /// Rota: `GET /v1/hr/training-pending`
    #[inline]
    pub fn list_training_pending(&self) -> ops::TrainingsListTrainingPending {
        ops::TrainingsListTrainingPending(Call::json(
            &self.0,
            Method::GET,
            "/v1/hr/training-pending",
            &[],
        ))
    }

    /// `GET /v1/hr/trainings`: o catálogo de treinamentos da organização.
    ///
    /// Cada item diz quantos cargos o exigem e quantas turmas não canceladas tem.
    ///
    /// Rota: `GET /v1/hr/trainings`
    #[inline]
    pub fn list_trainings(&self) -> ops::TrainingsListTrainings {
        ops::TrainingsListTrainings(Call::json(&self.0, Method::GET, "/v1/hr/trainings", &[]))
    }

    /// `PUT /v1/hr/jobs/{id}/trainings`: troca a lista de obrigatórios do cargo.
    ///
    /// A lista vem inteira, na ordem; vazia tira todos. Só entra treinamento
    /// ativo da organização (o arquivado que o cargo já exigia pode ficar).
    ///
    /// - `id`: Id do cargo
    ///
    /// Rota: `PUT /v1/hr/jobs/{id}/trainings`
    #[inline]
    pub fn set_job_trainings(&self, id: &str, body: &HrJobTrainingsInput) -> Call<HrJobTrainings> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/hr/jobs/{id}/trainings", &[&id]);
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/training-enrollments/{id}/attendance`: lança a presença.
    ///
    /// Presente ou ausente, uma pessoa por vez, e pode ser corrigida enquanto a
    /// turma está agendada. A conclusão só é gravada ao concluir a turma.
    ///
    /// - `id`: Id da inscrição
    ///
    /// Rota: `POST /v1/hr/training-enrollments/{id}/attendance`
    #[inline]
    pub fn set_training_attendance(
        &self,
        id: &str,
        body: &HrTrainingAttendanceInput,
    ) -> Call<HrTrainingEnrollment> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/training-enrollments/{id}/attendance",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PUT /v1/hr/training-enrollments/{id}/certificate`: anexa o certificado.
    ///
    /// O arquivo sobe antes pelo Files (`POST /v1/files`). Aqui o RH o adota: lê
    /// com a sessão de quem anexa e guarda uma cópia que só ele abre, presa ao
    /// vínculo. Anexar de novo troca o certificado.
    ///
    /// - `id`: Id da inscrição
    ///
    /// Rota: `PUT /v1/hr/training-enrollments/{id}/certificate`
    #[inline]
    pub fn set_training_certificate(
        &self,
        id: &str,
        body: &HrTrainingCertificateInput,
    ) -> Call<HrTrainingEnrollment> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/hr/training-enrollments/{id}/certificate",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/hr/trainings/{id}/status`: arquiva ou reativa um treinamento.
    ///
    /// Arquivado some das escolhas, não abre turma nova e sai da conta dos
    /// obrigatórios; as turmas e as conclusões que já existem continuam.
    ///
    /// - `id`: Id do treinamento
    ///
    /// Rota: `POST /v1/hr/trainings/{id}/status`
    #[inline]
    pub fn set_training_status(&self, id: &str, body: &HrTrainingStatusInput) -> Call<HrTraining> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hr/trainings/{id}/status",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PATCH /v1/hr/trainings/{id}`: altera o treinamento.
    ///
    /// Manda o registro inteiro: campo ausente é gravado vazio. Mudar a validade
    /// só vale para as turmas concluídas depois: o que já foi concluído mantém o
    /// vencimento que ganhou.
    ///
    /// - `id`: Id do treinamento
    ///
    /// Rota: `PATCH /v1/hr/trainings/{id}`
    #[inline]
    pub fn update_training(&self, id: &str, body: &HrTrainingInput) -> Call<HrTraining> {
        let mut call = Call::json(&self.0, Method::PATCH, "/v1/hr/trainings/{id}", &[&id]);
        call.set_json(body);
        call
    }

    /// `PATCH /v1/hr/training-classes/{id}`: altera uma turma agendada.
    ///
    /// Instrutor, local, datas e vagas. Manda o registro inteiro: campo ausente é
    /// gravado vazio. O treinamento da turma não muda.
    ///
    /// - `id`: Id da turma
    ///
    /// Rota: `PATCH /v1/hr/training-classes/{id}`
    #[inline]
    pub fn update_training_class(
        &self,
        id: &str,
        body: &HrTrainingClassInput,
    ) -> Call<HrTrainingClass> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/hr/training-classes/{id}",
            &[&id],
        );
        call.set_json(body);
        call
    }
}
