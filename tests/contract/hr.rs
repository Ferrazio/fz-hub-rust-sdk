// Gerado por scripts/generate.ts. Não edite.

use crate::harness::{self, Contract};

#[test]
fn types() {
    let mut t = Contract::shapes();
    t.shape::<ferrazio::hr::HrAbsence>("HrAbsence");
    t.shape::<ferrazio::hr::HrAbsenceEffect>("HrAbsenceEffect");
    t.shape::<ferrazio::hr::HrAbsenceHealth>("HrAbsenceHealth");
    t.shape::<ferrazio::hr::HrAbsenceInput>("HrAbsenceInput");
    t.shape::<ferrazio::hr::HrAbsenceLine>("HrAbsenceLine");
    t.shape::<ferrazio::hr::HrAbsenceStatus>("HrAbsenceStatus");
    t.shape::<ferrazio::hr::HrAbsenceType>("HrAbsenceType");
    t.shape::<ferrazio::hr::HrAbsenceTypeInput>("HrAbsenceTypeInput");
    t.shape::<ferrazio::hr::HrAbsenceTypes>("HrAbsenceTypes");
    t.shape::<ferrazio::hr::HrAbsencesPage>("HrAbsencesPage");
    t.shape::<ferrazio::hr::HrAbsenteeism>("HrAbsenteeism");
    t.shape::<ferrazio::hr::HrAccessGranted>("HrAccessGranted");
    t.shape::<ferrazio::hr::HrAccidentCatType>("HrAccidentCatType");
    t.shape::<ferrazio::hr::HrAccidentKind>("HrAccidentKind");
    t.shape::<ferrazio::hr::HrAccidentLocationKind>("HrAccidentLocationKind");
    t.shape::<ferrazio::hr::HrAccidentStatus>("HrAccidentStatus");
    t.shape::<ferrazio::hr::HrAdmissionInput>("HrAdmissionInput");
    t.shape::<ferrazio::hr::HrApplication>("HrApplication");
    t.shape::<ferrazio::hr::HrApplicationHireInput>("HrApplicationHireInput");
    t.shape::<ferrazio::hr::HrApplicationInput>("HrApplicationInput");
    t.shape::<ferrazio::hr::HrApplicationMove>("HrApplicationMove");
    t.shape::<ferrazio::hr::HrApplicationMoveInput>("HrApplicationMoveInput");
    t.shape::<ferrazio::hr::HrApplicationMoveStatus>("HrApplicationMoveStatus");
    t.shape::<ferrazio::hr::HrApplicationMoves>("HrApplicationMoves");
    t.shape::<ferrazio::hr::HrApplicationSource>("HrApplicationSource");
    t.shape::<ferrazio::hr::HrApplicationStatus>("HrApplicationStatus");
    t.shape::<ferrazio::hr::HrApplicationsPage>("HrApplicationsPage");
    t.shape::<ferrazio::hr::HrApprovalRule>("HrApprovalRule");
    t.shape::<ferrazio::hr::HrApprovalRuleInput>("HrApprovalRuleInput");
    t.shape::<ferrazio::hr::HrApprovalRules>("HrApprovalRules");
    t.shape::<ferrazio::hr::HrApprovalTarget>("HrApprovalTarget");
    t.shape::<ferrazio::hr::HrApprover>("HrApprover");
    t.shape::<ferrazio::hr::HrBankAccount>("HrBankAccount");
    t.shape::<ferrazio::hr::HrBankAccountInput>("HrBankAccountInput");
    t.shape::<ferrazio::hr::HrBankAccountType>("HrBankAccountType");
    t.shape::<ferrazio::hr::HrBatchRule>("HrBatchRule");
    t.shape::<ferrazio::hr::HrBatchSkipReason>("HrBatchSkipReason");
    t.shape::<ferrazio::hr::HrBatchStatus>("HrBatchStatus");
    t.shape::<ferrazio::hr::HrBenefitCancelInput>("HrBenefitCancelInput");
    t.shape::<ferrazio::hr::HrBenefitDiscountRule>("HrBenefitDiscountRule");
    t.shape::<ferrazio::hr::HrBenefitEndInput>("HrBenefitEndInput");
    t.shape::<ferrazio::hr::HrBenefitEnrollment>("HrBenefitEnrollment");
    t.shape::<ferrazio::hr::HrBenefitEnrollmentInput>("HrBenefitEnrollmentInput");
    t.shape::<ferrazio::hr::HrBenefitEnrollmentStatus>("HrBenefitEnrollmentStatus");
    t.shape::<ferrazio::hr::HrBenefitEnrollmentsPage>("HrBenefitEnrollmentsPage");
    t.shape::<ferrazio::hr::HrBenefitKind>("HrBenefitKind");
    t.shape::<ferrazio::hr::HrBenefitMonth>("HrBenefitMonth");
    t.shape::<ferrazio::hr::HrBenefitMonthLine>("HrBenefitMonthLine");
    t.shape::<ferrazio::hr::HrBenefitMonthTotal>("HrBenefitMonthTotal");
    t.shape::<ferrazio::hr::HrBenefitPlan>("HrBenefitPlan");
    t.shape::<ferrazio::hr::HrBenefitPlanInput>("HrBenefitPlanInput");
    t.shape::<ferrazio::hr::HrBenefitPlans>("HrBenefitPlans");
    t.shape::<ferrazio::hr::HrCareerMatrix>("HrCareerMatrix");
    t.shape::<ferrazio::hr::HrChecklist>("HrChecklist");
    t.shape::<ferrazio::hr::HrChecklistPurpose>("HrChecklistPurpose");
    t.shape::<ferrazio::hr::HrChecklistResponsible>("HrChecklistResponsible");
    t.shape::<ferrazio::hr::HrChecklistStep>("HrChecklistStep");
    t.shape::<ferrazio::hr::HrColleaguesPage>("HrColleaguesPage");
    t.shape::<ferrazio::hr::HrCompaGroup>("HrCompaGroup");
    t.shape::<ferrazio::hr::HrCompensation>("HrCompensation");
    t.shape::<ferrazio::hr::HrCompetenciesPage>("HrCompetenciesPage");
    t.shape::<ferrazio::hr::HrCompetency>("HrCompetency");
    t.shape::<ferrazio::hr::HrCompetencyInput>("HrCompetencyInput");
    t.shape::<ferrazio::hr::HrCompetencyKind>("HrCompetencyKind");
    t.shape::<ferrazio::hr::HrCompetencyStatus>("HrCompetencyStatus");
    t.shape::<ferrazio::hr::HrCompetencyStatusInput>("HrCompetencyStatusInput");
    t.shape::<ferrazio::hr::HrCostGroup>("HrCostGroup");
    t.shape::<ferrazio::hr::HrCostGroups>("HrCostGroups");
    t.shape::<ferrazio::hr::HrDashboard>("HrDashboard");
    t.shape::<ferrazio::hr::HrDashboardDocuments>("HrDashboardDocuments");
    t.shape::<ferrazio::hr::HrDashboardMovements>("HrDashboardMovements");
    t.shape::<ferrazio::hr::HrDashboardPeople>("HrDashboardPeople");
    t.shape::<ferrazio::hr::HrDashboardTerminations>("HrDashboardTerminations");
    t.shape::<ferrazio::hr::HrDashboardVacations>("HrDashboardVacations");
    t.shape::<ferrazio::hr::HrDecision>("HrDecision");
    t.shape::<ferrazio::hr::HrDecisionChoice>("HrDecisionChoice");
    t.shape::<ferrazio::hr::HrDeleted>("HrDeleted");
    t.shape::<ferrazio::hr::HrDependent>("HrDependent");
    t.shape::<ferrazio::hr::HrDependentInput>("HrDependentInput");
    t.shape::<ferrazio::hr::HrDependentRelationship>("HrDependentRelationship");
    t.shape::<ferrazio::hr::HrDependents>("HrDependents");
    t.shape::<ferrazio::hr::HrDevelopmentAction>("HrDevelopmentAction");
    t.shape::<ferrazio::hr::HrDevelopmentActionInput>("HrDevelopmentActionInput");
    t.shape::<ferrazio::hr::HrDevelopmentActionKind>("HrDevelopmentActionKind");
    t.shape::<ferrazio::hr::HrDevelopmentActionStatus>("HrDevelopmentActionStatus");
    t.shape::<ferrazio::hr::HrDevelopmentActionStatusInput>("HrDevelopmentActionStatusInput");
    t.shape::<ferrazio::hr::HrDevelopmentPlan>("HrDevelopmentPlan");
    t.shape::<ferrazio::hr::HrDevelopmentPlanCloseInput>("HrDevelopmentPlanCloseInput");
    t.shape::<ferrazio::hr::HrDevelopmentPlanInput>("HrDevelopmentPlanInput");
    t.shape::<ferrazio::hr::HrDevelopmentPlanOutcome>("HrDevelopmentPlanOutcome");
    t.shape::<ferrazio::hr::HrDevelopmentPlanStatus>("HrDevelopmentPlanStatus");
    t.shape::<ferrazio::hr::HrDevelopmentPlansPage>("HrDevelopmentPlansPage");
    t.shape::<ferrazio::hr::HrDiversity>("HrDiversity");
    t.shape::<ferrazio::hr::HrDiversityInput>("HrDiversityInput");
    t.shape::<ferrazio::hr::HrDocumentStatus>("HrDocumentStatus");
    t.shape::<ferrazio::hr::HrDocumentType>("HrDocumentType");
    t.shape::<ferrazio::hr::HrDocumentTypeInput>("HrDocumentTypeInput");
    t.shape::<ferrazio::hr::HrDocumentTypes>("HrDocumentTypes");
    t.shape::<ferrazio::hr::HrEmployeeDocument>("HrEmployeeDocument");
    t.shape::<ferrazio::hr::HrEmployeeDocumentInput>("HrEmployeeDocumentInput");
    t.shape::<ferrazio::hr::HrEmployeeDocumentsPage>("HrEmployeeDocumentsPage");
    t.shape::<ferrazio::hr::HrEmployment>("HrEmployment");
    t.shape::<ferrazio::hr::HrEmploymentKind>("HrEmploymentKind");
    t.shape::<ferrazio::hr::HrEmploymentSchedule>("HrEmploymentSchedule");
    t.shape::<ferrazio::hr::HrEmploymentStatus>("HrEmploymentStatus");
    t.shape::<ferrazio::hr::HrEmploymentTrainings>("HrEmploymentTrainings");
    t.shape::<ferrazio::hr::HrEmploymentsPage>("HrEmploymentsPage");
    t.shape::<ferrazio::hr::HrEsocialBatch>("HrEsocialBatch");
    t.shape::<ferrazio::hr::HrEsocialBatchStatus>("HrEsocialBatchStatus");
    t.shape::<ferrazio::hr::HrEsocialBatchesPage>("HrEsocialBatchesPage");
    t.shape::<ferrazio::hr::HrEsocialEnvironment>("HrEsocialEnvironment");
    t.shape::<ferrazio::hr::HrEsocialEvent>("HrEsocialEvent");
    t.shape::<ferrazio::hr::HrEsocialEventDetail>("HrEsocialEventDetail");
    t.shape::<ferrazio::hr::HrEsocialEventStatus>("HrEsocialEventStatus");
    t.shape::<ferrazio::hr::HrEsocialEventType>("HrEsocialEventType");
    t.shape::<ferrazio::hr::HrEsocialEventsPage>("HrEsocialEventsPage");
    t.shape::<ferrazio::hr::HrEsocialGenerateInput>("HrEsocialGenerateInput");
    t.shape::<ferrazio::hr::HrEsocialGenerated>("HrEsocialGenerated");
    t.shape::<ferrazio::hr::HrEsocialMessage>("HrEsocialMessage");
    t.shape::<ferrazio::hr::HrEsocialMessageSeverity>("HrEsocialMessageSeverity");
    t.shape::<ferrazio::hr::HrEsocialOverview>("HrEsocialOverview");
    t.shape::<ferrazio::hr::HrEsocialSettings>("HrEsocialSettings");
    t.shape::<ferrazio::hr::HrEsocialSettlement>("HrEsocialSettlement");
    t.shape::<ferrazio::hr::HrEsocialSettlementDispatch>("HrEsocialSettlementDispatch");
    t.shape::<ferrazio::hr::HrEsocialSettlementItem>("HrEsocialSettlementItem");
    t.shape::<ferrazio::hr::HrEsocialSettlementKind>("HrEsocialSettlementKind");
    t.shape::<ferrazio::hr::HrEsocialSettlementLine>("HrEsocialSettlementLine");
    t.shape::<ferrazio::hr::HrEsocialSettlementPosting>("HrEsocialSettlementPosting");
    t.shape::<ferrazio::hr::HrEsocialSettlementPostingStatus>("HrEsocialSettlementPostingStatus");
    t.shape::<ferrazio::hr::HrEsocialStatusCount>("HrEsocialStatusCount");
    t.shape::<ferrazio::hr::HrExamDueState>("HrExamDueState");
    t.shape::<ferrazio::hr::HrExamKind>("HrExamKind");
    t.shape::<ferrazio::hr::HrExamResult>("HrExamResult");
    t.shape::<ferrazio::hr::HrExamStatus>("HrExamStatus");
    t.shape::<ferrazio::hr::HrFeedback>("HrFeedback");
    t.shape::<ferrazio::hr::HrFeedbackInput>("HrFeedbackInput");
    t.shape::<ferrazio::hr::HrFeedbackKind>("HrFeedbackKind");
    t.shape::<ferrazio::hr::HrFeedbackVisibility>("HrFeedbackVisibility");
    t.shape::<ferrazio::hr::HrFeedbacksPage>("HrFeedbacksPage");
    t.shape::<ferrazio::hr::HrGoal>("HrGoal");
    t.shape::<ferrazio::hr::HrGoalCheckIn>("HrGoalCheckIn");
    t.shape::<ferrazio::hr::HrGoalCheckInInput>("HrGoalCheckInInput");
    t.shape::<ferrazio::hr::HrGoalCheckInsPage>("HrGoalCheckInsPage");
    t.shape::<ferrazio::hr::HrGoalCloseInput>("HrGoalCloseInput");
    t.shape::<ferrazio::hr::HrGoalConfidence>("HrGoalConfidence");
    t.shape::<ferrazio::hr::HrGoalInput>("HrGoalInput");
    t.shape::<ferrazio::hr::HrGoalMetric>("HrGoalMetric");
    t.shape::<ferrazio::hr::HrGoalOutcome>("HrGoalOutcome");
    t.shape::<ferrazio::hr::HrGoalStatus>("HrGoalStatus");
    t.shape::<ferrazio::hr::HrGoalsPage>("HrGoalsPage");
    t.shape::<ferrazio::hr::HrGrantAccessInput>("HrGrantAccessInput");
    t.shape::<ferrazio::hr::HrHiredApplication>("HrHiredApplication");
    t.shape::<ferrazio::hr::HrHoliday>("HrHoliday");
    t.shape::<ferrazio::hr::HrHolidayInput>("HrHolidayInput");
    t.shape::<ferrazio::hr::HrHolidays>("HrHolidays");
    t.shape::<ferrazio::hr::HrHourBank>("HrHourBank");
    t.shape::<ferrazio::hr::HrHourBankAgreement>("HrHourBankAgreement");
    t.shape::<ferrazio::hr::HrHourBankAgreementEndInput>("HrHourBankAgreementEndInput");
    t.shape::<ferrazio::hr::HrHourBankAgreementInput>("HrHourBankAgreementInput");
    t.shape::<ferrazio::hr::HrHourBankBalance>("HrHourBankBalance");
    t.shape::<ferrazio::hr::HrHourBankCredit>("HrHourBankCredit");
    t.shape::<ferrazio::hr::HrHourBankCreditState>("HrHourBankCreditState");
    t.shape::<ferrazio::hr::HrHourBankEntry>("HrHourBankEntry");
    t.shape::<ferrazio::hr::HrHourBankEntryInput>("HrHourBankEntryInput");
    t.shape::<ferrazio::hr::HrHourBankEntryKind>("HrHourBankEntryKind");
    t.shape::<ferrazio::hr::HrHourBankEntryOrigin>("HrHourBankEntryOrigin");
    t.shape::<ferrazio::hr::HrHourBankManualEntryKind>("HrHourBankManualEntryKind");
    t.shape::<ferrazio::hr::HrHourBankRegime>("HrHourBankRegime");
    t.shape::<ferrazio::hr::HrIndicatorCompa>("HrIndicatorCompa");
    t.shape::<ferrazio::hr::HrIndicatorCost>("HrIndicatorCost");
    t.shape::<ferrazio::hr::HrIndicators>("HrIndicators");
    t.shape::<ferrazio::hr::HrInssBracket>("HrInssBracket");
    t.shape::<ferrazio::hr::HrIrrfBracket>("HrIrrfBracket");
    t.shape::<ferrazio::hr::HrIrrfReduction>("HrIrrfReduction");
    t.shape::<ferrazio::hr::HrJob>("HrJob");
    t.shape::<ferrazio::hr::HrJobCompetencies>("HrJobCompetencies");
    t.shape::<ferrazio::hr::HrJobCompetenciesInput>("HrJobCompetenciesInput");
    t.shape::<ferrazio::hr::HrJobCompetency>("HrJobCompetency");
    t.shape::<ferrazio::hr::HrJobCompetencyInput>("HrJobCompetencyInput");
    t.shape::<ferrazio::hr::HrJobFamiliesPage>("HrJobFamiliesPage");
    t.shape::<ferrazio::hr::HrJobFamily>("HrJobFamily");
    t.shape::<ferrazio::hr::HrJobFamilyInput>("HrJobFamilyInput");
    t.shape::<ferrazio::hr::HrJobInput>("HrJobInput");
    t.shape::<ferrazio::hr::HrJobLevel>("HrJobLevel");
    t.shape::<ferrazio::hr::HrJobOpening>("HrJobOpening");
    t.shape::<ferrazio::hr::HrJobOpeningInput>("HrJobOpeningInput");
    t.shape::<ferrazio::hr::HrJobOpeningStatus>("HrJobOpeningStatus");
    t.shape::<ferrazio::hr::HrJobOpeningStatusChange>("HrJobOpeningStatusChange");
    t.shape::<ferrazio::hr::HrJobOpeningStatusInput>("HrJobOpeningStatusInput");
    t.shape::<ferrazio::hr::HrJobOpeningsPage>("HrJobOpeningsPage");
    t.shape::<ferrazio::hr::HrJobStatus>("HrJobStatus");
    t.shape::<ferrazio::hr::HrJobTraining>("HrJobTraining");
    t.shape::<ferrazio::hr::HrJobTrainings>("HrJobTrainings");
    t.shape::<ferrazio::hr::HrJobTrainingsInput>("HrJobTrainingsInput");
    t.shape::<ferrazio::hr::HrJobsPage>("HrJobsPage");
    t.shape::<ferrazio::hr::HrLaborData>("HrLaborData");
    t.shape::<ferrazio::hr::HrLaborDataInput>("HrLaborDataInput");
    t.shape::<ferrazio::hr::HrMatrixJob>("HrMatrixJob");
    t.shape::<ferrazio::hr::HrMatrixLevel>("HrMatrixLevel");
    t.shape::<ferrazio::hr::HrMovement>("HrMovement");
    t.shape::<ferrazio::hr::HrMovementBatch>("HrMovementBatch");
    t.shape::<ferrazio::hr::HrMovementBatchCriteria>("HrMovementBatchCriteria");
    t.shape::<ferrazio::hr::HrMovementBatchCriteriaInput>("HrMovementBatchCriteriaInput");
    t.shape::<ferrazio::hr::HrMovementBatchInput>("HrMovementBatchInput");
    t.shape::<ferrazio::hr::HrMovementBatchItem>("HrMovementBatchItem");
    t.shape::<ferrazio::hr::HrMovementBatchItemsPage>("HrMovementBatchItemsPage");
    t.shape::<ferrazio::hr::HrMovementBatchPayroll>("HrMovementBatchPayroll");
    t.shape::<ferrazio::hr::HrMovementBatchSubmitInput>("HrMovementBatchSubmitInput");
    t.shape::<ferrazio::hr::HrMovementBatchView>("HrMovementBatchView");
    t.shape::<ferrazio::hr::HrMovementBatchesPage>("HrMovementBatchesPage");
    t.shape::<ferrazio::hr::HrMovementInput>("HrMovementInput");
    t.shape::<ferrazio::hr::HrMovementKind>("HrMovementKind");
    t.shape::<ferrazio::hr::HrMovementReason>("HrMovementReason");
    t.shape::<ferrazio::hr::HrMovementReasonInput>("HrMovementReasonInput");
    t.shape::<ferrazio::hr::HrMovementReasonUpdate>("HrMovementReasonUpdate");
    t.shape::<ferrazio::hr::HrMovementReasons>("HrMovementReasons");
    t.shape::<ferrazio::hr::HrMovementStatus>("HrMovementStatus");
    t.shape::<ferrazio::hr::HrMovementsPage>("HrMovementsPage");
    t.shape::<ferrazio::hr::HrMyBenefit>("HrMyBenefit");
    t.shape::<ferrazio::hr::HrMyBenefits>("HrMyBenefits");
    t.shape::<ferrazio::hr::HrMyCompetencies>("HrMyCompetencies");
    t.shape::<ferrazio::hr::HrMyHourBank>("HrMyHourBank");
    t.shape::<ferrazio::hr::HrMyPayslips>("HrMyPayslips");
    t.shape::<ferrazio::hr::HrMySchedule>("HrMySchedule");
    t.shape::<ferrazio::hr::HrMySurvey>("HrMySurvey");
    t.shape::<ferrazio::hr::HrMySurveysPage>("HrMySurveysPage");
    t.shape::<ferrazio::hr::HrMyTimeSheet>("HrMyTimeSheet");
    t.shape::<ferrazio::hr::HrMyTrainings>("HrMyTrainings");
    t.shape::<ferrazio::hr::HrOccupationalExam>("HrOccupationalExam");
    t.shape::<ferrazio::hr::HrOccupationalExamCancelInput>("HrOccupationalExamCancelInput");
    t.shape::<ferrazio::hr::HrOccupationalExamDue>("HrOccupationalExamDue");
    t.shape::<ferrazio::hr::HrOccupationalExamInput>("HrOccupationalExamInput");
    t.shape::<ferrazio::hr::HrOccupationalExamRestrictions>("HrOccupationalExamRestrictions");
    t.shape::<ferrazio::hr::HrOccupationalExams>("HrOccupationalExams");
    t.shape::<ferrazio::hr::HrOccupationalExamsDue>("HrOccupationalExamsDue");
    t.shape::<ferrazio::hr::HrOpenedReviewCycle>("HrOpenedReviewCycle");
    t.shape::<ferrazio::hr::HrOrgChart>("HrOrgChart");
    t.shape::<ferrazio::hr::HrOrgChartNode>("HrOrgChartNode");
    t.shape::<ferrazio::hr::HrOrgChartOccupant>("HrOrgChartOccupant");
    t.shape::<ferrazio::hr::HrOrgPerson>("HrOrgPerson");
    t.shape::<ferrazio::hr::HrPayrollAllocation>("HrPayrollAllocation");
    t.shape::<ferrazio::hr::HrPayrollCalculated>("HrPayrollCalculated");
    t.shape::<ferrazio::hr::HrPayrollCalculationInput>("HrPayrollCalculationInput");
    t.shape::<ferrazio::hr::HrPayrollDispatch>("HrPayrollDispatch");
    t.shape::<ferrazio::hr::HrPayrollEmployee>("HrPayrollEmployee");
    t.shape::<ferrazio::hr::HrPayrollEntries>("HrPayrollEntries");
    t.shape::<ferrazio::hr::HrPayrollEntry>("HrPayrollEntry");
    t.shape::<ferrazio::hr::HrPayrollEntryInput>("HrPayrollEntryInput");
    t.shape::<ferrazio::hr::HrPayrollError>("HrPayrollError");
    t.shape::<ferrazio::hr::HrPayrollErrorCode>("HrPayrollErrorCode");
    t.shape::<ferrazio::hr::HrPayrollImportInput>("HrPayrollImportInput");
    t.shape::<ferrazio::hr::HrPayrollItem>("HrPayrollItem");
    t.shape::<ferrazio::hr::HrPayrollItemInput>("HrPayrollItemInput");
    t.shape::<ferrazio::hr::HrPayrollItemKind>("HrPayrollItemKind");
    t.shape::<ferrazio::hr::HrPayrollItemVersionInput>("HrPayrollItemVersionInput");
    t.shape::<ferrazio::hr::HrPayrollItems>("HrPayrollItems");
    t.shape::<ferrazio::hr::HrPayrollLine>("HrPayrollLine");
    t.shape::<ferrazio::hr::HrPayrollLineKind>("HrPayrollLineKind");
    t.shape::<ferrazio::hr::HrPayrollLines>("HrPayrollLines");
    t.shape::<ferrazio::hr::HrPayrollPosting>("HrPayrollPosting");
    t.shape::<ferrazio::hr::HrPayrollPostingKind>("HrPayrollPostingKind");
    t.shape::<ferrazio::hr::HrPayrollPostingStatus>("HrPayrollPostingStatus");
    t.shape::<ferrazio::hr::HrPayrollRemittance>("HrPayrollRemittance");
    t.shape::<ferrazio::hr::HrPayrollRun>("HrPayrollRun");
    t.shape::<ferrazio::hr::HrPayrollRunDetail>("HrPayrollRunDetail");
    t.shape::<ferrazio::hr::HrPayrollRunKind>("HrPayrollRunKind");
    t.shape::<ferrazio::hr::HrPayrollRunStatus>("HrPayrollRunStatus");
    t.shape::<ferrazio::hr::HrPayrollRunsPage>("HrPayrollRunsPage");
    t.shape::<ferrazio::hr::HrPayrollSettings>("HrPayrollSettings");
    t.shape::<ferrazio::hr::HrPayrollSkipReason>("HrPayrollSkipReason");
    t.shape::<ferrazio::hr::HrPayrollSkipped>("HrPayrollSkipped");
    t.shape::<ferrazio::hr::HrPayrollTable>("HrPayrollTable");
    t.shape::<ferrazio::hr::HrPayrollTables>("HrPayrollTables");
    t.shape::<ferrazio::hr::HrPayrollTotals>("HrPayrollTotals");
    t.shape::<ferrazio::hr::HrPayrollVersionInput>("HrPayrollVersionInput");
    t.shape::<ferrazio::hr::HrPayrollWarning>("HrPayrollWarning");
    t.shape::<ferrazio::hr::HrPayrollWarningCode>("HrPayrollWarningCode");
    t.shape::<ferrazio::hr::HrPayslip>("HrPayslip");
    t.shape::<ferrazio::hr::HrPayslipStatus>("HrPayslipStatus");
    t.shape::<ferrazio::hr::HrPendingTraining>("HrPendingTraining");
    t.shape::<ferrazio::hr::HrPendingTrainingsPage>("HrPendingTrainingsPage");
    t.shape::<ferrazio::hr::HrPlannedDay>("HrPlannedDay");
    t.shape::<ferrazio::hr::HrPosition>("HrPosition");
    t.shape::<ferrazio::hr::HrPositionInput>("HrPositionInput");
    t.shape::<ferrazio::hr::HrPositionRisk>("HrPositionRisk");
    t.shape::<ferrazio::hr::HrPositionRiskEnd>("HrPositionRiskEnd");
    t.shape::<ferrazio::hr::HrPositionRiskFields>("HrPositionRiskFields");
    t.shape::<ferrazio::hr::HrPositionRiskInput>("HrPositionRiskInput");
    t.shape::<ferrazio::hr::HrPositionRiskUpdate>("HrPositionRiskUpdate");
    t.shape::<ferrazio::hr::HrPositionRisks>("HrPositionRisks");
    t.shape::<ferrazio::hr::HrPositionStatus>("HrPositionStatus");
    t.shape::<ferrazio::hr::HrPositionStatusInput>("HrPositionStatusInput");
    t.shape::<ferrazio::hr::HrPositionsPage>("HrPositionsPage");
    t.shape::<ferrazio::hr::HrPpeDeliveries>("HrPpeDeliveries");
    t.shape::<ferrazio::hr::HrPpeDelivery>("HrPpeDelivery");
    t.shape::<ferrazio::hr::HrPpeDeliveryInput>("HrPpeDeliveryInput");
    t.shape::<ferrazio::hr::HrPpeReturnInput>("HrPpeReturnInput");
    t.shape::<ferrazio::hr::HrPpeStatus>("HrPpeStatus");
    t.shape::<ferrazio::hr::HrRecruitmentFunnel>("HrRecruitmentFunnel");
    t.shape::<ferrazio::hr::HrRecruitmentFunnelInput>("HrRecruitmentFunnelInput");
    t.shape::<ferrazio::hr::HrRecruitmentReason>("HrRecruitmentReason");
    t.shape::<ferrazio::hr::HrRecruitmentReasonInput>("HrRecruitmentReasonInput");
    t.shape::<ferrazio::hr::HrRecruitmentStage>("HrRecruitmentStage");
    t.shape::<ferrazio::hr::HrRecruitmentStageColor>("HrRecruitmentStageColor");
    t.shape::<ferrazio::hr::HrRecruitmentStageInput>("HrRecruitmentStageInput");
    t.shape::<ferrazio::hr::HrRecruitmentStageKind>("HrRecruitmentStageKind");
    t.shape::<ferrazio::hr::HrReportingLine>("HrReportingLine");
    t.shape::<ferrazio::hr::HrRequiredTraining>("HrRequiredTraining");
    t.shape::<ferrazio::hr::HrRequiredTrainingStatus>("HrRequiredTrainingStatus");
    t.shape::<ferrazio::hr::HrReview>("HrReview");
    t.shape::<ferrazio::hr::HrReviewAggregate>("HrReviewAggregate");
    t.shape::<ferrazio::hr::HrReviewAggregateLevel>("HrReviewAggregateLevel");
    t.shape::<ferrazio::hr::HrReviewAggregateRelation>("HrReviewAggregateRelation");
    t.shape::<ferrazio::hr::HrReviewAnswerInput>("HrReviewAnswerInput");
    t.shape::<ferrazio::hr::HrReviewCalibrationInput>("HrReviewCalibrationInput");
    t.shape::<ferrazio::hr::HrReviewCycle>("HrReviewCycle");
    t.shape::<ferrazio::hr::HrReviewCycleInput>("HrReviewCycleInput");
    t.shape::<ferrazio::hr::HrReviewCycleKind>("HrReviewCycleKind");
    t.shape::<ferrazio::hr::HrReviewCycleOpenInput>("HrReviewCycleOpenInput");
    t.shape::<ferrazio::hr::HrReviewCycleStatus>("HrReviewCycleStatus");
    t.shape::<ferrazio::hr::HrReviewCycleStepInput>("HrReviewCycleStepInput");
    t.shape::<ferrazio::hr::HrReviewCyclesPage>("HrReviewCyclesPage");
    t.shape::<ferrazio::hr::HrReviewLevel>("HrReviewLevel");
    t.shape::<ferrazio::hr::HrReviewPeerInput>("HrReviewPeerInput");
    t.shape::<ferrazio::hr::HrReviewProgress>("HrReviewProgress");
    t.shape::<ferrazio::hr::HrReviewProposalInput>("HrReviewProposalInput");
    t.shape::<ferrazio::hr::HrReviewRelation>("HrReviewRelation");
    t.shape::<ferrazio::hr::HrReviewResult>("HrReviewResult");
    t.shape::<ferrazio::hr::HrReviewRulerItem>("HrReviewRulerItem");
    t.shape::<ferrazio::hr::HrReviewStatus>("HrReviewStatus");
    t.shape::<ferrazio::hr::HrReviewSubject>("HrReviewSubject");
    t.shape::<ferrazio::hr::HrReviewSubjectsPage>("HrReviewSubjectsPage");
    t.shape::<ferrazio::hr::HrReviewer>("HrReviewer");
    t.shape::<ferrazio::hr::HrReviewsPage>("HrReviewsPage");
    t.shape::<ferrazio::hr::HrRiskAgentGroup>("HrRiskAgentGroup");
    t.shape::<ferrazio::hr::HrRiskAssessment>("HrRiskAssessment");
    t.shape::<ferrazio::hr::HrRiskProtection>("HrRiskProtection");
    t.shape::<ferrazio::hr::HrSalaryBasis>("HrSalaryBasis");
    t.shape::<ferrazio::hr::HrSalaryGrade>("HrSalaryGrade");
    t.shape::<ferrazio::hr::HrSalaryGradeInput>("HrSalaryGradeInput");
    t.shape::<ferrazio::hr::HrSalaryGradesPage>("HrSalaryGradesPage");
    t.shape::<ferrazio::hr::HrSalaryRange>("HrSalaryRange");
    t.shape::<ferrazio::hr::HrSalaryRangeInput>("HrSalaryRangeInput");
    t.shape::<ferrazio::hr::HrSalaryRangePosition>("HrSalaryRangePosition");
    t.shape::<ferrazio::hr::HrSalaryRanges>("HrSalaryRanges");
    t.shape::<ferrazio::hr::HrScheduleAssignInput>("HrScheduleAssignInput");
    t.shape::<ferrazio::hr::HrScheduleAssignment>("HrScheduleAssignment");
    t.shape::<ferrazio::hr::HrScheduleSlot>("HrScheduleSlot");
    t.shape::<ferrazio::hr::HrScheduleSlotInput>("HrScheduleSlotInput");
    t.shape::<ferrazio::hr::HrSetManagerInput>("HrSetManagerInput");
    t.shape::<ferrazio::hr::HrSettings>("HrSettings");
    t.shape::<ferrazio::hr::HrSettingsInput>("HrSettingsInput");
    t.shape::<ferrazio::hr::HrSignatureCancelInput>("HrSignatureCancelInput");
    t.shape::<ferrazio::hr::HrSignatureField>("HrSignatureField");
    t.shape::<ferrazio::hr::HrSignatureFields>("HrSignatureFields");
    t.shape::<ferrazio::hr::HrSignatureFiling>("HrSignatureFiling");
    t.shape::<ferrazio::hr::HrSignatureRequest>("HrSignatureRequest");
    t.shape::<ferrazio::hr::HrSignatureRequestInput>("HrSignatureRequestInput");
    t.shape::<ferrazio::hr::HrSignatureRequestsPage>("HrSignatureRequestsPage");
    t.shape::<ferrazio::hr::HrSignatureSignerInput>("HrSignatureSignerInput");
    t.shape::<ferrazio::hr::HrSignatureStatus>("HrSignatureStatus");
    t.shape::<ferrazio::hr::HrSignatureSubjectKind>("HrSignatureSubjectKind");
    t.shape::<ferrazio::hr::HrSignerRole>("HrSignerRole");
    t.shape::<ferrazio::hr::HrSstCancelInput>("HrSstCancelInput");
    t.shape::<ferrazio::hr::HrSurvey>("HrSurvey");
    t.shape::<ferrazio::hr::HrSurveyAnswerInput>("HrSurveyAnswerInput");
    t.shape::<ferrazio::hr::HrSurveyCloseInput>("HrSurveyCloseInput");
    t.shape::<ferrazio::hr::HrSurveyCut>("HrSurveyCut");
    t.shape::<ferrazio::hr::HrSurveyCutKind>("HrSurveyCutKind");
    t.shape::<ferrazio::hr::HrSurveyInput>("HrSurveyInput");
    t.shape::<ferrazio::hr::HrSurveyOpenInput>("HrSurveyOpenInput");
    t.shape::<ferrazio::hr::HrSurveyQuestion>("HrSurveyQuestion");
    t.shape::<ferrazio::hr::HrSurveyQuestionInput>("HrSurveyQuestionInput");
    t.shape::<ferrazio::hr::HrSurveyQuestionKind>("HrSurveyQuestionKind");
    t.shape::<ferrazio::hr::HrSurveyQuestionResult>("HrSurveyQuestionResult");
    t.shape::<ferrazio::hr::HrSurveyResponseInput>("HrSurveyResponseInput");
    t.shape::<ferrazio::hr::HrSurveyResults>("HrSurveyResults");
    t.shape::<ferrazio::hr::HrSurveyStatus>("HrSurveyStatus");
    t.shape::<ferrazio::hr::HrSurveysPage>("HrSurveysPage");
    t.shape::<ferrazio::hr::HrSystemRubric>("HrSystemRubric");
    t.shape::<ferrazio::hr::HrTermination>("HrTermination");
    t.shape::<ferrazio::hr::HrTerminationInput>("HrTerminationInput");
    t.shape::<ferrazio::hr::HrTerminationKind>("HrTerminationKind");
    t.shape::<ferrazio::hr::HrTerminationNotice>("HrTerminationNotice");
    t.shape::<ferrazio::hr::HrTerminationStatus>("HrTerminationStatus");
    t.shape::<ferrazio::hr::HrTerminationsPage>("HrTerminationsPage");
    t.shape::<ferrazio::hr::HrTimeClosing>("HrTimeClosing");
    t.shape::<ferrazio::hr::HrTimeClosingInput>("HrTimeClosingInput");
    t.shape::<ferrazio::hr::HrTimeClosingLine>("HrTimeClosingLine");
    t.shape::<ferrazio::hr::HrTimeClosingList>("HrTimeClosingList");
    t.shape::<ferrazio::hr::HrTimeClosingOutcome>("HrTimeClosingOutcome");
    t.shape::<ferrazio::hr::HrTimeClosingReopenInput>("HrTimeClosingReopenInput");
    t.shape::<ferrazio::hr::HrTimeClosingStatus>("HrTimeClosingStatus");
    t.shape::<ferrazio::hr::HrTimeImport>("HrTimeImport");
    t.shape::<ferrazio::hr::HrTimeImportInput>("HrTimeImportInput");
    t.shape::<ferrazio::hr::HrTimeImportsPage>("HrTimeImportsPage");
    t.shape::<ferrazio::hr::HrTimePunch>("HrTimePunch");
    t.shape::<ferrazio::hr::HrTimePunchDisregardInput>("HrTimePunchDisregardInput");
    t.shape::<ferrazio::hr::HrTimePunchInput>("HrTimePunchInput");
    t.shape::<ferrazio::hr::HrTimePunchSource>("HrTimePunchSource");
    t.shape::<ferrazio::hr::HrTimeSheet>("HrTimeSheet");
    t.shape::<ferrazio::hr::HrTimeSheetDay>("HrTimeSheetDay");
    t.shape::<ferrazio::hr::HrTimeSheetDayStatus>("HrTimeSheetDayStatus");
    t.shape::<ferrazio::hr::HrTimeSheetTotals>("HrTimeSheetTotals");
    t.shape::<ferrazio::hr::HrTraining>("HrTraining");
    t.shape::<ferrazio::hr::HrTrainingAttendanceInput>("HrTrainingAttendanceInput");
    t.shape::<ferrazio::hr::HrTrainingCertificateInput>("HrTrainingCertificateInput");
    t.shape::<ferrazio::hr::HrTrainingClass>("HrTrainingClass");
    t.shape::<ferrazio::hr::HrTrainingClassInput>("HrTrainingClassInput");
    t.shape::<ferrazio::hr::HrTrainingClassStatus>("HrTrainingClassStatus");
    t.shape::<ferrazio::hr::HrTrainingClassVersionInput>("HrTrainingClassVersionInput");
    t.shape::<ferrazio::hr::HrTrainingClassesPage>("HrTrainingClassesPage");
    t.shape::<ferrazio::hr::HrTrainingEnrollInput>("HrTrainingEnrollInput");
    t.shape::<ferrazio::hr::HrTrainingEnrollment>("HrTrainingEnrollment");
    t.shape::<ferrazio::hr::HrTrainingEnrollmentStatus>("HrTrainingEnrollmentStatus");
    t.shape::<ferrazio::hr::HrTrainingEnrollmentsPage>("HrTrainingEnrollmentsPage");
    t.shape::<ferrazio::hr::HrTrainingInput>("HrTrainingInput");
    t.shape::<ferrazio::hr::HrTrainingModality>("HrTrainingModality");
    t.shape::<ferrazio::hr::HrTrainingStatus>("HrTrainingStatus");
    t.shape::<ferrazio::hr::HrTrainingStatusInput>("HrTrainingStatusInput");
    t.shape::<ferrazio::hr::HrTrainingsPage>("HrTrainingsPage");
    t.shape::<ferrazio::hr::HrTurnover>("HrTurnover");
    t.shape::<ferrazio::hr::HrTurnoverLine>("HrTurnoverLine");
    t.shape::<ferrazio::hr::HrVacationPeriod>("HrVacationPeriod");
    t.shape::<ferrazio::hr::HrVacationPeriodStatus>("HrVacationPeriodStatus");
    t.shape::<ferrazio::hr::HrVacationPeriodsPage>("HrVacationPeriodsPage");
    t.shape::<ferrazio::hr::HrVacationRequest>("HrVacationRequest");
    t.shape::<ferrazio::hr::HrVacationRequestInput>("HrVacationRequestInput");
    t.shape::<ferrazio::hr::HrVacationRequestStatus>("HrVacationRequestStatus");
    t.shape::<ferrazio::hr::HrVacationRequestsPage>("HrVacationRequestsPage");
    t.shape::<ferrazio::hr::HrWorkAccident>("HrWorkAccident");
    t.shape::<ferrazio::hr::HrWorkAccidentCat>("HrWorkAccidentCat");
    t.shape::<ferrazio::hr::HrWorkAccidentDetails>("HrWorkAccidentDetails");
    t.shape::<ferrazio::hr::HrWorkAccidentEsocial>("HrWorkAccidentEsocial");
    t.shape::<ferrazio::hr::HrWorkAccidentEsocialInput>("HrWorkAccidentEsocialInput");
    t.shape::<ferrazio::hr::HrWorkAccidentInput>("HrWorkAccidentInput");
    t.shape::<ferrazio::hr::HrWorkAccidentIssueInput>("HrWorkAccidentIssueInput");
    t.shape::<ferrazio::hr::HrWorkAccidents>("HrWorkAccidents");
    t.shape::<ferrazio::hr::HrWorkSchedule>("HrWorkSchedule");
    t.shape::<ferrazio::hr::HrWorkScheduleInput>("HrWorkScheduleInput");
    t.shape::<ferrazio::hr::HrWorkScheduleKind>("HrWorkScheduleKind");
    t.shape::<ferrazio::hr::HrWorkSchedules>("HrWorkSchedules");
    t.finish();
}

#[tokio::test]
async fn calls_0() {
    let mut t = Contract::calls().await;
    t.call(
        "DELETE",
        "/v1/hr/admissions/{id}",
        "/v1/hr/admissions/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .admissions()
                    .cancel_admission("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/admissions/{id}/confirm",
        "/v1/hr/admissions/s%201/confirm",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .admissions()
                    .confirm_admission("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/admissions",
        "/v1/hr/admissions",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .admissions()
                    .create_admission(&harness::sample("HrAdmissionInput"))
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
        "/v1/hr/admissions/{id}/grant-access",
        "/v1/hr/admissions/s%201/grant-access",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .admissions()
                    .grant_access("s 1", &harness::sample("HrGrantAccessInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/hr/admissions/{id}",
        "/v1/hr/admissions/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .admissions()
                    .update_admission("s 1", &harness::sample("HrAdmissionInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/hr/benefit-plans/{id}",
        "/v1/hr/benefit-plans/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .benefits()
                    .archive_benefit_plan("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/benefit-enrollments/{id}/cancel",
        "/v1/hr/benefit-enrollments/s%201/cancel",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .benefits()
                    .cancel_benefit_enrollment("s 1", &harness::sample("HrBenefitCancelInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/benefit-plans",
        "/v1/hr/benefit-plans",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .benefits()
                    .create_benefit_plan(&harness::sample("HrBenefitPlanInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/benefit-enrollments/{id}/end",
        "/v1/hr/benefit-enrollments/s%201/end",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .benefits()
                    .end_benefit_enrollment("s 1", &harness::sample("HrBenefitEndInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/benefit-enrollments",
        "/v1/hr/benefit-enrollments",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .benefits()
                    .enroll_benefit(&harness::sample("HrBenefitEnrollmentInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/benefits/month",
        "/v1/hr/benefits/month",
        &["month=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .benefits()
                    .get_benefit_month("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/benefit-enrollments",
        "/v1/hr/benefit-enrollments",
        &[
            "employment_id=s 1",
            "plan_id=s 1",
            "status=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .benefits()
                    .list_benefit_enrollments()
                    .employment_id("s 1")
                    .plan_id("s 1")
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
        "/v1/hr/benefit-plans",
        "/v1/hr/benefit-plans",
        &["archived=true"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .benefits()
                    .list_benefit_plans()
                    .archived(true)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/hr/benefit-plans/{id}",
        "/v1/hr/benefit-plans/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .benefits()
                    .update_benefit_plan("s 1", &harness::sample("HrBenefitPlanInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/surveys/{id}/close",
        "/v1/hr/surveys/s%201/close",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .climate()
                    .close_survey("s 1", &harness::sample("HrSurveyCloseInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call("POST", "/v1/hr/surveys", "/v1/hr/surveys", &[], &[], |fz| {
        Box::pin(async move {
            fz.hr()
                .climate()
                .create_survey(&harness::sample("HrSurveyInput"))
                .send()
                .await
                .map(drop)
        })
    })
    .await;
    t.call(
        "DELETE",
        "/v1/hr/surveys/{id}",
        "/v1/hr/surveys/s%201",
        &["version=7"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .climate()
                    .discard_survey("s 1", 7)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/surveys/{id}",
        "/v1/hr/surveys/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.hr().climate().get_survey("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/surveys/{id}/results",
        "/v1/hr/surveys/s%201/results",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .climate()
                    .get_survey_results("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/surveys",
        "/v1/hr/surveys",
        &["status=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .climate()
                    .list_surveys()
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
        "POST",
        "/v1/hr/surveys/{id}/open",
        "/v1/hr/surveys/s%201/open",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .climate()
                    .open_survey("s 1", &harness::sample("HrSurveyOpenInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/hr/surveys/{id}",
        "/v1/hr/surveys/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .climate()
                    .update_survey("s 1", &harness::sample("HrSurveyInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/competencies",
        "/v1/hr/competencies",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .competencies()
                    .create_competency(&harness::sample("HrCompetencyInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/job-families/{id}/career-matrix",
        "/v1/hr/job-families/s%201/career-matrix",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .competencies()
                    .get_career_matrix("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/competencies/{id}",
        "/v1/hr/competencies/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .competencies()
                    .get_competency("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/jobs/{id}/competencies",
        "/v1/hr/jobs/s%201/competencies",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .competencies()
                    .get_job_competencies("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/competencies",
        "/v1/hr/competencies",
        &[
            "status=s 1",
            "kind=s 1",
            "q=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .competencies()
                    .list_competencies()
                    .status("s 1")
                    .kind("s 1")
                    .q("s 1")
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
        "/v1/hr/competencies/{id}/status",
        "/v1/hr/competencies/s%201/status",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .competencies()
                    .set_competency_status("s 1", &harness::sample("HrCompetencyStatusInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/hr/jobs/{id}/competencies",
        "/v1/hr/jobs/s%201/competencies",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .competencies()
                    .set_job_competencies("s 1", &harness::sample("HrJobCompetenciesInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/hr/competencies/{id}",
        "/v1/hr/competencies/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .competencies()
                    .update_competency("s 1", &harness::sample("HrCompetencyInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/dashboard",
        "/v1/hr/dashboard",
        &[],
        &[],
        |fz| Box::pin(async move { fz.hr().dashboard().get_dashboard().send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/employments/{id}/documents",
        "/v1/hr/employments/s%201/documents",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .documents()
                    .add_document("s 1", &harness::sample("HrEmployeeDocumentInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/documents/{id}/file",
        "/v1/hr/documents/s%201/file",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .documents()
                    .download_document_file("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/documents",
        "/v1/hr/documents",
        &[
            "employment_id=s 1",
            "expiring_before=2026-01-02",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .documents()
                    .list_documents()
                    .employment_id("s 1")
                    .expiring_before(harness::date())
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
        "/v1/hr/employments/{id}/dependents",
        "/v1/hr/employments/s%201/dependents",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .employments()
                    .create_dependent("s 1", &harness::sample("HrDependentInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/employments/{id}/bank-account",
        "/v1/hr/employments/s%201/bank-account",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .employments()
                    .get_bank_account("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/employments/{id}/checklist",
        "/v1/hr/employments/s%201/checklist",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .employments()
                    .get_checklist("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/employments/{id}/compensation",
        "/v1/hr/employments/s%201/compensation",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .employments()
                    .get_compensation("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/employments/{id}/diversity",
        "/v1/hr/employments/s%201/diversity",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .employments()
                    .get_diversity("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/employments/{id}",
        "/v1/hr/employments/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .employments()
                    .get_employment("s 1")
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
        "GET",
        "/v1/hr/employments/{id}/labor-data",
        "/v1/hr/employments/s%201/labor-data",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .employments()
                    .get_labor_data("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/employments/{id}/timeline",
        "/v1/hr/employments/s%201/timeline",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .employments()
                    .get_timeline("s 1")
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
        "/v1/hr/employments/{id}/dependents",
        "/v1/hr/employments/s%201/dependents",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .employments()
                    .list_dependents("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/employments",
        "/v1/hr/employments",
        &[
            "status=s 1",
            "unit_id=s 1",
            "job_id=s 1",
            "q=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .employments()
                    .list_employments()
                    .status("s 1")
                    .unit_id("s 1")
                    .job_id("s 1")
                    .q("s 1")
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
        "/v1/hr/persons/{person_id}/employments",
        "/v1/hr/persons/s%201/employments",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .employments()
                    .list_employments_by_person("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/hr/employments/{id}/bank-account",
        "/v1/hr/employments/s%201/bank-account",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .employments()
                    .set_bank_account("s 1", &harness::sample("HrBankAccountInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/hr/employments/{id}/diversity",
        "/v1/hr/employments/s%201/diversity",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .employments()
                    .set_diversity("s 1", &harness::sample("HrDiversityInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/hr/employments/{id}/dependents/{dependent_id}",
        "/v1/hr/employments/s%201/dependents/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .employments()
                    .update_dependent("s 1", "s 1", &harness::sample("HrDependentInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/hr/employments/{id}/labor-data",
        "/v1/hr/employments/s%201/labor-data",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .employments()
                    .update_labor_data("s 1", &harness::sample("HrLaborDataInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/esocial/events/{id}/cancel",
        "/v1/hr/esocial/events/s%201/cancel",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .esocial()
                    .cancel_esocial_event("s 1", &harness::sample("HrPayrollVersionInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/esocial/settlements/{period}/dispatch",
        "/v1/hr/esocial/settlements/s%201/dispatch",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .esocial()
                    .dispatch_esocial_settlement("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/esocial/events/{id}/exclude",
        "/v1/hr/esocial/events/s%201/exclude",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .esocial()
                    .exclude_esocial_event("s 1", &harness::sample("HrPayrollVersionInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/esocial/generate",
        "/v1/hr/esocial/generate",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .esocial()
                    .generate_esocial_events(&harness::sample("HrEsocialGenerateInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/esocial/events/{id}",
        "/v1/hr/esocial/events/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .esocial()
                    .get_esocial_event("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/esocial/overview",
        "/v1/hr/esocial/overview",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .esocial()
                    .get_esocial_overview()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/esocial/settings",
        "/v1/hr/esocial/settings",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .esocial()
                    .get_esocial_settings()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/esocial/settlements/{period}",
        "/v1/hr/esocial/settlements/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .esocial()
                    .get_esocial_settlement("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/esocial/batches",
        "/v1/hr/esocial/batches",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .esocial()
                    .list_esocial_batches()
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
        "/v1/hr/esocial/events",
        "/v1/hr/esocial/events",
        &[
            "status=s 1",
            "event_type=s 1",
            "employment_id=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .esocial()
                    .list_esocial_events()
                    .status("s 1")
                    .event_type("s 1")
                    .employment_id("s 1")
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
        "/v1/hr/esocial/settings",
        "/v1/hr/esocial/settings",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .esocial()
                    .put_esocial_settings(&harness::sample("HrEsocialSettings"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/esocial/events/{id}/regenerate",
        "/v1/hr/esocial/events/s%201/regenerate",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .esocial()
                    .regenerate_esocial_event("s 1", &harness::sample("HrPayrollVersionInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/indicators",
        "/v1/hr/indicators",
        &["from=s 1", "to=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .indicators()
                    .get_indicators()
                    .from("s 1")
                    .to("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call("POST", "/v1/hr/jobs", "/v1/hr/jobs", &[], &[], |fz| {
        Box::pin(async move {
            fz.hr()
                .jobs()
                .create_job(&harness::sample("HrJobInput"))
                .send()
                .await
                .map(drop)
        })
    })
    .await;
    t.call(
        "POST",
        "/v1/hr/job-families",
        "/v1/hr/job-families",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .jobs()
                    .create_job_family(&harness::sample("HrJobFamilyInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/salary-grades",
        "/v1/hr/salary-grades",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .jobs()
                    .create_salary_grade(&harness::sample("HrSalaryGradeInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/salary-grades/{id}/ranges",
        "/v1/hr/salary-grades/s%201/ranges",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .jobs()
                    .create_salary_range("s 1", &harness::sample("HrSalaryRangeInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/hr/jobs/{id}",
        "/v1/hr/jobs/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.hr().jobs().delete_job("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "DELETE",
        "/v1/hr/job-families/{id}",
        "/v1/hr/job-families/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .jobs()
                    .delete_job_family("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/jobs/{id}",
        "/v1/hr/jobs/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.hr().jobs().get_job("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/job-families",
        "/v1/hr/job-families",
        &["q=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .jobs()
                    .list_job_families()
                    .q("s 1")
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
        "/v1/hr/jobs",
        "/v1/hr/jobs",
        &[
            "q=s 1",
            "family_id=s 1",
            "status=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .jobs()
                    .list_jobs()
                    .q("s 1")
                    .family_id("s 1")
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
        "/v1/hr/salary-grades",
        "/v1/hr/salary-grades",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .jobs()
                    .list_salary_grades()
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
        "/v1/hr/salary-grades/{id}/ranges",
        "/v1/hr/salary-grades/s%201/ranges",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .jobs()
                    .list_salary_ranges("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/hr/jobs/{id}",
        "/v1/hr/jobs/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .jobs()
                    .update_job("s 1", &harness::sample("HrJobInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/hr/job-families/{id}",
        "/v1/hr/job-families/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .jobs()
                    .update_job_family("s 1", &harness::sample("HrJobFamilyInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/hr/salary-grades/{id}",
        "/v1/hr/salary-grades/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .jobs()
                    .update_salary_grade("s 1", &harness::sample("HrSalaryGradeInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/vacation-requests/{id}/cancel",
        "/v1/hr/vacation-requests/s%201/cancel",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .leave()
                    .cancel_vacation_request("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/absences",
        "/v1/hr/absences",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .leave()
                    .create_absence(&harness::sample("HrAbsenceInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/holidays",
        "/v1/hr/holidays",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .leave()
                    .create_holiday(&harness::sample("HrHolidayInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/vacation-requests",
        "/v1/hr/vacation-requests",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .leave()
                    .create_vacation_request(&harness::sample("HrVacationRequestInput"))
                    .idempotency_key("s 1")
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
async fn calls_2() {
    let mut t = Contract::calls().await;
    t.call(
        "POST",
        "/v1/hr/absences/{id}/decide",
        "/v1/hr/absences/s%201/decide",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .leave()
                    .decide_absence("s 1", &harness::sample("HrDecision"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/vacation-requests/{id}/decide",
        "/v1/hr/vacation-requests/s%201/decide",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .leave()
                    .decide_vacation_request("s 1", &harness::sample("HrDecision"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/hr/holidays/{id}",
        "/v1/hr/holidays/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.hr().leave().delete_holiday("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/absences/{id}/health",
        "/v1/hr/absences/s%201/health",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .leave()
                    .get_absence_health("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/absences",
        "/v1/hr/absences",
        &[
            "employment_id=s 1",
            "status=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .leave()
                    .list_absences()
                    .employment_id("s 1")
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
        "/v1/hr/holidays",
        "/v1/hr/holidays",
        &["year=7"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .leave()
                    .list_holidays()
                    .year(7)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/vacation-periods",
        "/v1/hr/vacation-periods",
        &[
            "employment_id=s 1",
            "status=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .leave()
                    .list_vacation_periods()
                    .employment_id("s 1")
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
        "/v1/hr/vacation-requests",
        "/v1/hr/vacation-requests",
        &[
            "employment_id=s 1",
            "status=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .leave()
                    .list_vacation_requests()
                    .employment_id("s 1")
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
        "POST",
        "/v1/hr/movement-batches/{id}/cancel",
        "/v1/hr/movement-batches/s%201/cancel",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .movements()
                    .cancel_movement_batch("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/movements",
        "/v1/hr/movements",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .movements()
                    .create_movement(&harness::sample("HrMovementInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/movement-batches",
        "/v1/hr/movement-batches",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .movements()
                    .create_movement_batch(&harness::sample("HrMovementBatchInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/movements/{id}/decide",
        "/v1/hr/movements/s%201/decide",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .movements()
                    .decide_movement("s 1", &harness::sample("HrDecision"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/movement-batches/{id}/decide",
        "/v1/hr/movement-batches/s%201/decide",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .movements()
                    .decide_movement_batch("s 1", &harness::sample("HrDecision"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/movement-batches/{id}",
        "/v1/hr/movement-batches/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .movements()
                    .get_movement_batch("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/movement-batches",
        "/v1/hr/movement-batches",
        &["status=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .movements()
                    .list_movement_batches()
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
        "/v1/hr/movement-batches/{id}/items",
        "/v1/hr/movement-batches/s%201/items",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .movements()
                    .list_movement_batch_items("s 1")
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
        "/v1/hr/movements",
        "/v1/hr/movements",
        &[
            "employment_id=s 1",
            "status=s 1",
            "kind=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .movements()
                    .list_movements()
                    .employment_id("s 1")
                    .status("s 1")
                    .kind("s 1")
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
        "/v1/hr/movement-batches/{id}/submit",
        "/v1/hr/movement-batches/s%201/submit",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .movements()
                    .submit_movement_batch("s 1", &harness::sample("HrMovementBatchSubmitInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/hr/movement-batches/{id}",
        "/v1/hr/movement-batches/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .movements()
                    .update_movement_batch("s 1", &harness::sample("HrMovementBatchInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/occupational-exams/{id}/cancel",
        "/v1/hr/occupational-exams/s%201/cancel",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .occupational_exams()
                    .cancel_occupational_exam(
                        "s 1",
                        &harness::sample("HrOccupationalExamCancelInput"),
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
        "/v1/hr/occupational-exams/{id}/restrictions",
        "/v1/hr/occupational-exams/s%201/restrictions",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .occupational_exams()
                    .get_occupational_exam_restrictions("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/employments/{id}/occupational-exams",
        "/v1/hr/employments/s%201/occupational-exams",
        &["cancelled=true"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .occupational_exams()
                    .list_occupational_exams("s 1")
                    .cancelled(true)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/occupational-exams/upcoming",
        "/v1/hr/occupational-exams/upcoming",
        &["within_days=7"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .occupational_exams()
                    .list_occupational_exams_due()
                    .within_days(7)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/occupational-exams",
        "/v1/hr/occupational-exams",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .occupational_exams()
                    .record_occupational_exam(&harness::sample("HrOccupationalExamInput"))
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
        "/v1/hr/payroll-entries",
        "/v1/hr/payroll-entries",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .payroll()
                    .add_payroll_entry(&harness::sample("HrPayrollEntryInput"))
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
        "/v1/hr/payroll-items/{id}/archive",
        "/v1/hr/payroll-items/s%201/archive",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .payroll()
                    .archive_payroll_item("s 1", &harness::sample("HrPayrollItemVersionInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/payroll-calculations",
        "/v1/hr/payroll-calculations",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .payroll()
                    .calculate_payroll_run(&harness::sample("HrPayrollCalculationInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/payroll-runs/{id}/close",
        "/v1/hr/payroll-runs/s%201/close",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .payroll()
                    .close_payroll_run("s 1", &harness::sample("HrPayrollVersionInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/payroll-items",
        "/v1/hr/payroll-items",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .payroll()
                    .create_payroll_item(&harness::sample("HrPayrollItemInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/hr/payroll-entries/{id}",
        "/v1/hr/payroll-entries/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .payroll()
                    .delete_payroll_entry("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/payroll-runs/{id}/discard",
        "/v1/hr/payroll-runs/s%201/discard",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .payroll()
                    .discard_payroll_run("s 1", &harness::sample("HrPayrollVersionInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/payroll-runs/{id}/dispatch",
        "/v1/hr/payroll-runs/s%201/dispatch",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .payroll()
                    .dispatch_payroll_run("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/payslips/{id}/file",
        "/v1/hr/payslips/s%201/file",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .payroll()
                    .download_payslip("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/payroll-runs/{id}",
        "/v1/hr/payroll-runs/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .payroll()
                    .get_payroll_run("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/payroll-settings",
        "/v1/hr/payroll-settings",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .payroll()
                    .get_payroll_settings()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/payroll-runs",
        "/v1/hr/payroll-runs",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .payroll()
                    .import_payroll_run(&harness::sample("HrPayrollImportInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/payroll-entries",
        "/v1/hr/payroll-entries",
        &["competence=s 1", "run_kind=s 1", "employment_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .payroll()
                    .list_payroll_entries("s 1")
                    .run_kind("s 1")
                    .employment_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/payroll-items",
        "/v1/hr/payroll-items",
        &["archived=true"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .payroll()
                    .list_payroll_items()
                    .archived(true)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/payroll-runs/{id}/lines",
        "/v1/hr/payroll-runs/s%201/lines",
        &["employment_id=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .payroll()
                    .list_payroll_lines("s 1")
                    .employment_id("s 1")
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
        "/v1/hr/payroll-runs",
        "/v1/hr/payroll-runs",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .payroll()
                    .list_payroll_runs()
                    .page_size(7)
                    .page_token("s 1")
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
async fn calls_3() {
    let mut t = Contract::calls().await;
    t.call(
        "GET",
        "/v1/hr/payroll-tables",
        "/v1/hr/payroll-tables",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .payroll()
                    .list_payroll_tables()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/hr/payroll-settings",
        "/v1/hr/payroll-settings",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .payroll()
                    .put_payroll_settings(&harness::sample("HrPayrollSettings"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/payroll-items/{id}/restore",
        "/v1/hr/payroll-items/s%201/restore",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .payroll()
                    .restore_payroll_item("s 1", &harness::sample("HrPayrollItemVersionInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/hr/payroll-items/{id}",
        "/v1/hr/payroll-items/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .payroll()
                    .update_payroll_item("s 1", &harness::sample("HrPayrollItemInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/development-plans/{id}/actions",
        "/v1/hr/development-plans/s%201/actions",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .performance()
                    .add_development_action("s 1", &harness::sample("HrDevelopmentActionInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/goals/{id}/check-ins",
        "/v1/hr/goals/s%201/check-ins",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .performance()
                    .check_in_goal("s 1", &harness::sample("HrGoalCheckInInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/development-plans/{id}/close",
        "/v1/hr/development-plans/s%201/close",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .performance()
                    .close_development_plan("s 1", &harness::sample("HrDevelopmentPlanCloseInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/goals/{id}/close",
        "/v1/hr/goals/s%201/close",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .performance()
                    .close_goal("s 1", &harness::sample("HrGoalCloseInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/development-plans",
        "/v1/hr/development-plans",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .performance()
                    .create_development_plan(&harness::sample("HrDevelopmentPlanInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/goals",
        "/v1/hr/goals",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .performance()
                    .create_goal(&harness::sample("HrGoalInput"))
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
        "/v1/hr/feedbacks/{id}",
        "/v1/hr/feedbacks/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .performance()
                    .delete_feedback("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/development-plans/{id}",
        "/v1/hr/development-plans/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .performance()
                    .get_development_plan("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/goals/{id}",
        "/v1/hr/goals/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.hr().performance().get_goal("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/employments/{id}/reporting-line",
        "/v1/hr/employments/s%201/reporting-line",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .performance()
                    .get_reporting_line("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/development-plans",
        "/v1/hr/development-plans",
        &[
            "employment_id=s 1",
            "status=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .performance()
                    .list_development_plans()
                    .employment_id("s 1")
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
        "/v1/hr/feedbacks",
        "/v1/hr/feedbacks",
        &[
            "employment_id=s 1",
            "kind=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .performance()
                    .list_feedbacks()
                    .employment_id("s 1")
                    .kind("s 1")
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
        "/v1/hr/goals/{id}/check-ins",
        "/v1/hr/goals/s%201/check-ins",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .performance()
                    .list_goal_check_ins("s 1")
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
        "/v1/hr/goals",
        "/v1/hr/goals",
        &[
            "employment_id=s 1",
            "status=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .performance()
                    .list_goals()
                    .employment_id("s 1")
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
        "POST",
        "/v1/hr/development-plans/{id}/actions/{action_id}/status",
        "/v1/hr/development-plans/s%201/actions/s%201/status",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .performance()
                    .set_development_action_status(
                        "s 1",
                        "s 1",
                        &harness::sample("HrDevelopmentActionStatusInput"),
                    )
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/hr/employments/{id}/manager",
        "/v1/hr/employments/s%201/manager",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .performance()
                    .set_manager("s 1", &harness::sample("HrSetManagerInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/hr/development-plans/{id}/actions/{action_id}",
        "/v1/hr/development-plans/s%201/actions/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .performance()
                    .update_development_action(
                        "s 1",
                        "s 1",
                        &harness::sample("HrDevelopmentActionInput"),
                    )
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/hr/development-plans/{id}",
        "/v1/hr/development-plans/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .performance()
                    .update_development_plan("s 1", &harness::sample("HrDevelopmentPlanInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/hr/goals/{id}",
        "/v1/hr/goals/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .performance()
                    .update_goal("s 1", &harness::sample("HrGoalInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/me/hr/ppe-deliveries/{id}/acknowledge",
        "/v1/me/hr/ppe-deliveries/s%201/acknowledge",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .portal()
                    .acknowledge_my_ppe_delivery("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/me/hr/development-plans/{id}/actions",
        "/v1/me/hr/development-plans/s%201/actions",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .portal()
                    .add_my_development_action("s 1", &harness::sample("HrDevelopmentActionInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/me/hr/vacation-requests/{id}/cancel",
        "/v1/me/hr/vacation-requests/s%201/cancel",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .portal()
                    .cancel_my_vacation_request("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/me/hr/goals/{id}/check-ins",
        "/v1/me/hr/goals/s%201/check-ins",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .portal()
                    .check_in_my_goal("s 1", &harness::sample("HrGoalCheckInInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/me/hr/development-plans/{id}/close",
        "/v1/me/hr/development-plans/s%201/close",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .portal()
                    .close_my_development_plan(
                        "s 1",
                        &harness::sample("HrDevelopmentPlanCloseInput"),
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
        "/v1/me/hr/goals/{id}/close",
        "/v1/me/hr/goals/s%201/close",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .portal()
                    .close_my_goal("s 1", &harness::sample("HrGoalCloseInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/me/hr/absences",
        "/v1/me/hr/absences",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .portal()
                    .create_my_absence(&harness::sample("HrAbsenceInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/me/hr/development-plans",
        "/v1/me/hr/development-plans",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .portal()
                    .create_my_development_plan(&harness::sample("HrDevelopmentPlanInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/me/hr/goals",
        "/v1/me/hr/goals",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .portal()
                    .create_my_goal(&harness::sample("HrGoalInput"))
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
        "/v1/me/hr/vacation-requests",
        "/v1/me/hr/vacation-requests",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .portal()
                    .create_my_vacation_request(&harness::sample("HrVacationRequestInput"))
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
        "/v1/me/hr/feedbacks/{id}",
        "/v1/me/hr/feedbacks/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .portal()
                    .delete_my_feedback("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/me/hr/payslips/{id}/file",
        "/v1/me/hr/payslips/s%201/file",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .portal()
                    .download_my_payslip("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/me/hr/training-enrollments/{id}/certificate",
        "/v1/me/hr/training-enrollments/s%201/certificate",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .portal()
                    .download_my_training_certificate("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/me/hr/benefits",
        "/v1/me/hr/benefits",
        &[],
        &[],
        |fz| Box::pin(async move { fz.hr().portal().get_my_benefits().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/me/hr/competencies",
        "/v1/me/hr/competencies",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .portal()
                    .get_my_competencies()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/me/hr/development-plans/{id}",
        "/v1/me/hr/development-plans/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .portal()
                    .get_my_development_plan("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/me/hr/goals/{id}",
        "/v1/me/hr/goals/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.hr().portal().get_my_goal("s 1").send().await.map(drop) }),
    )
    .await;
    t.finish();
}

#[tokio::test]
async fn calls_4() {
    let mut t = Contract::calls().await;
    t.call(
        "GET",
        "/v1/me/hr/hour-bank",
        "/v1/me/hr/hour-bank",
        &[],
        &[],
        |fz| Box::pin(async move { fz.hr().portal().get_my_hour_bank().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/me/hr/occupational-exams",
        "/v1/me/hr/occupational-exams",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .portal()
                    .get_my_occupational_exams()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/me/hr/payslips",
        "/v1/me/hr/payslips",
        &[],
        &[],
        |fz| Box::pin(async move { fz.hr().portal().get_my_payslips().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/me/hr/ppe-deliveries",
        "/v1/me/hr/ppe-deliveries",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .portal()
                    .get_my_ppe_deliveries()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/me/hr/reporting-line",
        "/v1/me/hr/reporting-line",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .portal()
                    .get_my_reporting_line()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/me/hr/reviews/{id}",
        "/v1/me/hr/reviews/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.hr().portal().get_my_review("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/me/hr/review-results/{id}",
        "/v1/me/hr/review-results/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .portal()
                    .get_my_review_result("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/me/hr/schedule",
        "/v1/me/hr/schedule",
        &["from=2026-01-02", "to=2026-01-02"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .portal()
                    .get_my_schedule()
                    .from(harness::date())
                    .to(harness::date())
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/me/hr/surveys/{id}",
        "/v1/me/hr/surveys/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.hr().portal().get_my_survey("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/me/hr/time-sheet",
        "/v1/me/hr/time-sheet",
        &["from=2026-01-02", "to=2026-01-02"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .portal()
                    .get_my_time_sheet()
                    .from(harness::date())
                    .to(harness::date())
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/me/hr/trainings",
        "/v1/me/hr/trainings",
        &[],
        &[],
        |fz| Box::pin(async move { fz.hr().portal().get_my_trainings().send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/me/hr/feedbacks",
        "/v1/me/hr/feedbacks",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .portal()
                    .give_feedback(&harness::sample("HrFeedbackInput"))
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
        "/v1/me/hr/colleagues",
        "/v1/me/hr/colleagues",
        &["unit_id=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .portal()
                    .list_colleagues()
                    .unit_id("s 1")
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
        "/v1/me/hr/absences",
        "/v1/me/hr/absences",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .portal()
                    .list_my_absences()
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
        "/v1/me/hr/absence-types",
        "/v1/me/hr/absence-types",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .portal()
                    .list_my_absence_types()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/me/hr/development-plans",
        "/v1/me/hr/development-plans",
        &["status=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .portal()
                    .list_my_development_plans()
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
        "/v1/me/hr/documents",
        "/v1/me/hr/documents",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .portal()
                    .list_my_documents()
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
        "/v1/me/hr/employments",
        "/v1/me/hr/employments",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .portal()
                    .list_my_employments()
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
        "/v1/me/hr/feedbacks",
        "/v1/me/hr/feedbacks",
        &["box=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .portal()
                    .list_my_feedbacks()
                    .r#box("s 1")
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
        "/v1/me/hr/goals/{id}/check-ins",
        "/v1/me/hr/goals/s%201/check-ins",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .portal()
                    .list_my_goal_check_ins("s 1")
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
        "/v1/me/hr/goals",
        "/v1/me/hr/goals",
        &["status=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .portal()
                    .list_my_goals()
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
        "/v1/me/hr/review-results",
        "/v1/me/hr/review-results",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .portal()
                    .list_my_review_results()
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
        "/v1/me/hr/reviews",
        "/v1/me/hr/reviews",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .portal()
                    .list_my_reviews()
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
        "/v1/me/hr/surveys",
        "/v1/me/hr/surveys",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .portal()
                    .list_my_surveys()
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
        "/v1/me/hr/team",
        "/v1/me/hr/team",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .portal()
                    .list_my_team()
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
        "/v1/me/hr/vacation-periods",
        "/v1/me/hr/vacation-periods",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .portal()
                    .list_my_vacation_periods()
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
        "/v1/me/hr/vacation-requests",
        "/v1/me/hr/vacation-requests",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .portal()
                    .list_my_vacation_requests()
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
        "/v1/me/hr/surveys/{id}/responses",
        "/v1/me/hr/surveys/s%201/responses",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .portal()
                    .respond_survey("s 1", &harness::sample("HrSurveyResponseInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/me/hr/reviews/{id}",
        "/v1/me/hr/reviews/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .portal()
                    .save_my_review("s 1", &harness::sample("HrReviewAnswerInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/me/hr/development-plans/{id}/actions/{action_id}/status",
        "/v1/me/hr/development-plans/s%201/actions/s%201/status",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .portal()
                    .set_my_development_action_status(
                        "s 1",
                        "s 1",
                        &harness::sample("HrDevelopmentActionStatusInput"),
                    )
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/me/hr/development-plans/{id}/actions/{action_id}",
        "/v1/me/hr/development-plans/s%201/actions/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .portal()
                    .update_my_development_action(
                        "s 1",
                        "s 1",
                        &harness::sample("HrDevelopmentActionInput"),
                    )
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/me/hr/development-plans/{id}",
        "/v1/me/hr/development-plans/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .portal()
                    .update_my_development_plan("s 1", &harness::sample("HrDevelopmentPlanInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/me/hr/goals/{id}",
        "/v1/me/hr/goals/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .portal()
                    .update_my_goal("s 1", &harness::sample("HrGoalInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/positions/{id}/close",
        "/v1/hr/positions/s%201/close",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .positions()
                    .close_position("s 1", &harness::sample("HrPositionStatusInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/positions",
        "/v1/hr/positions",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .positions()
                    .create_position(&harness::sample("HrPositionInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/positions/{id}/freeze",
        "/v1/hr/positions/s%201/freeze",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .positions()
                    .freeze_position("s 1", &harness::sample("HrPositionStatusInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/org-chart",
        "/v1/hr/org-chart",
        &[
            "root_position_id=s 1",
            "unit_id=s 1",
            "depth=7",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .positions()
                    .get_org_chart()
                    .root_position_id("s 1")
                    .unit_id("s 1")
                    .depth(7)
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
        "/v1/hr/positions/{id}",
        "/v1/hr/positions/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .positions()
                    .get_position("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/positions",
        "/v1/hr/positions",
        &[
            "unit_id=s 1",
            "status=s 1",
            "job_id=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .positions()
                    .list_positions()
                    .unit_id("s 1")
                    .status("s 1")
                    .job_id("s 1")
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
        "/v1/hr/positions/{id}/unfreeze",
        "/v1/hr/positions/s%201/unfreeze",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .positions()
                    .unfreeze_position("s 1", &harness::sample("HrPositionStatusInput"))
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
async fn calls_5() {
    let mut t = Contract::calls().await;
    t.call(
        "PATCH",
        "/v1/hr/positions/{id}",
        "/v1/hr/positions/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .positions()
                    .update_position("s 1", &harness::sample("HrPositionInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/openings/{id}/applications",
        "/v1/hr/openings/s%201/applications",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .recruitment()
                    .create_application("s 1", &harness::sample("HrApplicationInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/openings",
        "/v1/hr/openings",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .recruitment()
                    .create_job_opening(&harness::sample("HrJobOpeningInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/applications/{id}",
        "/v1/hr/applications/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .recruitment()
                    .get_application("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/openings/{id}",
        "/v1/hr/openings/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .recruitment()
                    .get_job_opening("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/recruitment/funnel",
        "/v1/hr/recruitment/funnel",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .recruitment()
                    .get_recruitment_funnel()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/applications/{id}/hire",
        "/v1/hr/applications/s%201/hire",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .recruitment()
                    .hire_application("s 1", &harness::sample("HrApplicationHireInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/applications/{id}/moves",
        "/v1/hr/applications/s%201/moves",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .recruitment()
                    .list_application_moves("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/openings/{id}/applications",
        "/v1/hr/openings/s%201/applications",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .recruitment()
                    .list_applications("s 1")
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
        "/v1/hr/openings",
        "/v1/hr/openings",
        &["status=s 1", "q=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .recruitment()
                    .list_job_openings()
                    .status("s 1")
                    .q("s 1")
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
        "/v1/hr/applications/{id}/move",
        "/v1/hr/applications/s%201/move",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .recruitment()
                    .move_application("s 1", &harness::sample("HrApplicationMoveInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/openings/{id}/status",
        "/v1/hr/openings/s%201/status",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .recruitment()
                    .set_job_opening_status("s 1", &harness::sample("HrJobOpeningStatusInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/hr/applications/{id}",
        "/v1/hr/applications/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .recruitment()
                    .update_application("s 1", &harness::sample("HrApplicationInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/hr/openings/{id}",
        "/v1/hr/openings/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .recruitment()
                    .update_job_opening("s 1", &harness::sample("HrJobOpeningInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/hr/recruitment/funnel",
        "/v1/hr/recruitment/funnel",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .recruitment()
                    .update_recruitment_funnel(&harness::sample("HrRecruitmentFunnelInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/review-subjects/{id}/calibration",
        "/v1/hr/review-subjects/s%201/calibration",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .reviews()
                    .calibrate_review("s 1", &harness::sample("HrReviewCalibrationInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/review-cycles/{id}/close",
        "/v1/hr/review-cycles/s%201/close",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .reviews()
                    .close_review_cycle("s 1", &harness::sample("HrReviewCycleStepInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/review-cycles",
        "/v1/hr/review-cycles",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .reviews()
                    .create_review_cycle(&harness::sample("HrReviewCycleInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/hr/review-cycles/{id}",
        "/v1/hr/review-cycles/s%201",
        &["version=7"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .reviews()
                    .discard_review_cycle("s 1", 7)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/review-cycles/{id}",
        "/v1/hr/review-cycles/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .reviews()
                    .get_review_cycle("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/review-subjects/{id}",
        "/v1/hr/review-subjects/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .reviews()
                    .get_review_subject("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/review-cycles",
        "/v1/hr/review-cycles",
        &["status=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .reviews()
                    .list_review_cycles()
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
        "/v1/hr/review-cycles/{id}/subjects",
        "/v1/hr/review-cycles/s%201/subjects",
        &[
            "unit_id=s 1",
            "unrated=true",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .reviews()
                    .list_review_subjects("s 1")
                    .unit_id("s 1")
                    .unrated(true)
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
        "/v1/hr/review-subjects/{id}/peers",
        "/v1/hr/review-subjects/s%201/peers",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .reviews()
                    .nominate_review_peer("s 1", &harness::sample("HrReviewPeerInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/review-cycles/{id}/open",
        "/v1/hr/review-cycles/s%201/open",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .reviews()
                    .open_review_cycle("s 1", &harness::sample("HrReviewCycleOpenInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/review-subjects/{id}/proposal",
        "/v1/hr/review-subjects/s%201/proposal",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .reviews()
                    .propose_review_rating("s 1", &harness::sample("HrReviewProposalInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/hr/review-subjects/{id}/peers/{review_id}",
        "/v1/hr/review-subjects/s%201/peers/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .reviews()
                    .remove_review_peer("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/review-cycles/{id}/calibration",
        "/v1/hr/review-cycles/s%201/calibration",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .reviews()
                    .start_review_calibration("s 1", &harness::sample("HrReviewCycleStepInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/hr/review-cycles/{id}",
        "/v1/hr/review-cycles/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .reviews()
                    .update_review_cycle("s 1", &harness::sample("HrReviewCycleInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/hr/employments/{id}/schedule",
        "/v1/hr/employments/s%201/schedule",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .schedules()
                    .assign_work_schedule("s 1", &harness::sample("HrScheduleAssignInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/work-schedules",
        "/v1/hr/work-schedules",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .schedules()
                    .create_work_schedule(&harness::sample("HrWorkScheduleInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/hr/work-schedules/{id}",
        "/v1/hr/work-schedules/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .schedules()
                    .delete_work_schedule("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/employments/{id}/schedule",
        "/v1/hr/employments/s%201/schedule",
        &["from=2026-01-02", "to=2026-01-02"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .schedules()
                    .get_employment_schedule("s 1")
                    .from(harness::date())
                    .to(harness::date())
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/work-schedule-options",
        "/v1/hr/work-schedule-options",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .schedules()
                    .list_work_schedule_options()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/work-schedules",
        "/v1/hr/work-schedules",
        &["archived=true"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .schedules()
                    .list_work_schedules()
                    .archived(true)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/hr/work-schedules/{id}",
        "/v1/hr/work-schedules/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .schedules()
                    .update_work_schedule("s 1", &harness::sample("HrWorkScheduleInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/absence-types",
        "/v1/hr/absence-types",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .settings()
                    .create_absence_type(&harness::sample("HrAbsenceTypeInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/approval-rules",
        "/v1/hr/approval-rules",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .settings()
                    .create_approval_rule(&harness::sample("HrApprovalRuleInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/document-types",
        "/v1/hr/document-types",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .settings()
                    .create_document_type(&harness::sample("HrDocumentTypeInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/movement-reasons",
        "/v1/hr/movement-reasons",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .settings()
                    .create_movement_reason(&harness::sample("HrMovementReasonInput"))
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
async fn calls_6() {
    let mut t = Contract::calls().await;
    t.call(
        "DELETE",
        "/v1/hr/approval-rules/{id}",
        "/v1/hr/approval-rules/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .settings()
                    .delete_approval_rule("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/hr/movement-reasons/{id}",
        "/v1/hr/movement-reasons/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .settings()
                    .delete_movement_reason("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/settings",
        "/v1/hr/settings",
        &[],
        &[],
        |fz| Box::pin(async move { fz.hr().settings().get_settings().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/absence-types",
        "/v1/hr/absence-types",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .settings()
                    .list_absence_types()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/approval-rules",
        "/v1/hr/approval-rules",
        &["target_kind=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .settings()
                    .list_approval_rules()
                    .target_kind("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/document-types",
        "/v1/hr/document-types",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .settings()
                    .list_document_types()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/movement-reasons",
        "/v1/hr/movement-reasons",
        &["kind=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .settings()
                    .list_movement_reasons()
                    .kind("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/hr/absence-types/{id}",
        "/v1/hr/absence-types/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .settings()
                    .update_absence_type("s 1", &harness::sample("HrAbsenceTypeInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/hr/approval-rules/{id}",
        "/v1/hr/approval-rules/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .settings()
                    .update_approval_rule("s 1", &harness::sample("HrApprovalRuleInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/hr/document-types/{id}",
        "/v1/hr/document-types/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .settings()
                    .update_document_type("s 1", &harness::sample("HrDocumentTypeInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/hr/movement-reasons/{id}",
        "/v1/hr/movement-reasons/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .settings()
                    .update_movement_reason("s 1", &harness::sample("HrMovementReasonUpdate"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/hr/settings",
        "/v1/hr/settings",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .settings()
                    .update_settings(&harness::sample("HrSettingsInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/signature-requests/{id}/cancel",
        "/v1/hr/signature-requests/s%201/cancel",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .signatures()
                    .cancel_signature_request("s 1", &harness::sample("HrSignatureCancelInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/signature-requests",
        "/v1/hr/signature-requests",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .signatures()
                    .create_signature_request(&harness::sample("HrSignatureRequestInput"))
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
        "/v1/hr/signature-requests/{id}",
        "/v1/hr/signature-requests/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .signatures()
                    .get_signature_request("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/signature-fields",
        "/v1/hr/signature-fields",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .signatures()
                    .list_signature_fields()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/signature-requests",
        "/v1/hr/signature-requests",
        &[
            "employment_id=s 1",
            "status=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .signatures()
                    .list_signature_requests()
                    .employment_id("s 1")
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
        "POST",
        "/v1/hr/ppe-deliveries/{id}/cancel",
        "/v1/hr/ppe-deliveries/s%201/cancel",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .sst()
                    .cancel_ppe_delivery("s 1", &harness::sample("HrSstCancelInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/work-accidents/{id}/cancel",
        "/v1/hr/work-accidents/s%201/cancel",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .sst()
                    .cancel_work_accident("s 1", &harness::sample("HrSstCancelInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/position-risks/{id}/end",
        "/v1/hr/position-risks/s%201/end",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .sst()
                    .end_position_risk("s 1", &harness::sample("HrPositionRiskEnd"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/work-accidents/{id}/details",
        "/v1/hr/work-accidents/s%201/details",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .sst()
                    .get_work_accident_details("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/work-accidents/{id}/issue",
        "/v1/hr/work-accidents/s%201/issue",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .sst()
                    .issue_work_accident_cat("s 1", &harness::sample("HrWorkAccidentIssueInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/position-risks",
        "/v1/hr/position-risks",
        &["position_id=s 1", "ended=true"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .sst()
                    .list_position_risks()
                    .position_id("s 1")
                    .ended(true)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/ppe-deliveries",
        "/v1/hr/ppe-deliveries",
        &["employment_id=s 1", "due_within_days=7", "closed=true"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .sst()
                    .list_ppe_deliveries()
                    .employment_id("s 1")
                    .due_within_days(7)
                    .closed(true)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/work-accidents",
        "/v1/hr/work-accidents",
        &["employment_id=s 1", "cancelled=true"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .sst()
                    .list_work_accidents()
                    .employment_id("s 1")
                    .cancelled(true)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/position-risks",
        "/v1/hr/position-risks",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .sst()
                    .record_position_risk(&harness::sample("HrPositionRiskInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/ppe-deliveries",
        "/v1/hr/ppe-deliveries",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .sst()
                    .record_ppe_delivery(&harness::sample("HrPpeDeliveryInput"))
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
        "/v1/hr/work-accidents",
        "/v1/hr/work-accidents",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .sst()
                    .record_work_accident(&harness::sample("HrWorkAccidentInput"))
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
        "/v1/hr/ppe-deliveries/{id}/return",
        "/v1/hr/ppe-deliveries/s%201/return",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .sst()
                    .return_ppe_delivery("s 1", &harness::sample("HrPpeReturnInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/hr/work-accidents/{id}/esocial",
        "/v1/hr/work-accidents/s%201/esocial",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .sst()
                    .set_work_accident_esocial(
                        "s 1",
                        &harness::sample("HrWorkAccidentEsocialInput"),
                    )
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/hr/position-risks/{id}",
        "/v1/hr/position-risks/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .sst()
                    .update_position_risk("s 1", &harness::sample("HrPositionRiskUpdate"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/terminations/{id}/cancel",
        "/v1/hr/terminations/s%201/cancel",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .terminations()
                    .cancel_termination("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/terminations/{id}/confirm",
        "/v1/hr/terminations/s%201/confirm",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .terminations()
                    .confirm_termination("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/terminations",
        "/v1/hr/terminations",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .terminations()
                    .create_termination(&harness::sample("HrTerminationInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/terminations",
        "/v1/hr/terminations",
        &[
            "employment_id=s 1",
            "status=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .terminations()
                    .list_terminations()
                    .employment_id("s 1")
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
        "POST",
        "/v1/hr/employments/{id}/hour-bank/agreements",
        "/v1/hr/employments/s%201/hour-bank/agreements",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .time()
                    .add_hour_bank_agreement("s 1", &harness::sample("HrHourBankAgreementInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/employments/{id}/hour-bank/entries",
        "/v1/hr/employments/s%201/hour-bank/entries",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .time()
                    .add_hour_bank_entry("s 1", &harness::sample("HrHourBankEntryInput"))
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
        "/v1/hr/employments/{id}/punches",
        "/v1/hr/employments/s%201/punches",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .time()
                    .add_time_punch("s 1", &harness::sample("HrTimePunchInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/time-closings",
        "/v1/hr/time-closings",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .time()
                    .close_time_sheets(&harness::sample("HrTimeClosingInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/punches/{id}/disregard",
        "/v1/hr/punches/s%201/disregard",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .time()
                    .disregard_time_punch("s 1", &harness::sample("HrTimePunchDisregardInput"))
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
async fn calls_7() {
    let mut t = Contract::calls().await;
    t.call(
        "POST",
        "/v1/hr/hour-bank/agreements/{id}/end",
        "/v1/hr/hour-bank/agreements/s%201/end",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .time()
                    .end_hour_bank_agreement("s 1", &harness::sample("HrHourBankAgreementEndInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/employments/{id}/hour-bank",
        "/v1/hr/employments/s%201/hour-bank",
        &[],
        &[],
        |fz| Box::pin(async move { fz.hr().time().get_hour_bank("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/employments/{id}/time-sheet",
        "/v1/hr/employments/s%201/time-sheet",
        &["from=2026-01-02", "to=2026-01-02"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .time()
                    .get_time_sheet("s 1")
                    .from(harness::date())
                    .to(harness::date())
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/time-imports",
        "/v1/hr/time-imports",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .time()
                    .import_time_file(&harness::sample("HrTimeImportInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/time-closings",
        "/v1/hr/time-closings",
        &["month=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .time()
                    .list_time_closings("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/time-imports",
        "/v1/hr/time-imports",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .time()
                    .list_time_imports()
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
        "/v1/hr/time-closings/{id}/reopen",
        "/v1/hr/time-closings/s%201/reopen",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .time()
                    .reopen_time_closing("s 1", &harness::sample("HrTimeClosingReopenInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/training-classes/{id}/cancel",
        "/v1/hr/training-classes/s%201/cancel",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .trainings()
                    .cancel_training_class("s 1", &harness::sample("HrTrainingClassVersionInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/training-enrollments/{id}/cancel",
        "/v1/hr/training-enrollments/s%201/cancel",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .trainings()
                    .cancel_training_enrollment("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/training-classes/{id}/complete",
        "/v1/hr/training-classes/s%201/complete",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .trainings()
                    .complete_training_class("s 1", &harness::sample("HrTrainingClassVersionInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/trainings",
        "/v1/hr/trainings",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .trainings()
                    .create_training(&harness::sample("HrTrainingInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/training-classes",
        "/v1/hr/training-classes",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .trainings()
                    .create_training_class(&harness::sample("HrTrainingClassInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/training-enrollments/{id}/certificate",
        "/v1/hr/training-enrollments/s%201/certificate",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .trainings()
                    .download_training_certificate("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/training-classes/{id}/enrollments",
        "/v1/hr/training-classes/s%201/enrollments",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .trainings()
                    .enroll_in_training("s 1", &harness::sample("HrTrainingEnrollInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/employments/{id}/trainings",
        "/v1/hr/employments/s%201/trainings",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .trainings()
                    .get_employment_trainings("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/jobs/{id}/trainings",
        "/v1/hr/jobs/s%201/trainings",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .trainings()
                    .get_job_trainings("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/trainings/{id}",
        "/v1/hr/trainings/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .trainings()
                    .get_training("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/training-classes/{id}",
        "/v1/hr/training-classes/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .trainings()
                    .get_training_class("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/hr/training-classes",
        "/v1/hr/training-classes",
        &[
            "training_id=s 1",
            "status=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .trainings()
                    .list_training_classes()
                    .training_id("s 1")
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
        "/v1/hr/training-classes/{id}/enrollments",
        "/v1/hr/training-classes/s%201/enrollments",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .trainings()
                    .list_training_enrollments("s 1")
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
        "/v1/hr/training-pending",
        "/v1/hr/training-pending",
        &[
            "unit_id=s 1",
            "status=s 1",
            "training_id=s 1",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .trainings()
                    .list_training_pending()
                    .unit_id("s 1")
                    .status("s 1")
                    .training_id("s 1")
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
        "/v1/hr/trainings",
        "/v1/hr/trainings",
        &["status=s 1", "q=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .trainings()
                    .list_trainings()
                    .status("s 1")
                    .q("s 1")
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
        "/v1/hr/jobs/{id}/trainings",
        "/v1/hr/jobs/s%201/trainings",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .trainings()
                    .set_job_trainings("s 1", &harness::sample("HrJobTrainingsInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/training-enrollments/{id}/attendance",
        "/v1/hr/training-enrollments/s%201/attendance",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .trainings()
                    .set_training_attendance("s 1", &harness::sample("HrTrainingAttendanceInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/hr/training-enrollments/{id}/certificate",
        "/v1/hr/training-enrollments/s%201/certificate",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .trainings()
                    .set_training_certificate("s 1", &harness::sample("HrTrainingCertificateInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/hr/trainings/{id}/status",
        "/v1/hr/trainings/s%201/status",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .trainings()
                    .set_training_status("s 1", &harness::sample("HrTrainingStatusInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/hr/trainings/{id}",
        "/v1/hr/trainings/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .trainings()
                    .update_training("s 1", &harness::sample("HrTrainingInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/hr/training-classes/{id}",
        "/v1/hr/training-classes/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.hr()
                    .trainings()
                    .update_training_class("s 1", &harness::sample("HrTrainingClassInput"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}
