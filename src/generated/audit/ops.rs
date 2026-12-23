//! Chamadas com parâmetros opcionais do módulo `audit`.
// Gerado por scripts/generate.ts. Não edite.

use super::{
    AuditActorKind, AuditDailyArchivePageDto, AuditRequestPageDto, AuditWriteEventPageDto,
};
use crate::call::{operation, paginated};

operation! {
    /// Chamada de `audit().list_daily_archives`.
    ListDailyArchives -> AuditDailyArchivePageDto
}
impl ListDailyArchives {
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
paginated!(ListDailyArchives, AuditDailyArchivePageDto, items);

operation! {
    /// Chamada de `audit().list_requests`.
    ListRequests -> AuditRequestPageDto
}
impl ListRequests {
    /// Só os acessos deste ator
    #[inline]
    pub fn actor_id(mut self, actor_id: &str) -> Self {
        self.0.set_query("actor_id", &actor_id);
        self
    }

    /// Só este tipo de ator: USER, API_KEY, SERVICE, WEBHOOK ou TOKEN_BEARER
    #[inline]
    pub fn actor_type(mut self, actor_type: AuditActorKind) -> Self {
        self.0.set_query("actor_type", &actor_type);
        self
    }

    /// Só os acessos feitos com esta chave de API
    #[inline]
    pub fn api_key_id(mut self, api_key_id: &str) -> Self {
        self.0.set_query("api_key_id", &api_key_id);
        self
    }

    /// Só este método HTTP
    #[inline]
    pub fn method(mut self, method: &str) -> Self {
        self.0.set_query("method", &method);
        self
    }

    /// Status HTTP mínimo, inclusive
    #[inline]
    pub fn status_min(mut self, status_min: i32) -> Self {
        self.0.set_query("status_min", &status_min);
        self
    }

    /// Status HTTP máximo, inclusive
    #[inline]
    pub fn status_max(mut self, status_max: i32) -> Self {
        self.0.set_query("status_max", &status_max);
        self
    }

    /// Só caminhos que começam com este prefixo
    #[inline]
    pub fn path_prefix(mut self, path_prefix: &str) -> Self {
        self.0.set_query("path_prefix", &path_prefix);
        self
    }

    /// Só os acessos vindos deste IP
    #[inline]
    pub fn ip(mut self, ip: &str) -> Self {
        self.0.set_query("ip", &ip);
        self
    }

    /// Busca direta pelo id da requisição
    #[inline]
    pub fn request_id(mut self, request_id: &str) -> Self {
        self.0.set_query("request_id", &request_id);
        self
    }

    /// Instante mínimo (RFC 3339), inclusive
    #[inline]
    pub fn occurred_from(mut self, occurred_from: &str) -> Self {
        self.0.set_query("occurred_from", &occurred_from);
        self
    }

    /// Instante máximo (RFC 3339), exclusive
    #[inline]
    pub fn occurred_to(mut self, occurred_to: &str) -> Self {
        self.0.set_query("occurred_to", &occurred_to);
        self
    }

    /// Só escritas: tudo que não é GET, HEAD nem OPTIONS
    #[inline]
    pub fn writes_only(mut self, writes_only: bool) -> Self {
        self.0.set_query("writes_only", &writes_only);
        self
    }

    /// Trecho procurado, sem caixa, no caminho, na query string e no navegador (2 a 100 caracteres)
    #[inline]
    pub fn text(mut self, text: &str) -> Self {
        self.0.set_query("text", &text);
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
paginated!(ListRequests, AuditRequestPageDto, items);

operation! {
    /// Chamada de `audit().list_write_events`.
    ListWriteEvents -> AuditWriteEventPageDto
}
impl ListWriteEvents {
    /// Agrupa: tudo que uma requisição alterou
    #[inline]
    pub fn correlation_id(mut self, correlation_id: &str) -> Self {
        self.0.set_query("correlation_id", &correlation_id);
        self
    }

    /// Filtra pelo tipo da entidade
    #[inline]
    pub fn entity_type(mut self, entity_type: &str) -> Self {
        self.0.set_query("entity_type", &entity_type);
        self
    }

    /// Filtra pela entidade
    #[inline]
    pub fn entity_id(mut self, entity_id: &str) -> Self {
        self.0.set_query("entity_id", &entity_id);
        self
    }

    /// Só as alterações feitas por este ator
    #[inline]
    pub fn actor_id(mut self, actor_id: &str) -> Self {
        self.0.set_query("actor_id", &actor_id);
        self
    }

    /// Só esta ação (CREATED, LOGIN_FAILED...)
    #[inline]
    pub fn action(mut self, action: &str) -> Self {
        self.0.set_query("action", &action);
        self
    }

    /// Só este tipo de ator: USER, API_KEY, SERVICE, WEBHOOK ou TOKEN_BEARER
    #[inline]
    pub fn actor_type(mut self, actor_type: AuditActorKind) -> Self {
        self.0.set_query("actor_type", &actor_type);
        self
    }

    /// Trecho procurado, sem caixa, no id da entidade e no conteúdo da alteração (2 a 100 caracteres)
    #[inline]
    pub fn text(mut self, text: &str) -> Self {
        self.0.set_query("text", &text);
        self
    }

    /// Instante mínimo (RFC 3339), inclusive
    #[inline]
    pub fn occurred_from(mut self, occurred_from: &str) -> Self {
        self.0.set_query("occurred_from", &occurred_from);
        self
    }

    /// Instante máximo (RFC 3339), exclusive
    #[inline]
    pub fn occurred_to(mut self, occurred_to: &str) -> Self {
        self.0.set_query("occurred_to", &occurred_to);
        self
    }

    /// Busca direta pelo id do write-event (o link de uma alteração)
    #[inline]
    pub fn event_id(mut self, event_id: &str) -> Self {
        self.0.set_query("event_id", &event_id);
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
paginated!(ListWriteEvents, AuditWriteEventPageDto, items);
