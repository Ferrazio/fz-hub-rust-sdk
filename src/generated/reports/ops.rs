//! Chamadas com parâmetros opcionais do módulo `reports`.
// Gerado por scripts/generate.ts. Não edite.

use super::{
    AlertRuleDto, AlertRuleListDto, ReportJobDto, ReportJobPageDto, SavedReportDto,
    SavedTemplateDto,
};
use crate::RawResponse;
use crate::call::{operation, paginated};

operation! {
    /// Chamada de `reports().create_rule`.
    CreateRule -> AlertRuleDto
}
impl CreateRule {
    /// Opcional, 1 a 128 caracteres ASCII visiveis. Repetir com a mesma chave e o mesmo corpo devolve o registro criado (201 de novo, sem gravar outro); a mesma chave com outro corpo da 409 `idempotency_key_reused`
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `reports().create_saved`.
    CreateSaved -> SavedReportDto
}
impl CreateSaved {
    /// Opcional, 1 a 128 caracteres ASCII visiveis. Repetir com a mesma chave e o mesmo corpo devolve o registro criado (201 de novo, sem gravar outro); a mesma chave com outro corpo da 409 `idempotency_key_reused`
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `reports().create_saved_template`.
    CreateSavedTemplate -> SavedTemplateDto
}
impl CreateSavedTemplate {
    /// Opcional, 1 a 128 caracteres ASCII visiveis. Repetir com a mesma chave e o mesmo corpo devolve o registro criado (201 de novo, sem gravar outro); a mesma chave com outro corpo da 409 `idempotency_key_reused`
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `reports().enqueue_report`.
    EnqueueReport -> ReportJobDto
}
impl EnqueueReport {
    /// Chave de idempotencia; vale o mesmo que `idempotency_key` no corpo, e os dois diferentes dao 422
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `reports().get_result`.
    GetResult -> RawResponse
}
impl GetResult {
    /// `json` (padrão): o envelope inteiro. `csv`: só as linhas de `data`, com cabeçalho na ordem de `columns` (RFC 4180, vírgula, CRLF, UTF-8). `xlsx`: as mesmas linhas numa pasta do Excel, número e data tipados. `pdf`: a tabela para ler e imprimir, até 2.000 linhas
    #[inline]
    pub fn format(mut self, format: &str) -> Self {
        self.0.set_query("format", &format);
        self
    }
}

operation! {
    /// Chamada de `reports().list_jobs`.
    ListJobs -> ReportJobPageDto
}
impl ListJobs {
    /// Filtra pela situação
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Itens por página (clamp no serviço)
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(ListJobs, ReportJobPageDto, items);

operation! {
    /// Chamada de `reports().list_rules`.
    ListRules -> AlertRuleListDto
}
impl ListRules {
    /// Só as regras deste relatório salvo
    #[inline]
    pub fn saved_report_id(mut self, saved_report_id: &str) -> Self {
        self.0.set_query("saved_report_id", &saved_report_id);
        self
    }
}
