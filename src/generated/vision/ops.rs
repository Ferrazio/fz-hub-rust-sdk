//! Chamadas com parâmetros opcionais do módulo `vision`.
// Gerado por scripts/generate.ts. Não edite.

use super::{
    VisionAudienceHitsDto, VisionDuplicateDto, VisionHistoryPageDto, VisionPanelDto,
    VisionPanelPageDto, VisionVersionPageDto,
};
use crate::call::{operation, paginated};

operation! {
    /// Chamada de `vision().create_vision_panel`.
    CreateVisionPanel -> VisionPanelDto
}
impl CreateVisionPanel {
    /// Opcional, 1 a 128 caracteres ASCII visiveis. Repetir com a mesma chave e o mesmo corpo devolve o painel criado, sem gravar outro nem gastar o teto; a mesma chave com outro corpo da 409 `idempotency_key_reused`
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `vision().create_vision_panel_from_template`.
    CreateVisionPanelFromTemplate -> VisionDuplicateDto
}
impl CreateVisionPanelFromTemplate {
    /// Opcional, 1 a 128 caracteres ASCII visiveis. Repetir com a mesma chave e o mesmo corpo devolve o mesmo painel, sem gravar outro nem gastar o teto, e com `skipped_widgets` vazio; a mesma chave com outro corpo da 409 `idempotency_key_reused`
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `vision().duplicate_vision_panel`.
    DuplicateVisionPanel -> VisionDuplicateDto
}
impl DuplicateVisionPanel {
    /// Opcional, 1 a 128 caracteres ASCII visiveis. Repetir com a mesma chave e o mesmo corpo devolve a mesma copia, sem gravar outra nem gastar o teto, e com `skipped_widgets` vazio; a mesma chave com outro corpo da 409 `idempotency_key_reused`
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `vision().list_vision_history`.
    ListVisionHistory -> VisionHistoryPageDto
}
impl ListVisionHistory {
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
paginated!(ListVisionHistory, VisionHistoryPageDto, items);

operation! {
    /// Chamada de `vision().list_vision_panels`.
    ListVisionPanels -> VisionPanelPageDto
}
impl ListVisionPanels {
    /// `all` (padrão), `mine`, `shared`, `favorites` ou `home`
    #[inline]
    pub fn scope(mut self, scope: &str) -> Self {
        self.0.set_query("scope", &scope);
        self
    }

    /// Busca no nome
    #[inline]
    pub fn q(mut self, q: &str) -> Self {
        self.0.set_query("q", &q);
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
paginated!(ListVisionPanels, VisionPanelPageDto, items);

operation! {
    /// Chamada de `vision().list_vision_versions`.
    ListVisionVersions -> VisionVersionPageDto
}
impl ListVisionVersions {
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
paginated!(ListVisionVersions, VisionVersionPageDto, items);

operation! {
    /// Chamada de `vision().search_vision_audiences`.
    SearchVisionAudiences -> VisionAudienceHitsDto
}
impl SearchVisionAudiences {
    /// Parte do nome
    #[inline]
    pub fn q(mut self, q: &str) -> Self {
        self.0.set_query("q", &q);
        self
    }
}
