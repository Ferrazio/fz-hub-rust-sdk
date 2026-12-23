//! Tipos do módulo `flow`.
// Gerado por scripts/generate.ts. Não edite.

use crate::generated::shared::FleetConnectionEngine;
use crate::types::{Nullable, Secret, string_enum};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Corpo de criação de fluxo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateFlowBody {
    /// O desenho, como JSON.
    ///
    /// O gatilho **não** é campo à parte: ele é derivado do grafo pelo serviço.
    /// Aceitá-lo aqui permitiria gravar um fluxo que dispara num evento e
    /// desenha outro.
    pub graph_json: String,
    /// Nome do fluxo (1-120 caracteres).
    pub name: String,
    /// Escopo. Ausente = tenant inteiro.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub organization_id: Nullable<String>,
}

impl CreateFlowBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(graph_json: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            graph_json: graph_json.into(),
            name: name.into(),
            organization_id: Nullable::Absent,
        }
    }

    /// Preenche `organization_id`.
    #[must_use]
    #[inline]
    pub fn organization_id(mut self, organization_id: impl Into<Nullable<String>>) -> Self {
        self.organization_id = organization_id.into();
        self
    }
}

/// Confirmação de remoção.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DeletedDto {
    /// Sempre `true` quando o fluxo existia e era do tenant.
    pub deleted: bool,
}

/// Uma coluna da tabela de um passo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EtlColumnDto {
    /// Nome.
    pub name: String,
    /// `text`, `number`, `date` ou `flag`.
    pub r#type: EtlColumnType,
}

string_enum! {
    /// Tipo de uma coluna da tabela de um passo: só documenta os
    /// valores, o fio é texto.
    pub enum EtlColumnType {
        Text = "text",
        Number = "number",
        Date = "date",
        Flag = "flag",
    }
}

/// Uma conexão de banco de dados da organização, somando os servidores.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EtlConnectionDto {
    /// O anúncio mais recente (RFC 3339, UTC).
    pub announced_at: DateTime<Utc>,
    /// Campo `engine`.
    pub engine: FleetConnectionEngine,
    /// Em quantos servidores válidos ela está. A execução só entra na fila
    /// quando ela está em todo servidor com agente de ETL vivo.
    pub hosts: i32,
    /// Nome que o desenho cita.
    pub name: String,
}

/// As conexões de banco de dados da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EtlConnectionListDto {
    /// Por nome.
    pub items: Vec<EtlConnectionDto>,
}

/// Corpo da criação de uma transformação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EtlCreatePipelineBody {
    /// Descrição (até 1000 caracteres).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Fixa onde toda execução roda; ausente não fixa. A política é
    /// conferida no pedido de execução.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub locality: Nullable<EtlLocality>,
    /// Nome (1 a 120 caracteres).
    pub name: String,
    /// O desenho. Desenho que ainda não compila é gravado como rascunho e
    /// volta com os defeitos em `check`.
    pub plan: Map<String, Value>,
}

impl EtlCreatePipelineBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>, plan: Map<String, Value>) -> Self {
        Self {
            name: name.into(),
            plan,
            description: None,
            locality: Nullable::Absent,
        }
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Preenche `locality`.
    #[must_use]
    #[inline]
    pub fn locality(mut self, locality: impl Into<Nullable<EtlLocality>>) -> Self {
        self.locality = locality.into();
        self
    }
}

string_enum! {
    /// Onde uma execução roda.
    pub enum EtlLocality {
        Server = "server",
        Runner = "runner",
        Local = "local",
    }
}

/// Corpo da gravação da política.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EtlLocalityPolicyBody {
    /// A versão do termo aceita agora (`current_terms_version`); só é lida
    /// quando a gravação liga o modo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accept_terms_version: Option<String>,
    /// As permitidas (uma a três).
    pub allowed: Vec<EtlLocality>,
    /// O padrão; uma das permitidas.
    pub default_locality: EtlLocality,
    /// A `version` que a pessoa leu (`0` para a política nunca gravada).
    /// Outra pessoa gravou antes: `409` `etl_version_conflict`. Ausente, vale
    /// a versão que o serviço lê na hora da gravação.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub expected_version: Nullable<i32>,
    /// "O dado não sai da empresa": exige `server` fora das permitidas.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keep_in_company: Option<bool>,
    /// O modo "local no servidor da empresa": exige `runner` e `local`
    /// permitidos.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub local_to_runner: Option<bool>,
}

impl EtlLocalityPolicyBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        allowed: impl IntoIterator<Item = impl Into<EtlLocality>>,
        default_locality: EtlLocality,
    ) -> Self {
        Self {
            allowed: allowed.into_iter().map(Into::into).collect(),
            default_locality,
            accept_terms_version: None,
            expected_version: Nullable::Absent,
            keep_in_company: None,
            local_to_runner: None,
        }
    }

    /// Preenche `accept_terms_version`.
    #[must_use]
    #[inline]
    pub fn accept_terms_version(mut self, accept_terms_version: impl Into<String>) -> Self {
        self.accept_terms_version = Some(accept_terms_version.into());
        self
    }

    /// Preenche `expected_version`.
    #[must_use]
    #[inline]
    pub fn expected_version(mut self, expected_version: impl Into<Nullable<i32>>) -> Self {
        self.expected_version = expected_version.into();
        self
    }

    /// Preenche `keep_in_company`.
    #[must_use]
    #[inline]
    pub fn keep_in_company(mut self, keep_in_company: bool) -> Self {
        self.keep_in_company = Some(keep_in_company);
        self
    }

    /// Preenche `local_to_runner`.
    #[must_use]
    #[inline]
    pub fn local_to_runner(mut self, local_to_runner: bool) -> Self {
        self.local_to_runner = Some(local_to_runner);
        self
    }
}

/// A política de localidade da organização.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EtlLocalityPolicyDto {
    /// As permitidas, na ordem `server`, `runner`, `local`.
    pub allowed: Vec<EtlLocality>,
    /// A versão do termo que a tela mostra e pede para ligar o modo.
    pub current_terms_version: String,
    /// A usada quando nem o pedido nem o desenho escolhem.
    pub default_locality: EtlLocality,
    /// "O dado não sai da empresa": `server` recusado.
    pub keep_in_company: bool,
    /// O modo "local no servidor da empresa": pedido local roda no servidor
    /// da empresa.
    pub local_to_runner: bool,
    /// Quando (RFC 3339, UTC).
    pub terms_accepted_at: Option<DateTime<Utc>>,
    /// Quem aceitou (id do usuário).
    pub terms_accepted_by: Option<String>,
    /// A versão do termo do servidor da empresa aceita; ausente sem aceite.
    pub terms_version: Option<String>,
    /// Quando (RFC 3339, UTC).
    pub updated_at: Option<DateTime<Utc>>,
    /// Quem gravou por último; ausente na política nunca gravada.
    pub updated_by: Option<String>,
    /// A versão gravada, que sobe a cada gravação; `0` na política nunca
    /// gravada. Devolva em `expected_version` ao gravar.
    pub version: i32,
}

/// Uma transformação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EtlPipelineDto {
    /// A conferência do desenho. Ausente na listagem.
    pub check: Option<EtlPlanCheckDto>,
    /// Criação (RFC 3339, UTC).
    pub created_at: DateTime<Utc>,
    /// Quem criou (id do usuário).
    pub created_by: String,
    /// Descrição.
    pub description: String,
    /// Id (snowflake como string).
    pub id: String,
    /// Onde toda execução dela roda, quando o desenho fixa; ausente deixa a
    /// escolha para o pedido e a política da organização.
    pub locality: Option<EtlLocality>,
    /// Nome.
    pub name: String,
    /// O desenho.
    pub plan: Map<String, Value>,
    /// `active` ou `archived`.
    pub status: EtlPipelineStatus,
    /// Última edição (RFC 3339, UTC).
    pub updated_at: DateTime<Utc>,
    /// Versão; sobe a cada edição. Mande a lida ao editar.
    pub version: i32,
}

/// Página de transformações (envelope keyset).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EtlPipelinePageDto {
    /// Itens, da mais recente para a mais antiga.
    pub items: Vec<EtlPipelineDto>,
    /// Cursor **opaco** da próxima página (vazio = última).
    pub next_page_token: String,
}

impl crate::Page for EtlPipelinePageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for EtlPipelinePageDto {
    type Item = EtlPipelineDto;
    fn into_items(self) -> Vec<EtlPipelineDto> {
        self.items
    }
}

string_enum! {
    /// O estado de uma transformação: enum na spec, e estado que
    /// a API não conhece é falha alta, nunca `unknown`.
    pub enum EtlPipelineStatus {
        Active = "active",
        Archived = "archived",
    }
}

/// O que a conferência do desenho respondeu.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EtlPlanCheckDto {
    /// Todos os defeitos, de uma vez.
    pub issues: Vec<EtlPlanIssueDto>,
    /// A tabela de cada passo; vazia quando não compila.
    pub schemas: Vec<EtlStepSchemaDto>,
    /// Os passos que leem arquivo.
    pub sources: Vec<EtlSourceDto>,
    /// `true` quando o desenho compila e pode rodar.
    pub valid: bool,
}

/// Um defeito do desenho.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EtlPlanIssueDto {
    /// Código estável (`etl.plan.*`).
    pub code: String,
    /// Explicação curta.
    pub detail: String,
    /// Passo do defeito; `0` quando é do desenho inteiro.
    pub step: i32,
}

/// Corpo da prévia de um desenho.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EtlPreviewBody {
    /// Um arquivo do Files ou um relatório para cada passo que lê arquivo
    /// (vazio quando o desenho só lê API).
    pub inputs: Vec<EtlRunInputDto>,
    /// A transformação gravada deste desenho. Obrigatória quando uma fonte
    /// API cita o cofre: o cofre abre para a transformação que ele
    /// autorizou, e só com os cofres que a gravação ligou a ela.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pipeline_id: Option<String>,
    /// O desenho, como está na tela.
    pub plan: Map<String, Value>,
    /// Linhas por passo (1 a 100). Ausente usa 20.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rows: Option<i32>,
}

impl EtlPreviewBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        inputs: impl IntoIterator<Item = impl Into<EtlRunInputDto>>,
        plan: Map<String, Value>,
    ) -> Self {
        Self {
            inputs: inputs.into_iter().map(Into::into).collect(),
            plan,
            pipeline_id: None,
            rows: None,
        }
    }

    /// Preenche `pipeline_id`.
    #[must_use]
    #[inline]
    pub fn pipeline_id(mut self, pipeline_id: impl Into<String>) -> Self {
        self.pipeline_id = Some(pipeline_id.into());
        self
    }

    /// Preenche `rows`.
    #[must_use]
    #[inline]
    pub fn rows(mut self, rows: i32) -> Self {
        self.rows = Some(rows);
        self
    }
}

/// A prévia de um desenho.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EtlPreviewDto {
    /// Vazio quando o motor rodou; o código `etl.*` quando parou no dado
    /// (coluna que falta no arquivo, linha ruim em fonte estrita, teto ou
    /// prazo da prévia). Com código, `steps` vem vazio.
    pub error_code: String,
    /// Onde parou.
    pub error_detail: String,
    /// As primeiras linhas que cada passo de validar com arquivo de recusadas
    /// recusou, com a coluna do motivo no fim. `step` é o passo de
    /// validar.
    pub rejected: Vec<EtlStepPreviewDto>,
    /// As primeiras linhas recusadas.
    pub rejections: Vec<EtlRunRejectionDto>,
    /// Linhas lidas das amostras.
    #[serde(with = "crate::wire::exact")]
    pub rows_read: i64,
    /// Linhas recusadas por célula fora do tipo.
    #[serde(with = "crate::wire::exact")]
    pub rows_rejected: i64,
    /// A amostra de cada fonte.
    pub samples: Vec<EtlPreviewSampleDto>,
    /// Um item por passo que não é destino.
    pub steps: Vec<EtlStepPreviewDto>,
}

/// O quanto de cada fonte a prévia leu.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EtlPreviewSampleDto {
    /// Bytes lidos.
    #[serde(with = "crate::wire::exact")]
    pub bytes: i64,
    /// O arquivo tem mais do que a amostra: resumo e ordenação valem para o
    /// começo dele.
    pub cut: bool,
    /// Passo da fonte.
    pub step: i32,
}

/// Uma execução.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EtlRunDto {
    /// Tentativas feitas.
    pub attempts: i32,
    /// Bytes lidos.
    #[serde(with = "crate::wire::exact")]
    pub bytes_read: i64,
    /// Alguém pediu o cancelamento.
    pub cancel_requested: bool,
    /// Pedido (RFC 3339, UTC).
    pub created_at: DateTime<Utc>,
    /// Tempo da tentativa que valeu, em milissegundos.
    #[serde(with = "crate::wire::exact")]
    pub elapsed_ms: i64,
    /// Código do veredito (`etl.*`) quando não terminou bem.
    pub error_code: String,
    /// Explicação curta e segura.
    pub error_detail: String,
    /// Destino final (RFC 3339, UTC); `null` enquanto não terminou.
    pub finished_at: Option<DateTime<Utc>>,
    /// Id (snowflake como string).
    pub id: String,
    /// Os arquivos escolhidos.
    pub inputs: Vec<EtlRunInputDto>,
    /// Onde roda, decidido no pedido.
    pub locality: EtlLocality,
    /// Limite de tentativas.
    pub max_attempts: i32,
    /// Os resultados; vazio enquanto não terminou bem.
    pub outputs: Vec<EtlRunOutputDto>,
    /// Transformação.
    pub pipeline_id: String,
    /// Nome da transformação no pedido.
    pub pipeline_name: String,
    /// Versão do desenho que rodou.
    pub pipeline_version: i32,
    /// As primeiras linhas recusadas, com o motivo.
    pub rejections: Vec<EtlRunRejectionDto>,
    /// Quem pediu (id do usuário).
    pub requested_by: String,
    /// Linhas lidas.
    #[serde(with = "crate::wire::exact")]
    pub rows_read: i64,
    /// Linhas recusadas.
    #[serde(with = "crate::wire::exact")]
    pub rows_rejected: i64,
    /// Primeira reivindicação (RFC 3339, UTC); `null` na fila.
    pub started_at: Option<DateTime<Utc>>,
    /// `queued`, `running`, `succeeded`, `failed`, `dead` ou `cancelled`.
    pub status: EtlRunStatus,
    /// Linhas e tempo de cada passo, na ordem do desenho. Vazio enquanto
    /// não terminou e quando o motor recusou o dado no meio.
    pub steps: Vec<EtlRunStepDto>,
    /// A entrega de cada destino "Gravar no sistema" ou "Publicar no
    /// Strategy Vision".
    pub writes: Vec<EtlRunWriteDto>,
}

/// A fonte escolhida para um passo: um arquivo OU um relatório.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EtlRunInputDto {
    /// Id do arquivo no Files. Vazio quando a fonte é um relatório.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_id: Option<String>,
    /// Id de um job do `reports` que terminou, lido em CSV.
    /// Vazio quando a fonte é um arquivo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub report_job_id: Option<String>,
    /// Passo da fonte.
    pub step: i32,
}

impl EtlRunInputDto {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(step: i32) -> Self {
        Self {
            step,
            file_id: None,
            report_job_id: None,
        }
    }

    /// Preenche `file_id`.
    #[must_use]
    #[inline]
    pub fn file_id(mut self, file_id: impl Into<String>) -> Self {
        self.file_id = Some(file_id.into());
        self
    }

    /// Preenche `report_job_id`.
    #[must_use]
    #[inline]
    pub fn report_job_id(mut self, report_job_id: impl Into<String>) -> Self {
        self.report_job_id = Some(report_job_id.into());
        self
    }
}

/// Um resultado gravado no Files.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EtlRunOutputDto {
    /// Bytes gravados.
    #[serde(with = "crate::wire::exact")]
    pub bytes: i64,
    /// Id do arquivo no Files (na pasta de quem pediu).
    pub file_id: String,
    /// Nome do arquivo.
    pub name: String,
    /// Linhas gravadas.
    #[serde(with = "crate::wire::exact")]
    pub rows: i64,
    /// Passo do destino.
    pub step: i32,
}

/// Página de execuções (envelope keyset).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EtlRunPageDto {
    /// Itens, da mais recente para a mais antiga.
    pub items: Vec<EtlRunDto>,
    /// Cursor **opaco** da próxima página (vazio = última).
    pub next_page_token: String,
}

impl crate::Page for EtlRunPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for EtlRunPageDto {
    type Item = EtlRunDto;
    fn into_items(self) -> Vec<EtlRunDto> {
        self.items
    }
}

/// Uma linha da fonte que não entrou.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EtlRunRejectionDto {
    /// Coluna que recusou.
    pub column: String,
    /// Linha do arquivo.
    pub line: i32,
    /// Passo da fonte.
    pub step: i32,
}

string_enum! {
    /// O estado de uma execução. `succeeded`, `failed`, `dead` e
    /// `cancelled` são finais.
    pub enum EtlRunStatus {
        Queued = "queued",
        Running = "running",
        Succeeded = "succeeded",
        Failed = "failed",
        Dead = "dead",
        Cancelled = "cancelled",
    }
}

/// O que um passo fez na execução.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EtlRunStepDto {
    /// Tempo gasto no próprio passo, sem o dos passos que ele lê, em
    /// milissegundos. Sai de amostragem: passo de menos de um milissegundo
    /// pode aparecer com zero.
    #[serde(with = "crate::wire::exact")]
    pub busy_ms: i64,
    /// Linhas que o passo entregou ao seguinte (no destino, as gravadas).
    /// Ordenar seguido de limitar já sai cortado.
    #[serde(with = "crate::wire::exact")]
    pub rows_out: i64,
    /// Passo do desenho.
    pub step: i32,
}

/// A entrega de um destino "Gravar no sistema" ao cadastro ou de
/// "Publicar no Strategy Vision" ao conjunto, depois do fim da
/// execução.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EtlRunWriteDto {
    /// Cadastros novos.
    #[serde(with = "crate::wire::exact")]
    pub created: i64,
    /// O conjunto publicado no Strategy Vision; vazio fora do Vision ou antes
    /// de publicar.
    pub dataset_id: String,
    /// A versão do conjunto que a execução gravou; 0 sem publicação.
    pub dataset_version: i32,
    /// Linhas já entregues.
    #[serde(with = "crate::wire::exact")]
    pub done_rows: i64,
    /// Código do motivo quando não terminou (`etl.system.*`,
    /// `etl.vision.*`).
    pub error_code: String,
    /// Linhas recusadas pelo cadastro.
    #[serde(with = "crate::wire::exact")]
    pub rejected: i64,
    /// O arquivo de recusadas no Files, com a linha, o motivo e o detalhe;
    /// vazio sem recusa.
    pub report_file_id: String,
    /// Linhas do arquivo.
    #[serde(with = "crate::wire::exact")]
    pub rows: i64,
    /// `pending`, `running`, `done`, `refused` (a pessoa não pode criar no
    /// cadastro), `failed` (o cadastro recusou o arquivo inteiro) ou `dead`
    /// (cadastro fora do ar além das tentativas).
    pub status: EtlRunWriteStatus,
    /// Passo do destino.
    pub step: i32,
    /// `catalog_products`, `stock_opening`, `persons`, `pay_receivables`,
    /// `pay_payables`, `marketing_leads` ou `vision` (o conjunto do Strategy
    /// Vision).
    pub target: String,
    /// Já existiam e ficaram como estavam.
    #[serde(with = "crate::wire::exact")]
    pub unchanged: i64,
    /// Cadastros completados (só os leads do Marketing).
    #[serde(with = "crate::wire::exact")]
    pub updated: i64,
}

string_enum! {
    /// Situação da entrega de um destino ao cadastro ou ao conjunto:
    /// só documenta os valores, o fio é texto.
    pub enum EtlRunWriteStatus {
        Pending = "pending",
        Running = "running",
        Done = "done",
        Refused = "refused",
        Failed = "failed",
        Dead = "dead",
    }
}

/// Corpo da criação e da edição de uma agenda.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EtlScheduleBody {
    /// Minuto da hora (`hourly`, 0 a 59) ou minutos desde a meia-noite (0 a
    /// 1439), no fuso da agenda.
    pub at_minute: i32,
    /// `hourly`, `daily`, `weekly` ou `monthly`.
    pub cadence: String,
    /// Ligada ou não.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// Na edição, obrigatória: a versão lida (outra pessoa salvou antes:
    /// `409`; ausente ou `0`: `422`). Ignorada na criação.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_version: Option<i32>,
    /// 1 a 28, só na mensal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub month_day: Option<i32>,
    /// A transformação que a agenda roda.
    pub pipeline_id: String,
    /// De onde cada fonte lê: uma entrada por passo que lê arquivo, com
    /// pelo menos uma pasta (ou uma fonte API no desenho, que muda sozinha).
    pub sources: Vec<EtlScheduleSourceDto>,
    /// Nome IANA do fuso (`America/Sao_Paulo`).
    pub timezone: String,
    /// 1 (segunda) a 7 (domingo), só na semanal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weekday: Option<i32>,
}

impl EtlScheduleBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        at_minute: i32,
        cadence: impl Into<String>,
        pipeline_id: impl Into<String>,
        sources: impl IntoIterator<Item = impl Into<EtlScheduleSourceDto>>,
        timezone: impl Into<String>,
    ) -> Self {
        Self {
            at_minute,
            cadence: cadence.into(),
            pipeline_id: pipeline_id.into(),
            sources: sources.into_iter().map(Into::into).collect(),
            timezone: timezone.into(),
            enabled: None,
            expected_version: None,
            month_day: None,
            weekday: None,
        }
    }

    /// Preenche `enabled`.
    #[must_use]
    #[inline]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = Some(enabled);
        self
    }

    /// Preenche `expected_version`.
    #[must_use]
    #[inline]
    pub fn expected_version(mut self, expected_version: i32) -> Self {
        self.expected_version = Some(expected_version);
        self
    }

    /// Preenche `month_day`.
    #[must_use]
    #[inline]
    pub fn month_day(mut self, month_day: i32) -> Self {
        self.month_day = Some(month_day);
        self
    }

    /// Preenche `weekday`.
    #[must_use]
    #[inline]
    pub fn weekday(mut self, weekday: i32) -> Self {
        self.weekday = Some(weekday);
        self
    }
}

/// Uma agenda de transformação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EtlScheduleDto {
    /// Minuto da hora (`hourly`) ou minutos desde a meia-noite, no fuso.
    pub at_minute: i32,
    /// `hourly`, `daily`, `weekly` ou `monthly`.
    pub cadence: String,
    /// Criação (RFC 3339, UTC).
    pub created_at: DateTime<Utc>,
    /// Desligada, a agenda não roda e guarda a próxima hora.
    pub enabled: bool,
    /// Id (snowflake como string).
    pub id: String,
    /// O porquê da última volta, quando não rodou.
    pub last_detail: String,
    /// A última volta (RFC 3339, UTC); `null` antes da primeira.
    pub last_fired_at: Option<DateTime<Utc>>,
    /// Como a última volta terminou: `started`, `unchanged` (os mesmos
    /// arquivos da anterior), `empty` (pasta sem CSV), `waiting` (arquivo no
    /// antivírus ou fila cheia; tenta de novo), `refused` ou `pipeline_gone`
    /// (transformação arquivada; a agenda se desliga). Vazio antes da
    /// primeira.
    pub last_outcome: String,
    /// A última execução que a agenda pediu.
    pub last_run_id: String,
    /// 1 a 28, só na mensal; `0` nas outras.
    pub month_day: i32,
    /// A próxima volta (RFC 3339, UTC).
    pub next_run_at: DateTime<Utc>,
    /// A dona: quem salvou por último. As execuções usam o acesso dela.
    pub owner_user_id: String,
    /// A transformação que a agenda roda.
    pub pipeline_id: String,
    /// De onde cada fonte lê.
    pub sources: Vec<EtlScheduleSourceDto>,
    /// Nome IANA do fuso (`America/Sao_Paulo`).
    pub timezone: String,
    /// Última edição (RFC 3339, UTC).
    pub updated_at: DateTime<Utc>,
    /// Versão; sobe a cada edição. Mande a lida ao editar.
    pub version: i32,
    /// 1 (segunda) a 7 (domingo), só na semanal; `0` nas outras.
    pub weekday: i32,
}

/// Página de agendas (envelope keyset).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EtlSchedulePageDto {
    /// Itens, da mais recente para a mais antiga.
    pub items: Vec<EtlScheduleDto>,
    /// Cursor **opaco** da próxima página (vazio = última).
    pub next_page_token: String,
}

impl crate::Page for EtlSchedulePageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for EtlSchedulePageDto {
    type Item = EtlScheduleDto;
    fn into_items(self) -> Vec<EtlScheduleDto> {
        self.items
    }
}

/// De onde uma fonte da agenda lê: um arquivo fixo **ou** uma pasta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EtlScheduleSourceDto {
    /// Id de um arquivo fixo do Files. Vazio quando a fonte é uma pasta.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_id: Option<String>,
    /// Id de uma pasta do Files: a volta lê o CSV mais novo dela. Vazio
    /// quando a fonte é um arquivo fixo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder_id: Option<String>,
    /// Passo da fonte.
    pub step: i32,
}

impl EtlScheduleSourceDto {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(step: i32) -> Self {
        Self {
            step,
            file_id: None,
            folder_id: None,
        }
    }

    /// Preenche `file_id`.
    #[must_use]
    #[inline]
    pub fn file_id(mut self, file_id: impl Into<String>) -> Self {
        self.file_id = Some(file_id.into());
        self
    }

    /// Preenche `folder_id`.
    #[must_use]
    #[inline]
    pub fn folder_id(mut self, folder_id: impl Into<String>) -> Self {
        self.folder_id = Some(folder_id.into());
        self
    }
}

string_enum! {
    /// Onde a porta `.../runs` pode pedir: `local` tem a porta própria, com a
    /// permissão própria.
    pub enum EtlServerLocality {
        Server = "server",
        Runner = "runner",
    }
}

/// Um passo que lê arquivo: a tela pede um arquivo para cada um ao rodar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EtlSourceDto {
    /// O nome que o desenho deu à fonte.
    pub label: String,
    /// Passo.
    pub step: i32,
}

/// Corpo do pedido de execução local.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EtlStartLocalRunBody {
    /// Chave de idempotência, como em `.../runs` (aqui ou no cabeçalho;
    /// obrigatória).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub idempotency_key: Option<String>,
    /// Um arquivo do Files ou um relatório para cada passo que lê arquivo.
    pub inputs: Vec<EtlRunInputDto>,
}

impl EtlStartLocalRunBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(inputs: impl IntoIterator<Item = impl Into<EtlRunInputDto>>) -> Self {
        Self {
            inputs: inputs.into_iter().map(Into::into).collect(),
            idempotency_key: None,
        }
    }

    /// Preenche `idempotency_key`.
    #[must_use]
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }
}

/// Corpo do pedido de execução.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EtlStartRunBody {
    /// Chave de idempotência, aqui ou no cabeçalho `Idempotency-Key`; uma das
    /// duas é obrigatória. A mesma chave, com as mesmas fontes,
    /// na mesma transformação e pela mesma porta, devolve a mesma execução,
    /// sem cobrar nem gravar de novo; com outras fontes, `409`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub idempotency_key: Option<String>,
    /// Um arquivo do Files ou um relatório para cada passo que lê arquivo
    /// (vazio quando o desenho só lê API).
    pub inputs: Vec<EtlRunInputDto>,
    /// `server` ou `runner`; ausente segue o desenho ou o padrão da
    /// organização. O pedido local vai por `.../runs/local`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub locality: Nullable<EtlServerLocality>,
}

impl EtlStartRunBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(inputs: impl IntoIterator<Item = impl Into<EtlRunInputDto>>) -> Self {
        Self {
            inputs: inputs.into_iter().map(Into::into).collect(),
            idempotency_key: None,
            locality: Nullable::Absent,
        }
    }

    /// Preenche `idempotency_key`.
    #[must_use]
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    /// Preenche `locality`.
    #[must_use]
    #[inline]
    pub fn locality(mut self, locality: impl Into<Nullable<EtlServerLocality>>) -> Self {
        self.locality = locality.into();
        self
    }
}

/// As primeiras linhas de um passo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EtlStepPreviewDto {
    /// As colunas, na ordem.
    pub columns: Vec<EtlColumnDto>,
    /// O passo tinha mais linhas na amostra do que as mostradas.
    pub more: bool,
    /// As linhas, uma célula por coluna: número com ponto, data
    /// `aaaa-mm-dd`, `true`/`false`, vazio para célula vazia.
    pub rows: Vec<Vec<String>>,
    /// Passo.
    pub step: i32,
}

/// A tabela que sai de um passo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EtlStepSchemaDto {
    /// As colunas, na ordem.
    pub columns: Vec<EtlColumnDto>,
    /// Passo.
    pub step: i32,
}

/// Corpo da edição de uma transformação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EtlUpdatePipelineBody {
    /// Descrição (até 1000 caracteres).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// A versão lida. Outra pessoa editou antes: `409`.
    pub expected_version: i32,
    /// Substituída como o resto: ausente deixa de fixar.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub locality: Nullable<EtlLocality>,
    /// Nome (1 a 120 caracteres).
    pub name: String,
    /// O desenho.
    pub plan: Map<String, Value>,
}

impl EtlUpdatePipelineBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(expected_version: i32, name: impl Into<String>, plan: Map<String, Value>) -> Self {
        Self {
            expected_version,
            name: name.into(),
            plan,
            description: None,
            locality: Nullable::Absent,
        }
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Preenche `locality`.
    #[must_use]
    #[inline]
    pub fn locality(mut self, locality: impl Into<Nullable<EtlLocality>>) -> Self {
        self.locality = locality.into();
        self
    }
}

/// Corpo da conferência de um desenho.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EtlValidateBody {
    /// O desenho.
    pub plan: Map<String, Value>,
}

impl EtlValidateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(plan: Map<String, Value>) -> Self {
        Self { plan }
    }
}

/// Uma ação da paleta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FlowActionDef {
    /// Torna a volta cobrável.
    pub billable: bool,
    /// Controle de fluxo (esperar, juntar), não efeito.
    pub control: bool,
    /// Uma linha explicando o que a ação faz.
    pub hint: String,
    /// Ícone do sprite do front.
    pub icon: String,
    /// O que vai em `FlowNode.key` do nó de ação.
    pub key: String,
    /// Rótulo na paleta e no nó.
    pub label: String,
    /// Formas de destinatário; vazio quando a ação não tem destinatário.
    pub recipients: Vec<FlowRecipientKind>,
    /// Ação de RBAC exigida além de `flow.create`/`flow.update` (`null` =
    /// nenhuma).
    pub required_action: Option<String>,
    /// O assunto que o gatilho precisa carregar (`null` quando serve a
    /// qualquer gatilho).
    pub subject_label: Option<String>,
    /// `executed` ou `planned`.
    pub support: FlowActionSupport,
    /// `null` quando a ação não tem campo de destino.
    pub target: Option<FlowActionTarget>,
    /// Gatilhos de que o efeito pode pender; vazio = qualquer um.
    pub triggers: Vec<String>,
}

string_enum! {
    /// Se o executor da ação está no ar (só documenta os valores).
    pub enum FlowActionSupport {
        Executed = "executed",
        Planned = "planned",
    }
}

/// O campo de destino de uma ação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FlowActionTarget {
    /// Rótulo do campo.
    pub label: String,
    /// Texto de exemplo do campo.
    pub placeholder: String,
    /// Obrigatório (vazio pode ser resposta válida quando `false`).
    pub required: bool,
    /// `free` (texto), ou o cadastro de onde a tela escolhe o id/chave.
    pub source: FlowTargetSource,
}

/// Um operador de condição.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FlowConditionOp {
    /// O rótulo em português.
    pub label: String,
    /// Exige valor comparado.
    pub needs_value: bool,
    /// A chave gravada no desenho.
    pub op: String,
}

/// Um fluxo gravado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FlowDto {
    /// Criação (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Versão do desenho **em vigor**.
    ///
    /// Começa em 1 e só avança quando o grafo muda: renomear ou desativar não
    /// produz versão nova, porque nenhuma das duas coisas muda o que
    /// aconteceria com um fato.
    pub current_version: i32,
    /// Campo `graph_json`.
    pub graph_json: String,
    /// Id do fluxo (snowflake como string - `u64` não sobrevive ao JSON de
    /// cliente JS sem perda de precisão).
    pub id: String,
    /// Fluxo desativado não dispara, mas continua visível e editável.
    pub is_active: bool,
    /// Nome dado pela pessoa.
    pub name: String,
    /// Escopo. Vazio = vale para o tenant inteiro.
    pub organization_id: String,
    /// `event_type` do gatilho, **derivado do desenho** pelo serviço.
    pub trigger_event_type: String,
    /// Última edição (RFC3339); `null` se nunca foi editado.
    pub updated_at: Option<DateTime<Utc>>,
}

string_enum! {
    /// Situação da promessa feita a um executor externo, vazia quando o
    /// passo não prometeu nada. Só documenta os valores, o fio é texto.
    pub enum FlowHandoffStatus {
        Published = "published",
        NotDelivered = "not_delivered",
        Empty = "",
    }
}

string_enum! {
    /// Onde está um disparo à mão: só documenta os valores, o fio é
    /// texto.
    pub enum FlowManualRunStatus {
        Pending = "pending",
        Running = "running",
        Done = "done",
        Dropped = "dropped",
        Dead = "dead",
    }
}

/// Um valor de lista fechada e o rótulo dele, na ordem da tela.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FlowOption {
    /// O rótulo em português.
    pub label: String,
    /// O valor gravado no desenho.
    pub value: String,
}

/// Um modelo pronto e a situação de cada fluxo dele.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FlowPresetDto {
    /// Os fluxos, na ordem do modelo.
    pub entries: Vec<FlowPresetEntryDto>,
    /// Nome do modelo.
    pub label: String,
    /// Chave do modelo (ex.: `subscription_reminders`).
    pub preset_key: String,
}

/// Um fluxo de modelo pronto e a situação dele na organização da sessão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FlowPresetEntryDto {
    /// Id do fluxo instalado (`GET /v1/flow/flows/{id}`); vazio quando não
    /// instalado.
    pub flow_id: String,
    /// `true` quando o fluxo deste modelo existe na organização.
    pub installed: bool,
    /// Nome do fluxo que o modelo cria.
    pub name: String,
    /// Por que não foi instalado nesta chamada (nome já usado por outro
    /// fluxo, por exemplo); vazio na leitura e quando instalou.
    pub reason: String,
    /// O fato que dispara o fluxo (ex.: `pay.subscription.due_soon`).
    pub trigger_event_type: String,
}

/// Uma forma de resolver o destinatário de uma ação de canal.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FlowRecipientKind {
    /// A chave gravada no desenho.
    pub kind: String,
    /// O rótulo em português.
    pub label: String,
    /// Exige o campo de valor preenchido.
    pub needs_value: bool,
    /// O valor é um id da plataforma (snowflake decimal), não texto.
    pub value_is_id: bool,
}

/// Uma volta: um fluxo sobre um fato.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FlowRunDto {
    /// Quantas vezes a volta foi retomada depois de parar pela metade.
    pub attempts: i32,
    /// Id do evento que originou a volta.
    pub event_id: String,
    /// O fato como chegou, em JSON. Só vem no detalhe
    /// (`GET /v1/flow/runs/{id}`); `null` nas listagens e nas voltas que não
    /// guardaram o fato.
    pub event_payload: Option<Map<String, Value>>,
    /// `event_type` do evento.
    pub event_type: String,
    /// Preenchido quando o desfecho é `failed`.
    pub failure_reason: String,
    /// Fim da volta (RFC3339); `null` enquanto ela não terminou.
    pub finished_at: Option<DateTime<Utc>>,
    /// Fluxo que rodou.
    pub flow_id: String,
    /// Versão do desenho que rodou.
    ///
    /// ⚠️ `0` é **volta anterior ao **, e não "primeira versão":
    /// afirmar a v1 diria algo que ninguém sabe.
    pub flow_version: i32,
    /// Id da volta.
    pub id: String,
    /// Quando a próxima retomada está agendada (RFC3339); `null` quando não há.
    pub next_attempt_at: Option<DateTime<Utc>>,
    /// Organização **do fato**, nunca a da sessão. Vazio = fato do tenant.
    pub organization_id: String,
    /// `started`, `executed`, `filtered`, `suppressed`, `failed` ou `waiting`.
    pub outcome: String,
    /// Quem disparou a volta pela tela; vazio na volta do fato, da agenda e
    /// da chamada recebida.
    pub requested_by: String,
    /// Início da volta (RFC3339).
    pub started_at: DateTime<Utc>,
    /// Passos percorridos, na ordem.
    pub steps: Vec<FlowRunStepDto>,
    /// Volta de TESTE: nada saiu, salvo o bloco marcado "chamar de
    /// verdade". Fica fora dos totais de `GET /v1/flow/runs/stats`.
    pub test: bool,
}

/// Voltas de um fluxo numa janela de dias, por desfecho.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FlowRunStatDto {
    /// Voltas que executaram as ações.
    #[serde(with = "crate::wire::exact")]
    pub executed: i64,
    /// Voltas que falharam.
    #[serde(with = "crate::wire::exact")]
    pub failed: i64,
    /// Voltas paradas por uma condição.
    #[serde(with = "crate::wire::exact")]
    pub filtered: i64,
    /// Fluxo contado.
    pub flow_id: String,
    /// Desfecho da volta mais recente.
    pub last_outcome: String,
    /// Início da volta mais recente (RFC3339).
    pub last_run_at: DateTime<Utc>,
    /// Voltas reivindicadas e ainda não concluídas.
    #[serde(with = "crate::wire::exact")]
    pub started: i64,
    /// Voltas sem corpo do fato (o domínio pediu para não seguir).
    #[serde(with = "crate::wire::exact")]
    pub suppressed: i64,
    /// Todas as voltas da janela.
    #[serde(with = "crate::wire::exact")]
    pub total: i64,
    /// Voltas paradas num bloco de espera.
    #[serde(with = "crate::wire::exact")]
    pub waiting: i64,
}

/// Contagem de voltas por fluxo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FlowRunStatsDto {
    /// Um item por fluxo que rodou na janela, o mais recente primeiro.
    pub items: Vec<FlowRunStatDto>,
}

/// Um passo percorrido numa volta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FlowRunStepDto {
    /// Quando o passo aconteceu (RFC3339). Vazio nas voltas gravadas antes
    /// deste campo.
    pub at: String,
    /// A chamada do bloco "Chamar API": `method`, `path`, `status`, `ok`,
    /// `elapsed_ms`, `error` e `body` (a resposta JSON, com valores de chaves
    /// sensíveis em `***`). `null` em todo passo que não é a resposta de uma
    /// chamada.
    pub call: Option<Map<String, Value>>,
    /// O que aconteceu, na língua de quem opera.
    pub detail: String,
    /// Chave da promessa feita a um executor externo (e-mail, sininho,
    /// webhook); vazia quando o passo não entregou nada a ninguém.
    pub handoff_key: String,
    /// `published` (entregue ao executor, desfecho ainda não voltou) ou
    /// `not_delivered`; vazio quando não há promessa.
    pub handoff_status: FlowHandoffStatus,
    /// A chave daquele nó (o `event_type` do gatilho, o efeito da ação).
    pub key: String,
    /// Família do passo: `trigger`, `condition`, `action` e `wait` são nós do
    /// desenho; `reply` é a resposta de um ensaio, `delivery` a entrega a um
    /// executor, `resume` a retomada de uma espera e `join` o encontro de ramos.
    pub kind: FlowRunStepKind,
    /// Nó do desenho a que o passo corresponde; `0` é o gatilho.
    pub node_id: i32,
    /// `false` marca o passo em que a volta parou.
    pub ok: bool,
}

string_enum! {
    /// Família de um passo da volta: só documenta os valores, o fio é
    /// texto.
    pub enum FlowRunStepKind {
        Trigger = "trigger",
        Condition = "condition",
        Action = "action",
        Wait = "wait",
        Reply = "reply",
        Delivery = "delivery",
        Resume = "resume",
        Join = "join",
    }
}

/// Página de voltas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FlowRunsPageDto {
    /// Voltas, mais recentes primeiro.
    pub items: Vec<FlowRunDto>,
    /// Cursor da próxima página; vazio quando acabou.
    pub next_page_token: String,
}

impl crate::Page for FlowRunsPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for FlowRunsPageDto {
    type Item = FlowRunDto;
    fn into_items(self) -> Vec<FlowRunDto> {
        self.items
    }
}

string_enum! {
    /// De onde sai o valor do destino (só documenta os valores; o fio é texto).
    pub enum FlowTargetSource {
        Free = "free",
        Destination = "destination",
        MailTemplate = "mail_template",
        EtlPipeline = "etl_pipeline",
        SavedReport = "saved_report",
    }
}

/// Um gatilho da paleta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FlowTriggerDef {
    /// Domínio produtor (`pay`, `sales`...; `flow` nos dois do próprio Flow).
    pub domain: String,
    /// Os campos que o fato entrega.
    pub fields: Vec<FlowTriggerField>,
    /// Uma linha dizendo o que aconteceu e quando.
    pub hint: String,
    /// O `event_type` (ou `inbound.webhook`, `schedule.time`): o que vai em
    /// `FlowNode.key` do nó de gatilho.
    pub key: String,
    /// `event`, `inbound` ou `schedule`.
    pub kind: FlowTriggerKind,
    /// Nome de exibição.
    pub label: String,
}

/// Um campo que o gatilho entrega.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FlowTriggerField {
    /// O que o campo significa.
    pub description: String,
    /// Um valor real, na forma exata em que chega.
    pub example: String,
    /// Caminho no corpo do fato (`member.person_id`).
    pub name: String,
    /// Vocabulário fechado do campo; vazio = valor livre.
    pub values: Vec<FlowOption>,
}

string_enum! {
    /// Tipo de gatilho (só documenta os valores; o fio é texto).
    pub enum FlowTriggerKind {
        Event = "event",
        Inbound = "inbound",
        Schedule = "schedule",
    }
}

/// Um desenho **congelado**.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FlowVersionDto {
    /// Quando esta versão foi congelada (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Id do fluxo a que a versão pertence.
    pub flow_id: String,
    /// O desenho de então, como JSON.
    pub graph_json: String,
    /// Nome que o fluxo tinha quando esta versão nasceu.
    pub name: String,
    /// Gatilho daquele desenho.
    pub trigger_event_type: String,
    /// Número da versão, monotônico por fluxo a partir de 1.
    pub version: i32,
}

/// Página de versões.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FlowVersionsPageDto {
    /// Versões, da mais nova para a mais velha.
    pub items: Vec<FlowVersionDto>,
    /// Cursor da próxima página; vazio quando acabou.
    pub next_page_token: String,
}

impl crate::Page for FlowVersionsPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for FlowVersionsPageDto {
    type Item = FlowVersionDto;
    fn into_items(self) -> Vec<FlowVersionDto> {
        self.items
    }
}

/// O vocabulário dos blocos do Flow.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FlowVocabulary {
    /// As ações, na ordem da paleta.
    pub actions: Vec<FlowActionDef>,
    /// O que fazer quando o "Chamar API" falha.
    pub http_on_failure: Vec<FlowOption>,
    /// Como a chamada do "Webhook recebido" é conferida.
    pub inbound_verify_modes: Vec<FlowOption>,
    /// Teto de uma espera, em segundos.
    #[serde(with = "crate::wire::exact")]
    pub max_wait_seconds: i64,
    /// Operadores de condição.
    pub operators: Vec<FlowConditionOp>,
    /// Cadências do gatilho de agenda.
    pub schedule_cadences: Vec<FlowOption>,
    /// O fuso proposto numa agenda nova.
    pub schedule_default_timezone: String,
    /// Fusos oferecidos (o servidor aceita qualquer nome IANA).
    pub schedule_timezones: Vec<String>,
    /// Os fatos do catálogo, depois o webhook recebido e a agenda.
    pub triggers: Vec<FlowTriggerDef>,
    /// Unidades de espera.
    pub wait_units: Vec<FlowWaitUnit>,
}

/// Uma unidade de espera.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FlowWaitUnit {
    /// O rótulo em português.
    pub label: String,
    /// Segundos de uma unidade.
    #[serde(with = "crate::wire::exact")]
    pub seconds: i64,
    /// A chave gravada no desenho.
    pub unit: String,
}

/// Página de fluxos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FlowsPageDto {
    /// Fluxos, mais recentes primeiro. Inclui os desativados.
    pub items: Vec<FlowDto>,
    /// Cursor da próxima página; vazio quando acabou.
    pub next_page_token: String,
}

impl crate::Page for FlowsPageDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for FlowsPageDto {
    type Item = FlowDto;
    fn into_items(self) -> Vec<FlowDto> {
        self.items
    }
}

/// O endereço do gatilho "Webhook recebido" de um fluxo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct InboundEndpointDto {
    /// O fluxo.
    pub flow_id: String,
    /// O caminho a chamar, `POST`, relativo à raiz da API.
    pub path: String,
    /// Quando o endereço foi girado pela última vez (RFC 3339), ou `null`.
    pub rotated_at: Option<DateTime<Utc>>,
    /// O token do endereço. Endereço, não credencial: quem protege é a
    /// conferência configurada no gatilho.
    pub token: Secret,
}

/// O recibo da chamada de fora.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct InboundReceiptDto {
    /// O id da chamada gravada. A repetição do remetente devolve o mesmo.
    pub id: String,
}

/// Onde está um disparo à mão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ManualRunDto {
    /// Por que não rodou, quando `dropped` ou `dead`.
    pub error: String,
    /// O fluxo.
    pub flow_id: String,
    /// O id do pedido.
    pub id: String,
    /// `test` ou `run`.
    pub mode: String,
    /// A volta (`GET /v1/flow/runs/{id}`), quando já existe; vazio antes.
    pub run_id: String,
    /// `pending`, `running`, `done`, `dropped` ou `dead`.
    pub status: FlowManualRunStatus,
}

/// O pedido gravado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ManualRunStartedDto {
    /// `true` quando a chave já tinha sido usada: o id é o do primeiro pedido.
    pub duplicated: bool,
    /// O id do pedido (o recebimento), que vira o `event_id` da volta. Não é o
    /// id da volta: ele sai em `run_id` de `GET /v1/flow/manual-runs/{id}`
    /// quando o worker roda.
    pub id: String,
}

/// Corpo do "Executar agora".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RunFlowBody {
    /// Chave de idempotência do cliente: é da pessoa no
    /// fluxo e vale enquanto o pedido existir (até 7 dias depois do fim). O
    /// mesmo pedido repetido devolve o mesmo id; a mesma chave com outro
    /// registro, ou já usada num "Testar", é `409` `idempotency_key_reused`.
    pub idempotency_key: String,
    /// O registro real sobre o qual a volta roda.
    pub resource_id: String,
}

impl RunFlowBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(idempotency_key: impl Into<String>, resource_id: impl Into<String>) -> Self {
        Self {
            idempotency_key: idempotency_key.into(),
            resource_id: resource_id.into(),
        }
    }
}

/// Corpo do "Testar".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TestFlowBody {
    /// O corpo do teste, um objeto JSON. Ausente com `resource_id` também
    /// ausente: o exemplo do catálogo do gatilho.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub data: Nullable<Map<String, Value>>,
    /// Chave de idempotência do cliente: é da pessoa no
    /// fluxo e vale enquanto o pedido existir (até 7 dias depois do fim). O
    /// mesmo pedido repetido devolve o mesmo id, mesmo com o fluxo desligado
    /// no meio; a mesma chave com outro pedido (outro modo, versão, registro,
    /// corpo ou plano) é `409` `idempotency_key_reused`.
    pub idempotency_key: String,
    /// O que cada bloco de efeito faz:
    /// `{"blocks": {"<id>": {"outcome": "succeed" | "fail" | "reply" | "no_reply" | "etl_done" | "real"...}}}`.
    /// Ausente: tudo dá certo sem sair. `real` só no "Chamar API" e no
    /// "Executar ETL", e é a única forma de um teste mandar algo para fora.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub plan: Nullable<Map<String, Value>>,
    /// Um registro real, hidratado pelo domínio dono como o fato seria.
    /// Ausente: o teste usa `data`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub resource_id: Nullable<String>,
    /// Versão do desenho a testar (a que está no editor, salva). Ausente é a
    /// corrente.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub version: Nullable<i32>,
}

impl TestFlowBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(idempotency_key: impl Into<String>) -> Self {
        Self {
            idempotency_key: idempotency_key.into(),
            data: Nullable::Absent,
            plan: Nullable::Absent,
            resource_id: Nullable::Absent,
            version: Nullable::Absent,
        }
    }

    /// Preenche `data`.
    #[must_use]
    #[inline]
    pub fn data(mut self, data: impl Into<Nullable<Map<String, Value>>>) -> Self {
        self.data = data.into();
        self
    }

    /// Preenche `plan`.
    #[must_use]
    #[inline]
    pub fn plan(mut self, plan: impl Into<Nullable<Map<String, Value>>>) -> Self {
        self.plan = plan.into();
        self
    }

    /// Preenche `resource_id`.
    #[must_use]
    #[inline]
    pub fn resource_id(mut self, resource_id: impl Into<Nullable<String>>) -> Self {
        self.resource_id = resource_id.into();
        self
    }

    /// Preenche `version`.
    #[must_use]
    #[inline]
    pub fn version(mut self, version: impl Into<Nullable<i32>>) -> Self {
        self.version = version.into();
        self
    }
}

/// Corpo de edição parcial. Campo ausente = não mexe.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct UpdateFlowBody {
    /// A versão do desenho que o cliente leu (`current_version`). Presente, a gravação só acontece se ela ainda for a
    /// corrente: outra pessoa que salvou o desenho no meio dá `409`
    /// `flow_version_conflict`, e nada muda. Ausente, a última gravação vence.
    ///
    /// ⚠️ A versão só anda quando o DESENHO muda: renomear ou ligar e desligar
    /// não a movem.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub expected_version: Nullable<i32>,
    /// Novo desenho, como JSON.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub graph_json: Nullable<String>,
    /// Ativar/desativar.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub is_active: Nullable<bool>,
    /// Novo nome.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub name: Nullable<String>,
}

impl UpdateFlowBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            expected_version: Nullable::Absent,
            graph_json: Nullable::Absent,
            is_active: Nullable::Absent,
            name: Nullable::Absent,
        }
    }

    /// Preenche `expected_version`.
    #[must_use]
    #[inline]
    pub fn expected_version(mut self, expected_version: impl Into<Nullable<i32>>) -> Self {
        self.expected_version = expected_version.into();
        self
    }

    /// Preenche `graph_json`.
    #[must_use]
    #[inline]
    pub fn graph_json(mut self, graph_json: impl Into<Nullable<String>>) -> Self {
        self.graph_json = graph_json.into();
        self
    }

    /// Preenche `is_active`.
    #[must_use]
    #[inline]
    pub fn is_active(mut self, is_active: impl Into<Nullable<bool>>) -> Self {
        self.is_active = is_active.into();
        self
    }

    /// Preenche `name`.
    #[must_use]
    #[inline]
    pub fn name(mut self, name: impl Into<Nullable<String>>) -> Self {
        self.name = name.into();
        self
    }
}
