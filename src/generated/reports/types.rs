//! Tipos do módulo `reports`.
// Gerado por scripts/generate.ts. Não edite.

use crate::generated::shared::ReportsColumnType;
use crate::types::{Nullable, string_enum};
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Filtro fixo de uma regra.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AlertFilterDto {
    /// Coluna filtrável do dataset.
    pub column: String,
    /// `eq`, `between`, `gte`, `lte`, `in` ou `contains`.
    pub op: ReportsFilterOp,
    /// Valor (escalar ou lista).
    pub value: Map<String, Value>,
}

impl AlertFilterDto {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(column: impl Into<String>, op: ReportsFilterOp, value: Map<String, Value>) -> Self {
        Self {
            column: column.into(),
            op,
            value,
        }
    }
}

/// Uma regra de alerta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AlertRuleDto {
    /// `gt`, `gte`, `lt` ou `lte`.
    pub comparator: ReportsAlertComparator,
    /// Criada em (RFC 3339, UTC).
    pub created_at: DateTime<Utc>,
    /// Quem criou.
    pub created_by: String,
    /// Ligada.
    pub enabled: bool,
    /// De quantos em quantos minutos conferir (60, 360 ou 1440).
    pub every_minutes: i32,
    /// Filtros fixos.
    pub filters: Vec<AlertFilterDto>,
    /// Id.
    pub id: String,
    /// Última conferência (RFC 3339, UTC); `null` antes dela.
    pub last_checked_at: Option<DateTime<Utc>>,
    /// Motivo da última falha; vazio quando a última deu certo.
    pub last_error: String,
    /// Job da última conferência.
    pub last_job_id: String,
    /// Linhas que cruzaram o limite na última conferência.
    pub last_matched_rows: i32,
    /// Último disparo (RFC 3339, UTC); `null` se nunca disparou.
    pub last_triggered_at: Option<DateTime<Utc>>,
    /// Valor da última conferência (decimal em string); vazio antes dela.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub last_value: Option<Decimal>,
    /// Alias da coluna numérica medida.
    pub metric: String,
    /// Nome da regra.
    pub name: String,
    /// Próxima conferência (RFC 3339, UTC).
    pub next_check_at: DateTime<Utc>,
    /// `own` ou `subtree`.
    pub org_scope: ReportsOrgScope,
    /// Coluna de data da janela; vazia sem janela.
    pub period_column: String,
    /// Quando voltou ao normal (RFC 3339, UTC); `null` se não voltou.
    pub resolved_at: Option<DateTime<Utc>>,
    /// Relatório salvo medido.
    pub saved_report_id: String,
    /// Nome do relatório salvo.
    pub saved_report_name: String,
    /// `ok` ou `firing`.
    pub state: ReportsAlertState,
    /// Limite (decimal em string).
    #[serde(with = "crate::wire::exact")]
    pub threshold: Decimal,
    /// Alterada em (RFC 3339, UTC).
    pub updated_at: DateTime<Utc>,
    /// `none`, `today`, `last_7_days`, `last_30_days`, `this_month` ou
    /// `previous_month`.
    pub window: ReportsAlertWindow,
}

/// Regras do tenant (coleção com teto, sem paginação).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AlertRuleListDto {
    /// Regras.
    pub items: Vec<AlertRuleDto>,
}

/// Resultado de apagar um salvo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DeleteSavedReportDto {
    /// Regras de alerta apagadas junto.
    pub rules_deleted: i32,
}

/// Pedido de um relatório.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EnqueueReportBody {
    /// Filtros, ordenação e parâmetros:
    /// `{"filters":[{"column","op","value"}],"sort":[{"column","dir"}],"params":{}}`.
    /// Ausente ou `null` = sem filtro. A forma é conferida na hora: chave fora
    /// dessas (`filter`, `direction`) ou item com campo a mais é `422`. Coluna, operador e valor são conferidos contra o
    /// modelo quando o worker renderiza.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub filters: Nullable<Map<String, Value>>,
    /// Chave de idempotência: repetir devolve o mesmo job.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub idempotency_key: Nullable<String>,
    /// `own` (só a organização) ou `subtree` (ela e as abaixo). Padrão `own`;
    /// outro valor é `422`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub org_scope: Nullable<ReportsOrgScope>,
    /// Organização do recorte; ausente = a do contexto.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
    /// Chave do modelo (de `GET /v1/reports/templates`).
    pub report_type: String,
}

impl EnqueueReportBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(report_type: impl Into<String>) -> Self {
        Self {
            report_type: report_type.into(),
            filters: Nullable::Absent,
            idempotency_key: Nullable::Absent,
            org_scope: Nullable::Absent,
            organization_id: Nullable::Absent,
        }
    }

    /// Preenche `filters`.
    #[must_use]
    #[inline]
    pub fn filters(mut self, filters: impl Into<Nullable<Map<String, Value>>>) -> Self {
        self.filters = filters.into();
        self
    }

    /// Preenche `idempotency_key`.
    #[must_use]
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<Nullable<String>>) -> Self {
        self.idempotency_key = idempotency_key.into();
        self
    }

    /// Preenche `org_scope`.
    #[must_use]
    #[inline]
    pub fn org_scope(mut self, org_scope: impl Into<Nullable<ReportsOrgScope>>) -> Self {
        self.org_scope = org_scope.into();
        self
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }
}

/// Coluna de saída do relatório salvo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OutputColumnDto {
    /// Chave em cada linha do resultado.
    pub alias: String,
    /// Tipo lógico do valor: `date`, `timestamp`, `decimal`, `int`, `bool`,
    /// `text` ou `enum`.
    pub column_type: ReportsColumnType,
    /// Rótulo.
    pub label: String,
    /// `true` quando serve de métrica de alerta.
    pub numeric: bool,
}

string_enum! {
    /// Código do motivo da falha de um job.
    pub enum ReportFailureCode {
        TooSlow = "too_slow",
        Deadline = "deadline",
        TooLarge = "too_large",
        Exhausted = "exhausted",
        Crashed = "crashed",
        SourceUnavailable = "source_unavailable",
        Internal = "internal",
        NotFound = "not_found",
        Duplicate = "duplicate",
        InvalidState = "invalid_state",
        InvalidInput = "invalid_input",
        Other = "other",
    }
}

/// Um job de relatório.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReportJobDto {
    /// Quando foi pedido (RFC 3339, UTC).
    pub created_at: DateTime<Utc>,
    /// Tamanho do CSV gravado, em bytes; 0 sem arquivo.
    #[serde(with = "crate::wire::exact")]
    pub csv_bytes: i64,
    /// Frescor dos dados lidos (RFC 3339, UTC); vazio antes de renderizar.
    pub data_as_of: String,
    /// Motivo da falha; vazio fora de `failed`.
    pub error_message: String,
    /// Até quando o arquivo fica guardado (RFC 3339, UTC): 30 dias
    /// depois do fim, ou o `params.retention_days` do pedido. `null` sem arquivo.
    pub expires_at: Option<DateTime<Utc>>,
    /// Código estável do motivo da falha; `null` fora de
    /// `failed`. Escolha a frase por ele, não pelo texto de `error_message`.
    /// `invalid_input` é a recusa da validação do pedido, com o detalhe em
    /// `error_message`.
    pub failure_code: Option<ReportFailureCode>,
    /// O pedido como ficou gravado (`filters`, `sort`, `params`), para a fila
    /// mostrar com que filtros o relatório saiu. `null` se não puder ser lido.
    pub filters: Map<String, Value>,
    /// Quando o job chegou ao estado final (RFC 3339, UTC); `null` enquanto roda.
    pub finished_at: Option<DateTime<Utc>>,
    /// `true` quando o arquivo pode ser baixado em `/result`.
    pub has_result: bool,
    /// Id do job (snowflake como string).
    pub id: String,
    /// Tamanho do JSON gravado, em bytes; 0 sem arquivo.
    #[serde(with = "crate::wire::exact")]
    pub json_bytes: i64,
    /// Tamanho do PDF gravado, em bytes; 0 sem arquivo.
    #[serde(with = "crate::wire::exact")]
    pub pdf_bytes: i64,
    /// Quando o arquivo vencido foi apagado (RFC 3339, UTC). O job segue na
    /// lista e `/result` responde `404` com o motivo `report_expired`. `null`
    /// enquanto o arquivo existe.
    pub purged_at: Option<DateTime<Utc>>,
    /// Modelo pedido.
    pub report_type: String,
    /// Usuário que pediu (snowflake como string). No pedido do Flow,
    /// quem salvou o fluxo.
    pub requested_by: String,
    /// Linhas do arquivo; 0 fora de `succeeded`.
    #[serde(with = "crate::wire::exact")]
    pub row_count: i64,
    /// `queued`, `claimed`, `running`, `succeeded`, `failed` ou `canceled`.
    pub status: ReportsJobStatus,
    /// `true` quando havia mais linhas que o teto do relatório (10 000 sem
    /// pedido, `row_limit` com pedido) e o arquivo parou nele: estreitar os
    /// filtros ou pedir mais linhas, até 100 000.
    pub truncated: bool,
    /// Tamanho do XLSX gravado, em bytes; 0 sem arquivo ou em job
    /// anterior ao formato, que não tem o XLSX.
    #[serde(with = "crate::wire::exact")]
    pub xlsx_bytes: i64,
}

/// Página de jobs + cursor (envelope keyset).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReportJobPageDto {
    /// Jobs desta página, do mais recente para o mais antigo.
    pub items: Vec<ReportJobDto>,
    /// Cursor **opaco** da próxima página (vazio = última).
    pub next_page_token: String,
}

impl crate::Page for ReportJobPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for ReportJobPageDto {
    type Item = ReportJobDto;
    fn into_items(self) -> Vec<ReportJobDto> {
        self.items
    }
}

/// Prévia na hora: o job da prévia como terminou e as primeiras
/// linhas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReportPreviewDto {
    /// O envelope JSON das até 20 primeiras linhas (o mesmo formato do
    /// resultado em JSON); `null` fora de `succeeded`.
    pub envelope: Option<Map<String, Value>>,
    /// O job da prévia. `failed` traz o motivo em `error_message`; `canceled`
    /// é a prévia que passou do prazo.
    pub job: ReportJobDto,
}

/// O relatório como a pessoa o monta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReportSpecDto {
    /// Coluna de data da série; só em `time_series`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bucket_column: Option<String>,
    /// `day`, `week`, `month`, `quarter` ou `year`; só em `time_series`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bucket_unit: Option<String>,
    /// `none`, `bar` ou `line`: dica para a tela. Vazio ou ausente no pedido
    /// vale `none`, e a resposta sempre traz o valor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chart: Option<ReportsChartHint>,
    /// Colunas de saída, na ordem.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub columns: Option<Vec<SpecColumnDto>>,
    /// Dataset (de `GET /v1/reports/datasets`).
    pub dataset: String,
    /// Colunas de agrupamento.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group_by: Option<Vec<String>>,
    /// Teto de linhas; 0 ou ausente = 10 000. Até 100 000.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub row_limit: Option<i32>,
    /// `flat_list`, `aggregate` ou `time_series`.
    pub shape: ReportsSpecShape,
    /// Ordenação.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort: Option<Vec<SpecSortDto>>,
}

impl ReportSpecDto {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(dataset: impl Into<String>, shape: ReportsSpecShape) -> Self {
        Self {
            dataset: dataset.into(),
            shape,
            bucket_column: None,
            bucket_unit: None,
            chart: None,
            columns: None,
            group_by: None,
            row_limit: None,
            sort: None,
        }
    }

    /// Preenche `bucket_column`.
    #[must_use]
    #[inline]
    pub fn bucket_column(mut self, bucket_column: impl Into<String>) -> Self {
        self.bucket_column = Some(bucket_column.into());
        self
    }

    /// Preenche `bucket_unit`.
    #[must_use]
    #[inline]
    pub fn bucket_unit(mut self, bucket_unit: impl Into<String>) -> Self {
        self.bucket_unit = Some(bucket_unit.into());
        self
    }

    /// Preenche `chart`.
    #[must_use]
    #[inline]
    pub fn chart(mut self, chart: ReportsChartHint) -> Self {
        self.chart = Some(chart);
        self
    }

    /// Preenche `columns`.
    #[must_use]
    #[inline]
    pub fn columns(mut self, columns: impl IntoIterator<Item = impl Into<SpecColumnDto>>) -> Self {
        self.columns = Some(columns.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `group_by`.
    #[must_use]
    #[inline]
    pub fn group_by(mut self, group_by: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.group_by = Some(group_by.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `row_limit`.
    #[must_use]
    #[inline]
    pub fn row_limit(mut self, row_limit: i32) -> Self {
        self.row_limit = Some(row_limit);
        self
    }

    /// Preenche `sort`.
    #[must_use]
    #[inline]
    pub fn sort(mut self, sort: impl IntoIterator<Item = impl Into<SpecSortDto>>) -> Self {
        self.sort = Some(sort.into_iter().map(Into::into).collect());
        self
    }
}

/// Um modelo de relatório ativo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReportTemplateDto {
    /// Bucket da série temporal (`day`, `week`, `month`, `quarter`, `year`);
    /// vazio nas outras formas.
    pub bucket_unit: String,
    /// Chaves de cada linha do `data` do resultado, na ordem.
    pub columns: Vec<String>,
    /// Filtros aceitos.
    pub filters: Vec<ReportTemplateFilterDto>,
    /// Chave do modelo (o `report_type` do pedido).
    pub report_type: String,
    /// `flat_list`, `aggregate`, `time_series` ou `window`.
    pub shape: ReportsTemplateShape,
    /// Serviço de origem do dataset (`pay`, `stock`, `catalog`...): a tela
    /// agrupa o catálogo por módulo.
    pub source: String,
    /// Fuso dos buckets temporais (vazio = UTC).
    pub timezone: String,
}

/// Um filtro aceito por um modelo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReportTemplateFilterDto {
    /// Operadores permitidos: `eq`, `between`, `gte`, `lte`, `in`, `contains`.
    pub allowed_ops: Vec<ReportsFilterOp>,
    /// Nome lógico da coluna (o `column` de cada filtro no pedido).
    pub column: String,
    /// `date`, `timestamp`, `decimal`, `int`, `bool`, `text` ou `enum`.
    pub column_type: ReportsColumnType,
    /// Valores aceitos quando o tipo é `enum`; vazio nos demais.
    pub enum_values: Vec<String>,
}

/// Catálogo de modelos (coleção pequena e fechada, sem paginação).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReportTemplateListDto {
    /// Modelos, ordenados pela chave.
    pub items: Vec<ReportTemplateDto>,
}

string_enum! {
    /// Comparador da regra de alerta: só documenta os valores, o fio é texto.
    pub enum ReportsAlertComparator {
        Gt = "gt",
        Gte = "gte",
        Lt = "lt",
        Lte = "lte",
    }
}

string_enum! {
    /// Estado da regra de alerta: só documenta os valores, o fio é texto.
    pub enum ReportsAlertState {
        Ok = "ok",
        Firing = "firing",
    }
}

string_enum! {
    /// Janela relativa da regra de alerta: só documenta os
    /// valores, o fio é texto.
    pub enum ReportsAlertWindow {
        None = "none",
        Today = "today",
        Last7Days = "last_7_days",
        Last30Days = "last_30_days",
        ThisMonth = "this_month",
        PreviousMonth = "previous_month",
    }
}

string_enum! {
    /// Dica de gráfico do relatório montado: só documenta os
    /// valores, o fio é texto.
    pub enum ReportsChartHint {
        None = "none",
        Bar = "bar",
        Line = "line",
    }
}

string_enum! {
    /// Operador de filtro: só documenta os valores, o fio é texto.
    pub enum ReportsFilterOp {
        Eq = "eq",
        Between = "between",
        Gte = "gte",
        Lte = "lte",
        In = "in",
        Contains = "contains",
    }
}

string_enum! {
    /// Situação do job de relatório: só documenta os valores, o fio é texto.
    pub enum ReportsJobStatus {
        Queued = "queued",
        Claimed = "claimed",
        Running = "running",
        Succeeded = "succeeded",
        Failed = "failed",
        Canceled = "canceled",
    }
}

string_enum! {
    /// Recorte de organizações: só documenta os valores, o fio é texto.
    pub enum ReportsOrgScope {
        Own = "own",
        Subtree = "subtree",
    }
}

string_enum! {
    /// Direção da ordenação: só documenta os valores, o fio é texto.
    pub enum ReportsSortDirection {
        Asc = "asc",
        Desc = "desc",
    }
}

string_enum! {
    /// Forma do relatório montado: só documenta os valores, o fio é texto.
    pub enum ReportsSpecShape {
        FlatList = "flat_list",
        Aggregate = "aggregate",
        TimeSeries = "time_series",
    }
}

string_enum! {
    /// Forma de um modelo do catálogo: só documenta os valores, o fio é texto.
    pub enum ReportsTemplateShape {
        FlatList = "flat_list",
        Aggregate = "aggregate",
        TimeSeries = "time_series",
        Window = "window",
    }
}

/// Criar ou substituir uma regra.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SaveAlertRuleBody {
    /// `gt`, `gte`, `lt` ou `lte`.
    pub comparator: ReportsAlertComparator,
    /// Ligada. Ao criar, ausente vale `true`; no `PUT` é obrigatório (`422`
    /// sem ele), para que editar o nome de uma regra desligada não a religue.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub enabled: Nullable<bool>,
    /// 60, 360 ou 1440.
    pub every_minutes: i32,
    /// Filtros fixos.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filters: Option<Vec<AlertFilterDto>>,
    /// Alias de uma coluna numérica de saída do relatório.
    pub metric: String,
    /// Nome da regra.
    pub name: String,
    /// `own` (padrão) ou `subtree`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub org_scope: Nullable<ReportsOrgScope>,
    /// Coluna de data da janela.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub period_column: Nullable<String>,
    /// Relatório salvo medido. Obrigatório ao criar; no `PUT` não pode vir
    /// (`422`): o relatório medido não muda, crie outra regra.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub saved_report_id: Nullable<String>,
    /// Limite (decimal em string).
    #[serde(with = "crate::wire::exact")]
    pub threshold: Decimal,
    /// Janela relativa (`none`, `today`, `last_7_days`, `last_30_days`,
    /// `this_month` ou `previous_month`); ausente = sem janela.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub window: Nullable<ReportsAlertWindow>,
}

impl SaveAlertRuleBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        comparator: ReportsAlertComparator,
        every_minutes: i32,
        metric: impl Into<String>,
        name: impl Into<String>,
        threshold: Decimal,
    ) -> Self {
        Self {
            comparator,
            every_minutes,
            metric: metric.into(),
            name: name.into(),
            threshold,
            enabled: Nullable::Absent,
            filters: None,
            org_scope: Nullable::Absent,
            period_column: Nullable::Absent,
            saved_report_id: Nullable::Absent,
            window: Nullable::Absent,
        }
    }

    /// Preenche `enabled`.
    #[must_use]
    #[inline]
    pub fn enabled(mut self, enabled: impl Into<Nullable<bool>>) -> Self {
        self.enabled = enabled.into();
        self
    }

    /// Preenche `filters`.
    #[must_use]
    #[inline]
    pub fn filters(mut self, filters: impl IntoIterator<Item = impl Into<AlertFilterDto>>) -> Self {
        self.filters = Some(filters.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `org_scope`.
    #[must_use]
    #[inline]
    pub fn org_scope(mut self, org_scope: impl Into<Nullable<ReportsOrgScope>>) -> Self {
        self.org_scope = org_scope.into();
        self
    }

    /// Preenche `period_column`.
    #[must_use]
    #[inline]
    pub fn period_column(mut self, period_column: impl Into<Nullable<String>>) -> Self {
        self.period_column = period_column.into();
        self
    }

    /// Preenche `saved_report_id`.
    #[must_use]
    #[inline]
    pub fn saved_report_id(mut self, saved_report_id: impl Into<Nullable<String>>) -> Self {
        self.saved_report_id = saved_report_id.into();
        self
    }

    /// Preenche `window`.
    #[must_use]
    #[inline]
    pub fn window(mut self, window: impl Into<Nullable<ReportsAlertWindow>>) -> Self {
        self.window = window.into();
        self
    }
}

/// Criar ou substituir um relatório salvo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SaveReportBody {
    /// Descrição.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
    /// Nome.
    pub name: String,
    /// A especificação (conferida pelo serviço contra o dataset).
    pub spec: ReportSpecDto,
}

impl SaveReportBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>, spec: ReportSpecDto) -> Self {
        Self {
            name: name.into(),
            spec,
            description: Nullable::Absent,
        }
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<Nullable<String>>) -> Self {
        self.description = description.into();
        self
    }
}

/// Salvar ou substituir um modelo salvo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SaveTemplateBody {
    /// Descrição.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
    /// Nome.
    pub name: String,
    /// O pedido, no formato do `filters` de `POST /v1/reports/jobs`. Período
    /// relativo: `{"column":"created_at","op":"period","value":"last_month"}`
    /// (`today`, `yesterday`, `last_7_days`, `last_30_days`, `this_month`,
    /// `last_month`, `this_year`, `last_year`: os do período do ETL), trocado
    /// pelas datas do momento em que o relatório é pedido. Ausente = sem filtro.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub request: Nullable<Map<String, Value>>,
    /// Chave do modelo. Obrigatória ao criar; no `PUT` não pode vir (`422`): outro modelo é outro salvo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub template_key: Nullable<String>,
}

impl SaveTemplateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            description: Nullable::Absent,
            request: Nullable::Absent,
            template_key: Nullable::Absent,
        }
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<Nullable<String>>) -> Self {
        self.description = description.into();
        self
    }

    /// Preenche `request`.
    #[must_use]
    #[inline]
    pub fn request(mut self, request: impl Into<Nullable<Map<String, Value>>>) -> Self {
        self.request = request.into();
        self
    }

    /// Preenche `template_key`.
    #[must_use]
    #[inline]
    pub fn template_key(mut self, template_key: impl Into<Nullable<String>>) -> Self {
        self.template_key = template_key.into();
        self
    }
}

/// Um relatório salvo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SavedReportDto {
    /// Criado em (RFC 3339, UTC).
    pub created_at: DateTime<Utc>,
    /// Quem criou (id do usuário).
    pub created_by: String,
    /// Descrição.
    pub description: String,
    /// Id (snowflake como string).
    pub id: String,
    /// Nome.
    pub name: String,
    /// Colunas de saída.
    pub outputs: Vec<OutputColumnDto>,
    /// `saved:<id>`: o `report_type` para `POST /v1/reports/jobs`.
    pub report_type: String,
    /// A especificação.
    pub spec: ReportSpecDto,
    /// Resumo no formato dos modelos (colunas e filtros aceitos); ausente se
    /// a especificação deixou de compilar.
    pub template: Option<ReportTemplateDto>,
    /// Alterado em (RFC 3339, UTC).
    pub updated_at: DateTime<Utc>,
}

/// Relatórios salvos do tenant (coleção com teto, sem paginação).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SavedReportListDto {
    /// Salvos, do mais recente para o mais antigo.
    pub items: Vec<SavedReportDto>,
}

/// Um modelo salvo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SavedTemplateDto {
    /// Criado em (RFC 3339, UTC).
    pub created_at: DateTime<Utc>,
    /// Quem salvou (id do usuário).
    pub created_by: String,
    /// Descrição.
    pub description: String,
    /// Id (snowflake como string).
    pub id: String,
    /// Nome.
    pub name: String,
    /// `saved_template:<id>`: o `report_type` para `POST /v1/reports/jobs`.
    pub report_type: String,
    /// O pedido guardado: `{"filters":[...],"sort":[...],"params":{}}`. Um
    /// filtro com `op: "period"` traz o período relativo no valor
    /// (`last_month`, `last_30_days`...).
    pub request: Map<String, Value>,
    /// Chave do modelo (de `GET /v1/reports/templates`).
    pub template_key: String,
    /// Alterado em (RFC 3339, UTC).
    pub updated_at: DateTime<Utc>,
}

/// Modelos salvos do tenant (coleção com teto, sem paginação).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SavedTemplateListDto {
    /// Modelos salvos, por nome.
    pub items: Vec<SavedTemplateDto>,
}

/// Uma coluna do relatório.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SpecColumnDto {
    /// Agregação (`sum`, `count`, `min`, `max`, `avg`); vazio ou ausente = sem.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agg: Option<String>,
    /// Coluna do dataset.
    pub column: String,
    /// Rótulo de exibição; vazio usa o nome da coluna.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

impl SpecColumnDto {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(column: impl Into<String>) -> Self {
        Self {
            column: column.into(),
            agg: None,
            label: None,
        }
    }

    /// Preenche `agg`.
    #[must_use]
    #[inline]
    pub fn agg(mut self, agg: impl Into<String>) -> Self {
        self.agg = Some(agg.into());
        self
    }

    /// Preenche `label`.
    #[must_use]
    #[inline]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }
}

/// Uma ordenação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SpecSortDto {
    /// Coluna do dataset. Nas formas agrupadas, precisa estar no agrupamento.
    pub column: String,
    /// `asc` ou `desc`; vazio ou ausente no pedido vale `asc`, e a resposta
    /// sempre traz o valor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direction: Option<ReportsSortDirection>,
}

impl SpecSortDto {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(column: impl Into<String>) -> Self {
        Self {
            column: column.into(),
            direction: None,
        }
    }

    /// Preenche `direction`.
    #[must_use]
    #[inline]
    pub fn direction(mut self, direction: ReportsSortDirection) -> Self {
        self.direction = Some(direction);
        self
    }
}
