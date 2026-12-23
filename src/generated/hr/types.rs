//! Tipos do módulo `hr`.
// Gerado por scripts/generate.ts. Não edite.

use crate::types::{Nullable, string_enum};
use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Uma ausência (atestado, licença, falta).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrAbsence {
    /// Criação (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Arquivo do comprovante. `null` = sem comprovante.
    pub document_file_id: Option<String>,
    /// Nome da pessoa do vínculo, para a fila de aprovação.
    pub employee_name: String,
    /// Vínculo.
    pub employment_id: String,
    /// Último dia (`AAAA-MM-DD`).
    pub end_date: NaiveDate,
    /// Há CID registrado (o valor só sai pela rota de saúde).
    pub has_cid: bool,
    /// Id (Snowflake).
    pub id: String,
    /// Primeiro dia (`AAAA-MM-DD`).
    pub start_date: NaiveDate,
    /// Situação da ausência (aprovação): `pending`, `approved` ou `rejected`.
    pub status: HrAbsenceStatus,
    /// Tipo de ausência.
    pub type_id: String,
    /// Nome do tipo, para exibir sem outra consulta.
    pub type_name: String,
}

string_enum! {
    /// Efeito do tipo de ausência: só documenta os valores, o fio é texto.
    pub enum HrAbsenceEffect {
        Paid = "paid",
        Unpaid = "unpaid",
        SuspendsPeriod = "suspends_period",
        InterruptsPeriod = "interrupts_period",
    }
}

/// O dado de saúde de uma ausência.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrAbsenceHealth {
    /// Ausência.
    pub absence_id: String,
    /// CID informado. `null` = sem CID.
    pub cid: Option<String>,
}

/// Uma ausência nova.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrAbsenceInput {
    /// CID do atestado (dado de saúde, gravado à parte).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cid: Option<String>,
    /// Arquivo do comprovante (enviado antes pelo upload).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_file_id: Option<String>,
    /// Vínculo. No portal Meu RH é ignorado (vale o vínculo de quem pede).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub employment_id: Option<String>,
    /// Último dia (`AAAA-MM-DD`).
    pub end_date: NaiveDate,
    /// Primeiro dia (`AAAA-MM-DD`).
    pub start_date: NaiveDate,
    /// Tipo de ausência.
    pub type_id: String,
}

impl HrAbsenceInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(end_date: NaiveDate, start_date: NaiveDate, type_id: impl Into<String>) -> Self {
        Self {
            end_date,
            start_date,
            type_id: type_id.into(),
            cid: None,
            document_file_id: None,
            employment_id: None,
        }
    }

    /// Preenche `cid`.
    #[must_use]
    #[inline]
    pub fn cid(mut self, cid: impl Into<String>) -> Self {
        self.cid = Some(cid.into());
        self
    }

    /// Preenche `document_file_id`.
    #[must_use]
    #[inline]
    pub fn document_file_id(mut self, document_file_id: impl Into<String>) -> Self {
        self.document_file_id = Some(document_file_id.into());
        self
    }

    /// Preenche `employment_id`.
    #[must_use]
    #[inline]
    pub fn employment_id(mut self, employment_id: impl Into<String>) -> Self {
        self.employment_id = Some(employment_id.into());
        self
    }
}

/// Absenteísmo de um mês ou do período, em dias úteis de pessoa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrAbsenceLine {
    /// Dias úteis em ausência aprovada.
    pub absent_days: i32,
    /// Dias úteis esperados: segunda a sexta com o vínculo em vigor, fora
    /// feriado e férias aprovadas.
    pub expected_days: i32,
    /// `AAAA-MM`; `null` na linha do período.
    pub month: Option<String>,
    /// Ausentes / esperados × 100, 2 casas; `null` sem dia esperado.
    #[serde(default, with = "crate::wire::exact")]
    pub rate: Option<Decimal>,
}

string_enum! {
    /// Situação da ausência: só documenta os valores, o fio é texto.
    pub enum HrAbsenceStatus {
        Pending = "pending",
        Approved = "approved",
        Rejected = "rejected",
    }
}

/// Um tipo de ausência.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrAbsenceType {
    /// Disponível para novas ausências.
    pub active: bool,
    /// `paid`, `unpaid`, `suspends_period` ou `interrupts_period`.
    pub effect: HrAbsenceEffect,
    /// Código do eSocial. `null` = sem código.
    pub esocial_code: Option<String>,
    /// Id (Snowflake).
    pub id: String,
    /// É ausência médica (atestado).
    pub is_medical: bool,
    /// Nome.
    pub name: String,
    /// Exige comprovante.
    pub requires_document: bool,
}

/// Um tipo de ausência (criação ou edição, o registro inteiro).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrAbsenceTypeInput {
    /// Disponível para novas ausências. Ausente = `true`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    /// `paid`, `unpaid`, `suspends_period` ou `interrupts_period`.
    pub effect: HrAbsenceEffect,
    /// Código do eSocial.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub esocial_code: Option<String>,
    /// É ausência médica (atestado).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_medical: Option<bool>,
    /// Nome.
    pub name: String,
    /// Exige comprovante.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requires_document: Option<bool>,
}

impl HrAbsenceTypeInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(effect: HrAbsenceEffect, name: impl Into<String>) -> Self {
        Self {
            effect,
            name: name.into(),
            active: None,
            esocial_code: None,
            is_medical: None,
            requires_document: None,
        }
    }

    /// Preenche `active`.
    #[must_use]
    #[inline]
    pub fn active(mut self, active: bool) -> Self {
        self.active = Some(active);
        self
    }

    /// Preenche `esocial_code`.
    #[must_use]
    #[inline]
    pub fn esocial_code(mut self, esocial_code: impl Into<String>) -> Self {
        self.esocial_code = Some(esocial_code.into());
        self
    }

    /// Preenche `is_medical`.
    #[must_use]
    #[inline]
    pub fn is_medical(mut self, is_medical: bool) -> Self {
        self.is_medical = Some(is_medical);
        self
    }

    /// Preenche `requires_document`.
    #[must_use]
    #[inline]
    pub fn requires_document(mut self, requires_document: bool) -> Self {
        self.requires_document = Some(requires_document);
        self
    }
}

/// Os tipos de ausência.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrAbsenceTypes {
    /// Os tipos.
    pub items: Vec<HrAbsenceType>,
}

/// Página de ausências.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrAbsencesPage {
    /// As ausências da página.
    pub items: Vec<HrAbsence>,
    /// Cursor da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for HrAbsencesPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for HrAbsencesPage {
    type Item = HrAbsence;
    fn into_items(self) -> Vec<HrAbsence> {
        self.items
    }
}

/// Absenteísmo (`hr.ferias.periodo.read`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrAbsenteeism {
    /// Um por mês, em ordem.
    pub months: Vec<HrAbsenceLine>,
    /// O período inteiro.
    pub period: Option<HrAbsenceLine>,
}

/// O que a concessão de acesso fez.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrAccessGranted {
    /// Para onde o convite foi, normalizado. `null` sem convite.
    pub email: Option<String>,
    /// O vínculo, já ligado ao membro (`member_id`).
    pub employment: HrEmployment,
    /// Validade do link do convite, em segundos. `null` sem convite.
    #[serde(default, with = "crate::wire::exact")]
    pub expires_in_seconds: Option<i64>,
    /// `true` = o convite foi para `email`; `false` = a pessoa já tinha login
    /// e só ficou ligada ao colaborador.
    pub invited: bool,
}

string_enum! {
    /// Tipo da CAT: só documenta os valores, o fio é texto.
    pub enum HrAccidentCatType {
        Initial = "initial",
        Reopening = "reopening",
        Death = "death",
    }
}

string_enum! {
    /// Tipo de acidente de trabalho: só documenta os valores, o fio é texto.
    pub enum HrAccidentKind {
        Typical = "typical",
        Commute = "commute",
        OccupationalDisease = "occupational_disease",
    }
}

string_enum! {
    /// Tipo de local do acidente: só documenta os valores, o fio é texto.
    pub enum HrAccidentLocationKind {
        Employer = "employer",
        ThirdParty = "third_party",
        PublicRoad = "public_road",
        Rural = "rural",
        Other = "other",
    }
}

string_enum! {
    /// Situação do acidente de trabalho: só documenta os valores, o fio é texto.
    pub enum HrAccidentStatus {
        Recorded = "recorded",
        Issued = "issued",
        Cancelled = "cancelled",
    }
}

/// Uma admissão (criação do rascunho ou edição). A edição manda o registro
/// inteiro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrAdmissionInput {
    /// Data de admissão (`AAAA-MM-DD`), obrigatória: o serviço não assume
    /// o dia de hoje.
    pub admission_date: NaiveDate,
    /// Centro de custo do Pay.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost_center_id: Option<String>,
    /// Moeda (ISO 4217). Vazio = `BRL`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Cargo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub job_id: Option<String>,
    /// `clt`, `intern`, `apprentice`, `temporary`, `contractor`,
    /// `self_employed`, `partner` ou `director`.
    pub kind: HrEmploymentKind,
    /// Membro do IAM, quando a pessoa já tem acesso. Vazio = sem acesso.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub member_id: Option<String>,
    /// Justificativa do salário fora da faixa (vira aprovação).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub out_of_range_reason: Option<String>,
    /// Pessoa do cadastro que está sendo admitida.
    pub person_id: String,
    /// Posição. Vazio = posição criada sozinha a partir de `job_id` e `unit_id`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position_id: Option<String>,
    /// Matrícula. Vazio = numeração automática da organização.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub registration_number: Option<String>,
    /// Salário (decimal em texto).
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub salary_amount: Option<Decimal>,
    /// `monthly`, `hourly` ou `daily`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub salary_basis: Option<HrSalaryBasis>,
    /// Unidade do IAM.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit_id: Option<String>,
    /// Na edição, a versão lida (velha = `409`). Ignorada na criação.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub version: Option<i64>,
    /// Carga horária semanal (decimal em texto).
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub workload_hours_week: Option<Decimal>,
}

impl HrAdmissionInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        admission_date: NaiveDate,
        kind: HrEmploymentKind,
        person_id: impl Into<String>,
    ) -> Self {
        Self {
            admission_date,
            kind,
            person_id: person_id.into(),
            cost_center_id: None,
            currency: None,
            job_id: None,
            member_id: None,
            out_of_range_reason: None,
            position_id: None,
            registration_number: None,
            salary_amount: None,
            salary_basis: None,
            unit_id: None,
            version: None,
            workload_hours_week: None,
        }
    }

    /// Preenche `cost_center_id`.
    #[must_use]
    #[inline]
    pub fn cost_center_id(mut self, cost_center_id: impl Into<String>) -> Self {
        self.cost_center_id = Some(cost_center_id.into());
        self
    }

    /// Preenche `currency`.
    #[must_use]
    #[inline]
    pub fn currency(mut self, currency: impl Into<String>) -> Self {
        self.currency = Some(currency.into());
        self
    }

    /// Preenche `job_id`.
    #[must_use]
    #[inline]
    pub fn job_id(mut self, job_id: impl Into<String>) -> Self {
        self.job_id = Some(job_id.into());
        self
    }

    /// Preenche `member_id`.
    #[must_use]
    #[inline]
    pub fn member_id(mut self, member_id: impl Into<String>) -> Self {
        self.member_id = Some(member_id.into());
        self
    }

    /// Preenche `out_of_range_reason`.
    #[must_use]
    #[inline]
    pub fn out_of_range_reason(mut self, out_of_range_reason: impl Into<String>) -> Self {
        self.out_of_range_reason = Some(out_of_range_reason.into());
        self
    }

    /// Preenche `position_id`.
    #[must_use]
    #[inline]
    pub fn position_id(mut self, position_id: impl Into<String>) -> Self {
        self.position_id = Some(position_id.into());
        self
    }

    /// Preenche `registration_number`.
    #[must_use]
    #[inline]
    pub fn registration_number(mut self, registration_number: impl Into<String>) -> Self {
        self.registration_number = Some(registration_number.into());
        self
    }

    /// Preenche `salary_amount`.
    #[must_use]
    #[inline]
    pub fn salary_amount(mut self, salary_amount: Decimal) -> Self {
        self.salary_amount = Some(salary_amount);
        self
    }

    /// Preenche `salary_basis`.
    #[must_use]
    #[inline]
    pub fn salary_basis(mut self, salary_basis: HrSalaryBasis) -> Self {
        self.salary_basis = Some(salary_basis);
        self
    }

    /// Preenche `unit_id`.
    #[must_use]
    #[inline]
    pub fn unit_id(mut self, unit_id: impl Into<String>) -> Self {
        self.unit_id = Some(unit_id.into());
        self
    }

    /// Preenche `version`.
    #[must_use]
    #[inline]
    pub fn version(mut self, version: i64) -> Self {
        self.version = Some(version);
        self
    }

    /// Preenche `workload_hours_week`.
    #[must_use]
    #[inline]
    pub fn workload_hours_week(mut self, workload_hours_week: Decimal) -> Self {
        self.workload_hours_week = Some(workload_hours_week);
        self
    }
}

/// Uma candidatura.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrApplication {
    /// Verdadeiro quando o cartão já está no quadro.
    pub card_placed: bool,
    /// Quando foi cadastrada (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Quem cadastrou.
    pub created_by_member_id: String,
    /// A admissão aberta pela contratação; ausente antes dela.
    pub employment_id: Option<String>,
    /// Id.
    pub id: String,
    /// Verdadeiro enquanto o último movimento espera a confirmação do quadro.
    pub move_pending: bool,
    /// Anotação do recrutador.
    pub notes: String,
    /// Vaga.
    pub opening_id: String,
    /// Situação da vaga.
    pub opening_status: HrJobOpeningStatus,
    /// Título da vaga.
    pub opening_title: String,
    /// A pessoa do cadastro.
    pub person_id: String,
    /// Nome da pessoa; vazio quando o cadastro não devolve.
    pub person_name: String,
    /// Link do currículo ou perfil.
    pub profile_url: String,
    /// Motivo de quem não seguiu; ausente nos demais.
    pub reason_id: Option<String>,
    /// Texto do motivo.
    pub reason_label: String,
    /// Explicação por escrito do motivo.
    pub reason_text: String,
    /// `referral`, `career_site`, `job_board`, `agency`, `internal` ou `other`.
    pub source: HrApplicationSource,
    /// Desde quando está na etapa (RFC 3339).
    pub stage_entered_at: DateTime<Utc>,
    /// Etapa em que está.
    pub stage_id: String,
    /// `open`, `won` ou `lost`.
    pub stage_kind: HrRecruitmentStageKind,
    /// Nome da etapa.
    pub stage_name: String,
    /// `active`, `hired` ou `rejected`.
    pub status: HrApplicationStatus,
    /// Versão para a gravação otimista.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

/// Contratar: o que a admissão em rascunho precisa e a vaga não sabe.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrApplicationHireInput {
    /// Data de admissão (`AAAA-MM-DD`).
    pub admission_date: NaiveDate,
    /// Moeda (ISO 4217). Vazio = `BRL`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// `clt`, `intern`, `apprentice`, `temporary`, `contractor`,
    /// `self_employed`, `partner` ou `director`.
    pub kind: HrEmploymentKind,
    /// Justificativa do salário fora da faixa (vira aprovação na admissão).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub out_of_range_reason: Option<String>,
    /// Matrícula. Vazio = numeração automática da organização.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub registration_number: Option<String>,
    /// Salário (decimal em texto).
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub salary_amount: Option<Decimal>,
    /// `monthly`, `hourly` ou `daily`. Vazio = `monthly`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub salary_basis: Option<HrSalaryBasis>,
    /// A versão lida da candidatura. Velha = `409`.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
    /// Carga horária semanal (decimal em texto). Vazio = a da posição.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub workload_hours_week: Option<Decimal>,
}

impl HrApplicationHireInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(admission_date: NaiveDate, kind: HrEmploymentKind, version: i64) -> Self {
        Self {
            admission_date,
            kind,
            version,
            currency: None,
            out_of_range_reason: None,
            registration_number: None,
            salary_amount: None,
            salary_basis: None,
            workload_hours_week: None,
        }
    }

    /// Preenche `currency`.
    #[must_use]
    #[inline]
    pub fn currency(mut self, currency: impl Into<String>) -> Self {
        self.currency = Some(currency.into());
        self
    }

    /// Preenche `out_of_range_reason`.
    #[must_use]
    #[inline]
    pub fn out_of_range_reason(mut self, out_of_range_reason: impl Into<String>) -> Self {
        self.out_of_range_reason = Some(out_of_range_reason.into());
        self
    }

    /// Preenche `registration_number`.
    #[must_use]
    #[inline]
    pub fn registration_number(mut self, registration_number: impl Into<String>) -> Self {
        self.registration_number = Some(registration_number.into());
        self
    }

    /// Preenche `salary_amount`.
    #[must_use]
    #[inline]
    pub fn salary_amount(mut self, salary_amount: Decimal) -> Self {
        self.salary_amount = Some(salary_amount);
        self
    }

    /// Preenche `salary_basis`.
    #[must_use]
    #[inline]
    pub fn salary_basis(mut self, salary_basis: HrSalaryBasis) -> Self {
        self.salary_basis = Some(salary_basis);
        self
    }

    /// Preenche `workload_hours_week`.
    #[must_use]
    #[inline]
    pub fn workload_hours_week(mut self, workload_hours_week: Decimal) -> Self {
        self.workload_hours_week = Some(workload_hours_week);
        self
    }
}

/// Uma candidatura a gravar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct HrApplicationInput {
    /// Anotação do recrutador (até 2000 caracteres). Não sai em evento.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// A pessoa do cadastro. Só na criação; ignorada na edição.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub person_id: Option<String>,
    /// Link do currículo ou perfil, `http` ou `https` (até 300 caracteres).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile_url: Option<String>,
    /// `referral`, `career_site`, `job_board`, `agency`, `internal` ou
    /// `other`. Ausente = `other`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<HrApplicationSource>,
    /// Na edição, a versão lida (velha = `409`). Ignorada na criação.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub version: Option<i64>,
}

impl HrApplicationInput {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            notes: None,
            person_id: None,
            profile_url: None,
            source: None,
            version: None,
        }
    }

    /// Preenche `notes`.
    #[must_use]
    #[inline]
    pub fn notes(mut self, notes: impl Into<String>) -> Self {
        self.notes = Some(notes.into());
        self
    }

    /// Preenche `person_id`.
    #[must_use]
    #[inline]
    pub fn person_id(mut self, person_id: impl Into<String>) -> Self {
        self.person_id = Some(person_id.into());
        self
    }

    /// Preenche `profile_url`.
    #[must_use]
    #[inline]
    pub fn profile_url(mut self, profile_url: impl Into<String>) -> Self {
        self.profile_url = Some(profile_url.into());
        self
    }

    /// Preenche `source`.
    #[must_use]
    #[inline]
    pub fn source(mut self, source: HrApplicationSource) -> Self {
        self.source = Some(source);
        self
    }

    /// Preenche `version`.
    #[must_use]
    #[inline]
    pub fn version(mut self, version: i64) -> Self {
        self.version = Some(version);
        self
    }
}

/// Um movimento de uma candidatura.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrApplicationMove {
    /// Quem moveu; ausente quando foi o sistema.
    pub actor_member_id: Option<String>,
    /// Quando (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Verdadeiro quando a troca foi feita na tela do quadro.
    pub from_board: bool,
    /// Etapa de onde saiu.
    pub from_stage_name: String,
    /// Id.
    pub id: String,
    /// Motivo escolhido.
    pub reason_label: String,
    /// Explicação por escrito do motivo.
    pub reason_text: String,
    /// Por que o quadro recusou.
    pub refusal: String,
    /// `pending` (esperando o quadro), `applied` ou `refused`.
    pub status: HrApplicationMoveStatus,
    /// `open`, `won` ou `lost`.
    pub to_kind: HrRecruitmentStageKind,
    /// Etapa para onde foi.
    pub to_stage_name: String,
}

/// Mover a candidatura de etapa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrApplicationMoveInput {
    /// O motivo, obrigatório na etapa de quem não seguiu. Nas demais não se
    /// guarda.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub reason_id: Nullable<String>,
    /// A explicação (até 500 caracteres), obrigatória quando o motivo pede.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason_text: Option<String>,
    /// A etapa de destino, em andamento ou de quem não seguiu.
    pub stage_id: String,
    /// A versão lida. Velha = `409`.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

impl HrApplicationMoveInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(stage_id: impl Into<String>, version: i64) -> Self {
        Self {
            stage_id: stage_id.into(),
            version,
            reason_id: Nullable::Absent,
            reason_text: None,
        }
    }

    /// Preenche `reason_id`.
    #[must_use]
    #[inline]
    pub fn reason_id(mut self, reason_id: impl Into<Nullable<String>>) -> Self {
        self.reason_id = reason_id.into();
        self
    }

    /// Preenche `reason_text`.
    #[must_use]
    #[inline]
    pub fn reason_text(mut self, reason_text: impl Into<String>) -> Self {
        self.reason_text = Some(reason_text.into());
        self
    }
}

string_enum! {
    /// Situação de uma mudança de etapa da candidatura: só documenta os valores, o fio é texto.
    pub enum HrApplicationMoveStatus {
        Pending = "pending",
        Applied = "applied",
        Refused = "refused",
    }
}

/// O histórico de uma candidatura.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrApplicationMoves {
    /// Os movimentos, do mais novo para o mais antigo (até 200).
    pub items: Vec<HrApplicationMove>,
}

string_enum! {
    /// Origem da candidatura: só documenta os valores, o fio é texto.
    pub enum HrApplicationSource {
        Referral = "referral",
        CareerSite = "career_site",
        JobBoard = "job_board",
        Agency = "agency",
        Internal = "internal",
        Other = "other",
    }
}

string_enum! {
    /// Situação da candidatura: só documenta os valores, o fio é texto.
    pub enum HrApplicationStatus {
        Active = "active",
        Hired = "hired",
        Rejected = "rejected",
    }
}

/// Página de candidaturas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrApplicationsPage {
    /// As candidaturas, da mais antiga para a mais nova.
    pub items: Vec<HrApplication>,
    /// Cursor da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for HrApplicationsPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for HrApplicationsPage {
    type Item = HrApplication;
    fn into_items(self) -> Vec<HrApplication> {
        self.items
    }
}

/// Uma regra de aprovação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrApprovalRule {
    /// `manager`, `role` ou `manager_then_role`.
    pub approver: HrApprover,
    /// Id (Snowflake).
    pub id: String,
    /// Aumento acima deste percentual exige aprovação (decimal em texto).
    /// `null` = qualquer aumento.
    #[serde(default, with = "crate::wire::exact")]
    pub min_raise_percent: Option<Decimal>,
    /// Tipo de movimentação a que se aplica. `null` = todos.
    pub movement_kind: Option<HrMovementKind>,
    /// Exige aprovação só quando o salário fica fora da faixa.
    pub only_out_of_range: bool,
    /// Cargo de acesso aprovador, quando `approver` usa `role`. `null` = sem.
    pub role_name: Option<String>,
    /// `movement`, `vacation`, `absence` ou `admission`.
    pub target_kind: HrApprovalTarget,
}

/// Uma regra de aprovação (criação ou edição, o registro inteiro).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrApprovalRuleInput {
    /// `manager`, `role` ou `manager_then_role`.
    pub approver: HrApprover,
    /// Aumento acima deste percentual exige aprovação (decimal em texto).
    /// Vazio = qualquer aumento.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub min_raise_percent: Option<Decimal>,
    /// Tipo de movimentação a que se aplica. Vazio = todos.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub movement_kind: Option<HrMovementKind>,
    /// Exige aprovação só quando o salário fica fora da faixa.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub only_out_of_range: Option<bool>,
    /// Cargo de acesso aprovador, quando `approver` usa `role`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role_name: Option<String>,
    /// `movement`, `vacation`, `absence` ou `admission`.
    pub target_kind: HrApprovalTarget,
}

impl HrApprovalRuleInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(approver: HrApprover, target_kind: HrApprovalTarget) -> Self {
        Self {
            approver,
            target_kind,
            min_raise_percent: None,
            movement_kind: None,
            only_out_of_range: None,
            role_name: None,
        }
    }

    /// Preenche `min_raise_percent`.
    #[must_use]
    #[inline]
    pub fn min_raise_percent(mut self, min_raise_percent: Decimal) -> Self {
        self.min_raise_percent = Some(min_raise_percent);
        self
    }

    /// Preenche `movement_kind`.
    #[must_use]
    #[inline]
    pub fn movement_kind(mut self, movement_kind: HrMovementKind) -> Self {
        self.movement_kind = Some(movement_kind);
        self
    }

    /// Preenche `only_out_of_range`.
    #[must_use]
    #[inline]
    pub fn only_out_of_range(mut self, only_out_of_range: bool) -> Self {
        self.only_out_of_range = Some(only_out_of_range);
        self
    }

    /// Preenche `role_name`.
    #[must_use]
    #[inline]
    pub fn role_name(mut self, role_name: impl Into<String>) -> Self {
        self.role_name = Some(role_name.into());
        self
    }
}

/// As regras de aprovação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrApprovalRules {
    /// As regras.
    pub items: Vec<HrApprovalRule>,
}

string_enum! {
    /// O que uma regra de aprovação cobre: só documenta os valores, o fio é texto.
    pub enum HrApprovalTarget {
        Movement = "movement",
        Vacation = "vacation",
        Absence = "absence",
        Admission = "admission",
    }
}

string_enum! {
    /// Quem aprova numa regra de aprovação: só documenta os valores, o fio é texto.
    pub enum HrApprover {
        Manager = "manager",
        Role = "role",
        ManagerThenRole = "manager_then_role",
    }
}

/// Conta bancária do vínculo (dado sensível).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrBankAccount {
    /// Número da conta com dígito.
    pub account: String,
    /// `checking`, `savings`, `salary` ou `payment` (conta de pagamento).
    pub account_type: HrBankAccountType,
    /// Código do banco (COMPE).
    pub bank_code: String,
    /// Agência.
    pub branch: String,
    /// Vínculo.
    pub employment_id: String,
    /// Chave Pix.
    pub pix_key: String,
    /// `false` = nenhuma conta cadastrada ainda (os demais campos vêm vazios).
    pub present: bool,
}

/// Conta bancária (o registro inteiro).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct HrBankAccountInput {
    /// Número da conta com dígito.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    /// `checking`, `savings`, `salary` ou `payment` (conta de pagamento).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account_type: Option<HrBankAccountType>,
    /// Código do banco (COMPE).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bank_code: Option<String>,
    /// Agência.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
    /// Chave Pix.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pix_key: Option<String>,
}

impl HrBankAccountInput {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            account: None,
            account_type: None,
            bank_code: None,
            branch: None,
            pix_key: None,
        }
    }

    /// Preenche `account`.
    #[must_use]
    #[inline]
    pub fn account(mut self, account: impl Into<String>) -> Self {
        self.account = Some(account.into());
        self
    }

    /// Preenche `account_type`.
    #[must_use]
    #[inline]
    pub fn account_type(mut self, account_type: HrBankAccountType) -> Self {
        self.account_type = Some(account_type);
        self
    }

    /// Preenche `bank_code`.
    #[must_use]
    #[inline]
    pub fn bank_code(mut self, bank_code: impl Into<String>) -> Self {
        self.bank_code = Some(bank_code.into());
        self
    }

    /// Preenche `branch`.
    #[must_use]
    #[inline]
    pub fn branch(mut self, branch: impl Into<String>) -> Self {
        self.branch = Some(branch.into());
        self
    }

    /// Preenche `pix_key`.
    #[must_use]
    #[inline]
    pub fn pix_key(mut self, pix_key: impl Into<String>) -> Self {
        self.pix_key = Some(pix_key.into());
        self
    }
}

string_enum! {
    /// Tipo de conta bancária do colaborador: só documenta os valores, o fio é texto.
    pub enum HrBankAccountType {
        Checking = "checking",
        Savings = "savings",
        Salary = "salary",
        Payment = "payment",
    }
}

string_enum! {
    /// Regra do reajuste em lote: só documenta os valores, o fio é texto.
    pub enum HrBatchRule {
        Percent = "percent",
        Amount = "amount",
    }
}

string_enum! {
    /// Por que um vínculo fica de fora do lote: só documenta os valores, o fio é texto.
    pub enum HrBatchSkipReason {
        Excluded = "excluded",
        OwnEmployment = "own_employment",
        LaterSalaryChange = "later_salary_change",
        SalaryChanged = "salary_changed",
        NotActive = "not_active",
    }
}

string_enum! {
    /// Situação do lote de reajuste: só documenta os valores, o fio é texto.
    pub enum HrBatchStatus {
        Draft = "draft",
        PendingApproval = "pending_approval",
        Approved = "approved",
        Rejected = "rejected",
        Cancelled = "cancelled",
    }
}

/// O cancelamento de uma adesão que ainda não começou.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrBenefitCancelInput {
    /// A versão lida.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

impl HrBenefitCancelInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(version: i64) -> Self {
        Self { version }
    }
}

string_enum! {
    /// Regra de desconto do benefício: só documenta os valores, o fio é texto.
    pub enum HrBenefitDiscountRule {
        None = "none",
        Fixed = "fixed",
        SalaryPercent = "salary_percent",
        CostPercent = "cost_percent",
    }
}

/// O fim de uma adesão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrBenefitEndInput {
    /// O último dia coberto (`AAAA-MM-DD`): não antes do início, até 90 dias
    /// atrás e um ano à frente.
    pub ends_on: NaiveDate,
    /// A versão lida.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

impl HrBenefitEndInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(ends_on: NaiveDate, version: i64) -> Self {
        Self { ends_on, version }
    }
}

/// Uma adesão de um vínculo a um plano.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrBenefitEnrollment {
    /// Quando (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Membro que aderiu.
    pub created_by: String,
    /// Os dependentes incluídos.
    pub dependent_ids: Vec<String>,
    /// O vínculo.
    pub employment_id: String,
    /// Último dia coberto; `null` sem fim marcado.
    pub ends_on: Option<NaiveDate>,
    /// Id (Snowflake).
    pub id: String,
    /// Tipo do plano.
    pub kind: HrBenefitKind,
    /// Observação.
    pub note: String,
    /// O plano.
    pub plan_id: String,
    /// Nome do plano.
    pub plan_name: String,
    /// Matrícula do vínculo.
    pub registration_number: String,
    /// Primeiro dia coberto (`AAAA-MM-DD`).
    pub starts_on: NaiveDate,
    /// `active`, `ended` ou `cancelled`.
    pub status: HrBenefitEnrollmentStatus,
    /// Versão, para terminar e cancelar.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

/// Uma adesão nova.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrBenefitEnrollmentInput {
    /// Dependentes do próprio vínculo (até 20; pede a leitura de dependentes).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dependent_ids: Option<Vec<String>>,
    /// O vínculo.
    pub employment_id: String,
    /// Observação (até 2000).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// O plano.
    pub plan_id: String,
    /// Primeiro dia coberto (`AAAA-MM-DD`): até 90 dias atrás e um ano à
    /// frente, nunca antes da admissão.
    pub starts_on: NaiveDate,
}

impl HrBenefitEnrollmentInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        employment_id: impl Into<String>,
        plan_id: impl Into<String>,
        starts_on: NaiveDate,
    ) -> Self {
        Self {
            employment_id: employment_id.into(),
            plan_id: plan_id.into(),
            starts_on,
            dependent_ids: None,
            note: None,
        }
    }

    /// Preenche `dependent_ids`.
    #[must_use]
    #[inline]
    pub fn dependent_ids(
        mut self,
        dependent_ids: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.dependent_ids = Some(dependent_ids.into_iter().map(Into::into).collect());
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
    /// Situação da adesão ao benefício: só documenta os valores, o fio é texto.
    pub enum HrBenefitEnrollmentStatus {
        Active = "active",
        Ended = "ended",
        Cancelled = "cancelled",
    }
}

/// Página de adesões.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrBenefitEnrollmentsPage {
    /// Da mais nova para a mais velha.
    pub items: Vec<HrBenefitEnrollment>,
    /// Cursor da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for HrBenefitEnrollmentsPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for HrBenefitEnrollmentsPage {
    type Item = HrBenefitEnrollment;
    fn into_items(self) -> Vec<HrBenefitEnrollment> {
        self.items
    }
}

string_enum! {
    /// Tipo de benefício: só documenta os valores, o fio é texto.
    pub enum HrBenefitKind {
        Transport = "transport",
        Meal = "meal",
        Food = "food",
        Health = "health",
        Dental = "dental",
        LifeInsurance = "life_insurance",
        Other = "other",
    }
}

/// A conta do mês da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrBenefitMonth {
    /// Uma linha por adesão que cobre algum dia do mês, por matrícula.
    pub lines: Vec<HrBenefitMonthLine>,
    /// O mês (`AAAA-MM`).
    pub month: String,
    /// Totais por moeda.
    pub totals: Vec<HrBenefitMonthTotal>,
    /// Havia mais de 5000 adesões no mês: a lista está cortada.
    pub truncated: bool,
}

/// Uma adesão no mês, proporcional aos dias cobertos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrBenefitMonthLine {
    /// Custo total (titular e dependentes), proporcional (decimal).
    #[serde(with = "crate::wire::exact")]
    pub cost: Decimal,
    /// Moeda.
    pub currency: String,
    /// Dias cobertos no mês.
    pub days: i32,
    /// Dependentes na adesão.
    pub dependents: i32,
    /// O que o colaborador paga, proporcional e com os tetos (decimal).
    #[serde(with = "crate::wire::exact")]
    pub discount: Decimal,
    /// O que fica para a empresa (decimal).
    #[serde(with = "crate::wire::exact")]
    pub employer: Decimal,
    /// O vínculo.
    pub employment_id: String,
    /// A adesão.
    pub enrollment_id: String,
    /// Tipo do plano.
    pub kind: HrBenefitKind,
    /// Dias do mês.
    pub month_days: i32,
    /// O plano.
    pub plan_id: String,
    /// Nome do plano.
    pub plan_name: String,
    /// Matrícula.
    pub registration_number: String,
}

/// Os totais do mês numa moeda.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrBenefitMonthTotal {
    /// Soma dos custos.
    #[serde(with = "crate::wire::exact")]
    pub cost: Decimal,
    /// Moeda.
    pub currency: String,
    /// Soma dos descontos.
    #[serde(with = "crate::wire::exact")]
    pub discount: Decimal,
    /// Soma do que fica para a empresa.
    #[serde(with = "crate::wire::exact")]
    pub employer: Decimal,
}

/// Um plano de benefício. Valores por mês, cheios.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrBenefitPlan {
    /// Adesões ativas. Com uma ou mais, o tipo e a moeda não mudam.
    pub active_enrollments: i32,
    /// Arquivado: fora do catálogo, sem adesão nova.
    pub archived: bool,
    /// Moeda (ISO 4217).
    pub currency: String,
    /// Custo de cada dependente por mês (só saúde, odonto e seguro de vida).
    #[serde(with = "crate::wire::exact")]
    pub dependent_cost: Decimal,
    /// `none`, `fixed`, `salary_percent` ou `cost_percent`.
    pub discount_rule: HrBenefitDiscountRule,
    /// O valor fixo ou o percentual (0 a 100) do desconto.
    #[serde(with = "crate::wire::exact")]
    pub discount_value: Decimal,
    /// Custo do titular por mês (decimal com 4 casas).
    #[serde(with = "crate::wire::exact")]
    pub holder_cost: Decimal,
    /// Id (Snowflake).
    pub id: String,
    /// `transport`, `meal`, `food`, `health`, `dental`, `life_insurance` ou
    /// `other`.
    pub kind: HrBenefitKind,
    /// Nome (ex.: "Unimed Nacional").
    pub name: String,
    /// Operadora ou fornecedor; vazio quando não informado.
    pub provider: String,
    /// Versão, para alterar.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

/// Um plano novo ou alterado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrBenefitPlanInput {
    /// Moeda (ISO 4217); vazio é BRL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Custo de cada dependente por mês; só saúde, odonto e seguro de vida.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub dependent_cost: Option<Decimal>,
    /// `none`, `fixed`, `salary_percent` ou `cost_percent`.
    pub discount_rule: HrBenefitDiscountRule,
    /// O valor fixo ou o percentual (0 a 100); vazio com `none`.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub discount_value: Option<Decimal>,
    /// Custo do titular por mês (decimal, até duas casas, até 1.000.000).
    #[serde(with = "crate::wire::exact")]
    pub holder_cost: Decimal,
    /// `transport`, `meal`, `food`, `health`, `dental`, `life_insurance` ou
    /// `other`.
    pub kind: HrBenefitKind,
    /// Nome (1 a 120), único entre os planos vivos.
    pub name: String,
    /// Operadora ou fornecedor (até 120).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    /// A versão lida, na alteração.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub version: Option<i64>,
}

impl HrBenefitPlanInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        discount_rule: HrBenefitDiscountRule,
        holder_cost: Decimal,
        kind: HrBenefitKind,
        name: impl Into<String>,
    ) -> Self {
        Self {
            discount_rule,
            holder_cost,
            kind,
            name: name.into(),
            currency: None,
            dependent_cost: None,
            discount_value: None,
            provider: None,
            version: None,
        }
    }

    /// Preenche `currency`.
    #[must_use]
    #[inline]
    pub fn currency(mut self, currency: impl Into<String>) -> Self {
        self.currency = Some(currency.into());
        self
    }

    /// Preenche `dependent_cost`.
    #[must_use]
    #[inline]
    pub fn dependent_cost(mut self, dependent_cost: Decimal) -> Self {
        self.dependent_cost = Some(dependent_cost);
        self
    }

    /// Preenche `discount_value`.
    #[must_use]
    #[inline]
    pub fn discount_value(mut self, discount_value: Decimal) -> Self {
        self.discount_value = Some(discount_value);
        self
    }

    /// Preenche `provider`.
    #[must_use]
    #[inline]
    pub fn provider(mut self, provider: impl Into<String>) -> Self {
        self.provider = Some(provider.into());
        self
    }

    /// Preenche `version`.
    #[must_use]
    #[inline]
    pub fn version(mut self, version: i64) -> Self {
        self.version = Some(version);
        self
    }
}

/// Os planos da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrBenefitPlans {
    /// Por tipo e nome; os arquivados no fim.
    pub items: Vec<HrBenefitPlan>,
}

/// A matriz de carreira de uma família.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrCareerMatrix {
    /// As competências pedidas por algum cargo da família, por nome.
    pub competencies: Vec<HrCompetency>,
    /// Família.
    pub family_id: String,
    /// Nome da família.
    pub family_name: String,
    /// Os cargos ativos, do grau mais baixo ao mais alto.
    pub jobs: Vec<HrMatrixJob>,
}

/// O checklist do vínculo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrChecklist {
    /// Etapas: admissão, integração e desligamento, cada finalidade pelo prazo.
    pub steps: Vec<HrChecklistStep>,
}

string_enum! {
    /// Fase do checklist: só documenta os valores, o fio é texto.
    pub enum HrChecklistPurpose {
        Admission = "admission",
        Onboarding = "onboarding",
        Termination = "termination",
    }
}

string_enum! {
    /// Responsável por um passo do checklist: só documenta os valores, o fio é texto.
    pub enum HrChecklistResponsible {
        Hr = "hr",
        Manager = "manager",
        Employee = "employee",
        It = "it",
        Role = "role",
    }
}

/// Uma etapa do checklist do vínculo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrChecklistStep {
    /// Quando a tarefa foi concluída ou cancelada (RFC 3339). `null` = aberta.
    pub done_at: Option<DateTime<Utc>>,
    /// Prazo (`AAAA-MM-DD`).
    pub due_date: NaiveDate,
    /// Id (Snowflake).
    pub id: String,
    /// `admission`, `onboarding` ou `termination`.
    pub purpose: HrChecklistPurpose,
    /// `hr`, `manager`, `employee`, `it` ou `role`.
    pub responsible: HrChecklistResponsible,
    /// A tarefa no `work`. `null` até o primeiro resumo de tarefas chegar.
    pub task_id: Option<String>,
    /// O que fazer.
    pub title: String,
}

/// Página do diretório de colegas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrColleaguesPage {
    /// As pessoas da página.
    pub items: Vec<HrOrgPerson>,
    /// Cursor da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for HrColleaguesPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for HrColleaguesPage {
    type Item = HrOrgPerson;
    fn into_items(self) -> Vec<HrOrgPerson> {
        self.items
    }
}

/// Uma linha de compa-ratio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrCompaGroup {
    /// Acima do máximo da faixa.
    pub above: i32,
    /// Média do salário sobre o ponto médio da faixa, 4 casas.
    #[serde(default, with = "crate::wire::exact")]
    pub average: Option<Decimal>,
    /// Abaixo do mínimo da faixa.
    pub below: i32,
    /// Vínculos com faixa vigente.
    pub employees: i32,
    /// A unidade; `null` em "sem unidade", em "outros" e no total.
    pub id: Option<String>,
    /// `true` na linha que junta os grupos com menos de 5 vínculos.
    pub others: bool,
    /// Dentro da faixa.
    pub within: i32,
}

/// Remuneração do vínculo, com a posição na faixa do grau.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrCompensation {
    /// Salário sobre o ponto médio, 4 casas (decimal em texto). `null` = sem faixa.
    #[serde(default, with = "crate::wire::exact")]
    pub compa_ratio: Option<Decimal>,
    /// Moeda (ISO 4217).
    pub currency: String,
    /// Vínculo.
    pub employment_id: String,
    /// Grau salarial do cargo. `null` = cargo sem grau.
    pub grade_id: Option<String>,
    /// A faixa vigente do grau. `null` = sem faixa.
    pub range: Option<HrSalaryRange>,
    /// `below`, `within` ou `above` da faixa. `null` = sem faixa.
    pub range_position: Option<HrSalaryRangePosition>,
    /// Salário (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub salary_amount: Decimal,
    /// `monthly`, `hourly` ou `daily`.
    pub salary_basis: HrSalaryBasis,
}

/// Página do catálogo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrCompetenciesPage {
    /// As competências, na ordem de criação.
    pub items: Vec<HrCompetency>,
    /// Cursor da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for HrCompetenciesPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for HrCompetenciesPage {
    type Item = HrCompetency;
    fn into_items(self) -> Vec<HrCompetency> {
        self.items
    }
}

/// Uma competência do catálogo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrCompetency {
    /// Quando (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Quem criou.
    pub created_by_member_id: String,
    /// Descrição.
    pub description: String,
    /// Id.
    pub id: String,
    /// Cargos que a pedem.
    pub job_count: i32,
    /// `behavioral`, `technical` ou `leadership`.
    pub kind: HrCompetencyKind,
    /// Nome, único na organização.
    pub name: String,
    /// `active` ou `archived`.
    pub status: HrCompetencyStatus,
    /// Versão para a gravação otimista.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

/// Uma competência a gravar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrCompetencyInput {
    /// Descrição (até 1000 caracteres).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// `behavioral`, `technical` ou `leadership`.
    pub kind: HrCompetencyKind,
    /// Nome (até 120 caracteres).
    pub name: String,
    /// Na edição, a versão lida (velha = `409`). Ignorada na criação.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub version: Option<i64>,
}

impl HrCompetencyInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(kind: HrCompetencyKind, name: impl Into<String>) -> Self {
        Self {
            kind,
            name: name.into(),
            description: None,
            version: None,
        }
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Preenche `version`.
    #[must_use]
    #[inline]
    pub fn version(mut self, version: i64) -> Self {
        self.version = Some(version);
        self
    }
}

string_enum! {
    /// Tipo de competência: só documenta os valores, o fio é texto.
    pub enum HrCompetencyKind {
        Behavioral = "behavioral",
        Technical = "technical",
        Leadership = "leadership",
    }
}

string_enum! {
    /// Situação da competência no catálogo: só documenta os valores, o fio é texto.
    pub enum HrCompetencyStatus {
        Active = "active",
        Archived = "archived",
    }
}

/// Arquivar ou reativar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrCompetencyStatusInput {
    /// `active` ou `archived`.
    pub status: HrCompetencyStatus,
    /// A versão lida. Velha = `409`.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

impl HrCompetencyStatusInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(status: HrCompetencyStatus, version: i64) -> Self {
        Self { status, version }
    }
}

/// Uma linha de custo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrCostGroup {
    /// Total / vínculos, 2 casas.
    #[serde(default, with = "crate::wire::exact")]
    pub average_per_employee: Option<Decimal>,
    /// Proventos, 4 casas.
    #[serde(with = "crate::wire::exact")]
    pub earnings: Decimal,
    /// Vínculos com folha no período.
    pub employees: i32,
    /// Encargos do empregador, 4 casas.
    #[serde(with = "crate::wire::exact")]
    pub employer_charges: Decimal,
    /// O centro de custo ou a unidade; `null` em "sem centro", "sem
    /// unidade", em "outros" e no total.
    pub id: Option<String>,
    /// `true` na linha que junta os grupos com menos de 5 vínculos.
    pub others: bool,
    /// Proventos + encargos, 4 casas.
    #[serde(with = "crate::wire::exact")]
    pub total: Decimal,
}

/// O custo de um recorte (por centro de custo ou por unidade).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrCostGroups {
    /// Vínculos com folha no período, mesmo com o total escondido.
    pub employees: i32,
    /// Do maior para o menor; grupos com menos de 5 vínculos vêm juntos em
    /// `others`, no fim.
    pub groups: Vec<HrCostGroup>,
    /// `true` quando a soma toda tem menos de 5 vínculos: sem total nem
    /// grupos, para não mostrar o salário de alguém.
    pub hidden: bool,
    /// O total; `null` com `hidden`.
    pub total: Option<HrCostGroup>,
}

/// O painel. Cada bloco só vem com a ação de leitura da área dele: `null`
/// quer dizer "sem a ação", nunca "zero".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrDashboard {
    /// Hoje, no fuso da organização (`AAAA-MM-DD`).
    pub date: NaiveDate,
    /// Documentos.
    pub documents: Option<HrDashboardDocuments>,
    /// Movimentações.
    pub movements: Option<HrDashboardMovements>,
    /// Vínculos.
    pub people: Option<HrDashboardPeople>,
    /// Desligamentos.
    pub terminations: Option<HrDashboardTerminations>,
    /// Férias e ausências.
    pub vacations: Option<HrDashboardVacations>,
}

/// Documentos vigentes no alcance de `hr.documentos.documento.read`; os de
/// tipo médico só com `hr.colaboradores.saude.read`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrDashboardDocuments {
    /// Vencidos.
    pub expired: i32,
    /// Dentro do aviso do tipo.
    pub expiring: i32,
}

/// Movimentações no alcance de `hr.movimentacoes.movimentacao.read`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrDashboardMovements {
    /// Esperando aprovação.
    pub pending_approval: i32,
    /// Aprovadas com vigência futura.
    pub scheduled: i32,
}

/// Vínculos no alcance de `hr.colaboradores.vinculo.read`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrDashboardPeople {
    /// Ativos.
    pub active: i32,
    /// Admitidos (ativos ou afastados) nos últimos 30 dias.
    pub admitted_recently: i32,
    /// Admissões em rascunho.
    pub drafts: i32,
    /// Afastados.
    pub on_leave: i32,
}

/// Desligamentos no alcance de `hr.desligamento.desligamento.manage`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrDashboardTerminations {
    /// Rascunhos.
    pub drafts: i32,
    /// Efetivados com último dia nos últimos 30 dias.
    pub effective_recently: i32,
    /// Agendados.
    pub scheduled: i32,
}

/// Férias e ausências no alcance de `hr.ferias.periodo.read`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrDashboardVacations {
    /// Períodos com saldo e concessivo vencido.
    pub expired: i32,
    /// Períodos com saldo e concessivo acabando em até 60 dias.
    pub expiring: i32,
    /// Ausências esperando decisão.
    pub pending_absences: i32,
    /// Pedidos de férias esperando decisão.
    pub pending_requests: i32,
}

/// Decisão de uma aprovação (movimentação, férias ou ausência).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrDecision {
    /// Comentário de quem decide (obrigatório na recusa, pelo serviço).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    /// `approve` ou `reject`.
    pub decision: HrDecisionChoice,
}

impl HrDecision {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(decision: HrDecisionChoice) -> Self {
        Self {
            decision,
            comment: None,
        }
    }

    /// Preenche `comment`.
    #[must_use]
    #[inline]
    pub fn comment(mut self, comment: impl Into<String>) -> Self {
        self.comment = Some(comment.into());
        self
    }
}

string_enum! {
    /// Decisão sobre uma solicitação: só documenta os valores, o fio é texto.
    pub enum HrDecisionChoice {
        Approve = "approve",
        Reject = "reject",
    }
}

/// Recibo de remoção.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrDeleted {
    /// Id do registro removido.
    pub id: String,
}

/// Um dependente do vínculo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrDependent {
    /// Nascimento (`AAAA-MM-DD`). `null` = não informado.
    pub birth_date: Option<NaiveDate>,
    /// CPF.
    pub cpf: String,
    /// Vínculo.
    pub employment_id: String,
    /// Dependente para o salário-família.
    pub family_allowance: bool,
    /// Id (Snowflake).
    pub id: String,
    /// Dependente para o IR.
    pub ir_dependent: bool,
    /// Nome.
    pub name: String,
    /// Pessoa do cadastro, quando o dependente está cadastrado. `null` = não.
    pub person_id: Option<String>,
    /// `child`, `spouse`, `partner`, `parent` ou `other`.
    pub relationship: HrDependentRelationship,
    /// Versão para a edição concorrente.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

/// Um dependente (criação ou edição). A edição manda o registro inteiro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrDependentInput {
    /// Nascimento (`AAAA-MM-DD`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub birth_date: Option<String>,
    /// CPF.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cpf: Option<String>,
    /// Dependente para o salário-família.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub family_allowance: Option<bool>,
    /// Dependente para o IR.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ir_dependent: Option<bool>,
    /// Nome.
    pub name: String,
    /// Pessoa do cadastro, quando o dependente está cadastrado. Vazio = não.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub person_id: Option<String>,
    /// `child`, `spouse`, `partner`, `parent` ou `other`.
    pub relationship: HrDependentRelationship,
    /// Na edição, a versão lida (velha = `409`). Ignorada na criação.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub version: Option<i64>,
}

impl HrDependentInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>, relationship: HrDependentRelationship) -> Self {
        Self {
            name: name.into(),
            relationship,
            birth_date: None,
            cpf: None,
            family_allowance: None,
            ir_dependent: None,
            person_id: None,
            version: None,
        }
    }

    /// Preenche `birth_date`.
    #[must_use]
    #[inline]
    pub fn birth_date(mut self, birth_date: impl Into<String>) -> Self {
        self.birth_date = Some(birth_date.into());
        self
    }

    /// Preenche `cpf`.
    #[must_use]
    #[inline]
    pub fn cpf(mut self, cpf: impl Into<String>) -> Self {
        self.cpf = Some(cpf.into());
        self
    }

    /// Preenche `family_allowance`.
    #[must_use]
    #[inline]
    pub fn family_allowance(mut self, family_allowance: bool) -> Self {
        self.family_allowance = Some(family_allowance);
        self
    }

    /// Preenche `ir_dependent`.
    #[must_use]
    #[inline]
    pub fn ir_dependent(mut self, ir_dependent: bool) -> Self {
        self.ir_dependent = Some(ir_dependent);
        self
    }

    /// Preenche `person_id`.
    #[must_use]
    #[inline]
    pub fn person_id(mut self, person_id: impl Into<String>) -> Self {
        self.person_id = Some(person_id.into());
        self
    }

    /// Preenche `version`.
    #[must_use]
    #[inline]
    pub fn version(mut self, version: i64) -> Self {
        self.version = Some(version);
        self
    }
}

string_enum! {
    /// Parentesco do dependente: só documenta os valores, o fio é texto.
    pub enum HrDependentRelationship {
        Child = "child",
        Spouse = "spouse",
        Partner = "partner",
        Parent = "parent",
        Other = "other",
    }
}

/// Os dependentes de um vínculo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrDependents {
    /// Os dependentes.
    pub items: Vec<HrDependent>,
}

/// Uma ação do PDI.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrDevelopmentAction {
    /// Competência do catálogo (`GET /v1/hr/competencies`). `null` = nenhuma.
    pub competency_id: Option<String>,
    /// Criação (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Membro que pôs a ação no plano.
    pub created_by_member_id: String,
    /// Conclusão (RFC 3339). `null` = não concluída.
    pub done_at: Option<DateTime<Utc>>,
    /// Prazo (`AAAA-MM-DD`), dentro do período do plano.
    pub due_date: NaiveDate,
    /// Meta da mesma pessoa a que a ação serve. `null` = nenhuma.
    pub goal_id: Option<String>,
    /// Id (Snowflake).
    pub id: String,
    /// `course`, `reading`, `mentoring`, `project`, `practice` ou `other`.
    pub kind: HrDevelopmentActionKind,
    /// Nota da última mudança de situação.
    pub note: String,
    /// O plano.
    pub plan_id: String,
    /// A competência que a ação desenvolve. Vazio = não informada.
    pub skill: String,
    /// `planned`, `in_progress`, `done` ou `cancelled`.
    pub status: HrDevelopmentActionStatus,
    /// Título.
    pub title: String,
    /// Versão para a edição concorrente.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

/// Uma ação (criação ou edição). A edição manda o registro inteiro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrDevelopmentActionInput {
    /// Competência do catálogo, ativa. Vazio = nenhuma.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub competency_id: Option<String>,
    /// Prazo (`AAAA-MM-DD`), dentro do período do plano.
    pub due_date: NaiveDate,
    /// Meta da mesma pessoa. Vazio = nenhuma.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub goal_id: Option<String>,
    /// `course`, `reading`, `mentoring`, `project`, `practice` ou `other`
    /// (padrão).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<HrDevelopmentActionKind>,
    /// A competência que a ação desenvolve (até 120 caracteres).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skill: Option<String>,
    /// Título.
    pub title: String,
    /// Na edição, a versão lida da ação (velha = `409`). Ignorada na criação.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub version: Option<i64>,
}

impl HrDevelopmentActionInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(due_date: NaiveDate, title: impl Into<String>) -> Self {
        Self {
            due_date,
            title: title.into(),
            competency_id: None,
            goal_id: None,
            kind: None,
            skill: None,
            version: None,
        }
    }

    /// Preenche `competency_id`.
    #[must_use]
    #[inline]
    pub fn competency_id(mut self, competency_id: impl Into<String>) -> Self {
        self.competency_id = Some(competency_id.into());
        self
    }

    /// Preenche `goal_id`.
    #[must_use]
    #[inline]
    pub fn goal_id(mut self, goal_id: impl Into<String>) -> Self {
        self.goal_id = Some(goal_id.into());
        self
    }

    /// Preenche `kind`.
    #[must_use]
    #[inline]
    pub fn kind(mut self, kind: HrDevelopmentActionKind) -> Self {
        self.kind = Some(kind);
        self
    }

    /// Preenche `skill`.
    #[must_use]
    #[inline]
    pub fn skill(mut self, skill: impl Into<String>) -> Self {
        self.skill = Some(skill.into());
        self
    }

    /// Preenche `version`.
    #[must_use]
    #[inline]
    pub fn version(mut self, version: i64) -> Self {
        self.version = Some(version);
        self
    }
}

string_enum! {
    /// Tipo de ação do PDI: só documenta os valores, o fio é texto.
    pub enum HrDevelopmentActionKind {
        Course = "course",
        Reading = "reading",
        Mentoring = "mentoring",
        Project = "project",
        Practice = "practice",
        Other = "other",
    }
}

string_enum! {
    /// Situação da ação do PDI: só documenta os valores, o fio é texto.
    pub enum HrDevelopmentActionStatus {
        Planned = "planned",
        InProgress = "in_progress",
        Done = "done",
        Cancelled = "cancelled",
    }
}

/// A mudança de situação de uma ação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrDevelopmentActionStatusInput {
    /// Nota (até 1000 caracteres): o que foi feito, por que parou.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// `planned`, `in_progress`, `done` ou `cancelled`.
    pub status: HrDevelopmentActionStatus,
    /// A versão lida da ação. Velha = `409`.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

impl HrDevelopmentActionStatusInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(status: HrDevelopmentActionStatus, version: i64) -> Self {
        Self {
            status,
            version,
            note: None,
        }
    }

    /// Preenche `note`.
    #[must_use]
    #[inline]
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }
}

/// Um PDI.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrDevelopmentPlan {
    /// As ações, por prazo. Vazio na lista; só o detalhe traz.
    pub actions: Vec<HrDevelopmentAction>,
    /// Ações concluídas.
    pub actions_done: i32,
    /// Ações não canceladas.
    pub actions_total: i32,
    /// Nota do encerramento.
    pub close_note: String,
    /// Encerramento (RFC 3339). `null` = ativo.
    pub closed_at: Option<DateTime<Utc>>,
    /// Criação (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Membro que abriu o plano.
    pub created_by_member_id: String,
    /// Vínculo do dono.
    pub employment_id: String,
    /// Fim (`AAAA-MM-DD`), até 2 anos depois do início.
    pub end_date: NaiveDate,
    /// Id (Snowflake).
    pub id: String,
    /// Aonde a pessoa quer chegar.
    pub objective: String,
    /// Nome do dono.
    pub owner_name: String,
    /// Progresso de 0 a 100: concluídas sobre as não canceladas.
    pub progress: i32,
    /// `true` quando o dono abriu o plano para si.
    pub self_assigned: bool,
    /// Início (`AAAA-MM-DD`).
    pub start_date: NaiveDate,
    /// `active`, `completed` ou `cancelled`.
    pub status: HrDevelopmentPlanStatus,
    /// Título.
    pub title: String,
    /// Versão para a edição concorrente.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

/// O encerramento de um plano.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrDevelopmentPlanCloseInput {
    /// Nota (até 1000 caracteres).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// `completed` ou `cancelled`.
    pub outcome: HrDevelopmentPlanOutcome,
    /// A versão lida. Velha = `409`.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

impl HrDevelopmentPlanCloseInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(outcome: HrDevelopmentPlanOutcome, version: i64) -> Self {
        Self {
            outcome,
            version,
            note: None,
        }
    }

    /// Preenche `note`.
    #[must_use]
    #[inline]
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }
}

/// Um plano (criação ou edição). A edição manda o registro inteiro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrDevelopmentPlanInput {
    /// O dono. Obrigatório em `/v1/hr/development-plans`; ignorado no portal
    /// e na edição.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub employment_id: Option<String>,
    /// Fim (`AAAA-MM-DD`), até 2 anos depois do início.
    pub end_date: NaiveDate,
    /// Aonde a pessoa quer chegar (até 2000 caracteres).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub objective: Option<String>,
    /// Início (`AAAA-MM-DD`). Vazio = hoje na criação, o mesmo na edição.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    /// Título.
    pub title: String,
    /// Na edição, a versão lida (velha = `409`). Ignorada na criação.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub version: Option<i64>,
}

impl HrDevelopmentPlanInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(end_date: NaiveDate, title: impl Into<String>) -> Self {
        Self {
            end_date,
            title: title.into(),
            employment_id: None,
            objective: None,
            start_date: None,
            version: None,
        }
    }

    /// Preenche `employment_id`.
    #[must_use]
    #[inline]
    pub fn employment_id(mut self, employment_id: impl Into<String>) -> Self {
        self.employment_id = Some(employment_id.into());
        self
    }

    /// Preenche `objective`.
    #[must_use]
    #[inline]
    pub fn objective(mut self, objective: impl Into<String>) -> Self {
        self.objective = Some(objective.into());
        self
    }

    /// Preenche `start_date`.
    #[must_use]
    #[inline]
    pub fn start_date(mut self, start_date: impl Into<String>) -> Self {
        self.start_date = Some(start_date.into());
        self
    }

    /// Preenche `version`.
    #[must_use]
    #[inline]
    pub fn version(mut self, version: i64) -> Self {
        self.version = Some(version);
        self
    }
}

string_enum! {
    /// Como o PDI fecha: só documenta os valores, o fio é texto.
    pub enum HrDevelopmentPlanOutcome {
        Completed = "completed",
        Cancelled = "cancelled",
    }
}

string_enum! {
    /// Situação do PDI: só documenta os valores, o fio é texto.
    pub enum HrDevelopmentPlanStatus {
        Active = "active",
        Completed = "completed",
        Cancelled = "cancelled",
    }
}

/// Página de planos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrDevelopmentPlansPage {
    /// Os planos, do mais novo ao mais velho, sem as ações.
    pub items: Vec<HrDevelopmentPlan>,
    /// Cursor da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for HrDevelopmentPlansPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for HrDevelopmentPlansPage {
    type Item = HrDevelopmentPlan;
    fn into_items(self) -> Vec<HrDevelopmentPlan> {
        self.items
    }
}

/// Dados de diversidade do vínculo (dado sensível, autodeclarado).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrDiversity {
    /// Deficiência declarada.
    pub disability: String,
    /// Vínculo.
    pub employment_id: String,
    /// `false` = nada declarado ainda.
    pub present: bool,
    /// Raça/cor autodeclarada.
    pub race: String,
}

/// Dados de diversidade (o registro inteiro).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct HrDiversityInput {
    /// Deficiência declarada.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disability: Option<String>,
    /// Raça/cor autodeclarada.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub race: Option<String>,
}

impl HrDiversityInput {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            disability: None,
            race: None,
        }
    }

    /// Preenche `disability`.
    #[must_use]
    #[inline]
    pub fn disability(mut self, disability: impl Into<String>) -> Self {
        self.disability = Some(disability.into());
        self
    }

    /// Preenche `race`.
    #[must_use]
    #[inline]
    pub fn race(mut self, race: impl Into<String>) -> Self {
        self.race = Some(race.into());
        self
    }
}

string_enum! {
    /// Situação do documento do colaborador quanto à validade: só documenta os valores, o fio é texto.
    pub enum HrDocumentStatus {
        Valid = "valid",
        Expiring = "expiring",
        Expired = "expired",
        Replaced = "replaced",
    }
}

/// Um tipo de documento do colaborador.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrDocumentType {
    /// Disponível para novos documentos.
    pub active: bool,
    /// Dias de antecedência do alerta de vencimento.
    pub alert_days_before: i32,
    /// O documento vence.
    pub expires: bool,
    /// Id (Snowflake).
    pub id: String,
    /// É documento médico (ASO, atestado).
    pub is_medical: bool,
    /// Nome.
    pub name: String,
    /// Tipos de vínculo que exigem o documento na admissão.
    pub required_for_kinds: Vec<HrEmploymentKind>,
}

/// Um tipo de documento (criação ou edição, o registro inteiro).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrDocumentTypeInput {
    /// Disponível para novos documentos. Ausente = `true`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    /// Dias de antecedência do alerta de vencimento.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alert_days_before: Option<i32>,
    /// O documento vence.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires: Option<bool>,
    /// É documento médico (ASO, atestado).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_medical: Option<bool>,
    /// Nome.
    pub name: String,
    /// Tipos de vínculo que exigem o documento na admissão.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub required_for_kinds: Option<Vec<HrEmploymentKind>>,
}

impl HrDocumentTypeInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            active: None,
            alert_days_before: None,
            expires: None,
            is_medical: None,
            required_for_kinds: None,
        }
    }

    /// Preenche `active`.
    #[must_use]
    #[inline]
    pub fn active(mut self, active: bool) -> Self {
        self.active = Some(active);
        self
    }

    /// Preenche `alert_days_before`.
    #[must_use]
    #[inline]
    pub fn alert_days_before(mut self, alert_days_before: i32) -> Self {
        self.alert_days_before = Some(alert_days_before);
        self
    }

    /// Preenche `expires`.
    #[must_use]
    #[inline]
    pub fn expires(mut self, expires: bool) -> Self {
        self.expires = Some(expires);
        self
    }

    /// Preenche `is_medical`.
    #[must_use]
    #[inline]
    pub fn is_medical(mut self, is_medical: bool) -> Self {
        self.is_medical = Some(is_medical);
        self
    }

    /// Preenche `required_for_kinds`.
    #[must_use]
    #[inline]
    pub fn required_for_kinds(
        mut self,
        required_for_kinds: impl IntoIterator<Item = impl Into<HrEmploymentKind>>,
    ) -> Self {
        self.required_for_kinds = Some(required_for_kinds.into_iter().map(Into::into).collect());
        self
    }
}

/// Os tipos de documento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrDocumentTypes {
    /// Os tipos.
    pub items: Vec<HrDocumentType>,
}

/// Um documento do colaborador.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrEmployeeDocument {
    /// Criação (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Vínculo.
    pub employment_id: String,
    /// Validade (`AAAA-MM-DD`). `null` = não vence.
    pub expires_at: Option<NaiveDate>,
    /// Arquivo (baixado pela rota de arquivos da API).
    pub file_id: String,
    /// Id (Snowflake).
    pub id: String,
    /// Emissão (`AAAA-MM-DD`). `null` = não informada.
    pub issued_at: Option<NaiveDate>,
    /// Situação do documento quanto à validade, calculada pelo serviço:
    /// `valid`, `expiring` (no prazo de alerta do tipo), `expired` ou
    /// `replaced` (substituído por um mais novo do mesmo tipo).
    pub status: HrDocumentStatus,
    /// Tipo de documento.
    pub type_id: String,
    /// Nome do tipo, para exibir sem outra consulta.
    pub type_name: String,
}

/// Um documento novo do colaborador.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrEmployeeDocumentInput {
    /// Validade (`AAAA-MM-DD`). Vazio = não vence.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
    /// Arquivo, enviado antes pelo upload.
    pub file_id: String,
    /// Emissão (`AAAA-MM-DD`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub issued_at: Option<String>,
    /// Tipo de documento.
    pub type_id: String,
}

impl HrEmployeeDocumentInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(file_id: impl Into<String>, type_id: impl Into<String>) -> Self {
        Self {
            file_id: file_id.into(),
            type_id: type_id.into(),
            expires_at: None,
            issued_at: None,
        }
    }

    /// Preenche `expires_at`.
    #[must_use]
    #[inline]
    pub fn expires_at(mut self, expires_at: impl Into<String>) -> Self {
        self.expires_at = Some(expires_at.into());
        self
    }

    /// Preenche `issued_at`.
    #[must_use]
    #[inline]
    pub fn issued_at(mut self, issued_at: impl Into<String>) -> Self {
        self.issued_at = Some(issued_at.into());
        self
    }
}

/// Página de documentos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrEmployeeDocumentsPage {
    /// Os documentos da página.
    pub items: Vec<HrEmployeeDocument>,
    /// Cursor da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for HrEmployeeDocumentsPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for HrEmployeeDocumentsPage {
    type Item = HrEmployeeDocument;
    fn into_items(self) -> Vec<HrEmployeeDocument> {
        self.items
    }
}

/// Um vínculo de trabalho.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrEmployment {
    /// Data de admissão (`AAAA-MM-DD`). `null` = não informada.
    pub admission_date: Option<NaiveDate>,
    /// Centro de custo do Pay. `null` = não informado.
    pub cost_center_id: Option<String>,
    /// Criação (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Moeda (ISO 4217).
    pub currency: String,
    /// Id (Snowflake).
    pub id: String,
    /// Cargo. `null` = sem cargo.
    pub job_id: Option<String>,
    /// Nome do cargo, para exibir sem outra consulta.
    pub job_name: String,
    /// `clt`, `intern`, `apprentice`, `temporary`, `contractor`,
    /// `self_employed`, `partner` ou `director`.
    pub kind: HrEmploymentKind,
    /// Membro do IAM. `null` = sem acesso ao sistema.
    pub member_id: Option<String>,
    /// Pessoa do cadastro.
    pub person_id: String,
    /// Posição ocupada. `null` = sem posição.
    pub position_id: Option<String>,
    /// Fim do primeiro período de experiência (`AAAA-MM-DD`). `null` = sem.
    pub probation_end_1: Option<String>,
    /// Fim da prorrogação da experiência (`AAAA-MM-DD`). `null` = sem.
    pub probation_end_2: Option<String>,
    /// Matrícula.
    pub registration_number: String,
    /// Salário (decimal em texto). `null` sem `hr.colaboradores.remuneracao.read`.
    #[serde(default, with = "crate::wire::exact")]
    pub salary_amount: Option<Decimal>,
    /// `monthly`, `hourly` ou `daily`. `null` junto do salário.
    pub salary_basis: Option<HrSalaryBasis>,
    /// `draft`, `active`, `on_leave`, `terminated` ou `cancelled`.
    pub status: HrEmploymentStatus,
    /// Data de desligamento (`AAAA-MM-DD`). `null` = vínculo vivo.
    pub termination_date: Option<NaiveDate>,
    /// Unidade do IAM. `null` = não informada.
    pub unit_id: Option<String>,
    /// Versão para a edição concorrente.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
    /// Carga horária semanal (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub workload_hours_week: Decimal,
}

string_enum! {
    /// Tipo de vínculo: só documenta os valores, o fio é texto.
    pub enum HrEmploymentKind {
        Clt = "clt",
        Intern = "intern",
        Apprentice = "apprentice",
        Temporary = "temporary",
        Contractor = "contractor",
        SelfEmployed = "self_employed",
        Partner = "partner",
        Director = "director",
    }
}

/// A escala de um vínculo e os dias previstos do intervalo pedido.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrEmploymentSchedule {
    /// A atribuição que vale hoje. `null` sem escala.
    pub current: Option<HrScheduleAssignment>,
    /// Um item por dia do intervalo.
    pub days: Vec<HrPlannedDay>,
    /// Vínculo.
    pub employment_id: String,
    /// A próxima atribuição com início no futuro.
    pub upcoming: Option<HrScheduleAssignment>,
    /// Jornada contratada, em horas por semana (decimal).
    pub workload_hours_week: String,
}

string_enum! {
    /// Situação do vínculo: só documenta os valores, o fio é texto.
    pub enum HrEmploymentStatus {
        Draft = "draft",
        Active = "active",
        OnLeave = "on_leave",
        Terminated = "terminated",
        Cancelled = "cancelled",
    }
}

/// Os treinamentos de um vínculo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrEmploymentTrainings {
    /// Vínculo.
    pub employment_id: String,
    /// As inscrições, da mais nova para a mais antiga (até 200).
    pub history: Vec<HrTrainingEnrollment>,
    /// Os obrigatórios do cargo atual, com a situação.
    pub required: Vec<HrRequiredTraining>,
}

/// Página de vínculos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrEmploymentsPage {
    /// Os vínculos da página.
    pub items: Vec<HrEmployment>,
    /// Cursor da próxima página; vazio na última (e sempre vazio nas listas
    /// sem paginação).
    pub next_page_token: String,
}

impl crate::Page for HrEmploymentsPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for HrEmploymentsPage {
    type Item = HrEmployment;
    fn into_items(self) -> Vec<HrEmployment> {
        self.items
    }
}

/// Um lote enviado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrEsocialBatch {
    /// Tentativas sem resposta conclusiva.
    pub attempts: i32,
    /// RFC 3339.
    pub created_at: DateTime<Utc>,
    /// O CNPJ do empregador que transmitiu.
    pub employer_cnpj: String,
    /// `restricted` ou `production`.
    pub environment: HrEsocialEnvironment,
    /// Quantos eventos.
    pub event_count: i32,
    /// 1 tabelas, 2 não periódicos.
    pub group: i32,
    /// Id (Snowflake).
    pub id: String,
    /// A próxima tentativa ou consulta (RFC 3339).
    pub next_attempt_at: DateTime<Utc>,
    /// O protocolo de envio; nulo antes de a Receita receber.
    pub protocol: Option<String>,
    /// O último `cdResposta`.
    pub response_code: i32,
    /// A última descrição.
    pub response_text: String,
    /// `sending`, `sent`, `done`, `rejected` ou `lost`.
    pub status: HrEsocialBatchStatus,
    /// RFC 3339.
    pub updated_at: DateTime<Utc>,
}

string_enum! {
    /// Situação do lote do eSocial: só documenta os valores, o fio é texto.
    pub enum HrEsocialBatchStatus {
        Sending = "sending",
        Sent = "sent",
        Done = "done",
        Rejected = "rejected",
        Lost = "lost",
    }
}

/// Página de lotes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrEsocialBatchesPage {
    /// Os lotes, do mais novo.
    pub items: Vec<HrEsocialBatch>,
    /// Cursor da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for HrEsocialBatchesPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for HrEsocialBatchesPage {
    type Item = HrEsocialBatch;
    fn into_items(self) -> Vec<HrEsocialBatch> {
        self.items
    }
}

string_enum! {
    /// Ambiente do eSocial: só documenta os valores, o fio é texto.
    pub enum HrEsocialEnvironment {
        Restricted = "restricted",
        Production = "production",
    }
}

/// Um evento do eSocial.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrEsocialEvent {
    /// O lote em que foi.
    pub batch_id: Option<String>,
    /// RFC 3339.
    pub created_at: DateTime<Utc>,
    /// O vínculo, nos de pessoa; nulo nos de tabela.
    pub employment_id: Option<String>,
    /// `restricted` ou `production`.
    pub environment: HrEsocialEnvironment,
    /// O `Id` do evento no leiaute (`ID` + 34 dígitos).
    pub esocial_id: String,
    /// `S-1000`, `S-1005`, `S-1010`, `S-1020`, `S-1200`, `S-1210`, `S-1298`,
    /// `S-1299`, `S-2200`, `S-2205`, `S-2206`, `S-2210`, `S-2220`, `S-2230`,
    /// `S-2240`, `S-2299` ou `S-3000`.
    pub event_type: HrEsocialEventType,
    /// Id (Snowflake).
    pub id: String,
    /// O que faltou no cadastro, o que o assinador recusou ou o que a
    /// Receita devolveu.
    pub messages: Vec<HrEsocialMessage>,
    /// Quando a Receita processou (RFC 3339).
    pub processed_at: Option<DateTime<Utc>>,
    /// O número do recibo, quando aceito.
    pub receipt: Option<String>,
    /// `invalid`, `ready`, `sending`, `sent`, `accepted`, `rejected`,
    /// `cancelled` ou `excluded` (aceito e depois excluído por um S-3000
    /// aceito).
    pub status: HrEsocialEventStatus,
    /// De quem é: `employer`, `estab:<CNPJ>`, `rubric:<código>`,
    /// `lotacao:<código>`, o id do vínculo (S-2200 e S-2299), `cad:<id>` e
    /// `ctr:<id>` (a alteração e o evento que ela segue), `leave:<chave>` e
    /// `leave_end:<chave>` (o afastamento), `cat:<id>`, `aso:<id>` e
    /// `exp:<id>` (SST), `remun:<ind>:<período>:<pessoa>` e
    /// `pgto:1:<mês>:<pessoa>` (com `:<evento substituído>` na
    /// retificação), `reabre:<ind>:<período>:<fechamento>`,
    /// `fech:<ind>:<período>` (com `:<reabertura>` depois de reaberto) ou
    /// `exclude:<id>` (o evento excluído).
    pub subject: String,
    /// RFC 3339.
    pub updated_at: DateTime<Utc>,
    /// A versão (para gerar de novo e descartar).
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

/// Um evento com o XML assinado e o retorno.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrEsocialEventDetail {
    /// O evento.
    pub event: HrEsocialEvent,
    /// O retorno da Receita; nulo antes do processamento.
    pub return_xml: Option<String>,
    /// O XML assinado como foi; nulo no evento inválido.
    pub xml: Option<String>,
}

string_enum! {
    /// Situação do evento do eSocial: só documenta os valores, o fio é texto.
    pub enum HrEsocialEventStatus {
        Invalid = "invalid",
        Ready = "ready",
        Sending = "sending",
        Sent = "sent",
        Accepted = "accepted",
        Rejected = "rejected",
        Cancelled = "cancelled",
        Excluded = "excluded",
    }
}

string_enum! {
    /// Leiaute do evento do eSocial: só documenta os valores, o fio é texto.
    pub enum HrEsocialEventType {
        S1000 = "S-1000",
        S1005 = "S-1005",
        S1010 = "S-1010",
        S1020 = "S-1020",
        S1200 = "S-1200",
        S1210 = "S-1210",
        S1298 = "S-1298",
        S1299 = "S-1299",
        S2200 = "S-2200",
        S2205 = "S-2205",
        S2206 = "S-2206",
        S2210 = "S-2210",
        S2220 = "S-2220",
        S2230 = "S-2230",
        S2240 = "S-2240",
        S2299 = "S-2299",
        S3000 = "S-3000",
    }
}

/// Página de eventos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrEsocialEventsPage {
    /// Os eventos, do mais novo.
    pub items: Vec<HrEsocialEvent>,
    /// Cursor da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for HrEsocialEventsPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for HrEsocialEventsPage {
    type Item = HrEsocialEvent;
    fn into_items(self) -> Vec<HrEsocialEvent> {
        self.items
    }
}

/// O que gerar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrEsocialGenerateInput {
    /// Só este vínculo (fora as tabelas e o fechamento); sem ele, todos os
    /// que faltam.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub employment_id: Nullable<String>,
    /// O período do `closing`: `AAAA-MM`, ou `AAAA` no 13º. Só nele.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub period: Nullable<String>,
    /// `tables` (S-1000, S-1005, S-1010 e S-1020), `admissions` (S-2200),
    /// `terminations` (S-2299), `changes` (S-2205 e S-2206 do cadastro ou do
    /// contrato que mudou), `leaves` (S-2230), `sst` (S-2210 por
    /// acidente, S-2220 por ASO e S-2240 das condições ambientais que
    /// mudaram), `payroll` (S-1200 por pessoa e período e S-1210 por pessoa
    /// e mês de pagamento, das folhas fechadas, com a retificação do que
    /// mudou depois do aceito e o S-1298 antes em período fechado) ou
    /// `closing` (o S-1299 do `period`).
    pub what: String,
}

impl HrEsocialGenerateInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(what: impl Into<String>) -> Self {
        Self {
            what: what.into(),
            employment_id: Nullable::Absent,
            period: Nullable::Absent,
        }
    }

    /// Preenche `employment_id`.
    #[must_use]
    #[inline]
    pub fn employment_id(mut self, employment_id: impl Into<Nullable<String>>) -> Self {
        self.employment_id = employment_id.into();
        self
    }

    /// Preenche `period`.
    #[must_use]
    #[inline]
    pub fn period(mut self, period: impl Into<Nullable<String>>) -> Self {
        self.period = period.into();
        self
    }
}

/// Os eventos gerados agora.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrEsocialGenerated {
    /// Um por assunto que faltava: `ready` ou `invalid` com as mensagens.
    pub items: Vec<HrEsocialEvent>,
}

/// Uma mensagem do evento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrEsocialMessage {
    /// `hr.esocial.*` quando é do cadastro (a tela traduz), o número da
    /// ocorrência quando é da Receita.
    pub code: String,
    /// O campo do cadastro ou o caminho no XML.
    pub field: String,
    /// `error` (o evento não vai) ou `warning` (vai, mas alguém olha).
    pub severity: HrEsocialMessageSeverity,
    /// O texto: em inglês quando é nosso, como veio quando é da Receita.
    pub text: String,
}

string_enum! {
    /// Gravidade de uma ocorrência do eSocial: só documenta os valores, o fio é texto.
    pub enum HrEsocialMessageSeverity {
        Error = "error",
        Warning = "warning",
    }
}

/// O resumo do eSocial.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrEsocialOverview {
    /// Vínculos celetistas sem S-2200.
    #[serde(with = "crate::wire::exact")]
    pub admissions_missing: i64,
    /// Vínculos com S-2200 aceito e sem S-2299: os que podem ter alteração
    /// cadastral, contratual ou afastamento a mandar.
    #[serde(with = "crate::wire::exact")]
    pub admitted: i64,
    /// Os eventos do ambiente, por situação.
    pub counts: Vec<HrEsocialStatusCount>,
    /// O CNPJ do empregador, da configuração da folha. Nulo sem ele (o
    /// eSocial não liga).
    pub employer_document: Option<String>,
    /// A configuração.
    pub settings: HrEsocialSettings,
    /// O S-1000 já foi aceito no ambiente.
    pub tables_accepted: bool,
    /// Desligamentos efetivados sem S-2299.
    #[serde(with = "crate::wire::exact")]
    pub terminations_missing: i64,
}

/// A configuração do eSocial da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrEsocialSettings {
    /// Classificação tributária (Tabela 08), 2 dígitos.
    pub class_trib: String,
    /// CNAE preponderante, 7 dígitos.
    pub cnae: String,
    /// Ligado: a geração e o envio funcionam.
    pub enabled: bool,
    /// O órgão de classe dele: `crm`, `crea` ou `other`; vazio sem órgão
    /// (exigido quando há agente nocivo).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub env_resp_council: Option<String>,
    /// A sigla do órgão quando `other` (até 20).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub env_resp_council_name: Option<String>,
    /// O responsável pelos registros ambientais do S-2240 (`respReg`): o
    /// CPF. Sem ele o S-2240 sai inválido.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub env_resp_cpf: Option<String>,
    /// O número no órgão (até 14).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub env_resp_number: Option<String>,
    /// A UF do órgão.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub env_resp_uf: Option<String>,
    /// `restricted` (produção restrita, sem efeito legal) ou `production`.
    pub environment: HrEsocialEnvironment,
    /// A empresa cumpre os seis requisitos da NR-6 e da NR-9 sobre o EPI
    /// (`epiCompl` do S-2240: proteção coletiva tentada, funcionamento, uso
    /// ininterrupto, validade do CA, troca e higienização). Desligado, o
    /// S-2240 responde N aos seis.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub epi_requirements: Option<bool>,
    /// FPAS, 3 dígitos.
    pub fpas: String,
    /// `indConstr`: 1 construtora.
    pub ind_constr: i32,
    /// `indCoop`: 0 não é cooperativa, 1 de trabalho, 2 de produção, 3 outra.
    pub ind_coop: i32,
    /// `indDesFolha`: 0 sem desoneração, 1 com, 2 município enquadrado.
    pub ind_des_folha: i32,
    /// O código da lotação tributária (até 30).
    pub lotacao_code: String,
    /// O CPF dele, opcional.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pcmso_cpf: Option<String>,
    /// O CRM dele (até 10).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pcmso_crm: Option<String>,
    /// O médico coordenador do PCMSO (`respMonit` do S-2220), opcional: o
    /// nome (até 70).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pcmso_name: Option<String>,
    /// A UF do CRM.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pcmso_uf: Option<String>,
    /// Microempresa ou empresa de pequeno porte (`indPorte`).
    pub small_company: bool,
    /// O primeiro mês sob o eSocial nesta organização (`AAAA-MM`). Quem foi
    /// admitido antes vai como cadastramento inicial.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub start_month: Nullable<String>,
    /// Código de terceiros, 4 dígitos.
    pub terceiros: String,
    /// CNPJ do sindicato da categoria (14 dígitos), quando há.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub union_cnpj: Nullable<String>,
    /// Última gravação (RFC 3339); nulo quando nunca gravada. Ignorado na
    /// gravação.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub updated_at: Nullable<String>,
    /// A versão lida (0 cria).
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

impl HrEsocialSettings {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(required: HrEsocialSettingsRequired) -> Self {
        Self {
            class_trib: required.class_trib,
            cnae: required.cnae,
            enabled: required.enabled,
            environment: required.environment,
            fpas: required.fpas,
            ind_constr: required.ind_constr,
            ind_coop: required.ind_coop,
            ind_des_folha: required.ind_des_folha,
            lotacao_code: required.lotacao_code,
            small_company: required.small_company,
            terceiros: required.terceiros,
            version: required.version,
            env_resp_council: None,
            env_resp_council_name: None,
            env_resp_cpf: None,
            env_resp_number: None,
            env_resp_uf: None,
            epi_requirements: None,
            pcmso_cpf: None,
            pcmso_crm: None,
            pcmso_name: None,
            pcmso_uf: None,
            start_month: Nullable::Absent,
            union_cnpj: Nullable::Absent,
            updated_at: Nullable::Absent,
        }
    }

    /// Preenche `env_resp_council`.
    #[must_use]
    #[inline]
    pub fn env_resp_council(mut self, env_resp_council: impl Into<String>) -> Self {
        self.env_resp_council = Some(env_resp_council.into());
        self
    }

    /// Preenche `env_resp_council_name`.
    #[must_use]
    #[inline]
    pub fn env_resp_council_name(mut self, env_resp_council_name: impl Into<String>) -> Self {
        self.env_resp_council_name = Some(env_resp_council_name.into());
        self
    }

    /// Preenche `env_resp_cpf`.
    #[must_use]
    #[inline]
    pub fn env_resp_cpf(mut self, env_resp_cpf: impl Into<String>) -> Self {
        self.env_resp_cpf = Some(env_resp_cpf.into());
        self
    }

    /// Preenche `env_resp_number`.
    #[must_use]
    #[inline]
    pub fn env_resp_number(mut self, env_resp_number: impl Into<String>) -> Self {
        self.env_resp_number = Some(env_resp_number.into());
        self
    }

    /// Preenche `env_resp_uf`.
    #[must_use]
    #[inline]
    pub fn env_resp_uf(mut self, env_resp_uf: impl Into<String>) -> Self {
        self.env_resp_uf = Some(env_resp_uf.into());
        self
    }

    /// Preenche `epi_requirements`.
    #[must_use]
    #[inline]
    pub fn epi_requirements(mut self, epi_requirements: bool) -> Self {
        self.epi_requirements = Some(epi_requirements);
        self
    }

    /// Preenche `pcmso_cpf`.
    #[must_use]
    #[inline]
    pub fn pcmso_cpf(mut self, pcmso_cpf: impl Into<String>) -> Self {
        self.pcmso_cpf = Some(pcmso_cpf.into());
        self
    }

    /// Preenche `pcmso_crm`.
    #[must_use]
    #[inline]
    pub fn pcmso_crm(mut self, pcmso_crm: impl Into<String>) -> Self {
        self.pcmso_crm = Some(pcmso_crm.into());
        self
    }

    /// Preenche `pcmso_name`.
    #[must_use]
    #[inline]
    pub fn pcmso_name(mut self, pcmso_name: impl Into<String>) -> Self {
        self.pcmso_name = Some(pcmso_name.into());
        self
    }

    /// Preenche `pcmso_uf`.
    #[must_use]
    #[inline]
    pub fn pcmso_uf(mut self, pcmso_uf: impl Into<String>) -> Self {
        self.pcmso_uf = Some(pcmso_uf.into());
        self
    }

    /// Preenche `start_month`.
    #[must_use]
    #[inline]
    pub fn start_month(mut self, start_month: impl Into<Nullable<String>>) -> Self {
        self.start_month = start_month.into();
        self
    }

    /// Preenche `union_cnpj`.
    #[must_use]
    #[inline]
    pub fn union_cnpj(mut self, union_cnpj: impl Into<Nullable<String>>) -> Self {
        self.union_cnpj = union_cnpj.into();
        self
    }

    /// Preenche `updated_at`.
    #[must_use]
    #[inline]
    pub fn updated_at(mut self, updated_at: impl Into<Nullable<String>>) -> Self {
        self.updated_at = updated_at.into();
        self
    }
}

/// Campos obrigatórios de [`HrEsocialSettings`].
#[derive(Debug, Clone, PartialEq)]
pub struct HrEsocialSettingsRequired {
    /// Classificação tributária (Tabela 08), 2 dígitos.
    pub class_trib: String,
    /// CNAE preponderante, 7 dígitos.
    pub cnae: String,
    /// Ligado: a geração e o envio funcionam.
    pub enabled: bool,
    /// `restricted` (produção restrita, sem efeito legal) ou `production`.
    pub environment: HrEsocialEnvironment,
    /// FPAS, 3 dígitos.
    pub fpas: String,
    /// `indConstr`: 1 construtora.
    pub ind_constr: i32,
    /// `indCoop`: 0 não é cooperativa, 1 de trabalho, 2 de produção, 3 outra.
    pub ind_coop: i32,
    /// `indDesFolha`: 0 sem desoneração, 1 com, 2 município enquadrado.
    pub ind_des_folha: i32,
    /// O código da lotação tributária (até 30).
    pub lotacao_code: String,
    /// Microempresa ou empresa de pequeno porte (`indPorte`).
    pub small_company: bool,
    /// Código de terceiros, 4 dígitos.
    pub terceiros: String,
    /// A versão lida (0 cria).
    pub version: i64,
}

/// A conferência das guias de um período.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrEsocialSettlement {
    /// O S-1299 aceito que vale; `null` com o período aberto.
    pub closing_event_id: Option<String>,
    /// O recibo do fechamento.
    pub closing_receipt: String,
    /// O ambiente da configuração.
    pub environment: HrEsocialEnvironment,
    /// INSS, IRRF e FGTS, nessa ordem.
    pub items: Vec<HrEsocialSettlementItem>,
    /// `AAAA-MM`, ou `AAAA` no 13º.
    pub period: String,
}

/// O lançamento das diferenças e como terminou.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrEsocialSettlementDispatch {
    /// Títulos lançados nesta chamada (o que já estava lançado não conta).
    pub done: i32,
    /// Recusados pelo financeiro.
    pub failed: i32,
    /// Sem resposta a tempo: o próximo clique tenta de novo.
    pub pending: i32,
    /// A conferência depois do lançamento.
    pub settlement: HrEsocialSettlement,
}

/// Um recolhimento conferido.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrEsocialSettlementItem {
    /// O salário-família e o salário-maternidade que o governo deduz do INSS.
    #[serde(with = "crate::wire::exact")]
    pub deductions: Decimal,
    /// Governo menos folha; `null` sem o totalizador. Positivo: falta
    /// recolher.
    #[serde(default, with = "crate::wire::exact")]
    pub difference: Option<Decimal>,
    /// O vencimento da guia (`AAAA-MM-DD`).
    pub due_date: NaiveDate,
    /// O devido apurado pelo governo no fechamento; `null` sem o
    /// totalizador.
    #[serde(default, with = "crate::wire::exact")]
    pub government: Option<Decimal>,
    /// `inss`, `irrf` ou `fgts`.
    pub kind: HrEsocialSettlementKind,
    /// As linhas do totalizador.
    pub lines: Vec<HrEsocialSettlementLine>,
    /// O que a folha calculou para a guia, somado ao complemento já lançado
    /// por fechamentos anteriores do período.
    #[serde(with = "crate::wire::exact")]
    pub payroll: Decimal,
    /// O título complementar; `null` antes de lançar.
    pub posting: Option<HrEsocialSettlementPosting>,
}

string_enum! {
    /// Guia conferida contra o fechamento do eSocial: só documenta os valores, o fio é texto.
    pub enum HrEsocialSettlementKind {
        Inss = "inss",
        Irrf = "irrf",
        Fgts = "fgts",
    }
}

/// Uma linha do totalizador do governo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrEsocialSettlementLine {
    /// O valor.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// O código de receita (`108202`, `056107`...), ou `salfam` e `salmat`
    /// (deduções do INSS), `fgts` (a depositar) e `fgts_base` (a base).
    pub code: String,
}

/// O título complementar de um recolhimento no financeiro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrEsocialSettlementPosting {
    /// O valor: a diferença a maior.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// O fechamento (S-1299) que deu origem.
    pub closing_event_id: String,
    /// O número do documento no título (`ESOCIAL-2026-10-INSS`).
    pub document_number: String,
    /// O vencimento (`AAAA-MM-DD`).
    pub due_date: NaiveDate,
    /// Id (Snowflake).
    pub id: String,
    /// O último motivo de recusa ou falha.
    pub last_error: String,
    /// O título no financeiro; `null` antes de chegar.
    pub payable_id: Option<String>,
    /// `pending` (não chegou), `done` ou `failed` (o financeiro recusou: ver
    /// `last_error`).
    pub status: HrEsocialSettlementPostingStatus,
}

string_enum! {
    /// Situação do título complementar da guia: só documenta os valores, o fio é texto.
    pub enum HrEsocialSettlementPostingStatus {
        Pending = "pending",
        Done = "done",
        Failed = "failed",
    }
}

/// Quantos eventos numa situação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrEsocialStatusCount {
    /// Quantos.
    #[serde(with = "crate::wire::exact")]
    pub count: i64,
    /// A situação do evento.
    pub status: HrEsocialEventStatus,
}

string_enum! {
    /// Situação do exame a fazer: só documenta os valores, o fio é texto.
    pub enum HrExamDueState {
        Missing = "missing",
        Overdue = "overdue",
        Due = "due",
    }
}

string_enum! {
    /// Tipo de exame ocupacional: só documenta os valores, o fio é texto.
    pub enum HrExamKind {
        Admission = "admission",
        Periodic = "periodic",
        ReturnToWork = "return_to_work",
        FunctionChange = "function_change",
        Dismissal = "dismissal",
    }
}

string_enum! {
    /// Resultado do ASO: só documenta os valores, o fio é texto.
    pub enum HrExamResult {
        Fit = "fit",
        FitWithRestrictions = "fit_with_restrictions",
        Unfit = "unfit",
    }
}

string_enum! {
    /// Situação do exame ocupacional: só documenta os valores, o fio é texto.
    pub enum HrExamStatus {
        Recorded = "recorded",
        Cancelled = "cancelled",
    }
}

/// Um feedback.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrFeedback {
    /// Membro de quem deu.
    pub author_member_id: String,
    /// Nome de quem deu.
    pub author_name: String,
    /// O texto.
    pub body: String,
    /// Quando (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Vínculo de quem recebeu.
    pub employment_id: String,
    /// Id (Snowflake).
    pub id: String,
    /// `praise` (elogio) ou `improvement` (ponto de melhoria).
    pub kind: HrFeedbackKind,
    /// `true` quando quem pede é quem deu (pode retirar).
    pub mine: bool,
    /// Nome de quem recebeu.
    pub recipient_name: String,
    /// `private` ou `public` (mural).
    pub visibility: HrFeedbackVisibility,
}

/// Um feedback a dar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrFeedbackInput {
    /// O texto (até 2000 caracteres).
    pub body: String,
    /// Vínculo de quem recebe.
    pub employment_id: String,
    /// `praise` ou `improvement`.
    pub kind: HrFeedbackKind,
    /// `private` (padrão) ou `public`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visibility: Option<HrFeedbackVisibility>,
}

impl HrFeedbackInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        body: impl Into<String>,
        employment_id: impl Into<String>,
        kind: HrFeedbackKind,
    ) -> Self {
        Self {
            body: body.into(),
            employment_id: employment_id.into(),
            kind,
            visibility: None,
        }
    }

    /// Preenche `visibility`.
    #[must_use]
    #[inline]
    pub fn visibility(mut self, visibility: HrFeedbackVisibility) -> Self {
        self.visibility = Some(visibility);
        self
    }
}

string_enum! {
    /// Tipo de feedback: só documenta os valores, o fio é texto.
    pub enum HrFeedbackKind {
        Praise = "praise",
        Improvement = "improvement",
    }
}

string_enum! {
    /// Visibilidade do feedback: só documenta os valores, o fio é texto.
    pub enum HrFeedbackVisibility {
        Private = "private",
        Public = "public",
    }
}

/// Página de feedbacks.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrFeedbacksPage {
    /// Os feedbacks, do mais novo ao mais velho.
    pub items: Vec<HrFeedback>,
    /// Cursor da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for HrFeedbacksPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for HrFeedbacksPage {
    type Item = HrFeedback;
    fn into_items(self) -> Vec<HrFeedback> {
        self.items
    }
}

/// Uma meta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrGoal {
    /// Encerramento (RFC 3339). `null` = ativa.
    pub closed_at: Option<DateTime<Utc>>,
    /// `on_track`, `at_risk` ou `off_track`. `null` = sem acompanhamento.
    pub confidence: Option<HrGoalConfidence>,
    /// Criação (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Membro que criou a meta.
    pub created_by_member_id: String,
    /// Valor do último acompanhamento (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub current_value: Decimal,
    /// Descrição.
    pub description: String,
    /// Prazo (`AAAA-MM-DD`).
    pub due_date: NaiveDate,
    /// Vínculo do dono.
    pub employment_id: String,
    /// Id (Snowflake).
    pub id: String,
    /// Último acompanhamento (RFC 3339). `null` = nenhum.
    pub last_check_in_at: Option<DateTime<Utc>>,
    /// `number`, `percent` ou `done`.
    pub metric: HrGoalMetric,
    /// Nome do dono.
    pub owner_name: String,
    /// A meta de cima (desdobramento). `null` = nenhuma.
    pub parent_goal_id: Option<String>,
    /// Progresso de 0 a 100 entre a partida e o alvo.
    pub progress: i32,
    /// `true` quando o dono criou a meta para si.
    pub self_assigned: bool,
    /// Início (`AAAA-MM-DD`).
    pub start_date: NaiveDate,
    /// Partida (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub start_value: Decimal,
    /// `active`, `achieved`, `missed` ou `cancelled`.
    pub status: HrGoalStatus,
    /// Alvo (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub target_value: Decimal,
    /// Título.
    pub title: String,
    /// Unidade do número (`number`).
    pub unit_label: String,
    /// Versão para a edição concorrente.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

/// Um acompanhamento de meta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrGoalCheckIn {
    /// Membro que informou.
    pub author_member_id: String,
    /// Nome de quem informou.
    pub author_name: String,
    /// `on_track`, `at_risk` ou `off_track`.
    pub confidence: HrGoalConfidence,
    /// Quando (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// A meta.
    pub goal_id: String,
    /// Id (Snowflake).
    pub id: String,
    /// Nota.
    pub note: String,
    /// O valor informado (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub value: Decimal,
}

/// Um acompanhamento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrGoalCheckInInput {
    /// `on_track` (padrão), `at_risk` ou `off_track`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confidence: Option<HrGoalConfidence>,
    /// Nota (até 1000 caracteres).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// O valor de hoje (decimal em texto). No `done`, 0 ou 1.
    #[serde(with = "crate::wire::exact")]
    pub value: Decimal,
}

impl HrGoalCheckInInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(value: Decimal) -> Self {
        Self {
            value,
            confidence: None,
            note: None,
        }
    }

    /// Preenche `confidence`.
    #[must_use]
    #[inline]
    pub fn confidence(mut self, confidence: HrGoalConfidence) -> Self {
        self.confidence = Some(confidence);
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

/// Página de acompanhamentos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrGoalCheckInsPage {
    /// Os acompanhamentos, do mais novo ao mais velho.
    pub items: Vec<HrGoalCheckIn>,
    /// Cursor da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for HrGoalCheckInsPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for HrGoalCheckInsPage {
    type Item = HrGoalCheckIn;
    fn into_items(self) -> Vec<HrGoalCheckIn> {
        self.items
    }
}

/// O encerramento de uma meta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrGoalCloseInput {
    /// Nota (até 1000 caracteres).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// `achieved`, `missed` ou `cancelled`.
    pub outcome: HrGoalOutcome,
    /// A versão lida. Velha = `409`.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

impl HrGoalCloseInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(outcome: HrGoalOutcome, version: i64) -> Self {
        Self {
            outcome,
            version,
            note: None,
        }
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
    /// Confiança no acompanhamento da meta: só documenta os valores, o fio é texto.
    pub enum HrGoalConfidence {
        OnTrack = "on_track",
        AtRisk = "at_risk",
        OffTrack = "off_track",
    }
}

/// Uma meta (criação ou edição). A edição manda o registro inteiro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrGoalInput {
    /// Descrição.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Prazo (`AAAA-MM-DD`).
    pub due_date: NaiveDate,
    /// O dono. Obrigatório em `/v1/hr/goals`; ignorado no portal e na edição.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub employment_id: Option<String>,
    /// `number` (padrão), `percent` ou `done`. Só na criação.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metric: Option<HrGoalMetric>,
    /// A meta de cima (desdobramento). Vazio = nenhuma.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_goal_id: Option<String>,
    /// Início (`AAAA-MM-DD`). Vazio = hoje na criação, o mesmo na edição.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    /// Partida (decimal em texto). Vazio = 0.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub start_value: Option<Decimal>,
    /// Alvo (decimal em texto). Vazio = 100 no `percent`, 1 no `done`.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub target_value: Option<Decimal>,
    /// Título.
    pub title: String,
    /// Unidade do número (`number`): "clientes", "R$".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit_label: Option<String>,
    /// Na edição, a versão lida (velha = `409`). Ignorada na criação.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub version: Option<i64>,
}

impl HrGoalInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(due_date: NaiveDate, title: impl Into<String>) -> Self {
        Self {
            due_date,
            title: title.into(),
            description: None,
            employment_id: None,
            metric: None,
            parent_goal_id: None,
            start_date: None,
            start_value: None,
            target_value: None,
            unit_label: None,
            version: None,
        }
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Preenche `employment_id`.
    #[must_use]
    #[inline]
    pub fn employment_id(mut self, employment_id: impl Into<String>) -> Self {
        self.employment_id = Some(employment_id.into());
        self
    }

    /// Preenche `metric`.
    #[must_use]
    #[inline]
    pub fn metric(mut self, metric: HrGoalMetric) -> Self {
        self.metric = Some(metric);
        self
    }

    /// Preenche `parent_goal_id`.
    #[must_use]
    #[inline]
    pub fn parent_goal_id(mut self, parent_goal_id: impl Into<String>) -> Self {
        self.parent_goal_id = Some(parent_goal_id.into());
        self
    }

    /// Preenche `start_date`.
    #[must_use]
    #[inline]
    pub fn start_date(mut self, start_date: impl Into<String>) -> Self {
        self.start_date = Some(start_date.into());
        self
    }

    /// Preenche `start_value`.
    #[must_use]
    #[inline]
    pub fn start_value(mut self, start_value: Decimal) -> Self {
        self.start_value = Some(start_value);
        self
    }

    /// Preenche `target_value`.
    #[must_use]
    #[inline]
    pub fn target_value(mut self, target_value: Decimal) -> Self {
        self.target_value = Some(target_value);
        self
    }

    /// Preenche `unit_label`.
    #[must_use]
    #[inline]
    pub fn unit_label(mut self, unit_label: impl Into<String>) -> Self {
        self.unit_label = Some(unit_label.into());
        self
    }

    /// Preenche `version`.
    #[must_use]
    #[inline]
    pub fn version(mut self, version: i64) -> Self {
        self.version = Some(version);
        self
    }
}

string_enum! {
    /// Métrica da meta: só documenta os valores, o fio é texto.
    pub enum HrGoalMetric {
        Number = "number",
        Percent = "percent",
        Done = "done",
    }
}

string_enum! {
    /// Como a meta fecha: só documenta os valores, o fio é texto.
    pub enum HrGoalOutcome {
        Achieved = "achieved",
        Missed = "missed",
        Cancelled = "cancelled",
    }
}

string_enum! {
    /// Situação da meta: só documenta os valores, o fio é texto.
    pub enum HrGoalStatus {
        Active = "active",
        Achieved = "achieved",
        Missed = "missed",
        Cancelled = "cancelled",
    }
}

/// Página de metas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrGoalsPage {
    /// As metas, da mais nova à mais velha.
    pub items: Vec<HrGoal>,
    /// Cursor da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for HrGoalsPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for HrGoalsPage {
    type Item = HrGoal;
    fn into_items(self) -> Vec<HrGoal> {
        self.items
    }
}

/// Concessão de acesso ao sistema.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrGrantAccessInput {
    /// E-mail que vira o login e recebe o convite.
    pub email: String,
    /// Perfil de acesso do IAM (`/v1/organizations/{id}/roles`). Ausente ou
    /// vazio = sem perfil, só o portal do colaborador.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role_id: Option<String>,
}

impl HrGrantAccessInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(email: impl Into<String>) -> Self {
        Self {
            email: email.into(),
            role_id: None,
        }
    }

    /// Preenche `role_id`.
    #[must_use]
    #[inline]
    pub fn role_id(mut self, role_id: impl Into<String>) -> Self {
        self.role_id = Some(role_id.into());
        self
    }
}

/// O resultado de uma contratação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrHiredApplication {
    /// A candidatura. Com `move_pending` ela ainda espera o quadro e passa a
    /// `hired` sozinha em seguida.
    pub application: Option<HrApplication>,
    /// A admissão em rascunho aberta para a pessoa.
    pub employment_id: String,
}

/// Um feriado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrHoliday {
    /// Data (`AAAA-MM-DD`).
    pub date: NaiveDate,
    /// Id (Snowflake).
    pub id: String,
    /// Nome.
    pub name: String,
    /// `organization` (vale para todos) ou `unit` (só a unidade).
    pub scope: String,
    /// Unidade, quando `scope = unit`. `null` = organização toda.
    pub unit_id: Option<String>,
}

/// Um feriado novo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrHolidayInput {
    /// Data (`AAAA-MM-DD`).
    pub date: NaiveDate,
    /// Nome.
    pub name: String,
    /// Unidade. Vazio = feriado da organização toda.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit_id: Option<String>,
}

impl HrHolidayInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(date: NaiveDate, name: impl Into<String>) -> Self {
        Self {
            date,
            name: name.into(),
            unit_id: None,
        }
    }

    /// Preenche `unit_id`.
    #[must_use]
    #[inline]
    pub fn unit_id(mut self, unit_id: impl Into<String>) -> Self {
        self.unit_id = Some(unit_id.into());
        self
    }
}

/// Os feriados.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrHolidays {
    /// Os feriados, por data.
    pub items: Vec<HrHoliday>,
}

/// O banco de horas de um vínculo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrHourBank {
    /// Os acordos, do mais novo.
    pub agreements: Vec<HrHourBankAgreement>,
    /// O saldo.
    pub balance: HrHourBankBalance,
    /// Os fechamentos, do mês mais novo, até 24.
    pub closings: Vec<HrTimeClosing>,
    /// O vínculo.
    pub employment_id: String,
    /// Os lançamentos, do mais novo, até 200.
    pub entries: Vec<HrHourBankEntry>,
}

/// O acordo de banco de horas (CLT art. 59).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrHourBankAgreement {
    /// Quando.
    pub created_at: DateTime<Utc>,
    /// Quem registrou.
    pub created_by: String,
    /// O vínculo.
    pub employment_id: String,
    /// Por que encerrou; `null` enquanto vale.
    pub end_reason: Option<String>,
    /// O último dia em vigor; `null` enquanto vale.
    pub ends_on: Option<NaiveDate>,
    /// Id (Snowflake).
    pub id: String,
    /// `monthly` (compensa no mesmo mês, §6º), `individual` (até 6 meses,
    /// §5º) ou `collective` (até 12 meses, por convenção, §2º).
    pub regime: HrHourBankRegime,
    /// O primeiro dia em vigor (`AAAA-MM-DD`).
    pub starts_on: NaiveDate,
    /// Meses de prazo do crédito; `0` no regime mensal.
    pub valid_months: i32,
    /// Versão, para o encerramento.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

/// O encerramento de um acordo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrHourBankAgreementEndInput {
    /// O último dia em vigor (`AAAA-MM-DD`).
    pub ends_on: NaiveDate,
    /// O motivo (até 500).
    pub reason: String,
    /// A versão lida.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

impl HrHourBankAgreementEndInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(ends_on: NaiveDate, reason: impl Into<String>, version: i64) -> Self {
        Self {
            ends_on,
            reason: reason.into(),
            version,
        }
    }
}

/// Um acordo novo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrHourBankAgreementInput {
    /// `monthly`, `individual` ou `collective`.
    pub regime: HrHourBankRegime,
    /// O primeiro dia (`AAAA-MM-DD`), depois do fim do acordo anterior.
    pub starts_on: NaiveDate,
    /// `0` no mensal; 1 a 6 no individual; 1 a 12 no coletivo.
    pub valid_months: i32,
}

impl HrHourBankAgreementInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(regime: HrHourBankRegime, starts_on: NaiveDate, valid_months: i32) -> Self {
        Self {
            regime,
            starts_on,
            valid_months,
        }
    }
}

/// O saldo, calculado do crédito que vence antes para o que vence depois.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrHourBankBalance {
    /// Sobra dos créditos em vigor.
    pub available_minutes: i32,
    /// Sobra dos créditos em vigor menos o devido. Negativo quando o
    /// colaborador deve horas.
    #[serde(with = "crate::wire::exact")]
    pub balance_minutes: i64,
    /// Os créditos, do vencimento mais perto.
    pub credits: Vec<HrHourBankCredit>,
    /// Sobra vencida que o laço de prazos ainda não lançou.
    pub expired_pending_minutes: i32,
    /// Débito e folga além do saldo.
    pub owed_minutes: i32,
    /// O que saiu para a folha: pagamento e sobra vencida.
    pub paid_minutes: i32,
}

/// Um crédito com o que sobra dele.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrHourBankCredit {
    /// O lançamento do crédito.
    pub entry_id: String,
    /// O vencimento.
    pub expires_on: NaiveDate,
    /// Minutos lançados.
    pub minutes: i32,
    /// O dia de referência.
    pub occurred_on: NaiveDate,
    /// Minutos que sobram.
    pub remaining: i32,
    /// `open`, `expiring` (vence em até 30 dias), `expired` (vencido, a
    /// sobra ainda não foi lançada) ou `settled` (usado ou vencido e lançado).
    pub state: HrHourBankCreditState,
}

string_enum! {
    /// Situação de um crédito do banco de horas: só documenta os valores, o fio é texto.
    pub enum HrHourBankCreditState {
        Open = "open",
        Expiring = "expiring",
        Expired = "expired",
        Settled = "settled",
    }
}

/// Um lançamento do razão de minutos. Nenhum some: o desfeito pela
/// reabertura do mês vem com `reversed_at`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrHourBankEntry {
    /// O fechamento de origem; só na origem `closing`.
    pub closing_id: Option<String>,
    /// Quando entrou.
    pub created_at: DateTime<Utc>,
    /// Quem lançou; `null` no vencimento.
    pub created_by: Option<String>,
    /// O crédito que venceu; só no vencimento.
    pub credit_entry_id: Option<String>,
    /// O vínculo.
    pub employment_id: String,
    /// O vencimento; só no crédito.
    pub expires_on: Option<NaiveDate>,
    /// Id (Snowflake).
    pub id: String,
    /// `credit`, `debit`, `compensation` (folga), `payout` (pago na folha)
    /// ou `expiry` (sobra vencida, a pagar).
    pub kind: HrHourBankEntryKind,
    /// Minutos.
    pub minutes: i32,
    /// O dia de referência (`AAAA-MM-DD`).
    pub occurred_on: NaiveDate,
    /// `closing` (do fechamento do mês), `manual` ou `sweep` (o vencimento).
    pub origin: HrHourBankEntryOrigin,
    /// O motivo; vazio fora do lançamento à mão.
    pub reason: String,
    /// Quando a reabertura do mês desfez; `null` em vigor.
    pub reversed_at: Option<DateTime<Utc>>,
}

/// Um lançamento à mão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrHourBankEntryInput {
    /// `credit`, `debit`, `compensation` (folga) ou `payout` (pago na folha).
    pub kind: HrHourBankManualEntryKind,
    /// Minutos (1 a 18000).
    pub minutes: i32,
    /// O dia de referência (`AAAA-MM-DD`), não futuro e dentro do vínculo.
    pub occurred_on: NaiveDate,
    /// O motivo (até 500).
    pub reason: String,
}

impl HrHourBankEntryInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        kind: HrHourBankManualEntryKind,
        minutes: i32,
        occurred_on: NaiveDate,
        reason: impl Into<String>,
    ) -> Self {
        Self {
            kind,
            minutes,
            occurred_on,
            reason: reason.into(),
        }
    }
}

string_enum! {
    /// Tipo de lançamento no banco de horas: só documenta os valores, o fio é texto.
    pub enum HrHourBankEntryKind {
        Credit = "credit",
        Debit = "debit",
        Compensation = "compensation",
        Payout = "payout",
        Expiry = "expiry",
    }
}

string_enum! {
    /// Origem do lançamento no banco de horas: só documenta os valores, o fio é texto.
    pub enum HrHourBankEntryOrigin {
        Closing = "closing",
        Manual = "manual",
        Sweep = "sweep",
    }
}

string_enum! {
    /// Tipo de lançamento à mão no banco de horas: só documenta os valores, o fio é texto.
    pub enum HrHourBankManualEntryKind {
        Credit = "credit",
        Debit = "debit",
        Compensation = "compensation",
        Payout = "payout",
    }
}

string_enum! {
    /// Regime do acordo de banco de horas: só documenta os valores, o fio é texto.
    pub enum HrHourBankRegime {
        Monthly = "monthly",
        Individual = "individual",
        Collective = "collective",
    }
}

/// Compa-ratio de hoje (`hr.colaboradores.remuneracao.read`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrIndicatorCompa {
    /// Por unidade, do maior para o menor, com `others` no fim.
    pub by_unit: Vec<HrCompaGroup>,
    /// Vínculos com salário mensal e faixa vigente.
    pub employees: i32,
    /// `true` com menos de 5 vínculos: sem total nem unidades.
    pub hidden: bool,
    /// O total; `null` com `hidden`.
    pub total: Option<HrCompaGroup>,
    /// Vínculos com salário mensal sem faixa vigente (fora da média).
    pub without_range: i32,
}

/// Custo das folhas fechadas do período, sem o adiantamento
/// (`hr.folha.folha.read`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct HrIndicatorCost {
    /// Pelo centro de custo atual do vínculo.
    pub by_cost_center: Option<HrCostGroups>,
    /// Pela unidade atual do vínculo.
    pub by_unit: Option<HrCostGroups>,
}

/// Os indicadores. Cada bloco só vem com a ação de leitura da área dele:
/// `null` quer dizer "sem a ação", nunca "zero".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrIndicators {
    /// Absenteísmo.
    pub absenteeism: Option<HrAbsenteeism>,
    /// Compa-ratio.
    pub compa: Option<HrIndicatorCompa>,
    /// Custo.
    pub cost: Option<HrIndicatorCost>,
    /// Primeiro mês (`AAAA-MM`).
    pub from: String,
    /// Último mês (`AAAA-MM`).
    pub to: String,
    /// Turnover.
    pub turnover: Option<HrTurnover>,
    /// Último dia contado (`AAAA-MM-DD`): o fim do mês de `to`, ou hoje no
    /// mês corrente.
    pub until: NaiveDate,
}

/// Uma faixa do INSS do empregado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrInssBracket {
    /// A alíquota, em percentual.
    #[serde(with = "crate::wire::exact")]
    pub rate: Decimal,
    /// O teto da faixa, em reais.
    #[serde(with = "crate::wire::exact")]
    pub up_to: Decimal,
}

/// Uma faixa do IRRF mensal.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrIrrfBracket {
    /// A parcela a deduzir.
    #[serde(with = "crate::wire::exact")]
    pub deduction: Decimal,
    /// A alíquota, em percentual.
    #[serde(with = "crate::wire::exact")]
    pub rate: Decimal,
    /// O teto da base; `null` na última faixa.
    #[serde(default, with = "crate::wire::exact")]
    pub up_to: Option<Decimal>,
}

/// A redução mensal do IRRF (Lei 15.270/2025).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrIrrfReduction {
    /// A constante da reta (`constante - fator x rendimento`).
    #[serde(with = "crate::wire::exact")]
    pub constant: Decimal,
    /// O fator da reta.
    #[serde(with = "crate::wire::exact")]
    pub factor: Decimal,
    /// A redução máxima nessa faixa.
    #[serde(with = "crate::wire::exact")]
    pub full_max: Decimal,
    /// Até este rendimento tributável o imposto zera.
    #[serde(with = "crate::wire::exact")]
    pub full_up_to: Decimal,
    /// Até este rendimento a redução cai em linha reta.
    #[serde(with = "crate::wire::exact")]
    pub partial_up_to: Decimal,
}

/// Um cargo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrJob {
    /// Código CBO. `null` = não informado.
    pub cbo_code: Option<String>,
    /// Descrição das atribuições.
    pub description: String,
    /// Família. `null` = sem família.
    pub family_id: Option<String>,
    /// Grau salarial. `null` = sem grau (sem faixa).
    pub grade_id: Option<String>,
    /// Id (Snowflake).
    pub id: String,
    /// `junior`, `pleno`, `senior`, `especialista`, `lider` ou `outro`.
    pub level: HrJobLevel,
    /// Nome.
    pub name: String,
    /// Requisitos.
    pub requirements: String,
    /// `active` ou `retired`.
    pub status: HrJobStatus,
    /// Cargo de acesso do IAM sugerido na admissão (só sugere). `null` = nenhum.
    pub suggested_role_id: Option<String>,
    /// Versão para a edição concorrente.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

/// As competências de um cargo, na ordem.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrJobCompetencies {
    /// As competências com o nível esperado.
    pub items: Vec<HrJobCompetency>,
    /// Cargo.
    pub job_id: String,
    /// Nome do cargo.
    pub job_name: String,
}

/// A lista inteira do cargo, na ordem.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrJobCompetenciesInput {
    /// Até 20; vazia tira todas.
    pub items: Vec<HrJobCompetencyInput>,
}

impl HrJobCompetenciesInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(items: impl IntoIterator<Item = impl Into<HrJobCompetencyInput>>) -> Self {
        Self {
            items: items.into_iter().map(Into::into).collect(),
        }
    }
}

/// Uma competência pedida por um cargo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrJobCompetency {
    /// Competência.
    pub competency_id: String,
    /// Nível esperado, de 1 a 5.
    pub expected_level: i32,
    /// Tipo.
    pub kind: HrCompetencyKind,
    /// Nome.
    pub name: String,
    /// Situação no catálogo.
    pub status: HrCompetencyStatus,
}

/// Uma competência com o nível esperado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrJobCompetencyInput {
    /// Competência.
    pub competency_id: String,
    /// De 1 a 5.
    pub expected_level: i32,
}

impl HrJobCompetencyInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(competency_id: impl Into<String>, expected_level: i32) -> Self {
        Self {
            competency_id: competency_id.into(),
            expected_level,
        }
    }
}

/// Página de famílias de cargos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrJobFamiliesPage {
    /// As famílias da página.
    pub items: Vec<HrJobFamily>,
    /// Cursor da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for HrJobFamiliesPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for HrJobFamiliesPage {
    type Item = HrJobFamily;
    fn into_items(self) -> Vec<HrJobFamily> {
        self.items
    }
}

/// Uma família de cargos (agrupa cargos afins, ex.: "Tecnologia").
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrJobFamily {
    /// Descrição.
    pub description: String,
    /// Id (Snowflake).
    pub id: String,
    /// Nome.
    pub name: String,
    /// Versão para a edição concorrente.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

/// Uma família de cargos (criação ou edição).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrJobFamilyInput {
    /// Descrição.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Nome.
    pub name: String,
    /// Na edição, a versão lida (velha = `409`). Ignorada na criação.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub version: Option<i64>,
}

impl HrJobFamilyInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            description: None,
            version: None,
        }
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Preenche `version`.
    #[must_use]
    #[inline]
    pub fn version(mut self, version: i64) -> Self {
        self.version = Some(version);
        self
    }
}

/// Um cargo (criação ou edição). A edição manda o registro inteiro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrJobInput {
    /// Código CBO.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cbo_code: Option<String>,
    /// Descrição das atribuições.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Família. Vazio = sem família.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub family_id: Option<String>,
    /// Grau salarial. Vazio = sem grau.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grade_id: Option<String>,
    /// `junior`, `pleno`, `senior`, `especialista`, `lider` ou `outro`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<HrJobLevel>,
    /// Nome.
    pub name: String,
    /// Requisitos.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requirements: Option<String>,
    /// `active` ou `retired`. Vazio = o padrão do serviço.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<HrJobStatus>,
    /// Cargo de acesso do IAM sugerido na admissão. Vazio = nenhum.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_role_id: Option<String>,
    /// Na edição, a versão lida (velha = `409`). Ignorada na criação.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub version: Option<i64>,
}

impl HrJobInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            cbo_code: None,
            description: None,
            family_id: None,
            grade_id: None,
            level: None,
            requirements: None,
            status: None,
            suggested_role_id: None,
            version: None,
        }
    }

    /// Preenche `cbo_code`.
    #[must_use]
    #[inline]
    pub fn cbo_code(mut self, cbo_code: impl Into<String>) -> Self {
        self.cbo_code = Some(cbo_code.into());
        self
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Preenche `family_id`.
    #[must_use]
    #[inline]
    pub fn family_id(mut self, family_id: impl Into<String>) -> Self {
        self.family_id = Some(family_id.into());
        self
    }

    /// Preenche `grade_id`.
    #[must_use]
    #[inline]
    pub fn grade_id(mut self, grade_id: impl Into<String>) -> Self {
        self.grade_id = Some(grade_id.into());
        self
    }

    /// Preenche `level`.
    #[must_use]
    #[inline]
    pub fn level(mut self, level: HrJobLevel) -> Self {
        self.level = Some(level);
        self
    }

    /// Preenche `requirements`.
    #[must_use]
    #[inline]
    pub fn requirements(mut self, requirements: impl Into<String>) -> Self {
        self.requirements = Some(requirements.into());
        self
    }

    /// Preenche `status`.
    #[must_use]
    #[inline]
    pub fn status(mut self, status: HrJobStatus) -> Self {
        self.status = Some(status);
        self
    }

    /// Preenche `suggested_role_id`.
    #[must_use]
    #[inline]
    pub fn suggested_role_id(mut self, suggested_role_id: impl Into<String>) -> Self {
        self.suggested_role_id = Some(suggested_role_id.into());
        self
    }

    /// Preenche `version`.
    #[must_use]
    #[inline]
    pub fn version(mut self, version: i64) -> Self {
        self.version = Some(version);
        self
    }
}

string_enum! {
    /// Nível do cargo: só documenta os valores, o fio é texto.
    pub enum HrJobLevel {
        Junior = "junior",
        Pleno = "pleno",
        Senior = "senior",
        Especialista = "especialista",
        Lider = "lider",
        Outro = "outro",
    }
}

/// Uma vaga.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrJobOpening {
    /// Candidaturas no processo.
    pub active_count: i32,
    /// Todas as candidaturas.
    pub application_count: i32,
    /// Quando foi preenchida ou cancelada (RFC 3339); ausente enquanto viva.
    pub closed_at: Option<DateTime<Utc>>,
    /// Quando foi criada (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Quem abriu.
    pub created_by_member_id: String,
    /// Descrição.
    pub description: String,
    /// Quantas já foram contratadas.
    pub hired_count: i32,
    /// Id.
    pub id: String,
    /// Cargo da posição.
    pub job_id: String,
    /// Nome do cargo.
    pub job_name: String,
    /// Quando abriu (RFC 3339).
    pub opened_at: DateTime<Utc>,
    /// Código da posição.
    pub position_code: String,
    /// A posição do quadro que a vaga preenche.
    pub position_id: String,
    /// Quantas pessoas a vaga contrata.
    pub seats: i32,
    /// `open`, `paused`, `filled` ou `cancelled`.
    pub status: HrJobOpeningStatus,
    /// Data em que se quer a vaga preenchida (`AAAA-MM-DD`); ausente sem data.
    pub target_date: Option<NaiveDate>,
    /// Título.
    pub title: String,
    /// Unidade da posição.
    pub unit_id: String,
    /// Versão para a gravação otimista.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

/// Uma vaga a gravar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct HrJobOpeningInput {
    /// Descrição (até 4000 caracteres).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// A posição do quadro. Só na criação; ignorada na edição.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position_id: Option<String>,
    /// Quantas pessoas contratar, de 1 a 100 e até o limite de ocupantes da
    /// posição. Ausente = 1.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub seats: Nullable<i32>,
    /// Data em que se quer a vaga preenchida (`AAAA-MM-DD`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub target_date: Nullable<NaiveDate>,
    /// Título (até 160 caracteres). Vazio = o nome do cargo da posição.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Na edição, a versão lida (velha = `409`). Ignorada na criação.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub version: Option<i64>,
}

impl HrJobOpeningInput {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            description: None,
            position_id: None,
            seats: Nullable::Absent,
            target_date: Nullable::Absent,
            title: None,
            version: None,
        }
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Preenche `position_id`.
    #[must_use]
    #[inline]
    pub fn position_id(mut self, position_id: impl Into<String>) -> Self {
        self.position_id = Some(position_id.into());
        self
    }

    /// Preenche `seats`.
    #[must_use]
    #[inline]
    pub fn seats(mut self, seats: impl Into<Nullable<i32>>) -> Self {
        self.seats = seats.into();
        self
    }

    /// Preenche `target_date`.
    #[must_use]
    #[inline]
    pub fn target_date(mut self, target_date: impl Into<Nullable<NaiveDate>>) -> Self {
        self.target_date = target_date.into();
        self
    }

    /// Preenche `title`.
    #[must_use]
    #[inline]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Preenche `version`.
    #[must_use]
    #[inline]
    pub fn version(mut self, version: i64) -> Self {
        self.version = Some(version);
        self
    }
}

string_enum! {
    /// Situação da vaga: só documenta os valores, o fio é texto.
    pub enum HrJobOpeningStatus {
        Open = "open",
        Paused = "paused",
        Filled = "filled",
        Cancelled = "cancelled",
    }
}

string_enum! {
    /// Situação que a vaga pode receber à mão: só documenta os valores, o fio é texto.
    pub enum HrJobOpeningStatusChange {
        Open = "open",
        Paused = "paused",
        Cancelled = "cancelled",
    }
}

/// Pausar, retomar ou cancelar uma vaga.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrJobOpeningStatusInput {
    /// `open`, `paused` ou `cancelled`. `filled` é o serviço que dá, na
    /// última contratação.
    pub status: HrJobOpeningStatusChange,
    /// A versão lida. Velha = `409`.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

impl HrJobOpeningStatusInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(status: HrJobOpeningStatusChange, version: i64) -> Self {
        Self { status, version }
    }
}

/// Página de vagas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrJobOpeningsPage {
    /// As vagas, da mais nova para a mais antiga.
    pub items: Vec<HrJobOpening>,
    /// Cursor da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for HrJobOpeningsPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for HrJobOpeningsPage {
    type Item = HrJobOpening;
    fn into_items(self) -> Vec<HrJobOpening> {
        self.items
    }
}

string_enum! {
    /// Situação do cargo: só documenta os valores, o fio é texto.
    pub enum HrJobStatus {
        Active = "active",
        Retired = "retired",
    }
}

/// Um treinamento exigido por um cargo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrJobTraining {
    /// Modalidade.
    pub modality: HrTrainingModality,
    /// Nome.
    pub name: String,
    /// Situação no catálogo.
    pub status: HrTrainingStatus,
    /// Treinamento.
    pub training_id: String,
    /// Validade em meses; ausente quando não vence.
    pub validity_months: Option<i32>,
    /// Carga horária em horas.
    pub workload_hours: String,
}

/// Os treinamentos obrigatórios de um cargo, na ordem.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrJobTrainings {
    /// Os treinamentos exigidos.
    pub items: Vec<HrJobTraining>,
    /// Cargo.
    pub job_id: String,
    /// Nome do cargo.
    pub job_name: String,
}

/// A lista inteira de obrigatórios do cargo, na ordem.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrJobTrainingsInput {
    /// Até 30 ids de treinamento; vazia tira todos.
    pub training_ids: Vec<String>,
}

impl HrJobTrainingsInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(training_ids: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            training_ids: training_ids.into_iter().map(Into::into).collect(),
        }
    }
}

/// Página de cargos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrJobsPage {
    /// Os cargos da página.
    pub items: Vec<HrJob>,
    /// Cursor da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for HrJobsPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for HrJobsPage {
    type Item = HrJob;
    fn into_items(self) -> Vec<HrJob> {
        self.items
    }
}

/// Dados trabalhistas do vínculo (CTPS, PIS e afins).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrLaborData {
    /// Número da CTPS.
    pub ctps_number: String,
    /// Série da CTPS.
    pub ctps_series: String,
    /// Escolaridade.
    pub education_level: String,
    /// Vínculo.
    pub employment_id: String,
    /// Primeiro emprego.
    pub first_job: bool,
    /// Certificado de reservista.
    pub military_cert: String,
    /// PIS/NIS.
    pub pis_nis: String,
    /// Título de eleitor.
    pub voter_id: String,
}

/// Dados trabalhistas (o registro inteiro).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct HrLaborDataInput {
    /// Número da CTPS.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ctps_number: Option<String>,
    /// Série da CTPS.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ctps_series: Option<String>,
    /// Escolaridade.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub education_level: Option<String>,
    /// Primeiro emprego.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_job: Option<bool>,
    /// Certificado de reservista.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub military_cert: Option<String>,
    /// PIS/NIS.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pis_nis: Option<String>,
    /// Título de eleitor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voter_id: Option<String>,
}

impl HrLaborDataInput {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            ctps_number: None,
            ctps_series: None,
            education_level: None,
            first_job: None,
            military_cert: None,
            pis_nis: None,
            voter_id: None,
        }
    }

    /// Preenche `ctps_number`.
    #[must_use]
    #[inline]
    pub fn ctps_number(mut self, ctps_number: impl Into<String>) -> Self {
        self.ctps_number = Some(ctps_number.into());
        self
    }

    /// Preenche `ctps_series`.
    #[must_use]
    #[inline]
    pub fn ctps_series(mut self, ctps_series: impl Into<String>) -> Self {
        self.ctps_series = Some(ctps_series.into());
        self
    }

    /// Preenche `education_level`.
    #[must_use]
    #[inline]
    pub fn education_level(mut self, education_level: impl Into<String>) -> Self {
        self.education_level = Some(education_level.into());
        self
    }

    /// Preenche `first_job`.
    #[must_use]
    #[inline]
    pub fn first_job(mut self, first_job: bool) -> Self {
        self.first_job = Some(first_job);
        self
    }

    /// Preenche `military_cert`.
    #[must_use]
    #[inline]
    pub fn military_cert(mut self, military_cert: impl Into<String>) -> Self {
        self.military_cert = Some(military_cert.into());
        self
    }

    /// Preenche `pis_nis`.
    #[must_use]
    #[inline]
    pub fn pis_nis(mut self, pis_nis: impl Into<String>) -> Self {
        self.pis_nis = Some(pis_nis.into());
        self
    }

    /// Preenche `voter_id`.
    #[must_use]
    #[inline]
    pub fn voter_id(mut self, voter_id: impl Into<String>) -> Self {
        self.voter_id = Some(voter_id.into());
        self
    }
}

/// Um cargo na matriz de carreira.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrMatrixJob {
    /// Grau salarial.
    pub grade_id: Option<String>,
    /// Nome do grau, ou vazio.
    pub grade_name: String,
    /// Cargo.
    pub job_id: String,
    /// `junior`, `pleno`, `senior`, `especialista`, `lider` ou `outro`.
    pub level: HrJobLevel,
    /// O nível esperado das competências que o cargo pede.
    pub levels: Vec<HrMatrixLevel>,
    /// Nome.
    pub name: String,
}

/// O nível esperado de uma competência num cargo da matriz.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrMatrixLevel {
    /// Competência.
    pub competency_id: String,
    /// De 1 a 5.
    pub expected_level: i32,
}

/// Uma movimentação do vínculo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrMovement {
    /// Quando foi aplicada ao vínculo (RFC 3339). `null` = ainda não.
    pub applied_at: Option<DateTime<Utc>>,
    /// Movimentação corrigida por esta. `null` = não é correção.
    pub corrects_movement_id: Option<String>,
    /// Criação (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Membro que registrou.
    pub created_by: String,
    /// Data de efeito (`AAAA-MM-DD`).
    pub effective_date: NaiveDate,
    /// Vínculo.
    pub employment_id: String,
    /// Id (Snowflake).
    pub id: String,
    /// Tipo (`admission`, `salary_change`, `job_change`, `position_change`,
    /// `unit_change`, `cost_center_change`, `workload_change`, `leave_start`,
    /// `leave_end`, `termination` ou `correction`).
    pub kind: HrMovementKind,
    /// O que muda, em JSON (texto). Campos de salário somem sem
    /// `hr.colaboradores.remuneracao.read`.
    pub payload_json: String,
    /// Motivo cadastrado. `null` = sem motivo.
    pub reason_id: Option<String>,
    /// Observação livre do motivo.
    pub reason_note: String,
    /// Data de efeito no passado (retroativa).
    pub retroactive: bool,
    /// `pending_approval`, `approved`, `rejected`, `applied` ou `superseded`.
    pub status: HrMovementStatus,
}

/// Um lote de reajuste.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrMovementBatch {
    /// Quando foi criado (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Membro que criou.
    pub created_by: String,
    /// Movimentações lançadas na aprovação.
    pub created_count: i32,
    /// Quem entra.
    pub criteria: HrMovementBatchCriteria,
    /// Quando foi decidido ou descartado.
    pub decided_at: Option<DateTime<Utc>>,
    /// Membro que decidiu ou descartou.
    pub decided_by: Option<String>,
    /// Comentário da decisão.
    pub decision_comment: String,
    /// Vigência das movimentações (`AAAA-MM-DD`).
    pub effective_date: NaiveDate,
    /// Id (Snowflake).
    pub id: String,
    /// Pessoas congeladas no envio (0 no rascunho).
    pub item_count: i32,
    /// Nome (ex.: "Dissídio 2026").
    pub name: String,
    /// Motivo do catálogo (tipo `salary_change`).
    pub reason_id: Option<String>,
    /// Justificativa; obrigatória com vigência no passado.
    pub reason_note: String,
    /// `percent` (percentual sobre o salário) ou `amount` (valor somado).
    pub rule: HrBatchRule,
    /// Quem ficou de fora, no envio ou na aprovação.
    pub skipped_count: i32,
    /// `draft`, `pending_approval`, `approved`, `rejected` ou `cancelled`.
    pub status: HrBatchStatus,
    /// Quando foi enviado para aprovação.
    pub submitted_at: Option<DateTime<Utc>>,
    /// O percentual ou o valor (decimal com duas casas).
    #[serde(with = "crate::wire::exact")]
    pub value: Decimal,
    /// Versão, para trocar e enviar.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

/// Quem entra no lote. Tudo `null`/vazio: todos os vínculos ativos e
/// afastados da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrMovementBatchCriteria {
    /// Só quem foi admitido até este dia (`AAAA-MM-DD`).
    pub admitted_until: Option<NaiveDate>,
    /// Vínculos tirados à mão.
    pub excluded_employment_ids: Vec<String>,
    /// O cargo.
    pub job_id: Option<String>,
    /// A unidade; as de baixo entram junto.
    pub unit_id: Option<String>,
}

/// Quem entra no lote.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct HrMovementBatchCriteriaInput {
    /// Só quem foi admitido até este dia (`AAAA-MM-DD`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub admitted_until: Option<String>,
    /// Vínculos tirados à mão (até 2000, sem repetição).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub excluded_employment_ids: Option<Vec<String>>,
    /// O cargo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub job_id: Option<String>,
    /// A unidade; as de baixo entram junto.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit_id: Option<String>,
}

impl HrMovementBatchCriteriaInput {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            admitted_until: None,
            excluded_employment_ids: None,
            job_id: None,
            unit_id: None,
        }
    }

    /// Preenche `admitted_until`.
    #[must_use]
    #[inline]
    pub fn admitted_until(mut self, admitted_until: impl Into<String>) -> Self {
        self.admitted_until = Some(admitted_until.into());
        self
    }

    /// Preenche `excluded_employment_ids`.
    #[must_use]
    #[inline]
    pub fn excluded_employment_ids(
        mut self,
        excluded_employment_ids: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.excluded_employment_ids = Some(
            excluded_employment_ids
                .into_iter()
                .map(Into::into)
                .collect(),
        );
        self
    }

    /// Preenche `job_id`.
    #[must_use]
    #[inline]
    pub fn job_id(mut self, job_id: impl Into<String>) -> Self {
        self.job_id = Some(job_id.into());
        self
    }

    /// Preenche `unit_id`.
    #[must_use]
    #[inline]
    pub fn unit_id(mut self, unit_id: impl Into<String>) -> Self {
        self.unit_id = Some(unit_id.into());
        self
    }
}

/// Um lote novo ou trocado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrMovementBatchInput {
    /// Quem entra.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub criteria: Option<HrMovementBatchCriteriaInput>,
    /// Vigência (`AAAA-MM-DD`): até 90 dias atrás e um ano à frente.
    pub effective_date: NaiveDate,
    /// Nome (1 a 120).
    pub name: String,
    /// Motivo do catálogo, do tipo `salary_change`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason_id: Option<String>,
    /// Justificativa (até 2000); obrigatória com vigência no passado.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason_note: Option<String>,
    /// `percent` ou `amount`.
    pub rule: HrBatchRule,
    /// Decimal com até duas casas: percentual até 100, valor até 1.000.000.
    #[serde(with = "crate::wire::exact")]
    pub value: Decimal,
    /// A versão lida, na troca.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub version: Option<i64>,
}

impl HrMovementBatchInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        effective_date: NaiveDate,
        name: impl Into<String>,
        rule: HrBatchRule,
        value: Decimal,
    ) -> Self {
        Self {
            effective_date,
            name: name.into(),
            rule,
            value,
            criteria: None,
            reason_id: None,
            reason_note: None,
            version: None,
        }
    }

    /// Preenche `criteria`.
    #[must_use]
    #[inline]
    pub fn criteria(mut self, criteria: HrMovementBatchCriteriaInput) -> Self {
        self.criteria = Some(criteria);
        self
    }

    /// Preenche `reason_id`.
    #[must_use]
    #[inline]
    pub fn reason_id(mut self, reason_id: impl Into<String>) -> Self {
        self.reason_id = Some(reason_id.into());
        self
    }

    /// Preenche `reason_note`.
    #[must_use]
    #[inline]
    pub fn reason_note(mut self, reason_note: impl Into<String>) -> Self {
        self.reason_note = Some(reason_note.into());
        self
    }

    /// Preenche `version`.
    #[must_use]
    #[inline]
    pub fn version(mut self, version: i64) -> Self {
        self.version = Some(version);
        self
    }
}

/// Uma pessoa do lote.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrMovementBatchItem {
    /// Novo salário sobre o ponto médio da faixa do grau; `null` sem faixa.
    #[serde(default, with = "crate::wire::exact")]
    pub compa_ratio: Option<Decimal>,
    /// Moeda.
    pub currency: String,
    /// Salário de antes (decimal).
    #[serde(with = "crate::wire::exact")]
    pub current_salary: Decimal,
    /// Vínculo.
    pub employment_id: String,
    /// Cargo.
    pub job_name: String,
    /// A movimentação lançada na aprovação.
    pub movement_id: Option<String>,
    /// Salário de depois (decimal); igual ao de antes para quem fica de fora.
    #[serde(with = "crate::wire::exact")]
    pub new_salary: Decimal,
    /// O novo salário sai da faixa do grau.
    pub out_of_range: bool,
    /// Matrícula.
    pub registration_number: String,
    /// Por que fica de fora; `null` quando entra. `excluded`,
    /// `own_employment`, `later_salary_change`, `salary_changed` ou
    /// `not_active`.
    pub skip_reason: Option<HrBatchSkipReason>,
}

/// Página de pessoas do lote.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrMovementBatchItemsPage {
    /// As pessoas, por id do vínculo.
    pub items: Vec<HrMovementBatchItem>,
    /// Cursor da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for HrMovementBatchItemsPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for HrMovementBatchItemsPage {
    type Item = HrMovementBatchItem;
    fn into_items(self) -> Vec<HrMovementBatchItem> {
        self.items
    }
}

/// O total da folha numa moeda, antes e depois do lote.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrMovementBatchPayroll {
    /// A mesma soma depois do reajuste (decimal).
    #[serde(with = "crate::wire::exact")]
    pub after: Decimal,
    /// Soma dos salários de quem entra, antes (decimal).
    #[serde(with = "crate::wire::exact")]
    pub before: Decimal,
    /// Moeda (ISO 4217).
    pub currency: String,
}

/// O envio do rascunho.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrMovementBatchSubmitInput {
    /// A versão lida.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

impl HrMovementBatchSubmitInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(version: i64) -> Self {
        Self { version }
    }
}

/// O lote com os totais: calculados na hora no rascunho, congelados depois
/// do envio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrMovementBatchView {
    /// O lote.
    pub batch: HrMovementBatch,
    /// Quantos entram.
    pub included: i32,
    /// Quantos saem fora da faixa salarial do grau.
    pub out_of_range: i32,
    /// Folha antes e depois, por moeda.
    pub payroll: Vec<HrMovementBatchPayroll>,
    /// Quantos ficam de fora (tirados à mão, o próprio vínculo de quem cria,
    /// reajuste posterior já aplicado).
    pub skipped: i32,
    /// O filtro alcança mais de 2000 vínculos: o envio recusa até estreitar.
    pub too_many: bool,
}

/// Página de lotes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrMovementBatchesPage {
    /// Os lotes, do mais novo para o mais antigo.
    pub items: Vec<HrMovementBatch>,
    /// Cursor da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for HrMovementBatchesPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for HrMovementBatchesPage {
    type Item = HrMovementBatch;
    fn into_items(self) -> Vec<HrMovementBatch> {
        self.items
    }
}

/// Uma movimentação nova.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrMovementInput {
    /// Os campos que mudam, nome para valor novo (ex.: `salary_amount` para
    /// `"5000.00"`, `job_id` para o cargo novo).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub changes: Option<BTreeMap<String, String>>,
    /// Movimentação que esta corrige. Vazio = não é correção.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub corrects_movement_id: Option<String>,
    /// Data de efeito (`AAAA-MM-DD`).
    pub effective_date: NaiveDate,
    /// Vínculo movimentado.
    pub employment_id: String,
    /// Tipo (`salary_change`, `job_change`, `position_change`, `unit_change`,
    /// `cost_center_change`, `workload_change` etc.).
    pub kind: HrMovementKind,
    /// Motivo cadastrado.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason_id: Option<String>,
    /// Observação livre do motivo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason_note: Option<String>,
}

impl HrMovementInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        effective_date: NaiveDate,
        employment_id: impl Into<String>,
        kind: HrMovementKind,
    ) -> Self {
        Self {
            effective_date,
            employment_id: employment_id.into(),
            kind,
            changes: None,
            corrects_movement_id: None,
            reason_id: None,
            reason_note: None,
        }
    }

    /// Preenche `changes`.
    #[must_use]
    #[inline]
    pub fn changes(mut self, changes: BTreeMap<String, String>) -> Self {
        self.changes = Some(changes);
        self
    }

    /// Preenche `corrects_movement_id`.
    #[must_use]
    #[inline]
    pub fn corrects_movement_id(mut self, corrects_movement_id: impl Into<String>) -> Self {
        self.corrects_movement_id = Some(corrects_movement_id.into());
        self
    }

    /// Preenche `reason_id`.
    #[must_use]
    #[inline]
    pub fn reason_id(mut self, reason_id: impl Into<String>) -> Self {
        self.reason_id = Some(reason_id.into());
        self
    }

    /// Preenche `reason_note`.
    #[must_use]
    #[inline]
    pub fn reason_note(mut self, reason_note: impl Into<String>) -> Self {
        self.reason_note = Some(reason_note.into());
        self
    }
}

string_enum! {
    /// Tipo de movimentação: só documenta os valores, o fio é texto.
    pub enum HrMovementKind {
        Admission = "admission",
        SalaryChange = "salary_change",
        JobChange = "job_change",
        PositionChange = "position_change",
        UnitChange = "unit_change",
        CostCenterChange = "cost_center_change",
        WorkloadChange = "workload_change",
        LeaveStart = "leave_start",
        LeaveEnd = "leave_end",
        Termination = "termination",
        Correction = "correction",
    }
}

/// Um motivo de movimentação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrMovementReason {
    /// Código do eSocial. `null` = sem código.
    pub esocial_code: Option<String>,
    /// Id (Snowflake).
    pub id: String,
    /// Tipo de movimentação a que se aplica.
    pub kind: HrMovementKind,
    /// Nome (promoção, mérito, enquadramento...).
    pub name: String,
}

/// Um motivo de movimentação novo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrMovementReasonInput {
    /// Código do eSocial.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub esocial_code: Option<String>,
    /// Tipo de movimentação a que se aplica.
    pub kind: HrMovementKind,
    /// Nome.
    pub name: String,
}

impl HrMovementReasonInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(kind: HrMovementKind, name: impl Into<String>) -> Self {
        Self {
            kind,
            name: name.into(),
            esocial_code: None,
        }
    }

    /// Preenche `esocial_code`.
    #[must_use]
    #[inline]
    pub fn esocial_code(mut self, esocial_code: impl Into<String>) -> Self {
        self.esocial_code = Some(esocial_code.into());
        self
    }
}

/// A troca de um motivo de movimentação: o tipo não muda.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrMovementReasonUpdate {
    /// Código do eSocial.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub esocial_code: Option<String>,
    /// Nome.
    pub name: String,
}

impl HrMovementReasonUpdate {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            esocial_code: None,
        }
    }

    /// Preenche `esocial_code`.
    #[must_use]
    #[inline]
    pub fn esocial_code(mut self, esocial_code: impl Into<String>) -> Self {
        self.esocial_code = Some(esocial_code.into());
        self
    }
}

/// Os motivos de movimentação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrMovementReasons {
    /// Os motivos.
    pub items: Vec<HrMovementReason>,
}

string_enum! {
    /// Situação da movimentação: só documenta os valores, o fio é texto.
    pub enum HrMovementStatus {
        PendingApproval = "pending_approval",
        Approved = "approved",
        Rejected = "rejected",
        Applied = "applied",
        Superseded = "superseded",
    }
}

/// Página de movimentações.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrMovementsPage {
    /// As movimentações da página.
    pub items: Vec<HrMovement>,
    /// Cursor da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for HrMovementsPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for HrMovementsPage {
    type Item = HrMovement;
    fn into_items(self) -> Vec<HrMovement> {
        self.items
    }
}

/// Um benefício meu, com a conta do mês corrente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrMyBenefit {
    /// A adesão.
    pub enrollment: HrBenefitEnrollment,
    /// A conta do mês corrente; `null` quando a adesão não cobre o mês.
    pub month: Option<HrBenefitMonthLine>,
}

/// Os meus benefícios.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrMyBenefits {
    /// As adesões ativas e as que terminaram neste mês.
    pub items: Vec<HrMyBenefit>,
}

/// As competências do próprio cargo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrMyCompetencies {
    /// As do cargo, quando há.
    pub competencies: Option<HrJobCompetencies>,
    /// Falso sem vínculo ativo ou sem cargo.
    pub has_job: bool,
}

/// O meu banco de horas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct HrMyHourBank {
    /// `null` sem vínculo ativo.
    pub bank: Option<HrHourBank>,
}

/// Os meus holerites.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrMyPayslips {
    /// Do mais novo (até 120).
    pub items: Vec<HrPayslip>,
}

/// A escala de quem está logado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrMySchedule {
    /// `false` sem vínculo ativo na organização.
    pub has_employment: bool,
    /// A escala e os dias previstos. `null` sem vínculo ativo.
    pub schedule: Option<HrEmploymentSchedule>,
}

/// Uma pesquisa vista por quem responde.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrMySurvey {
    /// `true` quando a pessoa já respondeu.
    pub answered: bool,
    /// A pesquisa (no detalhe, com as perguntas).
    pub survey: HrSurvey,
}

/// Página das minhas pesquisas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrMySurveysPage {
    /// As pesquisas abertas, da mais nova à mais velha, sem as perguntas.
    pub items: Vec<HrMySurvey>,
    /// Cursor da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for HrMySurveysPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for HrMySurveysPage {
    type Item = HrMySurvey;
    fn into_items(self) -> Vec<HrMySurvey> {
        self.items
    }
}

/// O meu espelho.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct HrMyTimeSheet {
    /// `null` sem vínculo ativo.
    pub sheet: Option<HrTimeSheet>,
}

/// Os próprios treinamentos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrMyTrainings {
    /// Falso sem vínculo ativo.
    pub has_employment: bool,
    /// Os obrigatórios do cargo e o histórico, quando há vínculo.
    pub trainings: Option<HrEmploymentTrainings>,
}

/// Um exame ocupacional. A restrição não vem aqui: só `has_restrictions`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrOccupationalExam {
    /// O motivo do cancelamento; vazio quando vale.
    pub cancel_reason: String,
    /// Quando registrou (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Quem registrou (membro).
    pub created_by: String,
    /// O documento do colaborador com o PDF do ASO; `null` sem anexo.
    pub document_id: Option<String>,
    /// O nome do colaborador; vazio quando o cadastro não devolve.
    pub employee_name: String,
    /// O vínculo.
    pub employment_id: String,
    /// O dia do exame (`AAAA-MM-DD`).
    pub exam_date: NaiveDate,
    /// Há restrição cifrada (só no `fit_with_restrictions`).
    pub has_restrictions: bool,
    /// Id (Snowflake).
    pub id: String,
    /// `admission`, `periodic`, `return_to_work`, `function_change` ou
    /// `dismissal`.
    pub kind: HrExamKind,
    /// Quando vence o próximo; `null` no demissional.
    pub next_due_on: Option<NaiveDate>,
    /// O CRM, só dígitos.
    pub physician_crm: String,
    /// O médico que assinou.
    pub physician_name: String,
    /// A UF do CRM.
    pub physician_uf: String,
    /// A matrícula do vínculo.
    pub registration_number: String,
    /// `fit`, `fit_with_restrictions` ou `unfit`.
    pub result: HrExamResult,
    /// `recorded` ou `cancelled`.
    pub status: HrExamStatus,
    /// Versão, para cancelar.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

/// O cancelamento de um exame lançado errado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrOccupationalExamCancelInput {
    /// O motivo (até 500).
    pub reason: String,
    /// A versão lida.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

impl HrOccupationalExamCancelInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(reason: impl Into<String>, version: i64) -> Self {
        Self {
            reason: reason.into(),
            version,
        }
    }
}

/// Um vínculo ativo sem ASO, com o ASO vencido ou vencendo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrOccupationalExamDue {
    /// A admissão (`AAAA-MM-DD`).
    pub admission_date: NaiveDate,
    /// O nome do colaborador; vazio quando o cadastro não devolve.
    pub employee_name: String,
    /// O vínculo.
    pub employment_id: String,
    /// O tipo do vínculo (`clt`, `apprentice` ou `temporary`).
    pub employment_kind: HrEmploymentKind,
    /// O dia do último exame; `null` em `missing`.
    pub last_exam_date: Option<NaiveDate>,
    /// O último exame; `null` em `missing`.
    pub last_exam_id: Option<String>,
    /// O tipo do último exame; `null` em `missing`.
    pub last_kind: Option<HrExamKind>,
    /// Quando vence; `null` em `missing`.
    pub next_due_on: Option<NaiveDate>,
    /// A matrícula.
    pub registration_number: String,
    /// `missing` (sem exame), `overdue` (vencido) ou `due` (vencendo).
    pub state: HrExamDueState,
}

/// Um exame novo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrOccupationalExamInput {
    /// O documento do colaborador com o PDF do ASO (já enviado pela aba
    /// Documentos).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub document_id: Nullable<String>,
    /// O vínculo.
    pub employment_id: String,
    /// O dia do exame (`AAAA-MM-DD`): não futuro, nunca mais de 90 dias antes
    /// da admissão; o admissional até a admissão; depois do desligamento só o
    /// demissional, até 10 dias depois do último dia.
    pub exam_date: NaiveDate,
    /// `admission`, `periodic`, `return_to_work`, `function_change` ou
    /// `dismissal`.
    pub kind: HrExamKind,
    /// O CRM, só dígitos (1 a 10).
    pub physician_crm: String,
    /// O médico que assinou (até 120).
    pub physician_name: String,
    /// A UF do CRM.
    pub physician_uf: String,
    /// A restrição, só no `fit_with_restrictions` (até 2000; vai cifrada).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub restrictions: Option<String>,
    /// `fit`, `fit_with_restrictions` ou `unfit`.
    pub result: HrExamResult,
    /// Meses até o próximo exame, pelo PCMSO (1 a 24); `0` no demissional.
    pub valid_months: i32,
}

impl HrOccupationalExamInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(required: HrOccupationalExamInputRequired) -> Self {
        Self {
            employment_id: required.employment_id,
            exam_date: required.exam_date,
            kind: required.kind,
            physician_crm: required.physician_crm,
            physician_name: required.physician_name,
            physician_uf: required.physician_uf,
            result: required.result,
            valid_months: required.valid_months,
            document_id: Nullable::Absent,
            restrictions: None,
        }
    }

    /// Preenche `document_id`.
    #[must_use]
    #[inline]
    pub fn document_id(mut self, document_id: impl Into<Nullable<String>>) -> Self {
        self.document_id = document_id.into();
        self
    }

    /// Preenche `restrictions`.
    #[must_use]
    #[inline]
    pub fn restrictions(mut self, restrictions: impl Into<String>) -> Self {
        self.restrictions = Some(restrictions.into());
        self
    }
}

/// Campos obrigatórios de [`HrOccupationalExamInput`].
#[derive(Debug, Clone, PartialEq)]
pub struct HrOccupationalExamInputRequired {
    /// O vínculo.
    pub employment_id: String,
    /// O dia do exame (`AAAA-MM-DD`): não futuro, nunca mais de 90 dias antes
    /// da admissão; o admissional até a admissão; depois do desligamento só o
    /// demissional, até 10 dias depois do último dia.
    pub exam_date: NaiveDate,
    /// `admission`, `periodic`, `return_to_work`, `function_change` ou
    /// `dismissal`.
    pub kind: HrExamKind,
    /// O CRM, só dígitos (1 a 10).
    pub physician_crm: String,
    /// O médico que assinou (até 120).
    pub physician_name: String,
    /// A UF do CRM.
    pub physician_uf: String,
    /// `fit`, `fit_with_restrictions` ou `unfit`.
    pub result: HrExamResult,
    /// Meses até o próximo exame, pelo PCMSO (1 a 24); `0` no demissional.
    pub valid_months: i32,
}

/// A restrição aberta de um exame.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrOccupationalExamRestrictions {
    /// O exame.
    pub exam_id: String,
    /// O texto da restrição; vazio quando o exame não tem.
    pub restrictions: String,
}

/// Os exames de um vínculo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrOccupationalExams {
    /// Do mais novo para o mais velho (até 200).
    pub items: Vec<HrOccupationalExam>,
}

/// O painel de vencimentos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrOccupationalExamsDue {
    /// Os sem exame primeiro, depois do vencimento mais antigo ao mais novo.
    pub items: Vec<HrOccupationalExamDue>,
    /// Havia mais de 2000 vínculos e o painel cortou.
    pub truncated: bool,
}

/// O ciclo aberto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrOpenedReviewCycle {
    /// O ciclo.
    pub cycle: HrReviewCycle,
    /// Pessoas avaliadas sem gestor na linha de reporte (ninguém faz a
    /// avaliação do gestor delas).
    pub without_manager: i32,
}

/// O organograma, em pré-ordem (pai antes dos filhos).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrOrgChart {
    /// Cursor da próxima página; vazio na última.
    pub next_page_token: String,
    /// Os nós da página, na pré-ordem.
    pub nodes: Vec<HrOrgChartNode>,
}

impl crate::Page for HrOrgChart {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for HrOrgChart {
    type Item = HrOrgChartNode;
    fn into_items(self) -> Vec<HrOrgChartNode> {
        self.nodes
    }
}

/// Um nó do organograma.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrOrgChartNode {
    /// Profundidade a partir da raiz pedida (a raiz é 0).
    pub depth: i32,
    /// Quem ocupa a posição. Vazio = vaga.
    pub occupants: Vec<HrOrgChartOccupant>,
    /// Id da posição pai. `null` na raiz.
    pub parent_id: Option<String>,
    /// A posição do nó.
    pub position: Option<HrPosition>,
}

/// Quem ocupa uma posição do organograma.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrOrgChartOccupant {
    /// Vínculo do ocupante.
    pub employment_id: String,
    /// Membro do IAM. `null` = sem acesso ao sistema.
    pub member_id: Option<String>,
    /// Pessoa do cadastro.
    pub person_id: String,
    /// Matrícula.
    pub registration_number: String,
}

/// Uma pessoa na estrutura: só identificação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrOrgPerson {
    /// Vínculo.
    pub employment_id: String,
    /// Cargo. `null` = sem cargo.
    pub job_id: Option<String>,
    /// Nome do cargo.
    pub job_name: String,
    /// Membro do IAM. `null` = sem acesso ao sistema.
    pub member_id: Option<String>,
    /// Nome da pessoa.
    pub name: String,
    /// Pessoa do cadastro.
    pub person_id: String,
    /// Posição. `null` = sem posição.
    pub position_id: Option<String>,
    /// Matrícula. No diretório de colegas (`/v1/me/hr/colleagues`) vem vazia
    /// para quem não lê o vínculo da pessoa.
    pub registration_number: String,
    /// `active` ou `on_leave` (o vínculo consultado pode estar em outra). No
    /// diretório de colegas, quem não lê o vínculo da pessoa vê o afastado
    /// como `active`: afastamento pode revelar licença médica.
    pub status: HrEmploymentStatus,
    /// Unidade do IAM. `null` = sem unidade.
    pub unit_id: Option<String>,
}

/// A parte de um centro de custo no rateio de uma guia.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrPayrollAllocation {
    /// O valor.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// O centro de custo.
    pub cost_center_id: String,
}

/// A folha calculada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrPayrollCalculated {
    /// O rascunho gravado, para conferir e fechar.
    pub run: HrPayrollRun,
    /// Quem ficou fora e por quê.
    pub skipped: Vec<HrPayrollSkipped>,
}

/// O pedido de cálculo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrPayrollCalculationInput {
    /// O percentual do adiantamento, de 1 a 60 (só no `advance`; sem ele, 40).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub advance_percent: Nullable<i32>,
    /// A competência (`AAAA-MM`), de 2025 até o mês que vem.
    pub competence: String,
    /// Só estes vínculos (até 500); vazio é todos os que entram no tipo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub employment_ids: Option<Vec<String>>,
    /// O tipo: `monthly`, `advance`, `thirteenth_first`,
    /// `thirteenth_second`, `vacation`, `termination` ou `complementary`.
    pub kind: HrPayrollRunKind,
    /// O pagamento (`AAAA-MM-DD`). Sem ele, a mensal paga no dia útil da
    /// configuração, a rescisão em 10 dias do último dia, as férias 2 dias
    /// antes do início e os outros tipos no fim da competência.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub pay_date: Nullable<NaiveDate>,
}

impl HrPayrollCalculationInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(competence: impl Into<String>, kind: HrPayrollRunKind) -> Self {
        Self {
            competence: competence.into(),
            kind,
            advance_percent: Nullable::Absent,
            employment_ids: None,
            pay_date: Nullable::Absent,
        }
    }

    /// Preenche `advance_percent`.
    #[must_use]
    #[inline]
    pub fn advance_percent(mut self, advance_percent: impl Into<Nullable<i32>>) -> Self {
        self.advance_percent = advance_percent.into();
        self
    }

    /// Preenche `employment_ids`.
    #[must_use]
    #[inline]
    pub fn employment_ids(
        mut self,
        employment_ids: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.employment_ids = Some(employment_ids.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `pay_date`.
    #[must_use]
    #[inline]
    pub fn pay_date(mut self, pay_date: impl Into<Nullable<NaiveDate>>) -> Self {
        self.pay_date = pay_date.into();
        self
    }
}

/// O fechamento ou o reenvio: a folha e o que chegou ao financeiro agora.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrPayrollDispatch {
    /// A folha, com os títulos atualizados.
    pub detail: HrPayrollRunDetail,
    /// Títulos no financeiro com o rateio feito (os de antes inclusive).
    pub done: i32,
    /// Recusados pelo financeiro agora.
    pub failed: i32,
    /// Ficaram para o próximo reenvio (prazo, financeiro fora).
    pub pending: i32,
}

/// Um vínculo na folha, com as somas e o holerite.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrPayrollEmployee {
    /// O nome.
    pub employee_name: String,
    /// O vínculo.
    pub employment_id: String,
    /// O holerite; `null` antes do fechamento.
    pub payslip_id: Option<String>,
    /// `pending`, `stored` ou `dead`; `null` antes do fechamento.
    pub payslip_status: Option<HrPayslipStatus>,
    /// A matrícula.
    pub registration_number: String,
    /// As somas do vínculo.
    pub totals: HrPayrollTotals,
}

/// Os lançamentos da competência.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrPayrollEntries {
    /// Pela matrícula (até 5000).
    pub items: Vec<HrPayrollEntry>,
}

/// Um lançamento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrPayrollEntry {
    /// O valor.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// A competência (`AAAA-MM`).
    pub competence: String,
    /// Quando.
    pub created_at: DateTime<Utc>,
    /// O membro que lançou.
    pub created_by: String,
    /// O nome.
    pub employee_name: String,
    /// O vínculo.
    pub employment_id: String,
    /// Id (Snowflake).
    pub id: String,
    /// O código da rubrica.
    pub item_code: String,
    /// A rubrica.
    pub item_id: String,
    /// O nome da rubrica.
    pub item_name: String,
    /// O tipo da rubrica.
    pub kind: HrPayrollItemKind,
    /// O porquê.
    pub note: String,
    /// Quantidade, horas ou percentual, só para o holerite.
    pub reference: String,
    /// A matrícula.
    pub registration_number: String,
    /// O tipo de folha em que entra.
    pub run_kind: HrPayrollRunKind,
}

/// Um lançamento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrPayrollEntryInput {
    /// O valor (texto decimal, até 2 casas, maior que zero, até 10 milhões).
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// A competência (`AAAA-MM`), de 2025 até o mês que vem.
    pub competence: String,
    /// O vínculo.
    pub employment_id: String,
    /// A rubrica da organização, ativa.
    pub item_id: String,
    /// O porquê (até 200).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Quantidade, horas ou percentual, só para o holerite (até 20).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    /// O tipo de folha em que entra: `monthly`, `advance`,
    /// `thirteenth_first`, `thirteenth_second`, `vacation`, `termination`
    /// ou `complementary`.
    pub run_kind: HrPayrollRunKind,
}

impl HrPayrollEntryInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        amount: Decimal,
        competence: impl Into<String>,
        employment_id: impl Into<String>,
        item_id: impl Into<String>,
        run_kind: HrPayrollRunKind,
    ) -> Self {
        Self {
            amount,
            competence: competence.into(),
            employment_id: employment_id.into(),
            item_id: item_id.into(),
            run_kind,
            note: None,
            reference: None,
        }
    }

    /// Preenche `note`.
    #[must_use]
    #[inline]
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// Preenche `reference`.
    #[must_use]
    #[inline]
    pub fn reference(mut self, reference: impl Into<String>) -> Self {
        self.reference = Some(reference.into());
        self
    }
}

/// Uma linha do arquivo que não entrou.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrPayrollError {
    /// `bad_line`, `unknown_employee`, `outside_competence` ou
    /// `negative_net`.
    pub code: HrPayrollErrorCode,
    /// O motivo.
    pub detail: String,
    /// A matrícula ou o CPF mascarado da linha.
    pub identifier: String,
    /// O número da linha no arquivo.
    pub line_no: i32,
}

string_enum! {
    /// Erro de uma linha do arquivo de folha: só documenta os valores, o fio é texto.
    pub enum HrPayrollErrorCode {
        BadLine = "bad_line",
        UnknownEmployee = "unknown_employee",
        OutsideCompetence = "outside_competence",
        NegativeNet = "negative_net",
    }
}

/// O arquivo da folha a importar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrPayrollImportInput {
    /// A competência (`AAAA-MM`), no máximo o mês que vem.
    pub competence: String,
    /// O CSV em texto (`;` ou `,`), com cabeçalho e uma linha por rubrica de
    /// cada vínculo (até 2 MiB). O front lê o arquivo em UTF-8 e cai para
    /// Windows-1252 quando não é.
    pub content: String,
    /// O nome do arquivo, só para a lista (até 200).
    pub file_name: String,
    /// O tipo: `monthly`, `advance`, `thirteenth_first`,
    /// `thirteenth_second`, `vacation`, `termination` ou `complementary`.
    pub kind: HrPayrollRunKind,
    /// O pagamento (`AAAA-MM-DD`). Sem ele, a mensal paga no dia útil da
    /// configuração do mês seguinte; os outros tipos exigem.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub pay_date: Nullable<NaiveDate>,
    /// O sistema de folha de onde veio (até 60), só para a lista.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_system: Option<String>,
}

impl HrPayrollImportInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        competence: impl Into<String>,
        content: impl Into<String>,
        file_name: impl Into<String>,
        kind: HrPayrollRunKind,
    ) -> Self {
        Self {
            competence: competence.into(),
            content: content.into(),
            file_name: file_name.into(),
            kind,
            pay_date: Nullable::Absent,
            source_system: None,
        }
    }

    /// Preenche `pay_date`.
    #[must_use]
    #[inline]
    pub fn pay_date(mut self, pay_date: impl Into<Nullable<NaiveDate>>) -> Self {
        self.pay_date = pay_date.into();
        self
    }

    /// Preenche `source_system`.
    #[must_use]
    #[inline]
    pub fn source_system(mut self, source_system: impl Into<String>) -> Self {
        self.source_system = Some(source_system.into());
        self
    }
}

/// Uma rubrica da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrPayrollItem {
    /// Arquivada não recebe lançamento novo.
    pub active: bool,
    /// Entra na média das variáveis nas férias, no 13º e na rescisão, junto
    /// das horas extras, do DSR e do adicional noturno do sistema.
    pub averaged: bool,
    /// O código na folha (maiúsculas, único na organização).
    pub code: String,
    /// Quando.
    pub created_at: DateTime<Utc>,
    /// O membro que criou.
    pub created_by: String,
    /// Entra na base do FGTS.
    pub fgts: bool,
    /// Id (Snowflake).
    pub id: String,
    /// Entra na base do INSS.
    pub inss: bool,
    /// Entra na base do IRRF.
    pub irrf: bool,
    /// `earning`, `deduction` ou `informative`.
    pub kind: HrPayrollItemKind,
    /// O nome no holerite.
    pub name: String,
    /// Versão, para mudar e arquivar.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

/// Uma rubrica da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrPayrollItemInput {
    /// Entra na média das variáveis nas férias, no 13º e na rescisão (só
    /// `earning`; o padrão é não).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub averaged: Option<bool>,
    /// O código (até 20: letra, número, `-`, `_` e `.`), fora dos do sistema.
    pub code: String,
    /// Entra na base do FGTS.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fgts: Option<bool>,
    /// Entra na base do INSS.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inss: Option<bool>,
    /// Entra na base do IRRF.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub irrf: Option<bool>,
    /// `earning`, `deduction` ou `informative` (encargo é só do sistema).
    pub kind: HrPayrollItemKind,
    /// O nome no holerite (até 120).
    pub name: String,
    /// A versão lida, só na mudança.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub version: Option<i64>,
}

impl HrPayrollItemInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(code: impl Into<String>, kind: HrPayrollItemKind, name: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            kind,
            name: name.into(),
            averaged: None,
            fgts: None,
            inss: None,
            irrf: None,
            version: None,
        }
    }

    /// Preenche `averaged`.
    #[must_use]
    #[inline]
    pub fn averaged(mut self, averaged: bool) -> Self {
        self.averaged = Some(averaged);
        self
    }

    /// Preenche `fgts`.
    #[must_use]
    #[inline]
    pub fn fgts(mut self, fgts: bool) -> Self {
        self.fgts = Some(fgts);
        self
    }

    /// Preenche `inss`.
    #[must_use]
    #[inline]
    pub fn inss(mut self, inss: bool) -> Self {
        self.inss = Some(inss);
        self
    }

    /// Preenche `irrf`.
    #[must_use]
    #[inline]
    pub fn irrf(mut self, irrf: bool) -> Self {
        self.irrf = Some(irrf);
        self
    }

    /// Preenche `version`.
    #[must_use]
    #[inline]
    pub fn version(mut self, version: i64) -> Self {
        self.version = Some(version);
        self
    }
}

string_enum! {
    /// Natureza da rubrica cadastrada pela organização: só documenta os valores, o fio é texto.
    pub enum HrPayrollItemKind {
        Earning = "earning",
        Deduction = "deduction",
        Informative = "informative",
    }
}

/// Versão lida, para arquivar e reativar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrPayrollItemVersionInput {
    /// A versão lida.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

impl HrPayrollItemVersionInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(version: i64) -> Self {
        Self { version }
    }
}

/// As rubricas da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrPayrollItems {
    /// Pelo código (até 300).
    pub items: Vec<HrPayrollItem>,
}

/// Uma linha da folha, como veio do arquivo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrPayrollLine {
    /// O valor.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// O vínculo.
    pub employment_id: String,
    /// `earning`, `deduction`, `employer_charge` ou `informative`.
    pub kind: HrPayrollLineKind,
    /// O número da linha no arquivo.
    pub line_no: i32,
    /// A referência (dias, horas, percentual), como veio.
    pub reference: String,
    /// A guia: `none`, `inss`, `irrf` ou `fgts`.
    pub remittance: HrPayrollRemittance,
    /// O código da rubrica no sistema de folha.
    pub rubric_code: String,
    /// A descrição da rubrica.
    pub rubric_name: String,
}

string_enum! {
    /// Natureza da rubrica na folha: só documenta os valores, o fio é texto.
    pub enum HrPayrollLineKind {
        Earning = "earning",
        Deduction = "deduction",
        EmployerCharge = "employer_charge",
        Informative = "informative",
    }
}

/// As linhas da folha.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrPayrollLines {
    /// Na ordem do arquivo (vínculo, linha).
    pub items: Vec<HrPayrollLine>,
    /// Cursor da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for HrPayrollLines {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for HrPayrollLines {
    type Item = HrPayrollLine;
    fn into_items(self) -> Vec<HrPayrollLine> {
        self.items
    }
}

/// Um título da folha no financeiro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrPayrollPosting {
    /// O rateio da guia; vazio com um centro só.
    pub allocations: Vec<HrPayrollAllocation>,
    /// O valor.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Tentativas.
    pub attempts: i32,
    /// O centro de custo do título; `null` sem.
    pub cost_center_id: Option<String>,
    /// A pessoa credora.
    pub creditor_person_id: String,
    /// O número do documento no título.
    pub document_number: String,
    /// O vencimento (`AAAA-MM-DD`).
    pub due_date: NaiveDate,
    /// O vínculo do líquido; `null` na guia.
    pub employment_id: Option<String>,
    /// Id (Snowflake).
    pub id: String,
    /// `net` (líquido de um vínculo), `inss`, `irrf` ou `fgts` (guias).
    pub kind: HrPayrollPostingKind,
    /// O último motivo de recusa ou falha.
    pub last_error: String,
    /// O título no financeiro; `null` antes de chegar.
    pub payable_id: Option<String>,
    /// `pending` (não chegou), `created` (sem o rateio), `done` ou `failed`
    /// (o financeiro recusou: ver `last_error`).
    pub status: HrPayrollPostingStatus,
}

string_enum! {
    /// Título que a folha leva ao financeiro: só documenta os valores, o fio é texto.
    pub enum HrPayrollPostingKind {
        Net = "net",
        Inss = "inss",
        Irrf = "irrf",
        Fgts = "fgts",
    }
}

string_enum! {
    /// Situação do título da folha no financeiro: só documenta os valores, o fio é texto.
    pub enum HrPayrollPostingStatus {
        Pending = "pending",
        Created = "created",
        Done = "done",
        Failed = "failed",
    }
}

string_enum! {
    /// Guia em que a rubrica entra: só documenta os valores, o fio é texto.
    pub enum HrPayrollRemittance {
        None = "none",
        Inss = "inss",
        Irrf = "irrf",
        Fgts = "fgts",
    }
}

/// Uma folha importada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrPayrollRun {
    /// Quando fechou.
    pub closed_at: Option<DateTime<Utc>>,
    /// Quem fechou; `null` aberta.
    pub closed_by: Option<String>,
    /// A competência (`AAAA-MM`).
    pub competence: String,
    /// Quando descartou.
    pub discarded_at: Option<DateTime<Utc>>,
    /// Quem descartou; `null` sem descarte.
    pub discarded_by: Option<String>,
    /// Vínculos na folha.
    pub employee_count: i32,
    /// Linhas que não entraram; com erro a folha não fecha.
    pub error_count: i32,
    /// O nome do arquivo.
    pub file_name: String,
    /// Id (Snowflake).
    pub id: String,
    /// Quando.
    pub imported_at: DateTime<Utc>,
    /// O membro que importou.
    pub imported_by: String,
    /// `monthly`, `advance`, `thirteenth_first`, `thirteenth_second`,
    /// `vacation`, `termination` ou `complementary`.
    pub kind: HrPayrollRunKind,
    /// Linhas que entraram.
    pub line_count: i32,
    /// O pagamento do líquido (`AAAA-MM-DD`).
    pub pay_date: NaiveDate,
    /// O sistema de folha de onde veio o arquivo.
    pub source_system: String,
    /// `draft` (conferência), `closed` ou `discarded`.
    pub status: HrPayrollRunStatus,
    /// As somas da folha.
    pub totals: HrPayrollTotals,
    /// Versão, para descartar e fechar.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

/// A folha com tudo o que a conferência mostra.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrPayrollRunDetail {
    /// Os vínculos, com as somas.
    pub employees: Vec<HrPayrollEmployee>,
    /// As linhas que não entraram.
    pub errors: Vec<HrPayrollError>,
    /// Os títulos no financeiro (depois do fechamento).
    pub postings: Vec<HrPayrollPosting>,
    /// A folha.
    pub run: HrPayrollRun,
    /// Os avisos (só no rascunho da mensal).
    pub warnings: Vec<HrPayrollWarning>,
}

string_enum! {
    /// Tipo de folha: só documenta os valores, o fio é texto.
    pub enum HrPayrollRunKind {
        Monthly = "monthly",
        Advance = "advance",
        ThirteenthFirst = "thirteenth_first",
        ThirteenthSecond = "thirteenth_second",
        Vacation = "vacation",
        Termination = "termination",
        Complementary = "complementary",
    }
}

string_enum! {
    /// Situação da folha: só documenta os valores, o fio é texto.
    pub enum HrPayrollRunStatus {
        Draft = "draft",
        Closed = "closed",
        Discarded = "discarded",
    }
}

/// Página de folhas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrPayrollRunsPage {
    /// As folhas, da importação mais nova.
    pub items: Vec<HrPayrollRun>,
    /// Cursor da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for HrPayrollRunsPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for HrPayrollRunsPage {
    type Item = HrPayrollRun;
    fn into_items(self) -> Vec<HrPayrollRun> {
        self.items
    }
}

/// A configuração da folha da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrPayrollSettings {
    /// A categoria de lançamento do financeiro.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub category_id: Nullable<String>,
    /// A conta contábil, quando não há categoria.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub chart_of_account_id: Nullable<String>,
    /// O CNPJ ou CPF do empregador no holerite (até 20).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub employer_document: Option<String>,
    /// O nome do empregador no holerite (até 120).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub employer_name: Option<String>,
    /// A pessoa credora da guia do FGTS.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub fgts_creditor_person_id: Nullable<String>,
    /// A pessoa credora da guia do INSS.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub inss_creditor_person_id: Nullable<String>,
    /// A pessoa credora da guia do IRRF.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub irrf_creditor_person_id: Nullable<String>,
    /// O dia útil do pagamento da folha mensal (1 a 5; o quinto é o teto da
    /// CLT, art. 459).
    pub pay_business_day: i32,
    /// Liga o envio dos títulos ao financeiro no fechamento.
    pub send_to_finance: bool,
    /// A versão lida; 0 quando nunca foi gravada.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
    /// A carteira de onde sai o pagamento (obrigatória com o envio).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub wallet_id: Nullable<String>,
}

impl HrPayrollSettings {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(pay_business_day: i32, send_to_finance: bool, version: i64) -> Self {
        Self {
            pay_business_day,
            send_to_finance,
            version,
            category_id: Nullable::Absent,
            chart_of_account_id: Nullable::Absent,
            employer_document: None,
            employer_name: None,
            fgts_creditor_person_id: Nullable::Absent,
            inss_creditor_person_id: Nullable::Absent,
            irrf_creditor_person_id: Nullable::Absent,
            wallet_id: Nullable::Absent,
        }
    }

    /// Preenche `category_id`.
    #[must_use]
    #[inline]
    pub fn category_id(mut self, category_id: impl Into<Nullable<String>>) -> Self {
        self.category_id = category_id.into();
        self
    }

    /// Preenche `chart_of_account_id`.
    #[must_use]
    #[inline]
    pub fn chart_of_account_id(mut self, chart_of_account_id: impl Into<Nullable<String>>) -> Self {
        self.chart_of_account_id = chart_of_account_id.into();
        self
    }

    /// Preenche `employer_document`.
    #[must_use]
    #[inline]
    pub fn employer_document(mut self, employer_document: impl Into<String>) -> Self {
        self.employer_document = Some(employer_document.into());
        self
    }

    /// Preenche `employer_name`.
    #[must_use]
    #[inline]
    pub fn employer_name(mut self, employer_name: impl Into<String>) -> Self {
        self.employer_name = Some(employer_name.into());
        self
    }

    /// Preenche `fgts_creditor_person_id`.
    #[must_use]
    #[inline]
    pub fn fgts_creditor_person_id(
        mut self,
        fgts_creditor_person_id: impl Into<Nullable<String>>,
    ) -> Self {
        self.fgts_creditor_person_id = fgts_creditor_person_id.into();
        self
    }

    /// Preenche `inss_creditor_person_id`.
    #[must_use]
    #[inline]
    pub fn inss_creditor_person_id(
        mut self,
        inss_creditor_person_id: impl Into<Nullable<String>>,
    ) -> Self {
        self.inss_creditor_person_id = inss_creditor_person_id.into();
        self
    }

    /// Preenche `irrf_creditor_person_id`.
    #[must_use]
    #[inline]
    pub fn irrf_creditor_person_id(
        mut self,
        irrf_creditor_person_id: impl Into<Nullable<String>>,
    ) -> Self {
        self.irrf_creditor_person_id = irrf_creditor_person_id.into();
        self
    }

    /// Preenche `wallet_id`.
    #[must_use]
    #[inline]
    pub fn wallet_id(mut self, wallet_id: impl Into<Nullable<String>>) -> Self {
        self.wallet_id = wallet_id.into();
        self
    }
}

string_enum! {
    /// Por que um vínculo fica de fora do cálculo: só documenta os valores, o fio é texto.
    pub enum HrPayrollSkipReason {
        KindExcluded = "kind_excluded",
        NoPaidDay = "no_paid_day",
        NothingDue = "nothing_due",
    }
}

/// Um vínculo que ficou fora do cálculo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrPayrollSkipped {
    /// O vínculo.
    pub employment_id: String,
    /// `kind_excluded` (a natureza não entra nesta folha), `no_paid_day`
    /// (sem dia pago na competência) ou `nothing_due` (nada a pagar).
    pub reason: HrPayrollSkipReason,
    /// A matrícula.
    pub registration_number: String,
}

/// Uma versão das tabelas legais, valendo de `valid_from` até a seguinte.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrPayrollTable {
    /// A remuneração até a qual o salário-família é pago.
    #[serde(with = "crate::wire::exact")]
    pub family_income_limit: Decimal,
    /// A cota do salário-família por filho.
    #[serde(with = "crate::wire::exact")]
    pub family_quota: Decimal,
    /// FGTS do aprendiz, em percentual.
    #[serde(with = "crate::wire::exact")]
    pub fgts_apprentice_rate: Decimal,
    /// FGTS, em percentual.
    #[serde(with = "crate::wire::exact")]
    pub fgts_rate: Decimal,
    /// A alíquota do contribuinte individual (diretor não empregado e sócio).
    #[serde(with = "crate::wire::exact")]
    pub individual_inss_rate: Decimal,
    /// INSS do empregado, faixas progressivas.
    pub inss: Vec<HrInssBracket>,
    /// O teto do salário de contribuição.
    #[serde(with = "crate::wire::exact")]
    pub inss_ceiling: Decimal,
    /// IRRF mensal, faixas.
    pub irrf: Vec<HrIrrfBracket>,
    /// A dedução por dependente.
    #[serde(with = "crate::wire::exact")]
    pub irrf_dependent: Decimal,
    /// O imposto igual ou menor que isto não é retido.
    #[serde(with = "crate::wire::exact")]
    pub irrf_min_withholding: Decimal,
    /// O desconto simplificado mensal.
    #[serde(with = "crate::wire::exact")]
    pub irrf_simplified: Decimal,
    /// O salário mínimo nacional.
    #[serde(with = "crate::wire::exact")]
    pub minimum_wage: Decimal,
    /// A redução mensal; `null` quando a lei do ano não tem.
    pub reduction: Option<HrIrrfReduction>,
    /// De onde vieram os números (portaria, lei, instrução normativa).
    pub source: String,
    /// O primeiro mês em que vale (`AAAA-MM`).
    pub valid_from: String,
}

/// As tabelas legais e as rubricas do sistema.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrPayrollTables {
    /// Pelo código.
    pub rubrics: Vec<HrSystemRubric>,
    /// Da versão mais velha para a mais nova.
    pub tables: Vec<HrPayrollTable>,
}

/// As somas, em texto decimal.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrPayrollTotals {
    /// Descontos.
    #[serde(with = "crate::wire::exact")]
    pub deductions: Decimal,
    /// Proventos.
    #[serde(with = "crate::wire::exact")]
    pub earnings: Decimal,
    /// Encargos do empregador (FGTS, INSS patronal), fora do líquido.
    #[serde(with = "crate::wire::exact")]
    pub employer_charges: Decimal,
    /// Líquido (proventos menos descontos).
    #[serde(with = "crate::wire::exact")]
    pub net: Decimal,
}

/// Versão lida, para descartar e fechar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrPayrollVersionInput {
    /// A versão lida.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

impl HrPayrollVersionInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(version: i64) -> Self {
        Self { version }
    }
}

/// Um aviso da conferência (não impede o fechamento).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrPayrollWarning {
    /// `missing_employee` (ativo na competência e fora do arquivo) ou
    /// `time_not_closed` (com marcação no mês e espelho sem fechamento).
    pub code: HrPayrollWarningCode,
    /// O nome.
    pub employee_name: String,
    /// O vínculo.
    pub employment_id: String,
    /// A matrícula.
    pub registration_number: String,
}

string_enum! {
    /// Aviso da conferência da folha: só documenta os valores, o fio é texto.
    pub enum HrPayrollWarningCode {
        MissingEmployee = "missing_employee",
        TimeNotClosed = "time_not_closed",
    }
}

/// Um holerite meu.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrPayslip {
    /// A competência (`AAAA-MM`).
    pub competence: String,
    /// O vínculo.
    pub employment_id: String,
    /// Id (Snowflake).
    pub id: String,
    /// O tipo da folha.
    pub kind: HrPayrollRunKind,
    /// O líquido.
    #[serde(with = "crate::wire::exact")]
    pub net: Decimal,
    /// O pagamento (`AAAA-MM-DD`).
    pub pay_date: NaiveDate,
    /// A folha.
    pub run_id: String,
    /// `pending` (sendo gerado), `stored` (para baixar) ou `dead`.
    pub status: HrPayslipStatus,
    /// Quando o PDF ficou pronto; `null` antes.
    pub stored_at: Option<DateTime<Utc>>,
}

string_enum! {
    /// Situação do holerite: só documenta os valores, o fio é texto.
    pub enum HrPayslipStatus {
        Pending = "pending",
        Stored = "stored",
        Dead = "dead",
    }
}

/// Um obrigatório que não está em dia.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct HrPendingTraining {
    /// A pessoa.
    pub person: Option<HrOrgPerson>,
    /// O obrigatório e a situação.
    pub required: Option<HrRequiredTraining>,
}

/// Página de pendências.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrPendingTrainingsPage {
    /// Vínculo e treinamento obrigatório que não está em dia.
    pub items: Vec<HrPendingTraining>,
    /// Cursor da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for HrPendingTrainingsPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for HrPendingTrainingsPage {
    type Item = HrPendingTraining;
    fn into_items(self) -> Vec<HrPendingTraining> {
        self.items
    }
}

/// Um dia previsto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrPlannedDay {
    /// Intervalo do turno, em minutos.
    pub break_minutes: i32,
    /// O dia (`AAAA-MM-DD`).
    pub date: NaiveDate,
    /// Fim do turno (`HH:MM`). Menor ou igual ao início = dia seguinte.
    pub end: Option<String>,
    /// Minutos esperados no dia (0 em folga).
    pub expected_minutes: i32,
    /// Nome do feriado. `null` em dia comum.
    pub holiday: Option<String>,
    /// Início do turno (`HH:MM`). `null` em folga, feriado e escala flexível.
    pub start: Option<String>,
    /// A escala que valia no dia. `null` sem atribuição ou fora do vínculo.
    pub work_schedule_id: Option<String>,
}

/// Uma posição do organograma.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrPosition {
    /// Prevista no orçamento.
    pub budgeted: bool,
    /// Extinção (`AAAA-MM-DD`). `null` = viva.
    pub closed_at: Option<NaiveDate>,
    /// Código da posição.
    pub code: String,
    /// Centro de custo do Pay. `null` = não informado.
    pub cost_center_id: Option<String>,
    /// Teto de ocupantes da posição compartilhada.
    pub headcount_limit: i32,
    /// Id (Snowflake).
    pub id: String,
    /// Chefe da unidade.
    pub is_unit_head: bool,
    /// Cargo da posição.
    pub job_id: String,
    /// Nome do cargo, para exibir sem outra consulta.
    pub job_name: String,
    /// Ocupantes hoje.
    pub occupied: i32,
    /// Abertura (`AAAA-MM-DD`). `null` = não informada.
    pub opened_at: Option<NaiveDate>,
    /// Posição a que responde. `null` = raiz do organograma.
    pub reports_to_position_id: Option<String>,
    /// Ocupação por número (ex.: "Atendente", 12 pessoas).
    pub shared: bool,
    /// `open`, `filled`, `frozen` ou `closed`.
    pub status: HrPositionStatus,
    /// Unidade do IAM.
    pub unit_id: String,
    /// Versão para a edição concorrente.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
    /// Carga horária semanal (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub workload_hours_week: Decimal,
}

/// Uma posição (criação ou edição). A edição manda o registro inteiro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrPositionInput {
    /// Prevista no orçamento.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub budgeted: Option<bool>,
    /// Código da posição.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// Centro de custo do Pay. Vazio = não informado.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost_center_id: Option<String>,
    /// Teto de ocupantes da posição compartilhada.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub headcount_limit: Option<i32>,
    /// Chefe da unidade.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_unit_head: Option<bool>,
    /// Cargo.
    pub job_id: String,
    /// Posição a que responde. Vazio = raiz.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reports_to_position_id: Option<String>,
    /// Ocupação por número (várias pessoas na mesma posição).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shared: Option<bool>,
    /// Unidade do IAM.
    pub unit_id: String,
    /// Na edição, a versão lida (velha = `409`). Ignorada na criação.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub version: Option<i64>,
    /// Carga horária semanal (decimal em texto).
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub workload_hours_week: Option<Decimal>,
}

impl HrPositionInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(job_id: impl Into<String>, unit_id: impl Into<String>) -> Self {
        Self {
            job_id: job_id.into(),
            unit_id: unit_id.into(),
            budgeted: None,
            code: None,
            cost_center_id: None,
            headcount_limit: None,
            is_unit_head: None,
            reports_to_position_id: None,
            shared: None,
            version: None,
            workload_hours_week: None,
        }
    }

    /// Preenche `budgeted`.
    #[must_use]
    #[inline]
    pub fn budgeted(mut self, budgeted: bool) -> Self {
        self.budgeted = Some(budgeted);
        self
    }

    /// Preenche `code`.
    #[must_use]
    #[inline]
    pub fn code(mut self, code: impl Into<String>) -> Self {
        self.code = Some(code.into());
        self
    }

    /// Preenche `cost_center_id`.
    #[must_use]
    #[inline]
    pub fn cost_center_id(mut self, cost_center_id: impl Into<String>) -> Self {
        self.cost_center_id = Some(cost_center_id.into());
        self
    }

    /// Preenche `headcount_limit`.
    #[must_use]
    #[inline]
    pub fn headcount_limit(mut self, headcount_limit: i32) -> Self {
        self.headcount_limit = Some(headcount_limit);
        self
    }

    /// Preenche `is_unit_head`.
    #[must_use]
    #[inline]
    pub fn is_unit_head(mut self, is_unit_head: bool) -> Self {
        self.is_unit_head = Some(is_unit_head);
        self
    }

    /// Preenche `reports_to_position_id`.
    #[must_use]
    #[inline]
    pub fn reports_to_position_id(mut self, reports_to_position_id: impl Into<String>) -> Self {
        self.reports_to_position_id = Some(reports_to_position_id.into());
        self
    }

    /// Preenche `shared`.
    #[must_use]
    #[inline]
    pub fn shared(mut self, shared: bool) -> Self {
        self.shared = Some(shared);
        self
    }

    /// Preenche `version`.
    #[must_use]
    #[inline]
    pub fn version(mut self, version: i64) -> Self {
        self.version = Some(version);
        self
    }

    /// Preenche `workload_hours_week`.
    #[must_use]
    #[inline]
    pub fn workload_hours_week(mut self, workload_hours_week: Decimal) -> Self {
        self.workload_hours_week = Some(workload_hours_week);
        self
    }
}

/// Um risco a que a posição expõe.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrPositionRisk {
    /// O código da tabela 24 do eSocial (`NN.NN.NNN`); `null` quando não
    /// houver. Só físico, químico e biológico têm.
    pub agent_code: Option<String>,
    /// `physical`, `chemical`, `biological`, `ergonomic` ou `accident`.
    pub agent_group: HrRiskAgentGroup,
    /// `qualitative` ou `quantitative`.
    pub assessment: HrRiskAssessment,
    /// Quando registrou (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Quem registrou (membro).
    pub created_by: String,
    /// O que expõe (até 200).
    pub description: String,
    /// O último dia de exposição; `null` enquanto vale.
    pub ends_on: Option<NaiveDate>,
    /// A proteção coletiva: `none`, `effective` ou `not_effective`.
    pub epc: HrRiskProtection,
    /// A proteção individual: `none`, `effective` ou `not_effective`.
    pub epi: HrRiskProtection,
    /// Id (Snowflake).
    pub id: String,
    /// A intensidade medida, com a unidade; `null` no qualitativo.
    pub intensity: Option<String>,
    /// O nome do cargo da posição; vazio sem cargo.
    pub job_name: String,
    /// O código da posição.
    pub position_code: String,
    /// A posição.
    pub position_id: String,
    /// Desde quando a posição expõe (`AAAA-MM-DD`).
    pub starts_on: NaiveDate,
    /// A técnica de medição (`tecMedicao`); `null` sem ela.
    pub technique: Option<String>,
    /// O limite de tolerância, com a unidade; `null` no qualitativo.
    pub tolerance_limit: Option<String>,
    /// A unidade de medida da tabela do eSocial (`unMed`, 1 a 30); `null`
    /// sem ela. O S-2240 pede no quantitativo.
    pub unit_code: Option<i32>,
    /// A unidade da posição.
    pub unit_id: String,
    /// Versão, para mudar e encerrar.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

/// O encerramento do risco.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrPositionRiskEnd {
    /// O último dia de exposição (`AAAA-MM-DD`), não antes do começo.
    pub ends_on: NaiveDate,
    /// A versão lida.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

impl HrPositionRiskEnd {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(ends_on: NaiveDate, version: i64) -> Self {
        Self { ends_on, version }
    }
}

/// O que o risco diz.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrPositionRiskFields {
    /// O código da tabela 24 do eSocial (`NN.NN.NNN`), só para físico,
    /// químico e biológico.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent_code: Option<String>,
    /// `physical`, `chemical`, `biological`, `ergonomic` ou `accident`.
    pub agent_group: HrRiskAgentGroup,
    /// `qualitative` ou `quantitative`.
    pub assessment: HrRiskAssessment,
    /// O que expõe (até 200).
    pub description: String,
    /// A proteção coletiva: `none`, `effective` ou `not_effective`.
    pub epc: HrRiskProtection,
    /// A proteção individual: `none`, `effective` ou `not_effective`.
    pub epi: HrRiskProtection,
    /// A intensidade, com a unidade (até 60); obrigatória no quantitativo e
    /// vazia no qualitativo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intensity: Option<String>,
    /// Desde quando a posição expõe (`AAAA-MM-DD`).
    pub starts_on: NaiveDate,
    /// Só no quantitativo: a técnica de medição (até 40).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub technique: Option<String>,
    /// O limite de tolerância, com a unidade (até 60); como a intensidade.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tolerance_limit: Option<String>,
    /// Só no quantitativo: a unidade de medida da tabela do eSocial
    /// (`unMed`, 1 a 30), que o S-2240 pede.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub unit_code: Nullable<i32>,
}

impl HrPositionRiskFields {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(required: HrPositionRiskFieldsRequired) -> Self {
        Self {
            agent_group: required.agent_group,
            assessment: required.assessment,
            description: required.description,
            epc: required.epc,
            epi: required.epi,
            starts_on: required.starts_on,
            agent_code: None,
            intensity: None,
            technique: None,
            tolerance_limit: None,
            unit_code: Nullable::Absent,
        }
    }

    /// Preenche `agent_code`.
    #[must_use]
    #[inline]
    pub fn agent_code(mut self, agent_code: impl Into<String>) -> Self {
        self.agent_code = Some(agent_code.into());
        self
    }

    /// Preenche `intensity`.
    #[must_use]
    #[inline]
    pub fn intensity(mut self, intensity: impl Into<String>) -> Self {
        self.intensity = Some(intensity.into());
        self
    }

    /// Preenche `technique`.
    #[must_use]
    #[inline]
    pub fn technique(mut self, technique: impl Into<String>) -> Self {
        self.technique = Some(technique.into());
        self
    }

    /// Preenche `tolerance_limit`.
    #[must_use]
    #[inline]
    pub fn tolerance_limit(mut self, tolerance_limit: impl Into<String>) -> Self {
        self.tolerance_limit = Some(tolerance_limit.into());
        self
    }

    /// Preenche `unit_code`.
    #[must_use]
    #[inline]
    pub fn unit_code(mut self, unit_code: impl Into<Nullable<i32>>) -> Self {
        self.unit_code = unit_code.into();
        self
    }
}

/// Campos obrigatórios de [`HrPositionRiskFields`].
#[derive(Debug, Clone, PartialEq)]
pub struct HrPositionRiskFieldsRequired {
    /// `physical`, `chemical`, `biological`, `ergonomic` ou `accident`.
    pub agent_group: HrRiskAgentGroup,
    /// `qualitative` ou `quantitative`.
    pub assessment: HrRiskAssessment,
    /// O que expõe (até 200).
    pub description: String,
    /// A proteção coletiva: `none`, `effective` ou `not_effective`.
    pub epc: HrRiskProtection,
    /// A proteção individual: `none`, `effective` ou `not_effective`.
    pub epi: HrRiskProtection,
    /// Desde quando a posição expõe (`AAAA-MM-DD`).
    pub starts_on: NaiveDate,
}

/// Um risco novo na posição.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrPositionRiskInput {
    /// A posição.
    pub position_id: String,
    /// O risco.
    pub risk: HrPositionRiskFields,
}

impl HrPositionRiskInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(position_id: impl Into<String>, risk: HrPositionRiskFields) -> Self {
        Self {
            position_id: position_id.into(),
            risk,
        }
    }
}

/// A mudança do risco em vigor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrPositionRiskUpdate {
    /// O risco.
    pub risk: HrPositionRiskFields,
    /// A versão lida.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

impl HrPositionRiskUpdate {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(risk: HrPositionRiskFields, version: i64) -> Self {
        Self { risk, version }
    }
}

/// Os riscos das posições do alcance.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrPositionRisks {
    /// Pelo código da posição e do mais novo para o mais velho (até 500).
    pub items: Vec<HrPositionRisk>,
}

string_enum! {
    /// Situação da posição: só documenta os valores, o fio é texto.
    pub enum HrPositionStatus {
        Open = "open",
        Filled = "filled",
        Frozen = "frozen",
        Closed = "closed",
    }
}

/// A versão lida da posição, para congelar, descongelar ou extinguir.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrPositionStatusInput {
    /// A versão lida. Velha = `409`.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

impl HrPositionStatusInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(version: i64) -> Self {
        Self { version }
    }
}

/// Página de posições.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrPositionsPage {
    /// As posições da página.
    pub items: Vec<HrPosition>,
    /// Cursor da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for HrPositionsPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for HrPositionsPage {
    type Item = HrPosition;
    fn into_items(self) -> Vec<HrPosition> {
        self.items
    }
}

/// As entregas de EPI.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrPpeDeliveries {
    /// Da entrega mais nova para a mais velha; com `due_within_days`, da
    /// troca mais antiga para a mais nova (até 500).
    pub items: Vec<HrPpeDelivery>,
}

/// Uma entrega de EPI.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrPpeDelivery {
    /// Quando o colaborador confirmou o recebimento (RFC 3339); `null` antes.
    pub acknowledged_at: Option<DateTime<Utc>>,
    /// O número do Certificado de Aprovação, só dígitos.
    pub ca_number: String,
    /// A validade do CA; `null` quando não informada.
    pub ca_valid_until: Option<NaiveDate>,
    /// O motivo do cancelamento; vazio quando vale.
    pub cancel_reason: String,
    /// Quando registrou (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Quem registrou (membro).
    pub created_by: String,
    /// O dia da entrega (`AAAA-MM-DD`).
    pub delivered_on: NaiveDate,
    /// O nome do colaborador; vazio quando o cadastro não devolve.
    pub employee_name: String,
    /// O vínculo.
    pub employment_id: String,
    /// Id (Snowflake).
    pub id: String,
    /// O equipamento (até 120).
    pub item: String,
    /// Quantas unidades.
    pub quantity: i32,
    /// A matrícula.
    pub registration_number: String,
    /// O dia da próxima troca; `null` sem troca periódica.
    pub replace_by: Option<String>,
    /// De quantos em quantos dias troca; `null` sem troca periódica.
    pub replace_every_days: Option<i32>,
    /// O dia da devolução; `null` antes.
    pub returned_on: Option<NaiveDate>,
    /// O risco da posição que o EPI protege; `null` quando não ligado.
    pub risk_id: Option<String>,
    /// `delivered`, `returned` ou `cancelled`.
    pub status: HrPpeStatus,
    /// Versão, para devolver e cancelar.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

/// Uma entrega de EPI nova.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrPpeDeliveryInput {
    /// O número do CA, só dígitos (1 a 10).
    pub ca_number: String,
    /// A validade do CA (`AAAA-MM-DD`): não pode ter vencido no dia da
    /// entrega.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub ca_valid_until: Nullable<NaiveDate>,
    /// O dia da entrega (`AAAA-MM-DD`), não futuro e dentro do vínculo.
    pub delivered_on: NaiveDate,
    /// O vínculo.
    pub employment_id: String,
    /// O equipamento (até 120).
    pub item: String,
    /// Quantas unidades (1 a 999).
    pub quantity: i32,
    /// De quantos em quantos dias troca (1 a 3650); vazio ou `0` sem troca
    /// periódica.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub replace_every_days: Nullable<i32>,
    /// O risco da posição do colaborador que o EPI protege.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub risk_id: Nullable<String>,
}

impl HrPpeDeliveryInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        ca_number: impl Into<String>,
        delivered_on: NaiveDate,
        employment_id: impl Into<String>,
        item: impl Into<String>,
        quantity: i32,
    ) -> Self {
        Self {
            ca_number: ca_number.into(),
            delivered_on,
            employment_id: employment_id.into(),
            item: item.into(),
            quantity,
            ca_valid_until: Nullable::Absent,
            replace_every_days: Nullable::Absent,
            risk_id: Nullable::Absent,
        }
    }

    /// Preenche `ca_valid_until`.
    #[must_use]
    #[inline]
    pub fn ca_valid_until(mut self, ca_valid_until: impl Into<Nullable<NaiveDate>>) -> Self {
        self.ca_valid_until = ca_valid_until.into();
        self
    }

    /// Preenche `replace_every_days`.
    #[must_use]
    #[inline]
    pub fn replace_every_days(mut self, replace_every_days: impl Into<Nullable<i32>>) -> Self {
        self.replace_every_days = replace_every_days.into();
        self
    }

    /// Preenche `risk_id`.
    #[must_use]
    #[inline]
    pub fn risk_id(mut self, risk_id: impl Into<Nullable<String>>) -> Self {
        self.risk_id = risk_id.into();
        self
    }
}

/// A devolução do EPI.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrPpeReturnInput {
    /// O dia da devolução (`AAAA-MM-DD`), entre a entrega e hoje.
    pub returned_on: NaiveDate,
    /// A versão lida.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

impl HrPpeReturnInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(returned_on: NaiveDate, version: i64) -> Self {
        Self {
            returned_on,
            version,
        }
    }
}

string_enum! {
    /// Situação da entrega de EPI: só documenta os valores, o fio é texto.
    pub enum HrPpeStatus {
        Delivered = "delivered",
        Returned = "returned",
        Cancelled = "cancelled",
    }
}

/// O funil de recrutamento da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrRecruitmentFunnel {
    /// O quadro do módulo de Quadros que espelha o funil; ausente antes da
    /// primeira sincronização.
    pub board_id: Option<String>,
    /// Os motivos, na ordem.
    pub reasons: Vec<HrRecruitmentReason>,
    /// As etapas, na ordem.
    pub stages: Vec<HrRecruitmentStage>,
    /// Verdadeiro quando o quadro já tem as etapas.
    pub synced: bool,
    /// Versão do funil.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

/// O funil inteiro, na ordem em que aparece. Etapa ou motivo que não vier
/// sai do funil.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrRecruitmentFunnelInput {
    /// De 1 a 50 motivos.
    pub reasons: Vec<HrRecruitmentReasonInput>,
    /// De 3 a 30 etapas.
    pub stages: Vec<HrRecruitmentStageInput>,
    /// A versão lida do funil. Velha = `409`.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

impl HrRecruitmentFunnelInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        reasons: impl IntoIterator<Item = impl Into<HrRecruitmentReasonInput>>,
        stages: impl IntoIterator<Item = impl Into<HrRecruitmentStageInput>>,
        version: i64,
    ) -> Self {
        Self {
            reasons: reasons.into_iter().map(Into::into).collect(),
            stages: stages.into_iter().map(Into::into).collect(),
            version,
        }
    }
}

/// Um motivo de quem não seguiu.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrRecruitmentReason {
    /// Id.
    pub id: String,
    /// Texto do motivo.
    pub label: String,
    /// Verdadeiro quando o motivo pede a explicação por escrito.
    pub needs_text: bool,
    /// Ordem, a partir de 1.
    pub position: i32,
}

/// Um motivo do funil redesenhado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrRecruitmentReasonInput {
    /// Id do motivo que fica. Vazio = motivo novo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Texto do motivo (até 80 caracteres, sem repetir).
    pub label: String,
    /// O motivo pede a explicação por escrito.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub needs_text: Option<bool>,
}

impl HrRecruitmentReasonInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            id: None,
            needs_text: None,
        }
    }

    /// Preenche `id`.
    #[must_use]
    #[inline]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Preenche `needs_text`.
    #[must_use]
    #[inline]
    pub fn needs_text(mut self, needs_text: bool) -> Self {
        self.needs_text = Some(needs_text);
        self
    }
}

/// Uma etapa do funil.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrRecruitmentStage {
    /// Cor da coluna.
    pub color: HrRecruitmentStageColor,
    /// Id, o mesmo da coluna no quadro.
    pub id: String,
    /// `open` (em andamento), `won` (contratado) ou `lost` (não seguiu).
    pub kind: HrRecruitmentStageKind,
    /// Nome.
    pub name: String,
    /// Ordem, a partir de 1.
    pub position: i32,
}

string_enum! {
    /// Cor da etapa do funil (paleta do quadro): só documenta os valores, o fio é texto.
    pub enum HrRecruitmentStageColor {
        Gray = "gray",
        Blue = "blue",
        Teal = "teal",
        Green = "green",
        Amber = "amber",
        Orange = "orange",
        Red = "red",
        Violet = "violet",
        Pink = "pink",
    }
}

/// Uma etapa do funil redesenhado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrRecruitmentStageInput {
    /// Cor da paleta do quadro: `gray`, `blue`, `teal`, `green`, `amber`,
    /// `orange`, `red`, `violet` ou `pink`.
    pub color: HrRecruitmentStageColor,
    /// Id da etapa que fica. Vazio = etapa nova.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// `open` (em andamento), `won` (contratado) ou `lost` (não seguiu). A
    /// etapa que fica não troca de tipo.
    pub kind: HrRecruitmentStageKind,
    /// Nome (até 60 caracteres, sem repetir no funil).
    pub name: String,
}

impl HrRecruitmentStageInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        color: HrRecruitmentStageColor,
        kind: HrRecruitmentStageKind,
        name: impl Into<String>,
    ) -> Self {
        Self {
            color,
            kind,
            name: name.into(),
            id: None,
        }
    }

    /// Preenche `id`.
    #[must_use]
    #[inline]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }
}

string_enum! {
    /// Tipo de etapa do funil de recrutamento: só documenta os valores, o fio é texto.
    pub enum HrRecruitmentStageKind {
        Open = "open",
        Won = "won",
        Lost = "lost",
    }
}

/// A linha de reporte: gestor direto, pares e equipe direta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrReportingLine {
    /// O vínculo consultado.
    pub employment: Option<HrOrgPerson>,
    /// O gestor direto. `null` = ninguém acima (raiz) ou posição de cima vaga.
    pub manager: Option<HrOrgPerson>,
    /// Quem responde ao mesmo gestor (até 200).
    pub peers: Vec<HrOrgPerson>,
    /// Quem responde a este vínculo (até 200).
    pub reports: Vec<HrOrgPerson>,
}

/// Um treinamento obrigatório do cargo de um vínculo, com a situação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrRequiredTraining {
    /// A conclusão mais nova (`AAAA-MM-DD`).
    pub completed_on: Option<NaiveDate>,
    /// Quando ela vence.
    pub expires_on: Option<NaiveDate>,
    /// Nome.
    pub name: String,
    /// `ok`, `expiring` (vence em até 30 dias), `expired` ou `missing`.
    pub status: HrRequiredTrainingStatus,
    /// Treinamento.
    pub training_id: String,
}

string_enum! {
    /// Situação de um treinamento obrigatório do colaborador: só documenta os valores, o fio é texto.
    pub enum HrRequiredTrainingStatus {
        Ok = "ok",
        Expiring = "expiring",
        Expired = "expired",
        Missing = "missing",
    }
}

/// Uma avaliação, como quem avalia vê.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrReview {
    /// O ciclo.
    pub cycle_id: String,
    /// Nome do ciclo.
    pub cycle_name: String,
    /// Último dia para enviar (`AAAA-MM-DD`).
    pub due_date: Option<NaiveDate>,
    /// Id (Snowflake).
    pub id: String,
    /// O que melhorar (só própria e gestor).
    pub improvements: String,
    /// Os níveis dados. Vazios na lista.
    pub levels: Vec<HrReviewLevel>,
    /// Nota geral (1 a 5). `null` sem nota.
    pub overall_rating: Option<i32>,
    /// `self`, `manager`, `peer` ou `report`.
    pub relation: HrReviewRelation,
    /// A régua. Vazia na lista; vem no detalhe.
    pub ruler: Vec<HrReviewRulerItem>,
    /// `pending`, `draft`, `submitted` ou `expired`.
    pub status: HrReviewStatus,
    /// Pontos fortes (só própria e gestor).
    pub strengths: String,
    /// Quem é avaliado.
    pub subject: HrOrgPerson,
    /// A pessoa avaliada no ciclo.
    pub subject_id: String,
    /// Envio (RFC 3339). `null` antes de enviar.
    pub submitted_at: Option<DateTime<Utc>>,
    /// Versão para a edição concorrente.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

/// As médias de uma relação, nunca as avaliações uma a uma.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrReviewAggregate {
    /// Quantas avaliações enviadas.
    pub count: i32,
    /// Média por competência.
    pub levels: Vec<HrReviewAggregateLevel>,
    /// Média da nota geral com uma casa. `null` sem nota.
    #[serde(default, with = "crate::wire::exact")]
    pub overall_average: Option<Decimal>,
    /// `self`, `manager`, `peer`, `report` ou `others` (pares e liderados
    /// juntos quando cada grupo tem menos de 3).
    pub relation: HrReviewAggregateRelation,
}

/// A média de uma competência numa relação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrReviewAggregateLevel {
    /// Média com uma casa (`"3.7"`).
    #[serde(with = "crate::wire::exact")]
    pub average: Decimal,
    /// Competência.
    pub competency_id: String,
}

string_enum! {
    /// Relação no agregado da avaliação: só documenta os valores, o fio é texto.
    pub enum HrReviewAggregateRelation {
        SelfValue = "self",
        Manager = "manager",
        Peer = "peer",
        Report = "report",
        Others = "others",
    }
}

/// A resposta de uma avaliação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrReviewAnswerInput {
    /// O que melhorar (até 2000; só própria e gestor).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub improvements: Option<String>,
    /// Um nível por competência da régua (o envio pede todas).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub levels: Option<Vec<HrReviewLevel>>,
    /// Nota geral de 1 a 5 (o envio pede).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub overall_rating: Nullable<i32>,
    /// Pontos fortes (até 2000; só própria e gestor).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strengths: Option<String>,
    /// `true` envia: enviada não muda. `false` grava o rascunho.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub submit: Option<bool>,
    /// A versão lida. Velha = `409`.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

impl HrReviewAnswerInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(version: i64) -> Self {
        Self {
            version,
            improvements: None,
            levels: None,
            overall_rating: Nullable::Absent,
            strengths: None,
            submit: None,
        }
    }

    /// Preenche `improvements`.
    #[must_use]
    #[inline]
    pub fn improvements(mut self, improvements: impl Into<String>) -> Self {
        self.improvements = Some(improvements.into());
        self
    }

    /// Preenche `levels`.
    #[must_use]
    #[inline]
    pub fn levels(mut self, levels: impl IntoIterator<Item = impl Into<HrReviewLevel>>) -> Self {
        self.levels = Some(levels.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `overall_rating`.
    #[must_use]
    #[inline]
    pub fn overall_rating(mut self, overall_rating: impl Into<Nullable<i32>>) -> Self {
        self.overall_rating = overall_rating.into();
        self
    }

    /// Preenche `strengths`.
    #[must_use]
    #[inline]
    pub fn strengths(mut self, strengths: impl Into<String>) -> Self {
        self.strengths = Some(strengths.into());
        self
    }

    /// Preenche `submit`.
    #[must_use]
    #[inline]
    pub fn submit(mut self, submit: bool) -> Self {
        self.submit = Some(submit);
        self
    }
}

/// A nota final do RH.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrReviewCalibrationInput {
    /// Nota interna (até 1000 caracteres). Nunca vai para a pessoa nem para
    /// evento.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// De 1 a 5.
    pub rating: i32,
    /// A versão lida da pessoa avaliada. Velha = `409`.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

impl HrReviewCalibrationInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(rating: i32, version: i64) -> Self {
        Self {
            rating,
            version,
            note: None,
        }
    }

    /// Preenche `note`.
    #[must_use]
    #[inline]
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }
}

/// Um ciclo de avaliação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrReviewCycle {
    /// Pessoas avaliadas (contadas na abertura).
    pub audience_count: i32,
    /// Ida para calibração (RFC 3339).
    pub calibration_at: Option<DateTime<Utc>>,
    /// Fechamento (RFC 3339).
    pub closed_at: Option<DateTime<Utc>>,
    /// Criação (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Membro que criou.
    pub created_by_member_id: String,
    /// Último dia para enviar (`AAAA-MM-DD`). `null` no rascunho.
    pub due_date: Option<NaiveDate>,
    /// Quantas pessoas ficaram com cada nota final, de 1 a 5.
    pub final_ratings: Vec<i32>,
    /// Id (Snowflake).
    pub id: String,
    /// `90` (só o gestor), `180` (a própria pessoa e o gestor) ou `360`
    /// (mais pares e liderados).
    pub kind: HrReviewCycleKind,
    /// Nome.
    pub name: String,
    /// Abertura (RFC 3339). `null` no rascunho.
    pub opened_at: Option<DateTime<Utc>>,
    /// Último dia do período avaliado (`AAAA-MM-DD`).
    pub period_end: NaiveDate,
    /// Primeiro dia do período avaliado (`AAAA-MM-DD`).
    pub period_start: NaiveDate,
    /// Pessoas com nota final.
    pub rated_count: i32,
    /// Avaliações pedidas.
    pub review_count: i32,
    /// `draft`, `open`, `calibration` ou `closed`.
    pub status: HrReviewCycleStatus,
    /// Avaliações enviadas.
    pub submitted_count: i32,
    /// Só esta unidade e as de baixo. `null` = a organização inteira.
    pub unit_id: Option<String>,
    /// Versão para a edição concorrente.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

/// Um rascunho de ciclo (criação ou edição).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrReviewCycleInput {
    /// `90`, `180` ou `360`.
    pub kind: HrReviewCycleKind,
    /// Nome.
    pub name: String,
    /// Último dia do período avaliado (`AAAA-MM-DD`), até 2 anos depois.
    pub period_end: NaiveDate,
    /// Primeiro dia do período avaliado (`AAAA-MM-DD`).
    pub period_start: NaiveDate,
    /// Só esta unidade e as de baixo. Ausente = a organização inteira.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub unit_id: Nullable<String>,
    /// Na edição, a versão lida (velha = `409`). Ignorada na criação.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub version: Option<i64>,
}

impl HrReviewCycleInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        kind: HrReviewCycleKind,
        name: impl Into<String>,
        period_end: NaiveDate,
        period_start: NaiveDate,
    ) -> Self {
        Self {
            kind,
            name: name.into(),
            period_end,
            period_start,
            unit_id: Nullable::Absent,
            version: None,
        }
    }

    /// Preenche `unit_id`.
    #[must_use]
    #[inline]
    pub fn unit_id(mut self, unit_id: impl Into<Nullable<String>>) -> Self {
        self.unit_id = unit_id.into();
        self
    }

    /// Preenche `version`.
    #[must_use]
    #[inline]
    pub fn version(mut self, version: i64) -> Self {
        self.version = Some(version);
        self
    }
}

string_enum! {
    /// Tipo do ciclo de avaliação: só documenta os valores, o fio é texto.
    pub enum HrReviewCycleKind {
        V90 = "90",
        V180 = "180",
        V360 = "360",
    }
}

/// A abertura.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrReviewCycleOpenInput {
    /// Último dia para enviar (`AAAA-MM-DD`), de amanhã a 60 dias.
    pub due_date: NaiveDate,
    /// A versão lida. Velha = `409`.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

impl HrReviewCycleOpenInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(due_date: NaiveDate, version: i64) -> Self {
        Self { due_date, version }
    }
}

string_enum! {
    /// Situação do ciclo de avaliação: só documenta os valores, o fio é texto.
    pub enum HrReviewCycleStatus {
        Draft = "draft",
        Open = "open",
        Calibration = "calibration",
        Closed = "closed",
    }
}

/// A passagem de fase (calibração ou fechamento).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrReviewCycleStepInput {
    /// A versão lida. Velha = `409`.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

impl HrReviewCycleStepInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(version: i64) -> Self {
        Self { version }
    }
}

/// Página de ciclos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrReviewCyclesPage {
    /// Os ciclos, do mais novo ao mais velho.
    pub items: Vec<HrReviewCycle>,
    /// Cursor da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for HrReviewCyclesPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for HrReviewCyclesPage {
    type Item = HrReviewCycle;
    fn into_items(self) -> Vec<HrReviewCycle> {
        self.items
    }
}

/// O nível dado a uma competência.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrReviewLevel {
    /// Competência da régua.
    pub competency_id: String,
    /// De 1 a 5.
    pub level: i32,
}

impl HrReviewLevel {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(competency_id: impl Into<String>, level: i32) -> Self {
        Self {
            competency_id: competency_id.into(),
            level,
        }
    }
}

/// Um par indicado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrReviewPeerInput {
    /// O vínculo do par (com acesso ao sistema).
    pub employment_id: String,
}

impl HrReviewPeerInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(employment_id: impl Into<String>) -> Self {
        Self {
            employment_id: employment_id.into(),
        }
    }
}

/// Quantas avaliações de uma relação foram pedidas e enviadas. Nunca quem.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrReviewProgress {
    /// `self`, `manager`, `peer` ou `report`.
    pub relation: HrReviewRelation,
    /// Enviadas.
    pub submitted: i32,
    /// Pedidas.
    pub total: i32,
}

/// A nota proposta pelo gestor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrReviewProposalInput {
    /// De 1 a 5.
    pub rating: i32,
    /// A versão lida da pessoa avaliada. Velha = `409`.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

impl HrReviewProposalInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(rating: i32, version: i64) -> Self {
        Self { rating, version }
    }
}

string_enum! {
    /// Relação de quem avalia com o avaliado: só documenta os valores, o fio é texto.
    pub enum HrReviewRelation {
        SelfValue = "self",
        Manager = "manager",
        Peer = "peer",
        Report = "report",
    }
}

/// O resultado de uma pessoa avaliada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrReviewResult {
    /// As médias que passam no mínimo.
    pub aggregates: Vec<HrReviewAggregate>,
    /// A do gestor, quando enviada.
    pub manager: Option<HrReview>,
    /// A própria avaliação, quando enviada.
    pub own: Option<HrReview>,
    /// Quem avalia. Vazio para a própria pessoa.
    pub reviewers: Vec<HrReviewer>,
    /// A régua da abertura.
    pub ruler: Vec<HrReviewRulerItem>,
    /// A pessoa avaliada.
    pub subject: HrReviewSubject,
}

/// Uma competência da régua, copiada do cargo na abertura.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrReviewRulerItem {
    /// Competência.
    pub competency_id: String,
    /// Nível esperado, de 1 a 5.
    pub expected_level: i32,
    /// Nome na abertura.
    pub name: String,
}

string_enum! {
    /// Situação de uma avaliação: só documenta os valores, o fio é texto.
    pub enum HrReviewStatus {
        Pending = "pending",
        Draft = "draft",
        Submitted = "submitted",
        Expired = "expired",
    }
}

/// Uma pessoa avaliada num ciclo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrReviewSubject {
    /// Nota interna da calibração. Vazia para quem não calibra.
    pub calibration_note: String,
    /// O ciclo.
    pub cycle_id: String,
    /// Nome do ciclo.
    pub cycle_name: String,
    /// Nota final do RH (1 a 5).
    pub final_rating: Option<i32>,
    /// Id (Snowflake).
    pub id: String,
    /// Cargo na abertura. `null` = sem cargo.
    pub job_id: Option<String>,
    /// Gestor na abertura. `null` = sem gestor.
    pub manager_member_id: Option<String>,
    /// A pessoa.
    pub person: HrOrgPerson,
    /// A adesão por relação.
    pub progress: Vec<HrReviewProgress>,
    /// Nota proposta pelo gestor (1 a 5). Nunca para a própria pessoa.
    pub proposed_rating: Option<i32>,
    /// Unidade na abertura. `null` = sem unidade.
    pub unit_id: Option<String>,
    /// Versão para a edição concorrente.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

/// Página de pessoas avaliadas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrReviewSubjectsPage {
    /// As pessoas avaliadas no escopo de quem lê.
    pub items: Vec<HrReviewSubject>,
    /// Cursor da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for HrReviewSubjectsPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for HrReviewSubjectsPage {
    type Item = HrReviewSubject;
    fn into_items(self) -> Vec<HrReviewSubject> {
        self.items
    }
}

/// Quem avalia a pessoa e em que pé está.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrReviewer {
    /// `self`, `manager`, `peer` ou `report`.
    pub relation: HrReviewRelation,
    /// A avaliação (para tirar o par indicado).
    pub review_id: String,
    /// Membro que avalia.
    pub reviewer_member_id: String,
    /// Nome de quem avalia.
    pub reviewer_name: String,
    /// `pending`, `draft`, `submitted` ou `expired`.
    pub status: HrReviewStatus,
}

/// Página das minhas avaliações a fazer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrReviewsPage {
    /// As avaliações dos ciclos abertos, sem a régua nem os níveis.
    pub items: Vec<HrReview>,
    /// Cursor da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for HrReviewsPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for HrReviewsPage {
    type Item = HrReview;
    fn into_items(self) -> Vec<HrReview> {
        self.items
    }
}

string_enum! {
    /// Grupo do agente de risco: só documenta os valores, o fio é texto.
    pub enum HrRiskAgentGroup {
        Physical = "physical",
        Chemical = "chemical",
        Biological = "biological",
        Ergonomic = "ergonomic",
        Accident = "accident",
    }
}

string_enum! {
    /// Tipo de avaliação do risco: só documenta os valores, o fio é texto.
    pub enum HrRiskAssessment {
        Qualitative = "qualitative",
        Quantitative = "quantitative",
    }
}

string_enum! {
    /// Eficácia da proteção coletiva ou individual: só documenta os valores, o fio é texto.
    pub enum HrRiskProtection {
        None = "none",
        Effective = "effective",
        NotEffective = "not_effective",
    }
}

string_enum! {
    /// Base do salário: só documenta os valores, o fio é texto.
    pub enum HrSalaryBasis {
        Monthly = "monthly",
        Hourly = "hourly",
        Daily = "daily",
    }
}

/// Um grau salarial (ex.: "G5").
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrSalaryGrade {
    /// Código curto.
    pub code: String,
    /// A faixa vigente hoje. `null` = sem faixa.
    pub current_range: Option<HrSalaryRange>,
    /// Id (Snowflake).
    pub id: String,
    /// Nome.
    pub name: String,
    /// Ordem de exibição.
    pub sort_order: i32,
    /// Versão para a edição concorrente.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

/// Um grau salarial (criação ou edição).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrSalaryGradeInput {
    /// Código curto.
    pub code: String,
    /// Nome.
    pub name: String,
    /// Ordem de exibição.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort_order: Option<i32>,
    /// Na edição, a versão lida (velha = `409`). Ignorada na criação.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub version: Option<i64>,
}

impl HrSalaryGradeInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(code: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            name: name.into(),
            sort_order: None,
            version: None,
        }
    }

    /// Preenche `sort_order`.
    #[must_use]
    #[inline]
    pub fn sort_order(mut self, sort_order: i32) -> Self {
        self.sort_order = Some(sort_order);
        self
    }

    /// Preenche `version`.
    #[must_use]
    #[inline]
    pub fn version(mut self, version: i64) -> Self {
        self.version = Some(version);
        self
    }
}

/// Página de graus salariais.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrSalaryGradesPage {
    /// Os graus da página.
    pub items: Vec<HrSalaryGrade>,
    /// Cursor da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for HrSalaryGradesPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for HrSalaryGradesPage {
    type Item = HrSalaryGrade;
    fn into_items(self) -> Vec<HrSalaryGrade> {
        self.items
    }
}

/// Uma faixa salarial de um grau, com vigência.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrSalaryRange {
    /// Moeda (ISO 4217).
    pub currency: String,
    /// Grau dono da faixa.
    pub grade_id: String,
    /// Id (Snowflake).
    pub id: String,
    /// Teto (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub max_amount: Decimal,
    /// Ponto médio (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub mid_amount: Decimal,
    /// Piso (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub min_amount: Decimal,
    /// Início da vigência (`AAAA-MM-DD`).
    pub valid_from: NaiveDate,
    /// Fim da vigência (`AAAA-MM-DD`). `null` = aberta.
    pub valid_until: Option<NaiveDate>,
}

/// Uma faixa salarial nova (nova vigência do grau).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrSalaryRangeInput {
    /// Moeda (ISO 4217). Vazio = `BRL`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Teto (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub max_amount: Decimal,
    /// Ponto médio (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub mid_amount: Decimal,
    /// Piso (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub min_amount: Decimal,
    /// Início da vigência (`AAAA-MM-DD`).
    pub valid_from: NaiveDate,
}

impl HrSalaryRangeInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        max_amount: Decimal,
        mid_amount: Decimal,
        min_amount: Decimal,
        valid_from: NaiveDate,
    ) -> Self {
        Self {
            max_amount,
            mid_amount,
            min_amount,
            valid_from,
            currency: None,
        }
    }

    /// Preenche `currency`.
    #[must_use]
    #[inline]
    pub fn currency(mut self, currency: impl Into<String>) -> Self {
        self.currency = Some(currency.into());
        self
    }
}

string_enum! {
    /// Onde o salário cai na faixa do cargo: só documenta os valores, o fio é texto.
    pub enum HrSalaryRangePosition {
        Below = "below",
        Within = "within",
        Above = "above",
    }
}

/// As faixas (vigências) de um grau.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrSalaryRanges {
    /// As faixas.
    pub items: Vec<HrSalaryRange>,
}

/// A atribuição de uma escala ao vínculo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrScheduleAssignInput {
    /// Primeiro dia em que vale (`AAAA-MM-DD`): da admissão em diante, até um
    /// ano à frente. No ciclo e no `12x36` é também o dia 1.
    pub starts_on: NaiveDate,
    /// A escala do catálogo.
    pub work_schedule_id: String,
}

impl HrScheduleAssignInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(starts_on: NaiveDate, work_schedule_id: impl Into<String>) -> Self {
        Self {
            starts_on,
            work_schedule_id: work_schedule_id.into(),
        }
    }
}

/// A escala atribuída a um vínculo a partir de um dia.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrScheduleAssignment {
    /// Quando foi gravada (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Vínculo.
    pub employment_id: String,
    /// Tipo da escala.
    pub kind: HrWorkScheduleKind,
    /// Nome da escala.
    pub name: String,
    /// O desenho da escala.
    pub slots: Vec<HrScheduleSlot>,
    /// Primeiro dia em que vale (`AAAA-MM-DD`); também é o dia 1 do ciclo.
    pub starts_on: NaiveDate,
    /// Horas por semana da escala (decimal).
    pub weekly_hours: String,
    /// Minutos por semana, só no `flexible`.
    pub weekly_minutes: i32,
    /// Id da escala.
    pub work_schedule_id: String,
}

/// Um dia do desenho da escala: turno ou folga.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrScheduleSlot {
    /// Intervalo não trabalhado, em minutos.
    pub break_minutes: i32,
    /// Fim (`HH:MM`). Menor ou igual ao início = termina no dia seguinte.
    pub end: Option<String>,
    /// `true` = folga; os horários vêm `null`.
    pub off: bool,
    /// Início (`HH:MM`).
    pub start: Option<String>,
}

/// Um dia do desenho pedido.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct HrScheduleSlotInput {
    /// Intervalo não trabalhado, em minutos (até 240; até 120 no `12x36`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub break_minutes: Option<i32>,
    /// Fim (`HH:MM`). Menor ou igual ao início = termina no dia seguinte. No
    /// `12x36` é ignorado: o fim é o início mais doze horas.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end: Option<String>,
    /// `true` = folga (os demais campos são ignorados).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub off: Option<bool>,
    /// Início (`HH:MM`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start: Option<String>,
}

impl HrScheduleSlotInput {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            break_minutes: None,
            end: None,
            off: None,
            start: None,
        }
    }

    /// Preenche `break_minutes`.
    #[must_use]
    #[inline]
    pub fn break_minutes(mut self, break_minutes: i32) -> Self {
        self.break_minutes = Some(break_minutes);
        self
    }

    /// Preenche `end`.
    #[must_use]
    #[inline]
    pub fn end(mut self, end: impl Into<String>) -> Self {
        self.end = Some(end.into());
        self
    }

    /// Preenche `off`.
    #[must_use]
    #[inline]
    pub fn off(mut self, off: bool) -> Self {
        self.off = Some(off);
        self
    }

    /// Preenche `start`.
    #[must_use]
    #[inline]
    pub fn start(mut self, start: impl Into<String>) -> Self {
        self.start = Some(start.into());
        self
    }
}

/// O gestor direto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct HrSetManagerInput {
    /// Vínculo do novo gestor. Vazio ou ausente = sem gestor (vira raiz).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub manager_employment_id: Option<String>,
}

impl HrSetManagerInput {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            manager_employment_id: None,
        }
    }

    /// Preenche `manager_employment_id`.
    #[must_use]
    #[inline]
    pub fn manager_employment_id(mut self, manager_employment_id: impl Into<String>) -> Self {
        self.manager_employment_id = Some(manager_employment_id.into());
        self
    }
}

/// A configuração do RH da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrSettings {
    /// Anos de guarda da conta bancária depois do fim do vínculo.
    pub bank_retention_years: i32,
    /// Meses de guarda do texto livre do candidato não contratado (anotação,
    /// link de perfil e motivo), contados da recusa ou do encerramento da vaga.
    pub candidate_retention_months: i32,
    /// Dias de aviso prévio sugeridos no desligamento.
    pub default_notice_days: i32,
    /// Anos de guarda dos dependentes depois do fim do vínculo.
    pub dependents_retention_years: i32,
    /// Anos de guarda, depois do fim do vínculo, do arquivo dos documentos
    /// comuns e dos certificados de treinamento no Files.
    pub documents_retention_years: i32,
    /// Anos de guarda do dado de saúde depois do fim do vínculo: o CID das
    /// ausências, a restrição do ASO e o arquivo dos documentos de saúde.
    pub health_retention_years: i32,
    /// Próxima matrícula automática.
    #[serde(with = "crate::wire::exact")]
    pub next_registration_number: i64,
    /// Prefixo da matrícula automática.
    pub registration_prefix: String,
    /// Anos de guarda da diversidade (raça e deficiência autodeclaradas)
    /// depois do fim do vínculo. Vencido o prazo, o dado é apagado.
    pub sensitive_retention_years: i32,
    /// Suspende o membro no IAM ao efetivar o desligamento.
    pub suspend_access_on_termination: bool,
    /// A organização gere posições; `false` = a posição é criada sozinha na
    /// admissão.
    pub uses_positions: bool,
    /// Versão para a edição concorrente.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

/// A configuração do RH (o registro inteiro, com a versão lida).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrSettingsInput {
    /// Anos de guarda da conta bancária depois do fim do vínculo, de 0 a 50.
    /// Ausente mantém o prazo que a organização já tem.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub bank_retention_years: Nullable<i32>,
    /// Meses de guarda do texto livre do candidato não contratado, de 0 a
    /// 60. Ausente mantém o prazo que a organização já tem.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub candidate_retention_months: Nullable<i32>,
    /// Dias de aviso prévio sugeridos no desligamento.
    pub default_notice_days: i32,
    /// Anos de guarda dos dependentes depois do fim do vínculo, de 0 a 50.
    /// Ausente mantém o prazo que a organização já tem.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub dependents_retention_years: Nullable<i32>,
    /// Anos de guarda, depois do fim do vínculo, do arquivo dos documentos
    /// comuns e dos certificados de treinamento no Files, de 0 a 50. Ausente
    /// mantém o prazo que a organização já tem.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub documents_retention_years: Nullable<i32>,
    /// Anos de guarda do dado de saúde (CID, restrição do ASO e arquivo dos
    /// documentos de saúde) depois do fim do vínculo, de 0 a 50. Ausente
    /// mantém o prazo que a organização já tem.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub health_retention_years: Nullable<i32>,
    /// Próxima matrícula automática.
    #[serde(with = "crate::wire::exact")]
    pub next_registration_number: i64,
    /// Prefixo da matrícula automática.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub registration_prefix: Option<String>,
    /// Anos de guarda da diversidade (raça e deficiência autodeclaradas)
    /// depois do fim do vínculo, de 0 a 50.
    pub sensitive_retention_years: i32,
    /// Suspende o membro no IAM ao efetivar o desligamento.
    pub suspend_access_on_termination: bool,
    /// A organização gere posições.
    pub uses_positions: bool,
    /// A versão lida (velha = `409`).
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

impl HrSettingsInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(required: HrSettingsInputRequired) -> Self {
        Self {
            default_notice_days: required.default_notice_days,
            next_registration_number: required.next_registration_number,
            sensitive_retention_years: required.sensitive_retention_years,
            suspend_access_on_termination: required.suspend_access_on_termination,
            uses_positions: required.uses_positions,
            version: required.version,
            bank_retention_years: Nullable::Absent,
            candidate_retention_months: Nullable::Absent,
            dependents_retention_years: Nullable::Absent,
            documents_retention_years: Nullable::Absent,
            health_retention_years: Nullable::Absent,
            registration_prefix: None,
        }
    }

    /// Preenche `bank_retention_years`.
    #[must_use]
    #[inline]
    pub fn bank_retention_years(mut self, bank_retention_years: impl Into<Nullable<i32>>) -> Self {
        self.bank_retention_years = bank_retention_years.into();
        self
    }

    /// Preenche `candidate_retention_months`.
    #[must_use]
    #[inline]
    pub fn candidate_retention_months(
        mut self,
        candidate_retention_months: impl Into<Nullable<i32>>,
    ) -> Self {
        self.candidate_retention_months = candidate_retention_months.into();
        self
    }

    /// Preenche `dependents_retention_years`.
    #[must_use]
    #[inline]
    pub fn dependents_retention_years(
        mut self,
        dependents_retention_years: impl Into<Nullable<i32>>,
    ) -> Self {
        self.dependents_retention_years = dependents_retention_years.into();
        self
    }

    /// Preenche `documents_retention_years`.
    #[must_use]
    #[inline]
    pub fn documents_retention_years(
        mut self,
        documents_retention_years: impl Into<Nullable<i32>>,
    ) -> Self {
        self.documents_retention_years = documents_retention_years.into();
        self
    }

    /// Preenche `health_retention_years`.
    #[must_use]
    #[inline]
    pub fn health_retention_years(
        mut self,
        health_retention_years: impl Into<Nullable<i32>>,
    ) -> Self {
        self.health_retention_years = health_retention_years.into();
        self
    }

    /// Preenche `registration_prefix`.
    #[must_use]
    #[inline]
    pub fn registration_prefix(mut self, registration_prefix: impl Into<String>) -> Self {
        self.registration_prefix = Some(registration_prefix.into());
        self
    }
}

/// Campos obrigatórios de [`HrSettingsInput`].
#[derive(Debug, Clone, PartialEq)]
pub struct HrSettingsInputRequired {
    /// Dias de aviso prévio sugeridos no desligamento.
    pub default_notice_days: i32,
    /// Próxima matrícula automática.
    pub next_registration_number: i64,
    /// Anos de guarda da diversidade (raça e deficiência autodeclaradas)
    /// depois do fim do vínculo, de 0 a 50.
    pub sensitive_retention_years: i32,
    /// Suspende o membro no IAM ao efetivar o desligamento.
    pub suspend_access_on_termination: bool,
    /// A organização gere posições.
    pub uses_positions: bool,
    /// A versão lida (velha = `409`).
    pub version: i64,
}

/// O cancelamento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct HrSignatureCancelInput {
    /// O motivo: vai ao Assinador e aparece para quem assina.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

impl HrSignatureCancelInput {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self { reason: None }
    }

    /// Preenche `reason`.
    #[must_use]
    #[inline]
    pub fn reason(mut self, reason: impl Into<String>) -> Self {
        self.reason = Some(reason.into());
        self
    }
}

/// Uma lacuna que o RH preenche sozinho.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrSignatureField {
    /// A chave da lacuna no modelo.
    pub key: String,
    /// O que ela recebe.
    pub label: String,
    /// `vacation` ou `termination` quando só esse registro a preenche;
    /// `null` para todo pedido.
    pub only: Option<HrSignatureSubjectKind>,
}

/// As lacunas do RH.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrSignatureFields {
    /// As lacunas, na ordem.
    pub items: Vec<HrSignatureField>,
}

string_enum! {
    /// Arquivamento do PDF assinado: só documenta os valores, o fio é texto.
    pub enum HrSignatureFiling {
        None = "none",
        Pending = "pending",
        Filed = "filed",
        Dead = "dead",
    }
}

/// Um pedido de assinatura.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrSignatureRequest {
    /// Quando o último assinou (RFC 3339). `null` enquanto não concluiu.
    pub completed_at: Option<DateTime<Utc>>,
    /// Criação (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// O documento do colaborador com o PDF assinado. `null` antes de arquivar.
    pub document_id: Option<String>,
    /// Onde o PDF assinado entra nos documentos. `null` = não arquiva.
    pub document_type_id: Option<String>,
    /// Vínculo.
    pub employment_id: String,
    /// O envelope no Assinador (`/assinador/{id}`). `null` enquanto não nasceu.
    pub envelope_id: Option<String>,
    /// O arquivamento do PDF assinado: `none`, `pending`, `filed` ou `dead`.
    pub filing: HrSignatureFiling,
    /// Por que o arquivamento falhou da última vez. `null` sem falha.
    pub filing_error: Option<String>,
    /// Id (Snowflake).
    pub id: String,
    /// Quem pediu (membro). `null` quando foi o próprio serviço.
    pub requested_by_member_id: Option<String>,
    /// Quantas já assinaram.
    pub signed_count: i32,
    /// Quantas pessoas assinam (quem só recebe cópia não conta).
    pub signer_count: i32,
    /// `creating`, `sent`, `completed`, `declined`, `expired`, `cancelled` ou
    /// `failed`.
    pub status: HrSignatureStatus,
    /// Por que recusou, expirou, foi cancelado ou falhou. `null` sem motivo.
    pub status_reason: Option<String>,
    /// O registro (o próprio vínculo, o pedido de férias ou o desligamento).
    pub subject_id: String,
    /// O registro que o documento formaliza: `employment`, `vacation` ou
    /// `termination`.
    pub subject_kind: HrSignatureSubjectKind,
    /// Última conferência com o Assinador (RFC 3339).
    pub synced_at: DateTime<Utc>,
    /// O modelo do Assinador.
    pub template_id: String,
    /// A versão do modelo usada.
    pub template_version: i32,
    /// Título do envelope.
    pub title: String,
    /// Versão, para a tela saber que mudou.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

/// Um pedido de assinatura novo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrSignatureRequestInput {
    /// Onde o PDF assinado entra nos documentos do colaborador. Vazio não
    /// arquiva. O tipo não pode exigir validade.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_type_id: Option<String>,
    /// O vínculo.
    pub employment_id: String,
    /// Prazo para assinar, em dias (até 90). `0` usa o padrão do Assinador.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_in_days: Option<i32>,
    /// Mensagem do convite.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// Até 9 pessoas, na ordem, depois do colaborador.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signers: Option<Vec<HrSignatureSignerInput>>,
    /// O pedido de férias ou o desligamento; vazio para o vínculo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject_id: Option<String>,
    /// `employment` (padrão), `vacation` ou `termination`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject_kind: Option<HrSignatureSubjectKind>,
    /// O modelo do Assinador.
    pub template_id: String,
    /// A versão do modelo lida na tela; `0` aceita a vigente. Versão velha é
    /// `409`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template_version: Option<i32>,
    /// Título do envelope; vazio usa o do modelo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// As lacunas do modelo que o RH não preenche, pela chave. As do RH
    /// (`GET /v1/hr/signature-fields`) aqui são `422`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub values: Option<BTreeMap<String, String>>,
}

impl HrSignatureRequestInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(employment_id: impl Into<String>, template_id: impl Into<String>) -> Self {
        Self {
            employment_id: employment_id.into(),
            template_id: template_id.into(),
            document_type_id: None,
            expires_in_days: None,
            message: None,
            signers: None,
            subject_id: None,
            subject_kind: None,
            template_version: None,
            title: None,
            values: None,
        }
    }

    /// Preenche `document_type_id`.
    #[must_use]
    #[inline]
    pub fn document_type_id(mut self, document_type_id: impl Into<String>) -> Self {
        self.document_type_id = Some(document_type_id.into());
        self
    }

    /// Preenche `expires_in_days`.
    #[must_use]
    #[inline]
    pub fn expires_in_days(mut self, expires_in_days: i32) -> Self {
        self.expires_in_days = Some(expires_in_days);
        self
    }

    /// Preenche `message`.
    #[must_use]
    #[inline]
    pub fn message(mut self, message: impl Into<String>) -> Self {
        self.message = Some(message.into());
        self
    }

    /// Preenche `signers`.
    #[must_use]
    #[inline]
    pub fn signers(
        mut self,
        signers: impl IntoIterator<Item = impl Into<HrSignatureSignerInput>>,
    ) -> Self {
        self.signers = Some(signers.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `subject_id`.
    #[must_use]
    #[inline]
    pub fn subject_id(mut self, subject_id: impl Into<String>) -> Self {
        self.subject_id = Some(subject_id.into());
        self
    }

    /// Preenche `subject_kind`.
    #[must_use]
    #[inline]
    pub fn subject_kind(mut self, subject_kind: HrSignatureSubjectKind) -> Self {
        self.subject_kind = Some(subject_kind);
        self
    }

    /// Preenche `template_version`.
    #[must_use]
    #[inline]
    pub fn template_version(mut self, template_version: i32) -> Self {
        self.template_version = Some(template_version);
        self
    }

    /// Preenche `title`.
    #[must_use]
    #[inline]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Preenche `values`.
    #[must_use]
    #[inline]
    pub fn values(mut self, values: BTreeMap<String, String>) -> Self {
        self.values = Some(values);
        self
    }
}

/// Página de pedidos de assinatura.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrSignatureRequestsPage {
    /// Os pedidos da página, do mais novo para o mais velho.
    pub items: Vec<HrSignatureRequest>,
    /// Cursor da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for HrSignatureRequestsPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for HrSignatureRequestsPage {
    type Item = HrSignatureRequest;
    fn into_items(self) -> Vec<HrSignatureRequest> {
        self.items
    }
}

/// Mais uma pessoa no envelope, depois do colaborador.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrSignatureSignerInput {
    /// E-mail do convite.
    pub email: String,
    /// Nome.
    pub name: String,
    /// `signer`, `witness`, `approver` ou `copy`. Vazio = `signer`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<HrSignerRole>,
}

impl HrSignatureSignerInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(email: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            email: email.into(),
            name: name.into(),
            role: None,
        }
    }

    /// Preenche `role`.
    #[must_use]
    #[inline]
    pub fn role(mut self, role: HrSignerRole) -> Self {
        self.role = Some(role);
        self
    }
}

string_enum! {
    /// Situação do pedido de assinatura: só documenta os valores, o fio é texto.
    pub enum HrSignatureStatus {
        Creating = "creating",
        Sent = "sent",
        Completed = "completed",
        Declined = "declined",
        Expired = "expired",
        Cancelled = "cancelled",
        Failed = "failed",
    }
}

string_enum! {
    /// Registro que o documento assinado formaliza: só documenta os valores, o fio é texto.
    pub enum HrSignatureSubjectKind {
        Employment = "employment",
        Vacation = "vacation",
        Termination = "termination",
    }
}

string_enum! {
    /// Papel do signatário: só documenta os valores, o fio é texto.
    pub enum HrSignerRole {
        Signer = "signer",
        Witness = "witness",
        Approver = "approver",
        Copy = "copy",
    }
}

/// O cancelamento de um lançamento errado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrSstCancelInput {
    /// O motivo (até 500).
    pub reason: String,
    /// A versão lida.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

impl HrSstCancelInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(reason: impl Into<String>, version: i64) -> Self {
        Self {
            reason: reason.into(),
            version,
        }
    }
}

/// Uma pesquisa de clima.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrSurvey {
    /// Pessoas com vínculo ativo ou afastado na abertura.
    pub audience_count: i32,
    /// Último dia para responder (`AAAA-MM-DD`). `null` no rascunho.
    pub close_date: Option<NaiveDate>,
    /// Fechamento (RFC 3339). `null` até fechar.
    pub closed_at: Option<DateTime<Utc>>,
    /// Criação (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Membro que criou.
    pub created_by_member_id: String,
    /// Id (Snowflake).
    pub id: String,
    /// Apresentação mostrada a quem responde.
    pub intro: String,
    /// Abertura (RFC 3339). `null` no rascunho.
    pub opened_at: Option<DateTime<Utc>>,
    /// As perguntas, na ordem. Vazio na lista; só o detalhe traz.
    pub questions: Vec<HrSurveyQuestion>,
    /// Pessoas que já responderam.
    pub response_count: i32,
    /// `draft`, `open` ou `closed`.
    pub status: HrSurveyStatus,
    /// Título.
    pub title: String,
    /// Versão para a edição concorrente.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

/// Uma nota.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrSurveyAnswerInput {
    /// A pergunta.
    pub question_id: String,
    /// De 1 a 5 em `scale`, de 0 a 10 em `enps`.
    pub value: i32,
}

impl HrSurveyAnswerInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(question_id: impl Into<String>, value: i32) -> Self {
        Self {
            question_id: question_id.into(),
            value,
        }
    }
}

/// O fechamento antes do prazo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrSurveyCloseInput {
    /// A versão lida. Velha = `409`.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

impl HrSurveyCloseInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(version: i64) -> Self {
        Self { version }
    }
}

/// Um recorte do resultado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrSurveyCut {
    /// `organization`, `unit` ou `others` (as unidades abaixo do mínimo, juntas).
    pub kind: HrSurveyCutKind,
    /// Por pergunta, na ordem da pesquisa.
    pub questions: Vec<HrSurveyQuestionResult>,
    /// Quantas respostas.
    pub responses: i32,
    /// Em `unit`: a unidade. `null` nos outros e nos vínculos sem unidade.
    pub unit_id: Option<String>,
}

string_enum! {
    /// Recorte do resultado da pesquisa: só documenta os valores, o fio é texto.
    pub enum HrSurveyCutKind {
        Organization = "organization",
        Unit = "unit",
        Others = "others",
    }
}

/// Um rascunho (criação ou edição). A edição manda a lista inteira de
/// perguntas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrSurveyInput {
    /// Apresentação (até 2000 caracteres).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intro: Option<String>,
    /// De 1 a 30 perguntas, na ordem.
    pub questions: Vec<HrSurveyQuestionInput>,
    /// Título.
    pub title: String,
    /// Na edição, a versão lida (velha = `409`). Ignorada na criação.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub version: Option<i64>,
}

impl HrSurveyInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        questions: impl IntoIterator<Item = impl Into<HrSurveyQuestionInput>>,
        title: impl Into<String>,
    ) -> Self {
        Self {
            questions: questions.into_iter().map(Into::into).collect(),
            title: title.into(),
            intro: None,
            version: None,
        }
    }

    /// Preenche `intro`.
    #[must_use]
    #[inline]
    pub fn intro(mut self, intro: impl Into<String>) -> Self {
        self.intro = Some(intro.into());
        self
    }

    /// Preenche `version`.
    #[must_use]
    #[inline]
    pub fn version(mut self, version: i64) -> Self {
        self.version = Some(version);
        self
    }
}

/// A abertura.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrSurveyOpenInput {
    /// Último dia para responder (`AAAA-MM-DD`), de hoje a 90 dias.
    pub close_date: NaiveDate,
    /// A versão lida. Velha = `409`.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

impl HrSurveyOpenInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(close_date: NaiveDate, version: i64) -> Self {
        Self {
            close_date,
            version,
        }
    }
}

/// Uma pergunta da pesquisa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrSurveyQuestion {
    /// Id (Snowflake).
    pub id: String,
    /// `scale` (1 a 5) ou `enps` (0 a 10).
    pub kind: HrSurveyQuestionKind,
    /// Posição, a partir de 1.
    pub position: i32,
    /// O texto.
    pub text: String,
}

/// Uma pergunta a gravar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrSurveyQuestionInput {
    /// `scale` ou `enps` (no máximo uma por pesquisa).
    pub kind: HrSurveyQuestionKind,
    /// O texto (até 300 caracteres).
    pub text: String,
}

impl HrSurveyQuestionInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(kind: HrSurveyQuestionKind, text: impl Into<String>) -> Self {
        Self {
            kind,
            text: text.into(),
        }
    }
}

string_enum! {
    /// Tipo de pergunta da pesquisa: só documenta os valores, o fio é texto.
    pub enum HrSurveyQuestionKind {
        Scale = "scale",
        Enps = "enps",
    }
}

/// O resultado de uma pergunta num recorte.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrSurveyQuestionResult {
    /// Média com uma casa (`"3.7"`). `null` em `enps`.
    pub average: Option<String>,
    /// Quantas respostas deram cada nota, da menor para a maior (5 em
    /// `scale`, 11 em `enps`).
    pub distribution: Vec<i32>,
    /// eNPS de -100 a 100: percentual de 9 e 10 menos o de 0 a 6. `null` em
    /// `scale`.
    pub enps: Option<i32>,
    /// `scale` ou `enps`.
    pub kind: HrSurveyQuestionKind,
    /// A pergunta.
    pub question_id: String,
}

/// Uma resposta: toda pergunta, uma vez.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrSurveyResponseInput {
    /// As notas.
    pub answers: Vec<HrSurveyAnswerInput>,
}

impl HrSurveyResponseInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(answers: impl IntoIterator<Item = impl Into<HrSurveyAnswerInput>>) -> Self {
        Self {
            answers: answers.into_iter().map(Into::into).collect(),
        }
    }
}

/// O resultado de uma pesquisa fechada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrSurveyResults {
    /// A organização primeiro, depois as unidades que passaram na regra e,
    /// quando o grupo chega ao mínimo, `others`.
    pub cuts: Vec<HrSurveyCut>,
    /// A organização chegou ao mínimo de respostas. `false` = `cuts` vazio.
    pub enough: bool,
    /// O mínimo de respostas por recorte (5).
    pub min_cut: i32,
    /// A pesquisa, com as perguntas.
    pub survey: HrSurvey,
}

string_enum! {
    /// Situação da pesquisa de clima: só documenta os valores, o fio é texto.
    pub enum HrSurveyStatus {
        Draft = "draft",
        Open = "open",
        Closed = "closed",
    }
}

/// Página de pesquisas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrSurveysPage {
    /// As pesquisas, da mais nova à mais velha, sem as perguntas.
    pub items: Vec<HrSurvey>,
    /// Cursor da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for HrSurveysPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for HrSurveysPage {
    type Item = HrSurvey;
    fn into_items(self) -> Vec<HrSurvey> {
        self.items
    }
}

/// Uma rubrica do sistema: o que o motor escreve na folha.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrSystemRubric {
    /// O código na folha.
    pub code: String,
    /// `earning`, `deduction`, `employer_charge` ou `informative`.
    pub kind: HrPayrollLineKind,
    /// O nome no holerite.
    pub name: String,
    /// A guia: `none`, `inss`, `irrf` ou `fgts`.
    pub remittance: HrPayrollRemittance,
}

/// Um desligamento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrTermination {
    /// Extingue a posição na efetivação em vez de voltar a vaga.
    pub close_position: bool,
    /// Criação (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Quando foi efetivado (RFC 3339). `null` = ainda não.
    pub effective_at: Option<DateTime<Utc>>,
    /// Vínculo.
    pub employment_id: String,
    /// Id (Snowflake).
    pub id: String,
    /// `without_cause`, `with_cause`, `resignation`, `agreement`,
    /// `contract_end`, `retirement` ou `death`.
    pub kind: HrTerminationKind,
    /// Último dia trabalhado (`AAAA-MM-DD`).
    pub last_day: NaiveDate,
    /// Aviso prévio: `worked`, `indemnified` ou `waived`.
    pub notice: HrTerminationNotice,
    /// Data do aviso (`AAAA-MM-DD`). `null` = sem aviso.
    pub notice_date: Option<NaiveDate>,
    /// Observação.
    pub reason_note: String,
    /// Pode ser recontratado.
    pub rehire_eligible: bool,
    /// `draft`, `scheduled`, `effective` ou `cancelled`.
    pub status: HrTerminationStatus,
    /// Suspende o acesso ao sistema na efetivação.
    pub suspend_access: bool,
}

/// Um desligamento novo (rascunho).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrTerminationInput {
    /// Extingue a posição na efetivação em vez de voltar a vaga.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub close_position: Option<bool>,
    /// Vínculo desligado.
    pub employment_id: String,
    /// `without_cause`, `with_cause`, `resignation`, `agreement`,
    /// `contract_end`, `retirement` ou `death`.
    pub kind: HrTerminationKind,
    /// Último dia trabalhado (`AAAA-MM-DD`).
    pub last_day: NaiveDate,
    /// Aviso prévio: `worked`, `indemnified` ou `waived`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notice: Option<HrTerminationNotice>,
    /// Data do aviso (`AAAA-MM-DD`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notice_date: Option<String>,
    /// Observação.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason_note: Option<String>,
    /// Pode ser recontratado.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rehire_eligible: Option<bool>,
    /// Suspende o acesso ao sistema na efetivação. Ausente = o padrão da
    /// configuração do RH.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub suspend_access: Nullable<bool>,
}

impl HrTerminationInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        employment_id: impl Into<String>,
        kind: HrTerminationKind,
        last_day: NaiveDate,
    ) -> Self {
        Self {
            employment_id: employment_id.into(),
            kind,
            last_day,
            close_position: None,
            notice: None,
            notice_date: None,
            reason_note: None,
            rehire_eligible: None,
            suspend_access: Nullable::Absent,
        }
    }

    /// Preenche `close_position`.
    #[must_use]
    #[inline]
    pub fn close_position(mut self, close_position: bool) -> Self {
        self.close_position = Some(close_position);
        self
    }

    /// Preenche `notice`.
    #[must_use]
    #[inline]
    pub fn notice(mut self, notice: HrTerminationNotice) -> Self {
        self.notice = Some(notice);
        self
    }

    /// Preenche `notice_date`.
    #[must_use]
    #[inline]
    pub fn notice_date(mut self, notice_date: impl Into<String>) -> Self {
        self.notice_date = Some(notice_date.into());
        self
    }

    /// Preenche `reason_note`.
    #[must_use]
    #[inline]
    pub fn reason_note(mut self, reason_note: impl Into<String>) -> Self {
        self.reason_note = Some(reason_note.into());
        self
    }

    /// Preenche `rehire_eligible`.
    #[must_use]
    #[inline]
    pub fn rehire_eligible(mut self, rehire_eligible: bool) -> Self {
        self.rehire_eligible = Some(rehire_eligible);
        self
    }

    /// Preenche `suspend_access`.
    #[must_use]
    #[inline]
    pub fn suspend_access(mut self, suspend_access: impl Into<Nullable<bool>>) -> Self {
        self.suspend_access = suspend_access.into();
        self
    }
}

string_enum! {
    /// Tipo de desligamento: só documenta os valores, o fio é texto.
    pub enum HrTerminationKind {
        WithoutCause = "without_cause",
        WithCause = "with_cause",
        Resignation = "resignation",
        Agreement = "agreement",
        ContractEnd = "contract_end",
        Retirement = "retirement",
        Death = "death",
    }
}

string_enum! {
    /// Aviso prévio do desligamento: só documenta os valores, o fio é texto.
    pub enum HrTerminationNotice {
        Worked = "worked",
        Indemnified = "indemnified",
        Waived = "waived",
    }
}

string_enum! {
    /// Situação do desligamento: só documenta os valores, o fio é texto.
    pub enum HrTerminationStatus {
        Draft = "draft",
        Scheduled = "scheduled",
        Effective = "effective",
        Cancelled = "cancelled",
    }
}

/// Página de desligamentos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrTerminationsPage {
    /// Os desligamentos da página.
    pub items: Vec<HrTermination>,
    /// Cursor da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for HrTerminationsPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for HrTerminationsPage {
    type Item = HrTermination;
    fn into_items(self) -> Vec<HrTermination> {
        self.items
    }
}

/// Um mês fechado do espelho de um vínculo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrTimeClosing {
    /// Faltas: vão para a folha, nunca para o banco.
    pub absent_days: i32,
    /// Havia acordo em vigor no último dia: a diferença foi para o banco.
    pub banked: bool,
    /// Quando.
    pub closed_at: DateTime<Utc>,
    /// Quem fechou.
    pub closed_by: String,
    /// O vencimento do crédito; `null` sem crédito.
    pub credit_expires_on: Option<NaiveDate>,
    /// Creditado no banco.
    pub credited_minutes: i32,
    /// Debitado do banco.
    pub debited_minutes: i32,
    /// Atraso a descontar na folha.
    pub discount_minutes: i32,
    /// O vínculo.
    pub employment_id: String,
    /// Minutos previstos.
    pub expected_minutes: i32,
    /// Extra do mês, passada a tolerância.
    pub extra_minutes: i32,
    /// O primeiro dia do mês dentro do vínculo.
    pub from: NaiveDate,
    /// Id (Snowflake).
    pub id: String,
    /// O mês (`AAAA-MM`).
    pub month: String,
    /// Noturno na hora reduzida.
    pub night_reduced_minutes: i32,
    /// Extra a pagar na folha.
    pub paid_extra_minutes: i32,
    /// Por quê.
    pub reopen_reason: Option<String>,
    /// Quando reabriu.
    pub reopened_at: Option<DateTime<Utc>>,
    /// Quem reabriu; `null` fechado.
    pub reopened_by: Option<String>,
    /// Atraso e saída antecipada, passada a tolerância.
    pub short_minutes: i32,
    /// `closed` (as marcações do mês travam) ou `reopened`.
    pub status: HrTimeClosingStatus,
    /// O último dia do mês dentro do vínculo.
    pub to: NaiveDate,
    /// Versão, para a reabertura.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
    /// Minutos trabalhados.
    pub worked_minutes: i32,
}

/// O fechamento do mês.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrTimeClosingInput {
    /// Um vínculo só; sem ele, todos os do alcance que ainda não fecharam o
    /// mês (até 500 por chamada).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub employment_id: Nullable<String>,
    /// O mês (`AAAA-MM`), já terminado.
    pub month: String,
}

impl HrTimeClosingInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(month: impl Into<String>) -> Self {
        Self {
            month: month.into(),
            employment_id: Nullable::Absent,
        }
    }

    /// Preenche `employment_id`.
    #[must_use]
    #[inline]
    pub fn employment_id(mut self, employment_id: impl Into<Nullable<String>>) -> Self {
        self.employment_id = employment_id.into();
        self
    }
}

/// Uma linha do painel de fechamentos do mês.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrTimeClosingLine {
    /// O fechamento.
    pub closing: HrTimeClosing,
    /// O nome da pessoa; vazio se o cadastro não devolveu.
    pub employee_name: String,
    /// A matrícula.
    pub registration_number: String,
}

/// Os fechamentos do mês.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrTimeClosingList {
    /// Pela matrícula; o reaberto e o fechado de novo aparecem os dois.
    pub items: Vec<HrTimeClosingLine>,
}

/// O resultado do fechamento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrTimeClosingOutcome {
    /// Vínculos que já tinham o mês fechado.
    pub already: i32,
    /// Os fechamentos gravados agora.
    pub closed: Vec<HrTimeClosing>,
    /// Vínculos com dia incompleto (número ímpar de marcações): trate as
    /// marcações e feche de novo.
    pub incomplete: Vec<String>,
    /// Vínculos sem dia no mês.
    pub outside: i32,
    /// Vínculos que ficaram para a próxima chamada (acima de 500, ou com
    /// marcação mudada no meio).
    pub remaining: i32,
}

/// A reabertura do mês.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrTimeClosingReopenInput {
    /// O motivo (até 500).
    pub reason: String,
    /// A versão lida.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

impl HrTimeClosingReopenInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(reason: impl Into<String>, version: i64) -> Self {
        Self {
            reason: reason.into(),
            version,
        }
    }
}

string_enum! {
    /// Situação do fechamento do ponto: só documenta os valores, o fio é texto.
    pub enum HrTimeClosingStatus {
        Closed = "closed",
        Reopened = "reopened",
    }
}

/// Uma importação de AFD. O CPF de quem não casou não é guardado: só os
/// quatro últimos dígitos, para a conferência.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrTimeImport {
    /// Quando.
    pub created_at: DateTime<Utc>,
    /// O membro que importou.
    pub created_by: String,
    /// Já existiam (mesmo relógio e NSR, ou mesmo vínculo no mesmo minuto).
    pub duplicate: i32,
    /// O CNPJ ou CPF do empregador do cabeçalho, só os dígitos.
    pub employer_document: String,
    /// O nome do arquivo enviado.
    pub file_name: String,
    /// A primeira marcação que entrou; `null` sem nenhuma.
    pub first_at: Option<DateTime<Utc>>,
    /// Id (Snowflake).
    pub id: String,
    /// Marcações que entraram.
    pub imported: i32,
    /// Linhas que não se leram.
    pub invalid: i32,
    /// O número das linhas que não se leram (até 50).
    pub invalid_lines: Vec<i32>,
    /// A última marcação que entrou; `null` sem nenhuma.
    pub last_at: Option<DateTime<Utc>>,
    /// O número de fabricação do REP, do cabeçalho.
    pub rep: String,
    /// Sem vínculo na organização no dia da marcação.
    pub unmatched: i32,
    /// Os quatro últimos dígitos dos CPFs sem vínculo (até 50).
    pub unmatched_tails: Vec<String>,
}

/// Um AFD a importar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrTimeImportInput {
    /// O conteúdo do AFD em texto, como o relógio exporta (até 2 MiB).
    pub content: String,
    /// O nome do arquivo, só para a lista (até 200).
    pub file_name: String,
}

impl HrTimeImportInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(content: impl Into<String>, file_name: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            file_name: file_name.into(),
        }
    }
}

/// Página de importações.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrTimeImportsPage {
    /// As importações da página, da mais nova para a mais velha.
    pub items: Vec<HrTimeImport>,
    /// Cursor da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for HrTimeImportsPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for HrTimeImportsPage {
    type Item = HrTimeImport;
    fn into_items(self) -> Vec<HrTimeImport> {
        self.items
    }
}

/// Uma marcação. Nunca some: a desconsiderada vem com `disregarded_at`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrTimePunch {
    /// Quando entrou no sistema.
    pub created_at: DateTime<Utc>,
    /// Quem incluiu à mão; `null` na do relógio.
    pub created_by: Option<String>,
    /// Por quê.
    pub disregard_reason: Option<String>,
    /// Quando foi desconsiderada; `null` na válida.
    pub disregarded_at: Option<DateTime<Utc>>,
    /// Quem desconsiderou.
    pub disregarded_by: Option<String>,
    /// O vínculo.
    pub employment_id: String,
    /// Id (Snowflake).
    pub id: String,
    /// A importação de onde veio; `null` na marcação à mão.
    pub import_id: Option<String>,
    /// O NSR no relógio; `null` na marcação à mão.
    #[serde(default, with = "crate::wire::exact")]
    pub nsr: Option<i64>,
    /// O instante, em minuto cheio.
    pub punched_at: DateTime<Utc>,
    /// O motivo da inclusão à mão; vazio na do relógio.
    pub reason: String,
    /// O relógio; `null` na marcação à mão.
    pub rep: Option<String>,
    /// `afd` (veio do relógio) ou `manual` (incluída à mão).
    pub source: HrTimePunchSource,
    /// Versão, para a desconsideração.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

/// A desconsideração de uma marcação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrTimePunchDisregardInput {
    /// O motivo (até 500).
    pub reason: String,
    /// A versão lida.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

impl HrTimePunchDisregardInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(reason: impl Into<String>, version: i64) -> Self {
        Self {
            reason: reason.into(),
            version,
        }
    }
}

/// Uma marcação à mão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrTimePunchInput {
    /// O instante (RFC 3339, com fuso); os segundos são descartados. Não
    /// futuro e dentro do vínculo.
    pub punched_at: DateTime<Utc>,
    /// O motivo (até 500).
    pub reason: String,
}

impl HrTimePunchInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(punched_at: DateTime<Utc>, reason: impl Into<String>) -> Self {
        Self {
            punched_at,
            reason: reason.into(),
        }
    }
}

string_enum! {
    /// Origem da marcação de ponto: só documenta os valores, o fio é texto.
    pub enum HrTimePunchSource {
        Afd = "afd",
        Manual = "manual",
    }
}

/// O espelho de ponto de um vínculo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrTimeSheet {
    /// Um item por dia, do primeiro ao último.
    pub days: Vec<HrTimeSheetDay>,
    /// O vínculo.
    pub employment_id: String,
    /// O primeiro dia.
    pub from: NaiveDate,
    /// O último dia.
    pub to: NaiveDate,
    /// Os totais.
    pub totals: HrTimeSheetTotals,
}

/// Um dia do espelho.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrTimeSheetDay {
    /// O dia (`AAAA-MM-DD`).
    pub date: NaiveDate,
    /// Minutos previstos (turno menos intervalo); `0` sem turno.
    pub expected_minutes: i32,
    /// Além do previsto, passada a tolerância de 10 minutos no dia.
    pub extra_minutes: i32,
    /// O nome do feriado; `null` em dia comum.
    pub holiday: Option<String>,
    /// Minutos de relógio entre 22h e 5h.
    pub night_minutes: i32,
    /// Os mesmos, na hora noturna reduzida (52min30s).
    pub night_reduced_minutes: i32,
    /// As marcações do dia (válidas e desconsideradas), em ordem. A saída
    /// depois da meia-noite conta no dia da entrada.
    pub punches: Vec<HrTimePunch>,
    /// Menos de 11 horas desde a última saída do dia anterior.
    pub rest_violation: bool,
    /// O turno previsto pela escala; `off` em folga, feriado ou escala
    /// flexível.
    pub shift: HrScheduleSlot,
    /// Aquém do previsto, passada a mesma tolerância.
    pub short_minutes: i32,
    /// `outside` (fora do vínculo), `off`, `holiday`, `vacation`, `absence`,
    /// `worked`, `incomplete` (número ímpar de marcações), `absent` (dia de
    /// turno sem marcação) ou `upcoming`.
    pub status: HrTimeSheetDayStatus,
    /// Minutos trabalhados, pelos pares entrada e saída.
    pub worked_minutes: i32,
}

string_enum! {
    /// Situação de um dia do espelho de ponto: só documenta os valores, o fio é texto.
    pub enum HrTimeSheetDayStatus {
        Outside = "outside",
        Off = "off",
        Holiday = "holiday",
        Vacation = "vacation",
        Absence = "absence",
        Worked = "worked",
        Incomplete = "incomplete",
        Absent = "absent",
        Upcoming = "upcoming",
    }
}

/// Os totais do período.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrTimeSheetTotals {
    /// Dias de turno sem marcação.
    pub absent_days: i32,
    /// Minutos previstos.
    pub expected_minutes: i32,
    /// Minutos além do previsto.
    pub extra_minutes: i32,
    /// Dias com número ímpar de marcações.
    pub incomplete_days: i32,
    /// Minutos noturnos de relógio.
    pub night_minutes: i32,
    /// Minutos noturnos reduzidos.
    pub night_reduced_minutes: i32,
    /// Dias com descanso menor que 11 horas.
    pub rest_violations: i32,
    /// Minutos aquém do previsto.
    pub short_minutes: i32,
    /// Minutos trabalhados.
    pub worked_minutes: i32,
}

/// Um treinamento do catálogo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrTraining {
    /// Turmas não canceladas.
    pub class_count: i32,
    /// Quando (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Quem criou.
    pub created_by_member_id: String,
    /// Descrição.
    pub description: String,
    /// Id.
    pub id: String,
    /// Cargos que o exigem.
    pub job_count: i32,
    /// `in_person`, `online` ou `hybrid`.
    pub modality: HrTrainingModality,
    /// Nome, único na organização.
    pub name: String,
    /// `active` ou `archived`.
    pub status: HrTrainingStatus,
    /// Validade em meses; ausente quando não vence.
    pub validity_months: Option<i32>,
    /// Versão para a gravação otimista.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
    /// Carga horária em horas, com uma casa (`"8.0"`).
    pub workload_hours: String,
}

/// A presença de uma pessoa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrTrainingAttendanceInput {
    /// `true` = presente, `false` = ausente.
    pub attended: bool,
}

impl HrTrainingAttendanceInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(attended: bool) -> Self {
        Self { attended }
    }
}

/// O arquivo do certificado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrTrainingCertificateInput {
    /// O arquivo que quem anexa subiu no Files (`POST /v1/files`).
    pub file_id: String,
}

impl HrTrainingCertificateInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(file_id: impl Into<String>) -> Self {
        Self {
            file_id: file_id.into(),
        }
    }
}

/// Uma turma.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrTrainingClass {
    /// Presentes.
    pub attended_count: i32,
    /// Vagas; ausente quando não há limite.
    pub capacity: Option<i32>,
    /// Quando (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Quem criou.
    pub created_by_member_id: String,
    /// Fim (`AAAA-MM-DD`).
    pub end_date: NaiveDate,
    /// Inscrições não canceladas.
    pub enrolled_count: i32,
    /// Id.
    pub id: String,
    /// Instrutor.
    pub instructor: String,
    /// Local ou link.
    pub location: String,
    /// Modalidade do treinamento.
    pub modality: HrTrainingModality,
    /// Inscrições ainda sem presença lançada.
    pub pending_count: i32,
    /// Início (`AAAA-MM-DD`).
    pub start_date: NaiveDate,
    /// `scheduled`, `completed` ou `cancelled`.
    pub status: HrTrainingClassStatus,
    /// Treinamento.
    pub training_id: String,
    /// Nome do treinamento.
    pub training_name: String,
    /// Validade do treinamento em meses; ausente quando não vence.
    pub validity_months: Option<i32>,
    /// Versão para a gravação otimista.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
    /// Carga horária do treinamento, em horas.
    pub workload_hours: String,
}

/// Uma turma a abrir.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrTrainingClassInput {
    /// Vagas, de 1 a 1000. Ausente = sem limite.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub capacity: Nullable<i32>,
    /// Fim (`AAAA-MM-DD`), no dia do início ou depois, até 366 dias.
    pub end_date: NaiveDate,
    /// Instrutor (até 160 caracteres).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instructor: Option<String>,
    /// Local ou link (até 300 caracteres).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
    /// Início (`AAAA-MM-DD`).
    pub start_date: NaiveDate,
    /// O treinamento da turma. Só na criação; ignorado na edição.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub training_id: Option<String>,
    /// Na edição, a versão lida (velha = `409`). Ignorada na criação.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub version: Option<i64>,
}

impl HrTrainingClassInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(end_date: NaiveDate, start_date: NaiveDate) -> Self {
        Self {
            end_date,
            start_date,
            capacity: Nullable::Absent,
            instructor: None,
            location: None,
            training_id: None,
            version: None,
        }
    }

    /// Preenche `capacity`.
    #[must_use]
    #[inline]
    pub fn capacity(mut self, capacity: impl Into<Nullable<i32>>) -> Self {
        self.capacity = capacity.into();
        self
    }

    /// Preenche `instructor`.
    #[must_use]
    #[inline]
    pub fn instructor(mut self, instructor: impl Into<String>) -> Self {
        self.instructor = Some(instructor.into());
        self
    }

    /// Preenche `location`.
    #[must_use]
    #[inline]
    pub fn location(mut self, location: impl Into<String>) -> Self {
        self.location = Some(location.into());
        self
    }

    /// Preenche `training_id`.
    #[must_use]
    #[inline]
    pub fn training_id(mut self, training_id: impl Into<String>) -> Self {
        self.training_id = Some(training_id.into());
        self
    }

    /// Preenche `version`.
    #[must_use]
    #[inline]
    pub fn version(mut self, version: i64) -> Self {
        self.version = Some(version);
        self
    }
}

string_enum! {
    /// Situação da turma: só documenta os valores, o fio é texto.
    pub enum HrTrainingClassStatus {
        Scheduled = "scheduled",
        Completed = "completed",
        Cancelled = "cancelled",
    }
}

/// A versão lida da turma.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrTrainingClassVersionInput {
    /// A versão lida. Velha = `409`.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

impl HrTrainingClassVersionInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(version: i64) -> Self {
        Self { version }
    }
}

/// Página de turmas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrTrainingClassesPage {
    /// As turmas, da mais nova para a mais antiga.
    pub items: Vec<HrTrainingClass>,
    /// Cursor da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for HrTrainingClassesPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for HrTrainingClassesPage {
    type Item = HrTrainingClass;
    fn into_items(self) -> Vec<HrTrainingClass> {
        self.items
    }
}

/// Quem inscrever.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrTrainingEnrollInput {
    /// O vínculo, ativo ou afastado.
    pub employment_id: String,
}

impl HrTrainingEnrollInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(employment_id: impl Into<String>) -> Self {
        Self {
            employment_id: employment_id.into(),
        }
    }
}

/// Uma inscrição numa turma.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrTrainingEnrollment {
    /// Fim da turma (`AAAA-MM-DD`).
    pub class_end: NaiveDate,
    /// Turma.
    pub class_id: String,
    /// Início da turma (`AAAA-MM-DD`).
    pub class_start: NaiveDate,
    /// Situação da turma.
    pub class_status: HrTrainingClassStatus,
    /// Dia da conclusão (`AAAA-MM-DD`); ausente enquanto não concluiu.
    pub completed_on: Option<NaiveDate>,
    /// Quando foi inscrita (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Dia em que a conclusão vence; ausente quando não vence.
    pub expires_on: Option<NaiveDate>,
    /// Se há certificado anexado.
    pub has_certificate: bool,
    /// Id.
    pub id: String,
    /// A pessoa inscrita.
    pub person: Option<HrOrgPerson>,
    /// `enrolled`, `attended`, `absent` ou `cancelled`.
    pub status: HrTrainingEnrollmentStatus,
    /// Treinamento.
    pub training_id: String,
    /// Nome do treinamento.
    pub training_name: String,
    /// Carga horária do treinamento, em horas.
    pub workload_hours: String,
}

string_enum! {
    /// Situação da inscrição na turma: só documenta os valores, o fio é texto.
    pub enum HrTrainingEnrollmentStatus {
        Enrolled = "enrolled",
        Attended = "attended",
        Absent = "absent",
        Cancelled = "cancelled",
    }
}

/// Página de inscrições de uma turma.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrTrainingEnrollmentsPage {
    /// As inscrições do alcance de quem pede, na ordem de inscrição.
    pub items: Vec<HrTrainingEnrollment>,
    /// Cursor da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for HrTrainingEnrollmentsPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for HrTrainingEnrollmentsPage {
    type Item = HrTrainingEnrollment;
    fn into_items(self) -> Vec<HrTrainingEnrollment> {
        self.items
    }
}

/// Um treinamento a gravar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrTrainingInput {
    /// Descrição (até 2000 caracteres).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// `in_person`, `online` ou `hybrid`.
    pub modality: HrTrainingModality,
    /// Nome (até 160 caracteres).
    pub name: String,
    /// Validade em meses, de 1 a 120. Ausente = não vence.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub validity_months: Nullable<i32>,
    /// Na edição, a versão lida (velha = `409`). Ignorada na criação.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub version: Option<i64>,
    /// Carga horária em horas, de 0.5 a 999.5, com no máximo uma casa.
    pub workload_hours: String,
}

impl HrTrainingInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        modality: HrTrainingModality,
        name: impl Into<String>,
        workload_hours: impl Into<String>,
    ) -> Self {
        Self {
            modality,
            name: name.into(),
            workload_hours: workload_hours.into(),
            description: None,
            validity_months: Nullable::Absent,
            version: None,
        }
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Preenche `validity_months`.
    #[must_use]
    #[inline]
    pub fn validity_months(mut self, validity_months: impl Into<Nullable<i32>>) -> Self {
        self.validity_months = validity_months.into();
        self
    }

    /// Preenche `version`.
    #[must_use]
    #[inline]
    pub fn version(mut self, version: i64) -> Self {
        self.version = Some(version);
        self
    }
}

string_enum! {
    /// Modalidade do treinamento: só documenta os valores, o fio é texto.
    pub enum HrTrainingModality {
        InPerson = "in_person",
        Online = "online",
        Hybrid = "hybrid",
    }
}

string_enum! {
    /// Situação do treinamento no catálogo: só documenta os valores, o fio é texto.
    pub enum HrTrainingStatus {
        Active = "active",
        Archived = "archived",
    }
}

/// Arquivar ou reativar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrTrainingStatusInput {
    /// `active` ou `archived`.
    pub status: HrTrainingStatus,
    /// A versão lida. Velha = `409`.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

impl HrTrainingStatusInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(status: HrTrainingStatus, version: i64) -> Self {
        Self { status, version }
    }
}

/// Página do catálogo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrTrainingsPage {
    /// Os treinamentos, na ordem de criação.
    pub items: Vec<HrTraining>,
    /// Cursor da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for HrTrainingsPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for HrTrainingsPage {
    type Item = HrTraining;
    fn into_items(self) -> Vec<HrTraining> {
        self.items
    }
}

/// Turnover (`hr.colaboradores.vinculo.read`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrTurnover {
    /// Um por mês, em ordem.
    pub months: Vec<HrTurnoverLine>,
    /// O período inteiro.
    pub period: Option<HrTurnoverLine>,
}

/// Turnover de um mês ou do período.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrTurnoverLine {
    /// Admitidos.
    pub admissions: i32,
    /// Decimal com 2 casas: (início + fim) / 2; no período, a média das
    /// médias dos meses.
    #[serde(with = "crate::wire::exact")]
    pub average_headcount: Decimal,
    /// Vínculos em vigor no último dia contado.
    pub headcount_end: i32,
    /// Vínculos em vigor no primeiro dia.
    pub headcount_start: i32,
    /// `AAAA-MM`; `null` na linha do período.
    pub month: Option<String>,
    /// Desligamentos / média × 100, 2 casas; `null` com média zero.
    #[serde(default, with = "crate::wire::exact")]
    pub termination_rate: Option<Decimal>,
    /// Desligados.
    pub terminations: i32,
    /// ((admissões + desligamentos) / 2) / média × 100, 2 casas; `null` com
    /// média zero.
    #[serde(default, with = "crate::wire::exact")]
    pub turnover_rate: Option<Decimal>,
    /// Dos desligados, os pedidos de demissão.
    pub voluntary: i32,
}

/// Um período aquisitivo de férias.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrVacationPeriod {
    /// Fim do período aquisitivo (`AAAA-MM-DD`).
    pub acquisition_end: NaiveDate,
    /// Início do período aquisitivo (`AAAA-MM-DD`).
    pub acquisition_start: NaiveDate,
    /// Fim do prazo concessivo (`AAAA-MM-DD`).
    pub concession_end: NaiveDate,
    /// Vínculo.
    pub employment_id: String,
    /// Dias de direito.
    pub entitled_days: i32,
    /// Id (Snowflake).
    pub id: String,
    /// Dias já programados.
    pub scheduled_days: i32,
    /// Dias vendidos (abono).
    pub sold_days: i32,
    /// `accruing`, `open`, `expiring`, `expired` ou `closed`.
    pub status: HrVacationPeriodStatus,
    /// Dias gozados.
    pub used_days: i32,
}

string_enum! {
    /// Situação do período aquisitivo: só documenta os valores, o fio é texto.
    pub enum HrVacationPeriodStatus {
        Accruing = "accruing",
        Open = "open",
        Expiring = "expiring",
        Expired = "expired",
        Closed = "closed",
    }
}

/// Página de períodos aquisitivos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrVacationPeriodsPage {
    /// Os períodos da página.
    pub items: Vec<HrVacationPeriod>,
    /// Cursor da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for HrVacationPeriodsPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for HrVacationPeriodsPage {
    type Item = HrVacationPeriod;
    fn into_items(self) -> Vec<HrVacationPeriod> {
        self.items
    }
}

/// Uma solicitação de férias.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrVacationRequest {
    /// Adiantamento da primeira parcela do 13º.
    pub advance_13th: bool,
    /// Comentário da decisão.
    pub comment: String,
    /// Criação (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Dias de gozo.
    pub days: i32,
    /// Quando foi decidida (RFC 3339). `null` = ainda não.
    pub decided_at: Option<DateTime<Utc>>,
    /// Membro que decidiu. `null` = ainda não decidida.
    pub decided_by: Option<String>,
    /// Nome da pessoa do vínculo, para a fila de aprovação.
    pub employee_name: String,
    /// Vínculo.
    pub employment_id: String,
    /// Id (Snowflake).
    pub id: String,
    /// Período aquisitivo usado.
    pub period_id: String,
    /// Membro que pediu.
    pub requested_by: String,
    /// Dias vendidos (abono).
    pub sell_days: i32,
    /// Primeiro dia (`AAAA-MM-DD`).
    pub start_date: NaiveDate,
    /// Situação da solicitação (aprovação e cancelamento): `pending`,
    /// `approved`, `rejected` ou `cancelled`.
    pub status: HrVacationRequestStatus,
}

/// Uma solicitação de férias nova.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrVacationRequestInput {
    /// Adiantar a primeira parcela do 13º.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub advance_13th: Option<bool>,
    /// Dias de gozo.
    pub days: i32,
    /// Vínculo. No portal Meu RH é ignorado (vale o vínculo de quem pede).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub employment_id: Option<String>,
    /// Período aquisitivo. Vazio = o mais antigo em aberto.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub period_id: Option<String>,
    /// Dias vendidos (abono).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sell_days: Option<i32>,
    /// Primeiro dia (`AAAA-MM-DD`).
    pub start_date: NaiveDate,
}

impl HrVacationRequestInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(days: i32, start_date: NaiveDate) -> Self {
        Self {
            days,
            start_date,
            advance_13th: None,
            employment_id: None,
            period_id: None,
            sell_days: None,
        }
    }

    /// Preenche `advance_13th`.
    #[must_use]
    #[inline]
    pub fn advance_13th(mut self, advance_13th: bool) -> Self {
        self.advance_13th = Some(advance_13th);
        self
    }

    /// Preenche `employment_id`.
    #[must_use]
    #[inline]
    pub fn employment_id(mut self, employment_id: impl Into<String>) -> Self {
        self.employment_id = Some(employment_id.into());
        self
    }

    /// Preenche `period_id`.
    #[must_use]
    #[inline]
    pub fn period_id(mut self, period_id: impl Into<String>) -> Self {
        self.period_id = Some(period_id.into());
        self
    }

    /// Preenche `sell_days`.
    #[must_use]
    #[inline]
    pub fn sell_days(mut self, sell_days: i32) -> Self {
        self.sell_days = Some(sell_days);
        self
    }
}

string_enum! {
    /// Situação da solicitação de férias: só documenta os valores, o fio é texto.
    pub enum HrVacationRequestStatus {
        Pending = "pending",
        Approved = "approved",
        Rejected = "rejected",
        Cancelled = "cancelled",
    }
}

/// Página de solicitações de férias.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrVacationRequestsPage {
    /// As solicitações da página.
    pub items: Vec<HrVacationRequest>,
    /// Cursor da próxima página; vazio na última.
    pub next_page_token: String,
}

impl crate::Page for HrVacationRequestsPage {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for HrVacationRequestsPage {
    type Item = HrVacationRequest;
    fn into_items(self) -> Vec<HrVacationRequest> {
        self.items
    }
}

/// Um acidente de trabalho. O relato, a lesão e o CID não vêm aqui: só
/// `has_details`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrWorkAccident {
    /// O motivo do cancelamento; vazio quando vale.
    pub cancel_reason: String,
    /// O número do recibo da CAT; `null` antes da emissão.
    pub cat_number: Option<String>,
    /// `initial`, `reopening` ou `death`.
    pub cat_type: HrAccidentCatType,
    /// Quando registrou (RFC 3339).
    pub created_at: DateTime<Utc>,
    /// Quem registrou (membro).
    pub created_by: String,
    /// O prazo da CAT: o primeiro dia útil seguinte, ou o próprio dia no
    /// óbito (art. 22 da Lei 8.213/91).
    pub deadline_on: NaiveDate,
    /// O dia do óbito; `null` fora da CAT de óbito.
    pub death_on: Option<NaiveDate>,
    /// O nome do colaborador; vazio quando o cadastro não devolve.
    pub employee_name: String,
    /// O vínculo.
    pub employment_id: String,
    /// O que o S-2210 pede além do registro (fora do envelope de saúde).
    pub esocial: HrWorkAccidentEsocial,
    /// Houve afastamento.
    pub had_leave: bool,
    /// Há relato cifrado (sai na guarda de saúde).
    pub has_details: bool,
    /// Houve internação.
    pub hospitalized: bool,
    /// Id (Snowflake).
    pub id: String,
    /// O dia em que a CAT foi emitida; `null` antes.
    pub issued_on: Option<NaiveDate>,
    /// `typical`, `commute` ou `occupational_disease`.
    pub kind: HrAccidentKind,
    /// Onde (até 200).
    pub location: String,
    /// `employer`, `third_party`, `public_road`, `rural` ou `other`.
    pub location_kind: HrAccidentLocationKind,
    /// Quando aconteceu (RFC 3339).
    pub occurred_at: DateTime<Utc>,
    /// Houve registro policial.
    pub police_report: bool,
    /// A matrícula.
    pub registration_number: String,
    /// `recorded`, `issued` ou `cancelled`.
    pub status: HrAccidentStatus,
    /// Versão, para emitir, cancelar e gravar os dados do eSocial.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

/// O atestado do acidente nos códigos do eSocial. É dado de saúde: vai
/// cifrado no envelope do acidente e só volta pela rota dos detalhes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct HrWorkAccidentCat {
    /// A parte do corpo atingida (Tabela 13, 9 dígitos, pontos aceitos).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body_part_code: Option<String>,
    /// O atendimento (`AAAA-MM-DDTHH:MM`), no dia do acidente ou depois.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub care_at: Option<String>,
    /// O diagnóstico provável (até 100).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub diagnosis: Option<String>,
    /// A natureza da lesão (Tabela 17, 9 dígitos, pontos aceitos).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub injury_code: Option<String>,
    /// A lateralidade: 0 não se aplica, 1 esquerda, 2 direita, 3 ambas.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub laterality: Option<i32>,
    /// O órgão de classe: `crm`, `cro` ou `rms`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub physician_council: Option<String>,
    /// O nome de quem emitiu o atestado (até 70).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub physician_name: Option<String>,
    /// O número no órgão (até 14).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub physician_number: Option<String>,
    /// A UF do órgão (obrigatória no CRM e no CRO).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub physician_uf: Option<String>,
    /// A duração estimada do tratamento, em dias (até 9999).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub treatment_days: Option<i32>,
}

impl HrWorkAccidentCat {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            body_part_code: None,
            care_at: None,
            diagnosis: None,
            injury_code: None,
            laterality: None,
            physician_council: None,
            physician_name: None,
            physician_number: None,
            physician_uf: None,
            treatment_days: None,
        }
    }

    /// Preenche `body_part_code`.
    #[must_use]
    #[inline]
    pub fn body_part_code(mut self, body_part_code: impl Into<String>) -> Self {
        self.body_part_code = Some(body_part_code.into());
        self
    }

    /// Preenche `care_at`.
    #[must_use]
    #[inline]
    pub fn care_at(mut self, care_at: impl Into<String>) -> Self {
        self.care_at = Some(care_at.into());
        self
    }

    /// Preenche `diagnosis`.
    #[must_use]
    #[inline]
    pub fn diagnosis(mut self, diagnosis: impl Into<String>) -> Self {
        self.diagnosis = Some(diagnosis.into());
        self
    }

    /// Preenche `injury_code`.
    #[must_use]
    #[inline]
    pub fn injury_code(mut self, injury_code: impl Into<String>) -> Self {
        self.injury_code = Some(injury_code.into());
        self
    }

    /// Preenche `laterality`.
    #[must_use]
    #[inline]
    pub fn laterality(mut self, laterality: i32) -> Self {
        self.laterality = Some(laterality);
        self
    }

    /// Preenche `physician_council`.
    #[must_use]
    #[inline]
    pub fn physician_council(mut self, physician_council: impl Into<String>) -> Self {
        self.physician_council = Some(physician_council.into());
        self
    }

    /// Preenche `physician_name`.
    #[must_use]
    #[inline]
    pub fn physician_name(mut self, physician_name: impl Into<String>) -> Self {
        self.physician_name = Some(physician_name.into());
        self
    }

    /// Preenche `physician_number`.
    #[must_use]
    #[inline]
    pub fn physician_number(mut self, physician_number: impl Into<String>) -> Self {
        self.physician_number = Some(physician_number.into());
        self
    }

    /// Preenche `physician_uf`.
    #[must_use]
    #[inline]
    pub fn physician_uf(mut self, physician_uf: impl Into<String>) -> Self {
        self.physician_uf = Some(physician_uf.into());
        self
    }

    /// Preenche `treatment_days`.
    #[must_use]
    #[inline]
    pub fn treatment_days(mut self, treatment_days: i32) -> Self {
        self.treatment_days = Some(treatment_days);
        self
    }
}

/// O relato aberto de um acidente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrWorkAccidentDetails {
    /// O acidente.
    pub accident_id: String,
    /// A parte do corpo atingida.
    pub body_part: String,
    /// O atestado codificado do S-2210.
    pub cat: HrWorkAccidentCat,
    /// O CID, quando houver.
    pub cid: String,
    /// O que aconteceu; vazio depois da guarda de saúde.
    pub description: String,
    /// A natureza da lesão.
    pub injury: String,
}

/// Os dados da CAT de fora do envelope de saúde: o endereço e os códigos
/// das tabelas do eSocial. Vazio é não informado; a geração do S-2210 diz
/// o que falta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct HrWorkAccidentEsocial {
    /// O agente causador (Tabela 14, 9 dígitos, pontos aceitos).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent_code: Option<String>,
    /// O município pelo nome (até 60); o código do IBGE sai dele com a UF.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// O bairro (até 90).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub district: Option<String>,
    /// As horas trabalhadas antes do acidente (`HHMM` ou `HH:MM`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hours_before: Option<String>,
    /// O último dia trabalhado (`AAAA-MM-DD`); vazio usa o dia do acidente.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_work_day: Option<String>,
    /// O CNPJ do estabelecimento onde foi; vazio no próprio usa o do
    /// empregador e é obrigatório no de terceiro.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place_cnpj: Option<String>,
    /// A situação geradora (Tabela 15 do eSocial, 9 dígitos, pontos
    /// aceitos).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub situation_code: Option<String>,
    /// O logradouro (até 100).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub street: Option<String>,
    /// O número (até 10); vazio vai como `S/N`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub street_number: Option<String>,
    /// A UF.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uf: Option<String>,
    /// O CEP, 8 dígitos (o hífen é aceito).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zip: Option<String>,
}

impl HrWorkAccidentEsocial {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            agent_code: None,
            city: None,
            district: None,
            hours_before: None,
            last_work_day: None,
            place_cnpj: None,
            situation_code: None,
            street: None,
            street_number: None,
            uf: None,
            zip: None,
        }
    }

    /// Preenche `agent_code`.
    #[must_use]
    #[inline]
    pub fn agent_code(mut self, agent_code: impl Into<String>) -> Self {
        self.agent_code = Some(agent_code.into());
        self
    }

    /// Preenche `city`.
    #[must_use]
    #[inline]
    pub fn city(mut self, city: impl Into<String>) -> Self {
        self.city = Some(city.into());
        self
    }

    /// Preenche `district`.
    #[must_use]
    #[inline]
    pub fn district(mut self, district: impl Into<String>) -> Self {
        self.district = Some(district.into());
        self
    }

    /// Preenche `hours_before`.
    #[must_use]
    #[inline]
    pub fn hours_before(mut self, hours_before: impl Into<String>) -> Self {
        self.hours_before = Some(hours_before.into());
        self
    }

    /// Preenche `last_work_day`.
    #[must_use]
    #[inline]
    pub fn last_work_day(mut self, last_work_day: impl Into<String>) -> Self {
        self.last_work_day = Some(last_work_day.into());
        self
    }

    /// Preenche `place_cnpj`.
    #[must_use]
    #[inline]
    pub fn place_cnpj(mut self, place_cnpj: impl Into<String>) -> Self {
        self.place_cnpj = Some(place_cnpj.into());
        self
    }

    /// Preenche `situation_code`.
    #[must_use]
    #[inline]
    pub fn situation_code(mut self, situation_code: impl Into<String>) -> Self {
        self.situation_code = Some(situation_code.into());
        self
    }

    /// Preenche `street`.
    #[must_use]
    #[inline]
    pub fn street(mut self, street: impl Into<String>) -> Self {
        self.street = Some(street.into());
        self
    }

    /// Preenche `street_number`.
    #[must_use]
    #[inline]
    pub fn street_number(mut self, street_number: impl Into<String>) -> Self {
        self.street_number = Some(street_number.into());
        self
    }

    /// Preenche `uf`.
    #[must_use]
    #[inline]
    pub fn uf(mut self, uf: impl Into<String>) -> Self {
        self.uf = Some(uf.into());
        self
    }

    /// Preenche `zip`.
    #[must_use]
    #[inline]
    pub fn zip(mut self, zip: impl Into<String>) -> Self {
        self.zip = Some(zip.into());
        self
    }
}

/// Os dados do S-2210 de um acidente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrWorkAccidentEsocialInput {
    /// O atestado (vai cifrado).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cat: Option<HrWorkAccidentCat>,
    /// O endereço e os códigos (fora do envelope).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub esocial: Option<HrWorkAccidentEsocial>,
    /// A versão lida.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

impl HrWorkAccidentEsocialInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(version: i64) -> Self {
        Self {
            version,
            cat: None,
            esocial: None,
        }
    }

    /// Preenche `cat`.
    #[must_use]
    #[inline]
    pub fn cat(mut self, cat: HrWorkAccidentCat) -> Self {
        self.cat = Some(cat);
        self
    }

    /// Preenche `esocial`.
    #[must_use]
    #[inline]
    pub fn esocial(mut self, esocial: HrWorkAccidentEsocial) -> Self {
        self.esocial = Some(esocial);
        self
    }
}

/// Um acidente novo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrWorkAccidentInput {
    /// A parte do corpo atingida (até 120; vai cifrada).
    pub body_part: String,
    /// `initial`, `reopening` ou `death`.
    pub cat_type: HrAccidentCatType,
    /// O CID, quando houver (até 16; vai cifrado).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cid: Option<String>,
    /// O dia do óbito (`AAAA-MM-DD`), obrigatório na CAT de óbito.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub death_on: Nullable<NaiveDate>,
    /// O que aconteceu (até 2000; vai cifrado).
    pub description: String,
    /// O vínculo.
    pub employment_id: String,
    /// Houve afastamento.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub had_leave: Option<bool>,
    /// Houve internação.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hospitalized: Option<bool>,
    /// A natureza da lesão (até 120; vai cifrada).
    pub injury: String,
    /// `typical`, `commute` ou `occupational_disease`.
    pub kind: HrAccidentKind,
    /// Onde (até 200).
    pub location: String,
    /// `employer`, `third_party`, `public_road`, `rural` ou `other`.
    pub location_kind: HrAccidentLocationKind,
    /// Quando aconteceu (RFC 3339, com o fuso), não futuro e dentro do
    /// vínculo; só a doença ocupacional pode vir depois do desligamento.
    pub occurred_at: DateTime<Utc>,
    /// Houve registro policial.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub police_report: Option<bool>,
}

impl HrWorkAccidentInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(required: HrWorkAccidentInputRequired) -> Self {
        Self {
            body_part: required.body_part,
            cat_type: required.cat_type,
            description: required.description,
            employment_id: required.employment_id,
            injury: required.injury,
            kind: required.kind,
            location: required.location,
            location_kind: required.location_kind,
            occurred_at: required.occurred_at,
            cid: None,
            death_on: Nullable::Absent,
            had_leave: None,
            hospitalized: None,
            police_report: None,
        }
    }

    /// Preenche `cid`.
    #[must_use]
    #[inline]
    pub fn cid(mut self, cid: impl Into<String>) -> Self {
        self.cid = Some(cid.into());
        self
    }

    /// Preenche `death_on`.
    #[must_use]
    #[inline]
    pub fn death_on(mut self, death_on: impl Into<Nullable<NaiveDate>>) -> Self {
        self.death_on = death_on.into();
        self
    }

    /// Preenche `had_leave`.
    #[must_use]
    #[inline]
    pub fn had_leave(mut self, had_leave: bool) -> Self {
        self.had_leave = Some(had_leave);
        self
    }

    /// Preenche `hospitalized`.
    #[must_use]
    #[inline]
    pub fn hospitalized(mut self, hospitalized: bool) -> Self {
        self.hospitalized = Some(hospitalized);
        self
    }

    /// Preenche `police_report`.
    #[must_use]
    #[inline]
    pub fn police_report(mut self, police_report: bool) -> Self {
        self.police_report = Some(police_report);
        self
    }
}

/// Campos obrigatórios de [`HrWorkAccidentInput`].
#[derive(Debug, Clone, PartialEq)]
pub struct HrWorkAccidentInputRequired {
    /// A parte do corpo atingida (até 120; vai cifrada).
    pub body_part: String,
    /// `initial`, `reopening` ou `death`.
    pub cat_type: HrAccidentCatType,
    /// O que aconteceu (até 2000; vai cifrado).
    pub description: String,
    /// O vínculo.
    pub employment_id: String,
    /// A natureza da lesão (até 120; vai cifrada).
    pub injury: String,
    /// `typical`, `commute` ou `occupational_disease`.
    pub kind: HrAccidentKind,
    /// Onde (até 200).
    pub location: String,
    /// `employer`, `third_party`, `public_road`, `rural` ou `other`.
    pub location_kind: HrAccidentLocationKind,
    /// Quando aconteceu (RFC 3339, com o fuso), não futuro e dentro do
    /// vínculo; só a doença ocupacional pode vir depois do desligamento.
    pub occurred_at: DateTime<Utc>,
}

/// O recibo da CAT emitida.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrWorkAccidentIssueInput {
    /// O número do recibo (até 40: dígitos, letras, `.`, `/` e `-`).
    pub cat_number: String,
    /// O dia da emissão (`AAAA-MM-DD`), entre o acidente e hoje.
    pub issued_on: NaiveDate,
    /// A versão lida.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
}

impl HrWorkAccidentIssueInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(cat_number: impl Into<String>, issued_on: NaiveDate, version: i64) -> Self {
        Self {
            cat_number: cat_number.into(),
            issued_on,
            version,
        }
    }
}

/// Os acidentes do alcance.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrWorkAccidents {
    /// Do mais novo para o mais velho (até 500).
    pub items: Vec<HrWorkAccident>,
}

/// Uma escala de trabalho.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrWorkSchedule {
    /// Arquivada: segue no histórico, não aceita atribuição nova.
    pub archived: bool,
    /// Quantas atribuições apontam para ela. Com uma ou mais, o desenho não
    /// muda mais.
    pub assignments: i32,
    /// Id (Snowflake).
    pub id: String,
    /// `fixed` (semana fixa), `shift` (ciclo de dias), `12x36` ou `flexible`
    /// (só o total semanal).
    pub kind: HrWorkScheduleKind,
    /// Nome.
    pub name: String,
    /// `fixed`: 7 dias, de segunda a domingo. `shift`: o ciclo, de 2 a 42
    /// dias. `12x36`: um turno. `flexible`: vazio.
    pub slots: Vec<HrScheduleSlot>,
    /// Versão, para a alteração.
    #[serde(with = "crate::wire::exact")]
    pub version: i64,
    /// Horas por semana que saem do desenho (decimal com duas casas; média no
    /// ciclo e no 12x36).
    pub weekly_hours: String,
    /// Minutos por semana, só no `flexible` (0 nos demais).
    pub weekly_minutes: i32,
}

/// Uma escala nova ou alterada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrWorkScheduleInput {
    /// `fixed`, `shift`, `12x36` ou `flexible`.
    pub kind: HrWorkScheduleKind,
    /// Nome, único entre as escalas não arquivadas.
    pub name: String,
    /// `fixed`: exatamente 7 dias, de segunda a domingo. `shift`: de 2 a 42
    /// dias. `12x36`: um turno. `flexible`: vazio.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slots: Option<Vec<HrScheduleSlotInput>>,
    /// A versão lida, na alteração.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::wire::exact"
    )]
    pub version: Option<i64>,
    /// Minutos por semana, só no `flexible` (1 a 3600).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weekly_minutes: Option<i32>,
}

impl HrWorkScheduleInput {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(kind: HrWorkScheduleKind, name: impl Into<String>) -> Self {
        Self {
            kind,
            name: name.into(),
            slots: None,
            version: None,
            weekly_minutes: None,
        }
    }

    /// Preenche `slots`.
    #[must_use]
    #[inline]
    pub fn slots(
        mut self,
        slots: impl IntoIterator<Item = impl Into<HrScheduleSlotInput>>,
    ) -> Self {
        self.slots = Some(slots.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `version`.
    #[must_use]
    #[inline]
    pub fn version(mut self, version: i64) -> Self {
        self.version = Some(version);
        self
    }

    /// Preenche `weekly_minutes`.
    #[must_use]
    #[inline]
    pub fn weekly_minutes(mut self, weekly_minutes: i32) -> Self {
        self.weekly_minutes = Some(weekly_minutes);
        self
    }
}

string_enum! {
    /// Tipo de escala: só documenta os valores, o fio é texto.
    pub enum HrWorkScheduleKind {
        Fixed = "fixed",
        Shift = "shift",
        V12x36 = "12x36",
        Flexible = "flexible",
    }
}

/// As escalas da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HrWorkSchedules {
    /// As escalas, por nome; as arquivadas vêm no fim.
    pub items: Vec<HrWorkSchedule>,
}
