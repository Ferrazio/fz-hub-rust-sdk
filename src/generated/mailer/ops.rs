//! Chamadas com parâmetros opcionais do módulo `mailer`.
// Gerado por scripts/generate.ts. Não edite.

use super::{
    DeliveriesListDto, EmailQueuedDto, EmailReadinessDto, EmailSuppressionsListDto,
    StandardTemplateVersionsListDto, StandardTemplatesListDto, TemplatesListDto,
};
use crate::call::{operation, paginated};

operation! {
    /// Chamada de `mailer().deliveries().list`.
    DeliveriesList -> DeliveriesListDto
}
impl DeliveriesList {
    /// Filtro por template
    #[inline]
    pub fn template_key(mut self, template_key: &str) -> Self {
        self.0.set_query("template_key", &template_key);
        self
    }

    /// Trecho do destinatário, sem diferenciar maiúsculas
    #[inline]
    pub fn recipient(mut self, recipient: &str) -> Self {
        self.0.set_query("recipient", &recipient);
        self
    }

    /// `sent` ou `failed`
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Início do período (RFC3339, inclusivo)
    #[inline]
    pub fn created_from(mut self, created_from: &str) -> Self {
        self.0.set_query("created_from", &created_from);
        self
    }

    /// Fim do período (RFC3339, exclusivo)
    #[inline]
    pub fn created_to(mut self, created_to: &str) -> Self {
        self.0.set_query("created_to", &created_to);
        self
    }

    /// Só o envio direto com este id, o devolvido por `POST /v1/mailer/emails`
    #[inline]
    pub fn send_id(mut self, send_id: &str) -> Self {
        self.0.set_query("send_id", &send_id);
        self
    }

    /// Tamanho da página
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(DeliveriesList, DeliveriesListDto, items);

operation! {
    /// Chamada de `mailer().emails().readiness`.
    EmailsReadiness -> EmailReadinessDto
}
impl EmailsReadiness {
    /// Remetente pretendido (ausente = `contact`), com a mesma reserva do envio.
    #[inline]
    pub fn sender_key(mut self, sender_key: &str) -> Self {
        self.0.set_query("sender_key", &sender_key);
        self
    }
}

operation! {
    /// Chamada de `mailer().emails().send`.
    EmailsSend -> EmailQueuedDto
}
impl EmailsSend {
    /// Chave de idempotência do envio; vale o mesmo que `idempotency_key` no corpo
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `mailer().suppressions().list`.
    SuppressionsList -> EmailSuppressionsListDto
}
impl SuppressionsList {
    /// Itens por página (padrão 50, teto 200).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor devolvido em `next_page_token`.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(SuppressionsList, EmailSuppressionsListDto, items);

operation! {
    /// Chamada de `mailer().templates().list`.
    TemplatesList -> TemplatesListDto
}
impl TemplatesList {
    /// Filtro por organização
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Tamanho da página (0/ausente = padrão da API)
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

    /// `true` = só o resumo: `html_template` e `text_template` voltam vazios
    #[inline]
    pub fn summary(mut self, summary: bool) -> Self {
        self.0.set_query("summary", &summary);
        self
    }
}
paginated!(TemplatesList, TemplatesListDto, items);

operation! {
    /// Chamada de `mailer().templates().standard_list`.
    TemplatesStandardList -> StandardTemplatesListDto
}
impl TemplatesStandardList {
    /// Escopo (ausente = tenant)
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }
}

operation! {
    /// Chamada de `mailer().templates().standard_versions_list`.
    TemplatesStandardVersionsList -> StandardTemplateVersionsListDto
}
impl TemplatesStandardVersionsList {
    /// Escopo (ausente = tenant)
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }
}
