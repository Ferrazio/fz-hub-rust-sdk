//! Chamadas com parâmetros opcionais do módulo `boards`.
// Gerado por scripts/generate.ts. Não edite.

use super::{
    BoardsBoardDetail, BoardsBoardsPage, BoardsCard, BoardsCardTypes, BoardsCardsPage,
    BoardsEmptyTrashBody, BoardsEmptyTrashResult, BoardsHistoryPage, BoardsTrashPage,
    TrashKindName,
};
use crate::call::{operation, paginated};

operation! {
    /// Chamada de `boards().card_history`.
    CardHistory -> BoardsHistoryPage
}
impl CardHistory {
    /// Tamanho da página. Aparado pelo serviço (padrão 50, teto 200).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(CardHistory, BoardsHistoryPage, items);

operation! {
    /// Chamada de `boards().create_board`.
    CreateBoard -> BoardsBoardDetail
}
impl CreateBoard {
    /// Opcional, 1 a 128 caracteres ASCII visiveis. Repetir com a mesma chave e o mesmo corpo devolve o registro criado (201 de novo, sem gravar outro); a mesma chave com outro corpo da 409 `idempotency_key_reused`
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `boards().create_card`.
    CreateCard -> BoardsCard
}
impl CreateCard {
    /// Opcional, 1 a 128 caracteres ASCII visiveis. Repetir com a mesma chave e o mesmo corpo devolve o registro criado (201 de novo, sem gravar outro); a mesma chave com outro corpo da 409 `idempotency_key_reused`
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `boards().empty_trash`.
    EmptyTrash -> BoardsEmptyTrashResult
}
impl EmptyTrash {
    /// Corpo da requisição (opcional).
    #[inline]
    pub fn body(mut self, body: &BoardsEmptyTrashBody) -> Self {
        self.0.set_json(body);
        self
    }
}

operation! {
    /// Chamada de `boards().list_boards`.
    ListBoards -> BoardsBoardsPage
}
impl ListBoards {
    /// Busca por nome.
    #[inline]
    pub fn q(mut self, q: &str) -> Self {
        self.0.set_query("q", &q);
        self
    }

    /// `true` lista só os arquivados.
    #[inline]
    pub fn archived(mut self, archived: bool) -> Self {
        self.0.set_query("archived", &archived);
        self
    }

    /// Só os desta unidade.
    #[inline]
    pub fn unit_id(mut self, unit_id: &str) -> Self {
        self.0.set_query("unit_id", &unit_id);
        self
    }

    /// Tamanho da página. Aparado pelo serviço (padrão 50, teto 200).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(ListBoards, BoardsBoardsPage, items);

operation! {
    /// Chamada de `boards().list_cards`.
    ListCards -> BoardsCardsPage
}
impl ListCards {
    /// Só desta coluna (o Kanban lê coluna por coluna).
    #[inline]
    pub fn column_id(mut self, column_id: &str) -> Self {
        self.0.set_query("column_id", &column_id);
        self
    }

    /// Só deste tipo.
    #[inline]
    pub fn type_id(mut self, type_id: &str) -> Self {
        self.0.set_query("type_id", &type_id);
        self
    }

    /// Só desta unidade e das de baixo.
    #[inline]
    pub fn unit_id(mut self, unit_id: &str) -> Self {
        self.0.set_query("unit_id", &unit_id);
        self
    }

    /// Busca no título.
    #[inline]
    pub fn q(mut self, q: &str) -> Self {
        self.0.set_query("q", &q);
        self
    }

    /// Tamanho da página. Aparado pelo serviço (padrão 50, teto 200).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(ListCards, BoardsCardsPage, items);

operation! {
    /// Chamada de `boards().list_card_types`.
    ListCardTypes -> BoardsCardTypes
}
impl ListCardTypes {
    /// Traz também os aposentados.
    #[inline]
    pub fn include_retired(mut self, include_retired: bool) -> Self {
        self.0.set_query("include_retired", &include_retired);
        self
    }
}

operation! {
    /// Chamada de `boards().list_trash`.
    ListTrash -> BoardsTrashPage
}
impl ListTrash {
    /// Só deste quadro.
    #[inline]
    pub fn board_id(mut self, board_id: &str) -> Self {
        self.0.set_query("board_id", &board_id);
        self
    }

    /// `board`, `column`, `card`, `card_type` ou `field`. Vazio = tudo.
    #[inline]
    pub fn kind(mut self, kind: TrashKindName) -> Self {
        self.0.set_query("kind", &kind);
        self
    }

    /// Tamanho da página. Aparado pelo serviço (padrão 50, teto 200).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(ListTrash, BoardsTrashPage, items);
