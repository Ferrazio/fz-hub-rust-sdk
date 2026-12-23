//! Rotas do módulo `reports`.
// Gerado por scripts/generate.ts. Não edite.

use super::ops;
use super::{
    AlertRuleDto, DatasetListDto, DeleteSavedReportDto, EnqueueReportBody, ReportJobDto,
    ReportPreviewDto, ReportTemplateListDto, SaveAlertRuleBody, SaveReportBody, SaveTemplateBody,
    SavedReportDto, SavedReportListDto, SavedTemplateDto, SavedTemplateListDto,
};
use crate::{Call, Ferrazio};
use reqwest::Method;

/// Rotas de `reports`. Acesso: `fz.reports()`.
#[derive(Debug, Clone)]
pub struct Reports(pub(crate) Ferrazio);

impl Reports {
    /// Cancela um job que ainda não terminou.
    ///
    /// Repetir o cancelamento devolve o job já cancelado (`200`); job que terminou
    /// com sucesso ou falha devolve `412`.
    ///
    /// - `id`: Id do job
    ///
    /// Rota: `POST /v1/reports/jobs/{id}/cancel`
    #[inline]
    pub fn cancel_job(&self, id: &str) -> Call<ReportJobDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/reports/jobs/{id}/cancel",
            &[&id],
        )
    }

    /// Cria uma regra de alerta sobre um relatório salvo.
    ///
    /// A métrica é uma coluna numérica de saída do salvo. Janela de período exige
    /// coluna de data filtrável. O tenant tem teto de regras.
    ///
    /// Rota: `POST /v1/reports/alerts`
    #[inline]
    pub fn create_rule(&self, body: &SaveAlertRuleBody) -> ops::CreateRule {
        let mut call = Call::json(&self.0, Method::POST, "/v1/reports/alerts", &[]);
        call.set_json(body);
        ops::CreateRule(call)
    }

    /// Salva um relatório montado.
    ///
    /// A especificação é conferida contra o dataset antes de gravar; o tenant tem
    /// teto de salvos.
    ///
    /// Rota: `POST /v1/reports/saved`
    #[inline]
    pub fn create_saved(&self, body: &SaveReportBody) -> ops::CreateSaved {
        let mut call = Call::json(&self.0, Method::POST, "/v1/reports/saved", &[]);
        call.set_json(body);
        ops::CreateSaved(call)
    }

    /// Salva um modelo com filtros e período relativo.
    ///
    /// O pedido é conferido contra o modelo como se rodasse agora; o período
    /// relativo fica guardado como período, não como as datas de hoje.
    ///
    /// Rota: `POST /v1/reports/saved-templates`
    #[inline]
    pub fn create_saved_template(&self, body: &SaveTemplateBody) -> ops::CreateSavedTemplate {
        let mut call = Call::json(&self.0, Method::POST, "/v1/reports/saved-templates", &[]);
        call.set_json(body);
        ops::CreateSavedTemplate(call)
    }

    /// Apaga uma regra de alerta.
    ///
    /// A regra para de ser medida; avisos já disparados continuam no histórico do
    /// fluxo.
    ///
    /// - `id`: Id da regra
    ///
    /// Rota: `DELETE /v1/reports/alerts/{id}`
    #[inline]
    pub fn delete_rule(&self, id: &str) -> Call<()> {
        Call::empty(&self.0, Method::DELETE, "/v1/reports/alerts/{id}", &[&id])
    }

    /// Apaga um relatório salvo e as regras de alerta dele.
    ///
    /// Devolve quantas regras de alerta foram apagadas junto.
    ///
    /// - `id`: Id do relatório salvo
    ///
    /// Rota: `DELETE /v1/reports/saved/{id}`
    #[inline]
    pub fn delete_saved(&self, id: &str) -> Call<DeleteSavedReportDto> {
        Call::json(&self.0, Method::DELETE, "/v1/reports/saved/{id}", &[&id])
    }

    /// Apaga um modelo salvo.
    ///
    /// Fluxo que exportava o modelo passa a falhar no passo com
    /// `report_saved_missing`.
    ///
    /// - `id`: Id do modelo salvo
    ///
    /// Rota: `DELETE /v1/reports/saved-templates/{id}`
    #[inline]
    pub fn delete_saved_template(&self, id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/reports/saved-templates/{id}",
            &[&id],
        )
    }

    /// Pede um relatório: enfileira o job e devolve na hora, sem esperar a render.
    ///
    /// A forma do `filters` e o `org_scope` são conferidos na hora (`422`); a
    /// coluna e o operador de cada filtro são conferidos contra o modelo quando o
    /// worker renderiza, e filtro que o modelo não aceita faz o job terminar em
    /// `failed` com o motivo. A falha do barramento depois de o job gravado não
    /// vira erro: o job já está na fila e o worker o pega.
    ///
    /// Rota: `POST /v1/reports/jobs`
    #[inline]
    pub fn enqueue_report(&self, body: &EnqueueReportBody) -> ops::EnqueueReport {
        let mut call = Call::json(&self.0, Method::POST, "/v1/reports/jobs", &[]);
        call.set_json(body);
        ops::EnqueueReport(call)
    }

    /// Lê um job (a tela consulta até ele terminar).
    ///
    /// Traz a situação, o motivo da falha, quando houver, e os dados do arquivo
    /// pronto.
    ///
    /// - `id`: Id do job
    ///
    /// Rota: `GET /v1/reports/jobs/{id}`
    #[inline]
    pub fn get_job(&self, id: &str) -> Call<ReportJobDto> {
        Call::json(&self.0, Method::GET, "/v1/reports/jobs/{id}", &[&id])
    }

    /// Baixa o resultado de um job que terminou com sucesso.
    ///
    /// O corpo é o arquivo que o worker gravou (JSON, ou o CSV, o XLSX ou o PDF
    /// ao lado dele),
    /// repassado em pedaços sem montar o documento inteiro na memória da API.
    ///
    /// - `id`: Id do job
    ///
    /// Rota: `GET /v1/reports/jobs/{id}/result`
    #[inline]
    pub fn get_result(&self, id: &str) -> ops::GetResult {
        ops::GetResult(Call::raw(
            &self.0,
            Method::GET,
            "/v1/reports/jobs/{id}/result",
            &[&id],
        ))
    }

    /// Lê uma regra de alerta.
    ///
    /// Inclui o último erro de medição e o job que mediu.
    ///
    /// - `id`: Id da regra
    ///
    /// Rota: `GET /v1/reports/alerts/{id}`
    #[inline]
    pub fn get_rule(&self, id: &str) -> Call<AlertRuleDto> {
        Call::json(&self.0, Method::GET, "/v1/reports/alerts/{id}", &[&id])
    }

    /// Lê um relatório salvo.
    ///
    /// O `report_type` devolvido é o que se usa em `POST /v1/reports/jobs` para
    /// rodar o salvo.
    ///
    /// - `id`: Id do relatório salvo
    ///
    /// Rota: `GET /v1/reports/saved/{id}`
    #[inline]
    pub fn get_saved(&self, id: &str) -> Call<SavedReportDto> {
        Call::json(&self.0, Method::GET, "/v1/reports/saved/{id}", &[&id])
    }

    /// Lê um modelo salvo.
    ///
    /// O `report_type` devolvido é o que se usa em `POST /v1/reports/jobs` para
    /// rodar o modelo salvo.
    ///
    /// - `id`: Id do modelo salvo
    ///
    /// Rota: `GET /v1/reports/saved-templates/{id}`
    #[inline]
    pub fn get_saved_template(&self, id: &str) -> Call<SavedTemplateDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/reports/saved-templates/{id}",
            &[&id],
        )
    }

    /// Lista os datasets que o montador pode usar.
    ///
    /// Cada dataset traz as colunas com o tipo e o que cada uma aceita: filtro,
    /// seleção, ordenação, agrupamento e agregações.
    ///
    /// Rota: `GET /v1/reports/datasets`
    #[inline]
    pub fn list_datasets(&self) -> Call<DatasetListDto> {
        Call::json(&self.0, Method::GET, "/v1/reports/datasets", &[])
    }

    /// Lista os jobs de relatório do tenant, do mais recente para o mais antigo.
    ///
    /// Paginado por cursor; filtra por situação.
    ///
    /// Rota: `GET /v1/reports/jobs`
    #[inline]
    pub fn list_jobs(&self) -> ops::ListJobs {
        ops::ListJobs(Call::json(&self.0, Method::GET, "/v1/reports/jobs", &[]))
    }

    /// Lista as regras de alerta do tenant.
    ///
    /// Filtra por relatório salvo. Cada regra traz o último valor medido, o estado
    /// e a próxima medição.
    ///
    /// Rota: `GET /v1/reports/alerts`
    #[inline]
    pub fn list_rules(&self) -> ops::ListRules {
        ops::ListRules(Call::json(&self.0, Method::GET, "/v1/reports/alerts", &[]))
    }

    /// Lista os relatórios salvos do tenant.
    ///
    /// Cada salvo traz a especificação, as colunas de saída e o resumo no formato
    /// dos modelos, para pedir como um relatório comum.
    ///
    /// Rota: `GET /v1/reports/saved`
    #[inline]
    pub fn list_saved(&self) -> Call<SavedReportListDto> {
        Call::json(&self.0, Method::GET, "/v1/reports/saved", &[])
    }

    /// Lista os modelos salvos do tenant.
    ///
    /// Só os de modelos cujo dado a pessoa lê, por nome.
    ///
    /// Rota: `GET /v1/reports/saved-templates`
    #[inline]
    pub fn list_saved_templates(&self) -> Call<SavedTemplateListDto> {
        Call::json(&self.0, Method::GET, "/v1/reports/saved-templates", &[])
    }

    /// Lista os modelos de relatório que podem ser pedidos.
    ///
    /// Cada modelo diz a forma do resultado, as colunas de cada linha e os filtros
    /// que aceita (coluna, tipo e operadores). É o que a tela usa para montar o
    /// formulário do pedido.
    ///
    /// Rota: `GET /v1/reports/templates`
    #[inline]
    pub fn list_templates(&self) -> Call<ReportTemplateListDto> {
        Call::json(&self.0, Method::GET, "/v1/reports/templates", &[])
    }

    /// Prévia na hora: roda o pedido com teto de 20 linhas e devolve
    /// as linhas na mesma resposta.
    ///
    /// A prévia passa pela fila (quem lê a réplica é o worker) como um job que
    /// não entra na lista nem na cobrança, e o arquivo dela some em um dia. A
    /// chave de idempotência do corpo é ignorada: cada clique é uma prévia nova.
    /// A prévia não conta no teto da fila do tenant, mas passa por ele
    /// : com 20 relatórios esperando, `429` `reports_queue_full`.
    ///
    /// Rota: `POST /v1/reports/preview`
    #[inline]
    pub fn preview_report(&self, body: &EnqueueReportBody) -> Call<ReportPreviewDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/reports/preview", &[]);
        call.set_json(body);
        call
    }

    /// Substitui uma regra de alerta (o relatório medido não muda).
    ///
    /// Mudar limite, janela ou filtros recomeça o estado em ok na próxima medição.
    /// `enabled` é obrigatório e `saved_report_id` não pode vir.
    ///
    /// - `id`: Id da regra
    ///
    /// Rota: `PUT /v1/reports/alerts/{id}`
    #[inline]
    pub fn update_rule(&self, id: &str, body: &SaveAlertRuleBody) -> Call<AlertRuleDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/reports/alerts/{id}", &[&id]);
        call.set_json(body);
        call
    }

    /// Substitui nome, descrição e especificação de um relatório salvo.
    ///
    /// A especificação nova é conferida de novo; regras de alerta cuja métrica
    /// deixou de existir passam a falhar na próxima medição.
    ///
    /// - `id`: Id do relatório salvo
    ///
    /// Rota: `PUT /v1/reports/saved/{id}`
    #[inline]
    pub fn update_saved(&self, id: &str, body: &SaveReportBody) -> Call<SavedReportDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/reports/saved/{id}", &[&id]);
        call.set_json(body);
        call
    }

    /// Substitui nome, descrição e pedido de um modelo salvo.
    ///
    /// O modelo não muda (`template_key` no corpo é `422`); o pedido novo é
    /// conferido de novo.
    ///
    /// - `id`: Id do modelo salvo
    ///
    /// Rota: `PUT /v1/reports/saved-templates/{id}`
    #[inline]
    pub fn update_saved_template(
        &self,
        id: &str,
        body: &SaveTemplateBody,
    ) -> Call<SavedTemplateDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/reports/saved-templates/{id}",
            &[&id],
        );
        call.set_json(body);
        call
    }
}
