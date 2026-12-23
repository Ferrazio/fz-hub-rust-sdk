//! Chamadas com parâmetros opcionais do módulo `fiscal`.
// Gerado por scripts/generate.ts. Não edite.

use super::{
    AuthorizerStatusDto, CertificateLinksListDto, CertificatesListDto, DfeDocumentDto,
    DfeDocumentsListDto, DocumentEventDto, EmittersListDto, FiscalDocumentDto,
    FiscalDocumentsListDto, IbptTablesListDto, IcmsUfRatesListDto, InutilizationRangeDto,
    InutilizationsListDto, MunicipalParametersDto, ProductProfilesListDto,
    ReformClassificationsDto, ReformLedgerDocumentsDto, ReformLedgerDto, ServiceInvoicesListDto,
    XmlPackagesListDto,
};
use crate::call::{operation, paginated};

operation! {
    /// Chamada de `fiscal().aliquotas_por_uf().list`.
    AliquotasPorUfList -> IcmsUfRatesListDto
}
impl AliquotasPorUfList {
    /// Tamanho da página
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
paginated!(AliquotasPorUfList, IcmsUfRatesListDto, items);

operation! {
    /// Chamada de `fiscal().autorizador().check`.
    AutorizadorCheck -> AuthorizerStatusDto
}
impl AutorizadorCheck {
    /// CNPJ do emitente cujo A1 abre a conexao mTLS (vazio = emitente da organizacao ativa)
    #[inline]
    pub fn emitter_cnpj(mut self, emitter_cnpj: &str) -> Self {
        self.0.set_query("emitter_cnpj", &emitter_cnpj);
        self
    }
}

operation! {
    /// Chamada de `fiscal().certificados().list`.
    CertificadosList -> CertificatesListDto
}
impl CertificadosList {
    /// Tamanho da página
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
paginated!(CertificadosList, CertificatesListDto, items);

operation! {
    /// Chamada de `fiscal().certificados().list_links`.
    CertificadosListLinks -> CertificateLinksListDto
}
impl CertificadosListLinks {
    /// Tamanho da página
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
paginated!(CertificadosListLinks, CertificateLinksListDto, items);

operation! {
    /// Chamada de `fiscal().distribuicao_df_e().list`.
    DistribuicaoDfEList -> DfeDocumentsListDto
}
impl DistribuicaoDfEList {
    /// Tamanho da página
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
paginated!(DistribuicaoDfEList, DfeDocumentsListDto, items);

operation! {
    /// Chamada de `fiscal().distribuicao_df_e().manifest`.
    DistribuicaoDfEManifest -> DfeDocumentDto
}
impl DistribuicaoDfEManifest {
    /// Chave da intenção (1 a 128 ASCII visíveis). Repetir a chave devolve o primeiro registro (concluído, ou 503 `fiscal_event_pending` enquanto a SEFAZ não respondeu) e nunca reenvia; a mesma chave com outro pedido é 422. Sem ela, o serviço deriva a chave do próprio pedido.
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `fiscal().documentos().cancel`.
    DocumentosCancel -> FiscalDocumentDto
}
impl DocumentosCancel {
    /// Chave da intenção (1 a 128 ASCII visíveis). Repetir a chave devolve o primeiro registro (concluído, ou 503 `fiscal_event_pending` enquanto a SEFAZ não respondeu) e nunca reenvia; a mesma chave com outro pedido é 422. Sem ela, o serviço deriva a chave do próprio pedido.
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `fiscal().documentos().correct`.
    DocumentosCorrect -> DocumentEventDto
}
impl DocumentosCorrect {
    /// Chave da intenção (1 a 128 ASCII visíveis). Repetir a chave devolve o primeiro registro (concluído, ou 503 `fiscal_event_pending` enquanto a SEFAZ não respondeu) e nunca reenvia; a mesma chave com outro pedido é 422. Sem ela, o serviço deriva a chave do próprio pedido.
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `fiscal().documentos().list_documents`.
    DocumentosListDocuments -> FiscalDocumentsListDto
}
impl DocumentosListDocuments {
    /// Tamanho da página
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

    /// Filtro por emitente (CNPJ)
    #[inline]
    pub fn emitter_cnpj(mut self, emitter_cnpj: &str) -> Self {
        self.0.set_query("emitter_cnpj", &emitter_cnpj);
        self
    }

    /// Filtro por modelo (nfe|nfce)
    #[inline]
    pub fn model(mut self, model: &str) -> Self {
        self.0.set_query("model", &model);
        self
    }

    /// Filtro por estado (draft..cancelled)
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// A nota de um título: o external_ref do título no financeiro
    #[inline]
    pub fn receivable_ref(mut self, receivable_ref: &str) -> Self {
        self.0.set_query("receivable_ref", &receivable_ref);
        self
    }
}
paginated!(DocumentosListDocuments, FiscalDocumentsListDto, items);

operation! {
    /// Chamada de `fiscal().documentos().list_xml_packages`.
    DocumentosListXmlPackages -> XmlPackagesListDto
}
impl DocumentosListXmlPackages {
    /// Tamanho da página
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
paginated!(DocumentosListXmlPackages, XmlPackagesListDto, items);

operation! {
    /// Chamada de `fiscal().emitentes().list`.
    EmitentesList -> EmittersListDto
}
impl EmitentesList {
    /// Tamanho da página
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
paginated!(EmitentesList, EmittersListDto, items);

operation! {
    /// Chamada de `fiscal().inutilizacao().inutilize`.
    InutilizacaoInutilize -> InutilizationRangeDto
}
impl InutilizacaoInutilize {
    /// Chave da intenção (1 a 128 ASCII visíveis). Repetir a chave devolve o primeiro registro (concluído, ou 503 `fiscal_event_pending` enquanto a SEFAZ não respondeu) e nunca reenvia; a mesma chave com outro pedido é 422. Sem ela, o serviço deriva a chave do próprio pedido.
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `fiscal().inutilizacao().list`.
    InutilizacaoList -> InutilizationsListDto
}
impl InutilizacaoList {
    /// Tamanho da página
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
paginated!(InutilizacaoList, InutilizationsListDto, items);

operation! {
    /// Chamada de `fiscal().nfs_e().get_municipal_parameters`.
    NfsEGetMunicipalParameters -> MunicipalParametersDto
}
impl NfsEGetMunicipalParameters {
    /// CNPJ do prestador; ausente = o emitente da organização ativa
    #[inline]
    pub fn provider_cnpj(mut self, provider_cnpj: &str) -> Self {
        self.0.set_query("provider_cnpj", &provider_cnpj);
        self
    }

    /// Código IBGE (7 dígitos); ausente = o do emitente
    #[inline]
    pub fn municipality(mut self, municipality: &str) -> Self {
        self.0.set_query("municipality", &municipality);
        self
    }

    /// Código NBS (9 dígitos); ausente = sem alíquotas
    #[inline]
    pub fn nbs(mut self, nbs: &str) -> Self {
        self.0.set_query("nbs", &nbs);
        self
    }

    /// Competência `AAAA-MM-DD`; ausente = hoje
    #[inline]
    pub fn competence(mut self, competence: &str) -> Self {
        self.0.set_query("competence", &competence);
        self
    }
}

operation! {
    /// Chamada de `fiscal().nfs_e().list`.
    NfsEList -> ServiceInvoicesListDto
}
impl NfsEList {
    /// Tamanho da página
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
paginated!(NfsEList, ServiceInvoicesListDto, items);

operation! {
    /// Chamada de `fiscal().perfis_de_produto().list`.
    PerfisDeProdutoList -> ProductProfilesListDto
}
impl PerfisDeProdutoList {
    /// Tamanho da página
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
paginated!(PerfisDeProdutoList, ProductProfilesListDto, items);

operation! {
    /// Chamada de `fiscal().reforma_tributaria().get_ledger`.
    ReformaTributariaGetLedger -> ReformLedgerDto
}
impl ReformaTributariaGetLedger {
    /// CNPJ do emitente (apenas dígitos). Ausente = o emitente da organização
    /// ativa da sessão.
    #[inline]
    pub fn emitter_cnpj(mut self, emitter_cnpj: &str) -> Self {
        self.0.set_query("emitter_cnpj", &emitter_cnpj);
        self
    }
}

operation! {
    /// Chamada de `fiscal().reforma_tributaria().list_documents`.
    ReformaTributariaListDocuments -> ReformLedgerDocumentsDto
}
impl ReformaTributariaListDocuments {
    /// CNPJ do emitente (apenas dígitos). Ausente = o emitente da organização
    /// ativa da sessão.
    #[inline]
    pub fn emitter_cnpj(mut self, emitter_cnpj: &str) -> Self {
        self.0.set_query("emitter_cnpj", &emitter_cnpj);
        self
    }

    /// Tamanho da página (padrão da API).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior. Vazio = primeira página.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(
    ReformaTributariaListDocuments,
    ReformLedgerDocumentsDto,
    items
);

operation! {
    /// Chamada de `fiscal().reforma_tributaria().search_classifications`.
    ReformaTributariaSearchClassifications -> ReformClassificationsDto
}
impl ReformaTributariaSearchClassifications {
    /// Começo do código (só dígitos) ou palavras da descrição. Ausente = tudo.
    #[inline]
    pub fn q(mut self, q: &str) -> Self {
        self.0.set_query("q", &q);
        self
    }

    /// Tamanho da página (padrão da API).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior. Vazio = primeira página.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(
    ReformaTributariaSearchClassifications,
    ReformClassificationsDto,
    items
);

operation! {
    /// Chamada de `fiscal().tabela_do_ibpt().list_tables`.
    TabelaDoIbptListTables -> IbptTablesListDto
}
impl TabelaDoIbptListTables {
    /// Só uma UF
    #[inline]
    pub fn uf(mut self, uf: &str) -> Self {
        self.0.set_query("uf", &uf);
        self
    }

    /// Tamanho da página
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
paginated!(TabelaDoIbptListTables, IbptTablesListDto, items);
