//! Chamadas com parâmetros opcionais do módulo `vault`.
// Gerado por scripts/generate.ts. Não edite.

use super::{VaultFilesPage, VaultKind, VaultsPage};
use crate::call::{operation, paginated};

operation! {
    /// Chamada de `vault().files().list_files`.
    FilesListFiles -> VaultFilesPage
}
impl FilesListFiles {
    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página seguinte.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(FilesListFiles, VaultFilesPage, items);

operation! {
    /// Chamada de `vault().vaults().list_vaults`.
    VaultsListVaults -> VaultsPage
}
impl VaultsListVaults {
    /// Só os de um tipo. Ausente: todos.
    #[inline]
    pub fn kind(mut self, kind: VaultKind) -> Self {
        self.0.set_query("kind", &kind);
        self
    }

    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página seguinte.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(VaultsListVaults, VaultsPage, items);
