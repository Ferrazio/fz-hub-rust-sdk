//! Rotas do módulo `hooks`.
// Gerado por scripts/generate.ts. Não edite.

use super::ops;
use super::{
    AttemptDto, HookDeliveryReplayBody, HookJwks, HookSubscriptionCreateBody, HookSubscriptionDto,
    HookSubscriptionUpdateBody, WebhookDeliveryDto,
};
use crate::{Call, Ferrazio};
use reqwest::Method;

/// Rotas de `hooks`. Acesso: `fz.hooks()`.
#[derive(Debug, Clone)]
pub struct Hooks(pub(crate) Ferrazio);

impl Hooks {
    /// `POST /v1/hooks/subscriptions`: cadastra um destino de webhook do tenant.
    ///
    /// A URL de destino é validada pelo SSRF guard no `hooks` (hosts internos ou
    /// privados são recusados) e o `name` não pode ser vazio, porque é ele que
    /// aparece na lista de destinos do desenho do fluxo. **Quando** entregar é decisão do fluxo, não deste cadastro.
    ///
    /// Rota: `POST /v1/hooks/subscriptions`
    #[inline]
    pub fn create(&self, body: &HookSubscriptionCreateBody) -> Call<HookSubscriptionDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/hooks/subscriptions", &[]);
        call.set_json(body);
        call
    }

    /// `DELETE /v1/hooks/subscriptions/{id}`: remove um destino (soft-delete).
    ///
    /// Soft-delete na API: o destino para de receber entregas mas o histórico é
    /// preservado. Tenant-scoped: id de outro tenant devolve `404`.
    ///
    /// ⚠️ Um fluxo que ainda aponte para ele passa a gravar entregas **`failed` e
    /// visíveis** na auditoria, e não descartes silenciosos.
    ///
    /// - `id`: Snowflake da subscription
    ///
    /// Rota: `DELETE /v1/hooks/subscriptions/{id}`
    #[inline]
    pub fn delete(&self, id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/hooks/subscriptions/{id}",
            &[&id],
        )
    }

    /// `GET /v1/hooks/subscriptions/{id}` - detalha uma subscription do tenant.
    ///
    /// Tenant-scoped na API: id desconhecido ou de outro tenant devolve `404`, nunca confirma existência cruzada.
    ///
    /// - `id`: Snowflake da subscription
    ///
    /// Rota: `GET /v1/hooks/subscriptions/{id}`
    #[inline]
    pub fn get_one(&self, id: &str) -> Call<HookSubscriptionDto> {
        Call::json(&self.0, Method::GET, "/v1/hooks/subscriptions/{id}", &[&id])
    }

    /// `GET /v1/hooks/deliveries/{id}/attempts` - histórico de tentativas de uma entrega.
    ///
    /// Cada tentativa registra o POST realizado (código de resposta, erro, duração e
    /// desfecho). Tenant-scoped: entrega de outro tenant devolve `404`. Saem as 200
    /// tentativas mais recentes: o reenvio soma tentativas sem fim.
    ///
    /// - `id`: Snowflake da entrega
    ///
    /// Rota: `GET /v1/hooks/deliveries/{id}/attempts`
    #[inline]
    pub fn list_attempts(&self, id: &str) -> Call<Vec<AttemptDto>> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/hooks/deliveries/{id}/attempts",
            &[&id],
        )
    }

    /// `GET /v1/hooks/deliveries` - lista as entregas de webhook do tenant (filtros opcionais).
    ///
    /// Cada entrega é o par evento × subscription com o estado de disparo. Paginação
    /// keyset/cursor: devolve `{ items, next_page_token }`; filtros por subscription, status,
    /// tipo de evento, fato e fluxo são combináveis.
    ///
    /// Rota: `GET /v1/hooks/deliveries`
    #[inline]
    pub fn list_deliveries(&self) -> ops::ListDeliveries {
        ops::ListDeliveries(Call::json(
            &self.0,
            Method::GET,
            "/v1/hooks/deliveries",
            &[],
        ))
    }

    /// `GET /v1/hooks/event-types` - descoberta de eventos assináveis (canal webhook).
    ///
    /// Devolve o catálogo de tipos de evento que uma subscription pode assinar, opcionalmente
    /// filtrado por `prefix`. Cada item traz `source`, `schema_version`, descrição, o nome de
    /// exibição, os campos do `data` com exemplo e um corpo de exemplo (`sample`).
    ///
    /// Rota: `GET /v1/hooks/event-types`
    #[inline]
    pub fn list_event_types(&self) -> ops::ListEventTypes {
        ops::ListEventTypes(Call::json(
            &self.0,
            Method::GET,
            "/v1/hooks/event-types",
            &[],
        ))
    }

    /// `GET /v1/hooks/signing-keys`: JWKS das chaves públicas de assinatura.
    ///
    /// Chaves públicas de assinatura dos webhooks, em formato JWKS (JSON Web Key Set), Ed25519/OKP. É UMA chave de plataforma por vez (a mesma para todos), versionada por `kid`; a janela expõe até três: `future`, `current` e `previous` (campo `fz_role`, apenas informativo: case SEMPRE pelo `kid` do header `X-Ferrazio-Key-Id`, nunca pelo papel).
    ///
    /// A assinatura é Ed25519 sobre `v1:{X-Ferrazio-Timestamp}:{corpo cru}`, em base64 no header `X-Ferrazio-Signature`.
    ///
    /// ROTAÇÃO: pode ocorrer a qualquer momento, sem aviso prévio. Ao receber um `kid` desconhecido ou uma assinatura que falha, busque este endpoint de novo (com cache e rate-limit) antes de descartar a entrega. Nunca fixe uma chave: fixe esta URL.
    ///
    /// Rota: `GET /v1/hooks/signing-keys`
    #[inline]
    pub fn list_signing_keys(&self) -> Call<HookJwks> {
        Call::json(&self.0, Method::GET, "/v1/hooks/signing-keys", &[])
    }

    /// `GET /v1/hooks/subscriptions`: lista os destinos do tenant (keyset/cursor).
    ///
    /// Filtrável por organização. Devolve o envelope `{ items, next_page_token }`; o cliente
    /// reenvia `next_page_token` em `page_token` para a próxima página (nunca o decodifica).
    ///
    /// Rota: `GET /v1/hooks/subscriptions`
    #[inline]
    pub fn list_subscriptions(&self) -> ops::ListSubscriptions {
        ops::ListSubscriptions(Call::json(
            &self.0,
            Method::GET,
            "/v1/hooks/subscriptions",
            &[],
        ))
    }

    /// `POST /v1/hooks/deliveries/{id}/replay` - re-dispara uma entrega (idempotente).
    ///
    /// A `idempotency_key` (Snowflake do cliente) torna o pedido idempotente: repetir com a
    /// mesma chave NÃO re-dispara, devolvendo a entrega já re-agendada. Tenant-scoped.
    ///
    /// A chave vale por tenant e por entrega: a mesma chave usada antes
    /// neste tenant para **outra** entrega responde `409`, e não 200 sem reenviar.
    ///
    /// - `id`: Snowflake da entrega
    ///
    /// Rota: `POST /v1/hooks/deliveries/{id}/replay`
    #[inline]
    pub fn replay(&self, id: &str, body: &HookDeliveryReplayBody) -> Call<WebhookDeliveryDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/hooks/deliveries/{id}/replay",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PATCH /v1/hooks/subscriptions/{id}`: atualização parcial do destino.
    ///
    /// Campos ausentes não alteram. `url` nova é revalidada pelo SSRF guard;
    /// `enabled` pausa ou reativa o destino; `name` não pode ficar vazio;
    /// `headers` presente substitui a lista inteira de headers secretos (`[]`
    /// remove todos), e ausente deixa os gravados como estão.
    ///
    /// - `id`: Snowflake da subscription
    ///
    /// Rota: `PATCH /v1/hooks/subscriptions/{id}`
    #[inline]
    pub fn update(&self, id: &str, body: &HookSubscriptionUpdateBody) -> Call<HookSubscriptionDto> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/hooks/subscriptions/{id}",
            &[&id],
        );
        call.set_json(body);
        call
    }
}
