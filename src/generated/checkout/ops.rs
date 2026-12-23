//! Chamadas com parâmetros opcionais do módulo `checkout`.
// Gerado por scripts/generate.ts. Não edite.

use super::{CheckoutDto, CheckoutsPageDto, PublicCheckoutDto, StuckProjectionsPageDto};
use crate::call::{operation, paginated};

operation! {
    /// Chamada de `checkout().create`.
    Create -> CheckoutDto
}
impl Create {
    /// Opcional, 1 a 128 caracteres ASCII visiveis, por tenant e para sempre. Repetir a criacao com a mesma chave e o mesmo corpo devolve a mesma cesta (mesmo token, sem outro `checkout.created`)
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `checkout().get_one`.
    GetOne -> CheckoutDto
}
impl GetOne {
    /// Organização dona (vazio = escopo tenant).
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }
}

operation! {
    /// Chamada de `checkout().list`.
    List -> CheckoutsPageDto
}
impl List {
    /// Tamanho da página. Aparado pelo serviço (padrão 20, teto 100).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página seguinte, devolvido em `next_page_token`.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }

    /// Recorte do ciclo de vida: `all` (padrão), `open`, `consumed`, `revoked`,
    /// `expired` ou `abandoned` (: marcada pela varredura de abandono
    /// e ainda não paga nem revogada).
    ///
    /// ⚠️ Nome fora do vocabulário é **recusado**, nunca trocado pelo padrão em
    /// silêncio: quem pediu `expired` e recebeu a lista inteira concluiria que
    /// não há cesta vencida.
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Organização dona (vazio = escopo tenant).
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }
}
paginated!(List, CheckoutsPageDto, items);

operation! {
    /// Chamada de `checkout().list_stuck_projections`.
    ListStuckProjections -> StuckProjectionsPageDto
}
impl ListStuckProjections {
    /// Tamanho da página. Aparado pelo serviço (padrão 20, teto 50).
    ///
    /// ⚠️ Teto menor que o da listagem de cestas (100) porque esta página vem
    /// com as **linhas** de cada cesta: quem resolve a fila precisa ver o item
    /// que o vizinho recusou.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página seguinte, devolvido em `next_page_token`.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }

    /// Organização dona (vazio = escopo tenant).
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }
}
paginated!(ListStuckProjections, StuckProjectionsPageDto, items);

operation! {
    /// Chamada de `checkout().pay_public`.
    PayPublic -> PublicCheckoutDto
}
impl PayPublic {
    /// Chave de idempotencia; vale o mesmo que `idempotency_key` no corpo, e os dois diferentes dao 422
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}
