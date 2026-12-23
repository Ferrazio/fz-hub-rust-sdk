//! Chamadas com parâmetros opcionais do módulo `archive`.
// Gerado por scripts/generate.ts. Não edite.

use super::{FileDto, FilePurgesListDto, FilesListDto, FoldersListDto, QuarantineReviewsListDto};
use crate::call::{operation, paginated};

operation! {
    /// Chamada de `archive().list`.
    List -> FilesListDto
}
impl List {
    /// Opcional. Se vier, tem de ser a organizacao da requisicao (a da sessao ou a do `X-Organization-Id`); outra e 404 com `code = organization_not_allowed`. O valor aceito e sempre o mesmo que a sessao ja define, entao omitir da o mesmo resultado
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Tamanho da página (teto aplicado pelo serviço)
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior (next_page_token)
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }

    /// Pasta listada (ausente = raiz do cofre)
    #[inline]
    pub fn folder_id(mut self, folder_id: &str) -> Self {
        self.0.set_query("folder_id", &folder_id);
        self
    }

    /// Trecho do nome do arquivo, sem caixa
    #[inline]
    pub fn q(mut self, q: &str) -> Self {
        self.0.set_query("q", &q);
        self
    }
}
paginated!(List, FilesListDto, items);

operation! {
    /// Chamada de `archive().list_blocked`.
    ListBlocked -> FilesListDto
}
impl ListBlocked {
    /// Tamanho da página (teto aplicado pelo serviço)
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
paginated!(ListBlocked, FilesListDto, items);

operation! {
    /// Chamada de `archive().list_deleted`.
    ListDeleted -> FilesListDto
}
impl ListDeleted {
    /// Tamanho da página (teto aplicado pelo serviço)
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior (next_page_token)
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }

    /// Trecho do nome do arquivo, sem caixa
    #[inline]
    pub fn q(mut self, q: &str) -> Self {
        self.0.set_query("q", &q);
        self
    }
}
paginated!(ListDeleted, FilesListDto, items);

operation! {
    /// Chamada de `archive().list_folders`.
    ListFolders -> FoldersListDto
}
impl ListFolders {
    /// Pasta-mãe (vazio/ausente = raiz do cofre)
    #[inline]
    pub fn parent_id(mut self, parent_id: &str) -> Self {
        self.0.set_query("parent_id", &parent_id);
        self
    }
}

operation! {
    /// Chamada de `archive().list_managed`.
    ListManaged -> FilesListDto
}
impl ListManaged {
    /// Tamanho da página (teto aplicado pelo serviço)
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior (next_page_token)
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }

    /// Trecho do nome do arquivo, sem caixa
    #[inline]
    pub fn q(mut self, q: &str) -> Self {
        self.0.set_query("q", &q);
        self
    }
}
paginated!(ListManaged, FilesListDto, items);

operation! {
    /// Chamada de `archive().list_purges`.
    ListPurges -> FilePurgesListDto
}
impl ListPurges {
    /// Tamanho da página (teto aplicado pelo serviço)
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior (next_page_token)
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }

    /// Trecho do nome do arquivo, sem caixa
    #[inline]
    pub fn q(mut self, q: &str) -> Self {
        self.0.set_query("q", &q);
        self
    }
}
paginated!(ListPurges, FilePurgesListDto, items);

operation! {
    /// Chamada de `archive().list_quarantined`.
    ListQuarantined -> FilesListDto
}
impl ListQuarantined {
    /// Tamanho da página (teto aplicado pelo serviço)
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
paginated!(ListQuarantined, FilesListDto, items);

operation! {
    /// Chamada de `archive().list_quarantine_reviews`.
    ListQuarantineReviews -> QuarantineReviewsListDto
}
impl ListQuarantineReviews {
    /// Tamanho da página (teto aplicado pelo serviço)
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
paginated!(ListQuarantineReviews, QuarantineReviewsListDto, items);

operation! {
    /// Chamada de `archive().list_recent`.
    ListRecent -> FilesListDto
}
impl ListRecent {
    /// Tamanho da página (teto aplicado pelo serviço)
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior (next_page_token)
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(ListRecent, FilesListDto, items);

operation! {
    /// Chamada de `archive().list_shared`.
    ListShared -> FilesListDto
}
impl ListShared {
    /// Tamanho da página (teto aplicado pelo serviço)
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior (next_page_token)
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }

    /// Trecho do nome do arquivo, sem caixa
    #[inline]
    pub fn q(mut self, q: &str) -> Self {
        self.0.set_query("q", &q);
        self
    }
}
paginated!(ListShared, FilesListDto, items);

operation! {
    /// Chamada de `archive().upload`.
    UploadCall -> FileDto
}
impl UploadCall {
    /// private (default) | public
    #[inline]
    pub fn visibility(mut self, visibility: &str) -> Self {
        self.0.set_query("visibility", &visibility);
        self
    }

    /// organization (default; tenant se a sessão não tem organização) | tenant | people | owner
    #[inline]
    pub fn scope(mut self, scope: &str) -> Self {
        self.0.set_query("scope", &scope);
        self
    }

    /// Opcional. Se vier, tem de ser a organizacao da requisicao (a da sessao ou a do `X-Organization-Id`); outra e 404 com `code = organization_not_allowed`. Nao escolhe a organizacao dona: o arquivo pertence sempre a organizacao da requisicao
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Upload gerenciado pelo sistema: força escopo de organização e não pode ser apagado por usuário comum
    #[inline]
    pub fn managed(mut self, managed: bool) -> Self {
        self.0.set_query("managed", &managed);
        self
    }

    /// Origem do vínculo gerenciado (`accounts_payable`, `accounts_receivable`...)
    #[inline]
    pub fn managed_kind(mut self, managed_kind: &str) -> Self {
        self.0.set_query("managed_kind", &managed_kind);
        self
    }

    /// Id da entidade de origem do vínculo gerenciado
    #[inline]
    pub fn managed_ref_id(mut self, managed_ref_id: i64) -> Self {
        self.0.set_query("managed_ref_id", &managed_ref_id);
        self
    }

    /// Pasta destino (ausente = raiz do cofre)
    #[inline]
    pub fn folder_id(mut self, folder_id: &str) -> Self {
        self.0.set_query("folder_id", &folder_id);
        self
    }

    /// Opcional. Repetir a subida com a mesma chave devolve o arquivo ja criado, sem medir nem cobrar de novo
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}
