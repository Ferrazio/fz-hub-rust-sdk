//! Chamadas com parâmetros opcionais do módulo `auth`.
// Gerado por scripts/generate.ts. Não edite.

use super::{AccountantClientPageDto, AppMembershipDto, IamEntryConfigDto, SsoDiscoverDto};
use crate::RawResponse;
use crate::call::{operation, paginated};

operation! {
    /// Chamada de `auth().authorize`.
    Authorize -> RawResponse
}
impl Authorize {
    /// Sempre `code`.
    #[inline]
    pub fn response_type(mut self, response_type: &str) -> Self {
        self.0.set_query("response_type", &response_type);
        self
    }

    /// URL do documento CIMD ou o id do registro dinâmico (`fzdc_`).
    #[inline]
    pub fn client_id(mut self, client_id: &str) -> Self {
        self.0.set_query("client_id", &client_id);
        self
    }

    /// Igual, byte a byte, a um dos `redirect_uris` do cliente.
    #[inline]
    pub fn redirect_uri(mut self, redirect_uri: &str) -> Self {
        self.0.set_query("redirect_uri", &redirect_uri);
        self
    }

    /// Os do servidor pedido em `resource`, separados por espaço: `docs:read`
    /// e `docs:report`, ou `platform:read` e `platform:execute`.
    #[inline]
    pub fn scope(mut self, scope: &str) -> Self {
        self.0.set_query("scope", &scope);
        self
    }

    /// Repassado como veio.
    #[inline]
    pub fn state(mut self, state: &str) -> Self {
        self.0.set_query("state", &state);
        self
    }

    /// PKCE: `BASE64URL(SHA256(code_verifier))`.
    #[inline]
    pub fn code_challenge(mut self, code_challenge: &str) -> Self {
        self.0.set_query("code_challenge", &code_challenge);
        self
    }

    /// Sempre `S256`.
    #[inline]
    pub fn code_challenge_method(mut self, code_challenge_method: &str) -> Self {
        self.0
            .set_query("code_challenge_method", &code_challenge_method);
        self
    }

    /// O recurso protegido (RFC 8707); vira o `aud` do token.
    #[inline]
    pub fn resource(mut self, resource: &str) -> Self {
        self.0.set_query("resource", &resource);
        self
    }
}

operation! {
    /// Chamada de `auth().discover`.
    Discover -> SsoDiscoverDto
}
impl Discover {
    /// Domínio do e-mail digitado (`empresa.com.br`); dispensável no domínio próprio. O e-mail inteiro não é aceito
    #[inline]
    pub fn domain(mut self, domain: &str) -> Self {
        self.0.set_query("domain", &domain);
        self
    }
}

operation! {
    /// Chamada de `auth().entry_config`.
    EntryConfig -> IamEntryConfigDto
}
impl EntryConfig {
    /// Tenant (Snowflake, em string). Exatamente um de `tenant_id` e `host`
    #[inline]
    pub fn tenant_id(mut self, tenant_id: &str) -> Self {
        self.0.set_query("tenant_id", &tenant_id);
        self
    }

    /// Host do login; só com a chave de serviço do front
    #[inline]
    pub fn host(mut self, host: &str) -> Self {
        self.0.set_query("host", &host);
        self
    }
}

operation! {
    /// Chamada de `auth().list_clients`.
    ListClients -> AccountantClientPageDto
}
impl ListClients {
    /// Itens por página (padrão 50, teto 100).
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
paginated!(ListClients, AccountantClientPageDto, items);

operation! {
    /// Chamada de `auth().membership`.
    Membership -> AppMembershipDto
}
impl Membership {
    /// Permissão a conferir (ex.: `ia.documentacao.conectar`). Opcional.
    #[inline]
    pub fn permission(mut self, permission: &str) -> Self {
        self.0.set_query("permission", &permission);
        self
    }
}
