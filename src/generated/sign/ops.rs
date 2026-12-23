//! Chamadas com parâmetros opcionais do módulo `sign`.
// Gerado por scripts/generate.ts. Não edite.

use super::{
    SignBatchDetailDto, SignBatchesPageDto, SignDaysPageDto, SignEnvelopeDetailDto,
    SignEnvelopeStatus, SignEnvelopesPageDto, SignFieldsPageDto, SignFormsPageDto, SignImportDto,
    SignImportsPageDto, SignPagesDto, SignReceivedDto, SignReceivedPageDto, SignTemplatesPageDto,
    SignVaultAudiencesDto,
};
use crate::RawResponse;
use crate::call::{operation, paginated};

operation! {
    /// Chamada de `sign().batches().create_sign_batch`.
    BatchesCreateSignBatch -> SignBatchDetailDto
}
impl BatchesCreateSignBatch {
    /// 1 a 128 caracteres ASCII visiveis (vazia conta como ausente). Repetir com a mesma chave devolve o lote ja criado; a chave vale enquanto o lote existir na organizacao
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `sign().batches().list_sign_batches`.
    BatchesListSignBatches -> SignBatchesPageDto
}
impl BatchesListSignBatches {
    /// Tamanho da página. O serviço aplica o teto do contrato de paginação.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco devolvido em `next_page_token`.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(BatchesListSignBatches, SignBatchesPageDto, items);

operation! {
    /// Chamada de `sign().envelopes().create_sign_envelope`.
    EnvelopesCreateSignEnvelope -> SignEnvelopeDetailDto
}
impl EnvelopesCreateSignEnvelope {
    /// Opcional, 1 a 128 caracteres ASCII visiveis (vazia conta como ausente). Repetir o mesmo pedido com a mesma chave devolve o envelope que ja existe; a chave com outro pedido e 409 sign_idempotency_mismatch. A chave vale enquanto o envelope existir na organizacao: descartado, ela fica livre
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `sign().envelopes().create_sign_envelope_from_template`.
    EnvelopesCreateSignEnvelopeFromTemplate -> SignEnvelopeDetailDto
}
impl EnvelopesCreateSignEnvelopeFromTemplate {
    /// 1 a 128 caracteres ASCII visiveis (vazia conta como ausente). Repetir o mesmo pedido com a mesma chave devolve o envelope ja criado; a chave com outro pedido, ou ja usada em outra rota de criacao, e 409 sign_idempotency_mismatch. A chave vale enquanto o envelope existir na organizacao
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `sign().envelopes().download_sign_document`.
    EnvelopesDownloadSignDocument -> RawResponse
}
impl EnvelopesDownloadSignDocument {
    /// `true` baixa o documento assinado: o original seguido dos selos
    /// visuais, só depois do selo e só quando ele saiu com o desenho
    /// (`412 sign_no_signed_document` sem ele). Ausente ou `false`, o original.
    #[inline]
    pub fn signed(mut self, signed: bool) -> Self {
        self.0.set_query("signed", &signed);
        self
    }

    /// `true` baixa o documento completo: o assinado seguido das
    /// páginas do certificado de assinaturas, num arquivo só (`412
    /// sign_no_complete_document` sem ele). Vence `signed`.
    #[inline]
    pub fn complete(mut self, complete: bool) -> Self {
        self.0.set_query("complete", &complete);
        self
    }
}

operation! {
    /// Chamada de `sign().envelopes().list_sign_envelopes`.
    EnvelopesListSignEnvelopes -> SignEnvelopesPageDto
}
impl EnvelopesListSignEnvelopes {
    /// Tamanho da página. O serviço aplica o teto do contrato de paginação.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco devolvido em `next_page_token`.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }

    /// `draft`, `sent`, `completed`, `declined`, `expired` ou `cancelled`.
    #[inline]
    pub fn status(mut self, status: SignEnvelopeStatus) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Trecho do título.
    #[inline]
    pub fn search(mut self, search: &str) -> Self {
        self.0.set_query("search", &search);
        self
    }

    /// Módulo de origem (`hr`, `sales`).
    #[inline]
    pub fn origin_kind(mut self, origin_kind: &str) -> Self {
        self.0.set_query("origin_kind", &origin_kind);
        self
    }

    /// Registro de origem naquele módulo.
    #[inline]
    pub fn origin_ref(mut self, origin_ref: &str) -> Self {
        self.0.set_query("origin_ref", &origin_ref);
        self
    }

    /// Só os de um cofre. Ausente: os de todo cofre que a pessoa vê e está
    /// aberto.
    #[inline]
    pub fn vault_id(mut self, vault_id: &str) -> Self {
        self.0.set_query("vault_id", &vault_id);
        self
    }
}
paginated!(EnvelopesListSignEnvelopes, SignEnvelopesPageDto, items);

operation! {
    /// Chamada de `sign().forms().create_sign_envelope_from_form`.
    FormsCreateSignEnvelopeFromForm -> SignEnvelopeDetailDto
}
impl FormsCreateSignEnvelopeFromForm {
    /// 1 a 128 caracteres ASCII visiveis (vazia conta como ausente). Repetir o mesmo pedido com a mesma chave devolve o envelope ja criado; a chave com outro pedido, ou ja usada em outra rota de criacao, e 409 sign_idempotency_mismatch. A chave vale enquanto o envelope existir na organizacao
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `sign().forms().list_sign_fields`.
    FormsListSignFields -> SignFieldsPageDto
}
impl FormsListSignFields {
    /// Tamanho da página. O serviço aplica o teto do contrato de paginação.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco devolvido em `next_page_token`.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }

    /// `true` inclui os arquivados.
    #[inline]
    pub fn archived(mut self, archived: bool) -> Self {
        self.0.set_query("archived", &archived);
        self
    }
}
paginated!(FormsListSignFields, SignFieldsPageDto, items);

operation! {
    /// Chamada de `sign().forms().list_sign_forms`.
    FormsListSignForms -> SignFormsPageDto
}
impl FormsListSignForms {
    /// Tamanho da página. O serviço aplica o teto do contrato de paginação.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco devolvido em `next_page_token`.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }

    /// `true` inclui os arquivados.
    #[inline]
    pub fn archived(mut self, archived: bool) -> Self {
        self.0.set_query("archived", &archived);
        self
    }
}
paginated!(FormsListSignForms, SignFormsPageDto, items);

operation! {
    /// Chamada de `sign().public().download_sign_invite_document`.
    PublicDownloadSignInviteDocument -> RawResponse
}
impl PublicDownloadSignInviteDocument {
    /// `true` baixa o documento assinado: o original seguido dos selos
    /// visuais, só depois do selo e só quando ele saiu com o desenho
    /// (`412 sign_no_signed_document` sem ele). Ausente ou `false`, o original.
    #[inline]
    pub fn signed(mut self, signed: bool) -> Self {
        self.0.set_query("signed", &signed);
        self
    }

    /// `true` baixa o documento completo: o assinado seguido das
    /// páginas do certificado de assinaturas, num arquivo só (`412
    /// sign_no_complete_document` sem ele). Vence `signed`.
    #[inline]
    pub fn complete(mut self, complete: bool) -> Self {
        self.0.set_query("complete", &complete);
        self
    }
}

operation! {
    /// Chamada de `sign().public().list_sign_days`.
    PublicListSignDays -> SignDaysPageDto
}
impl PublicListSignDays {
    /// Tamanho da página. O serviço aplica o teto (31 dias).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco devolvido em `next_page_token`.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(PublicListSignDays, SignDaysPageDto, items);

operation! {
    /// Chamada de `sign().public().render_sign_invite_pages`.
    PublicRenderSignInvitePages -> SignPagesDto
}
impl PublicRenderSignInvitePages {
    /// Primeira página desenhada, a partir de 1 (padrão 1).
    #[inline]
    pub fn first(mut self, first: i32) -> Self {
        self.0.set_query("first", &first);
        self
    }

    /// Quantas páginas desenhar a partir de `first`, até 10 (padrão 10).
    #[inline]
    pub fn limit(mut self, limit: i32) -> Self {
        self.0.set_query("limit", &limit);
        self
    }
}

operation! {
    /// Chamada de `sign().received().download_sign_received_document`.
    ReceivedDownloadSignReceivedDocument -> RawResponse
}
impl ReceivedDownloadSignReceivedDocument {
    /// `true` baixa o documento assinado: o original seguido dos selos
    /// visuais, só depois do selo e só quando ele saiu com o desenho
    /// (`412 sign_no_signed_document` sem ele). Ausente ou `false`, o original.
    #[inline]
    pub fn signed(mut self, signed: bool) -> Self {
        self.0.set_query("signed", &signed);
        self
    }

    /// `true` baixa o documento completo: o assinado seguido das
    /// páginas do certificado de assinaturas, num arquivo só (`412
    /// sign_no_complete_document` sem ele). Vence `signed`.
    #[inline]
    pub fn complete(mut self, complete: bool) -> Self {
        self.0.set_query("complete", &complete);
        self
    }
}

operation! {
    /// Chamada de `sign().received().keep_sign_received`.
    ReceivedKeepSignReceived -> SignReceivedDto
}
impl ReceivedKeepSignReceived {
    /// O cofre. Ausente é o cofre padrão da organização.
    #[inline]
    pub fn vault_id(mut self, vault_id: &str) -> Self {
        self.0.set_query("vault_id", &vault_id);
        self
    }
}

operation! {
    /// Chamada de `sign().received().list_sign_received`.
    ReceivedListSignReceived -> SignReceivedPageDto
}
impl ReceivedListSignReceived {
    /// Tamanho da página. O serviço aplica o teto do contrato de paginação.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco devolvido em `next_page_token`.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }

    /// Só os de um cofre. Ausente: os de todo cofre que a pessoa vê e está
    /// aberto.
    #[inline]
    pub fn vault_id(mut self, vault_id: &str) -> Self {
        self.0.set_query("vault_id", &vault_id);
        self
    }
}
paginated!(ReceivedListSignReceived, SignReceivedPageDto, items);

operation! {
    /// Chamada de `sign().templates().list_sign_templates`.
    TemplatesListSignTemplates -> SignTemplatesPageDto
}
impl TemplatesListSignTemplates {
    /// Tamanho da página. O serviço aplica o teto do contrato de paginação.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco devolvido em `next_page_token`.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }

    /// `true` inclui os arquivados.
    #[inline]
    pub fn archived(mut self, archived: bool) -> Self {
        self.0.set_query("archived", &archived);
        self
    }
}
paginated!(TemplatesListSignTemplates, SignTemplatesPageDto, items);

operation! {
    /// Chamada de `sign().vaults().import_sign_document`.
    VaultsImportSignDocument -> SignImportDto
}
impl VaultsImportSignDocument {
    /// Opcional, 1 a 128 caracteres ASCII visiveis (vazia conta como ausente). Repetir a chamada com a mesma chave devolve o documento que ja existe; apagada a importacao, a chave fica livre
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `sign().vaults().list_sign_imports`.
    VaultsListSignImports -> SignImportsPageDto
}
impl VaultsListSignImports {
    /// Tamanho da página. O serviço aplica o teto do contrato de paginação.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco devolvido em `next_page_token`.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }

    /// Só os de um cofre. Ausente: os de todo cofre que a pessoa vê e está
    /// aberto.
    #[inline]
    pub fn vault_id(mut self, vault_id: &str) -> Self {
        self.0.set_query("vault_id", &vault_id);
        self
    }

    /// Trecho do título ou do nome do arquivo.
    #[inline]
    pub fn search(mut self, search: &str) -> Self {
        self.0.set_query("search", &search);
        self
    }
}
paginated!(VaultsListSignImports, SignImportsPageDto, items);

operation! {
    /// Chamada de `sign().vaults().search_sign_vault_audiences`.
    VaultsSearchSignVaultAudiences -> SignVaultAudiencesDto
}
impl VaultsSearchSignVaultAudiences {
    /// Trecho do nome. Vazio: os primeiros por nome.
    #[inline]
    pub fn query(mut self, query: &str) -> Self {
        self.0.set_query("query", &query);
        self
    }
}
