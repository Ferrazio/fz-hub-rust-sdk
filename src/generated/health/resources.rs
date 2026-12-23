//! Rotas do módulo `health`.
// Gerado por scripts/generate.ts. Não edite.

use super::{AllHealthResponse, HealthResponse};
use crate::{Call, Ferrazio};
use reqwest::Method;

/// Rotas de `health`. Acesso: `fz.health()`.
#[derive(Debug, Clone)]
pub struct Health(pub(crate) Ferrazio);

impl Health {
    /// `GET /v1/healthz/all` - agrega saúde de todos os subsistemas em uma chamada.
    ///
    /// Exige o header `X-Health-Key`: esta é a rota que entrega o mapa
    /// inteiro da plataforma numa chamada, e era a mais cara de deixar aberta.
    ///
    /// Respostas:
    /// - `200 OK` = tudo servindo (todos os campos `true`)
    ///
    /// Rota: `GET /v1/healthz/all` (pública)
    #[inline]
    pub fn healthz_all(&self, x_health_key: &str) -> Call<AllHealthResponse> {
        let mut call = Call::json(&self.0, Method::GET, "/v1/healthz/all", &[]).public();
        call.set_header("x-health-key", x_health_key);
        call
    }

    /// `GET /v1/healthz/archive` - saúde do módulo `archive`.
    ///
    /// Exige o header `X-Health-Key`: sem ele a resposta é `404` opaco.
    ///
    /// Rota: `GET /v1/healthz/archive` (pública)
    #[inline]
    pub fn healthz_archive(&self, x_health_key: &str) -> Call<HealthResponse> {
        let mut call = Call::json(&self.0, Method::GET, "/v1/healthz/archive", &[]).public();
        call.set_header("x-health-key", x_health_key);
        call
    }

    /// `GET /v1/healthz/audit` - saúde do módulo `audit`.
    ///
    /// Exige o header `X-Health-Key`: sem ele a resposta é `404` opaco. Cobre a **API de leitura** da trilha (`AuditRead`).
    ///
    /// Rota: `GET /v1/healthz/audit` (pública)
    #[inline]
    pub fn healthz_audit(&self, x_health_key: &str) -> Call<HealthResponse> {
        let mut call = Call::json(&self.0, Method::GET, "/v1/healthz/audit", &[]).public();
        call.set_header("x-health-key", x_health_key);
        call
    }

    /// `GET /v1/healthz/billing` - saúde do módulo `billing` (catálogo
    /// comercial e loja de módulos).
    ///
    /// Exige o header `X-Health-Key`: sem ele a resposta é `404` opaco.
    ///
    /// Rota: `GET /v1/healthz/billing` (pública)
    #[inline]
    pub fn healthz_billing(&self, x_health_key: &str) -> Call<HealthResponse> {
        let mut call = Call::json(&self.0, Method::GET, "/v1/healthz/billing", &[]).public();
        call.set_header("x-health-key", x_health_key);
        call
    }

    /// `GET /v1/healthz/catalog` - saúde do módulo `catalog`.
    ///
    /// Exige o header `X-Health-Key`: sem ele a resposta é `404` opaco. Módulo pago (entitlement `catalog`) - mas o health
    /// em si não é gated: saber que o processo está de pé não revela nada do
    /// tenant, e um 402 aqui esconderia queda de infraestrutura.
    ///
    /// Rota: `GET /v1/healthz/catalog` (pública)
    #[inline]
    pub fn healthz_catalog(&self, x_health_key: &str) -> Call<HealthResponse> {
        let mut call = Call::json(&self.0, Method::GET, "/v1/healthz/catalog", &[]).public();
        call.set_header("x-health-key", x_health_key);
        call
    }

    /// `GET /v1/healthz/checkout` - saúde do módulo `checkout`.
    ///
    /// Exige o header `X-Health-Key`: sem ele a resposta é `404` opaco. ⚠️ Cobre as duas rotas ANÔNIMAS: um `checkout` morto não
    /// aparece como erro no produto do lojista, aparece como pagador que abre o
    /// link e não consegue pagar - e ninguém do lado de dentro fica sabendo.
    ///
    /// Rota: `GET /v1/healthz/checkout` (pública)
    #[inline]
    pub fn healthz_checkout(&self, x_health_key: &str) -> Call<HealthResponse> {
        let mut call = Call::json(&self.0, Method::GET, "/v1/healthz/checkout", &[]).public();
        call.set_header("x-health-key", x_health_key);
        call
    }

    /// `GET /v1/healthz/fiscal` - saúde do módulo `fiscal` (Fiscal Engine).
    ///
    /// Rota: `GET /v1/healthz/fiscal` (pública)
    #[inline]
    pub fn healthz_fiscal(&self, x_health_key: &str) -> Call<HealthResponse> {
        let mut call = Call::json(&self.0, Method::GET, "/v1/healthz/fiscal", &[]).public();
        call.set_header("x-health-key", x_health_key);
        call
    }

    /// `GET /v1/healthz/flow` - saúde do módulo `flow` (automação).
    ///
    /// Rota: `GET /v1/healthz/flow` (pública)
    #[inline]
    pub fn healthz_flow(&self, x_health_key: &str) -> Call<HealthResponse> {
        let mut call = Call::json(&self.0, Method::GET, "/v1/healthz/flow", &[]).public();
        call.set_header("x-health-key", x_health_key);
        call
    }

    /// `GET /v1/healthz/API` - saúde da API.
    ///
    /// Retorna `200 OK` enquanto o processo responde.
    ///
    /// Exige o header `X-Health-Key`: sem ele a resposta é `404` opaco.
    ///
    /// Rota: `GET /v1/healthz/gateway` (pública)
    #[inline]
    pub fn healthz_gateway(&self, x_health_key: &str) -> Call<HealthResponse> {
        let mut call = Call::json(&self.0, Method::GET, "/v1/healthz/gateway", &[]).public();
        call.set_header("x-health-key", x_health_key);
        call
    }

    /// `GET /v1/healthz/hooks` - saúde do módulo `hooks` (`ferrazio.hooks.v1.Hooks`).
    ///
    /// Rota: `GET /v1/healthz/hooks` (pública)
    #[inline]
    pub fn healthz_hooks(&self, x_health_key: &str) -> Call<HealthResponse> {
        let mut call = Call::json(&self.0, Method::GET, "/v1/healthz/hooks", &[]).public();
        call.set_header("x-health-key", x_health_key);
        call
    }

    /// `GET /v1/healthz/auth` - saúde do módulo `auth`.
    ///
    /// Exige o header `X-Health-Key`: sem ele a resposta é `404` opaco.
    ///
    /// Rota: `GET /v1/healthz/iam` (pública)
    #[inline]
    pub fn healthz_iam(&self, x_health_key: &str) -> Call<HealthResponse> {
        let mut call = Call::json(&self.0, Method::GET, "/v1/healthz/iam", &[]).public();
        call.set_header("x-health-key", x_health_key);
        call
    }

    /// `GET /v1/healthz/mailer` - saúde do módulo `mailer` (api).
    ///
    /// Exige o header `X-Health-Key`: sem ele a resposta é `404` opaco.
    ///
    /// Rota: `GET /v1/healthz/mailer` (pública)
    #[inline]
    pub fn healthz_mailer(&self, x_health_key: &str) -> Call<HealthResponse> {
        let mut call = Call::json(&self.0, Method::GET, "/v1/healthz/mailer", &[]).public();
        call.set_header("x-health-key", x_health_key);
        call
    }

    /// `GET /v1/healthz/marketplace` - saúde do módulo `marketplace`.
    ///
    /// Exige o header `X-Health-Key`: sem ele a resposta é `404` opaco. ⚠️ Cobre o webhook ANÔNIMO: um `marketplace` morto não
    /// aparece como erro no produto, aparece como estoque errado no Mercado Livre
    /// dias depois, porque o provider desliga a notificação de quem não responde.
    ///
    /// Rota: `GET /v1/healthz/marketplace` (pública)
    #[inline]
    pub fn healthz_marketplace(&self, x_health_key: &str) -> Call<HealthResponse> {
        let mut call = Call::json(&self.0, Method::GET, "/v1/healthz/marketplace", &[]).public();
        call.set_header("x-health-key", x_health_key);
        call
    }

    /// `GET /v1/healthz/notify` - saúde do módulo `notify` (central in-app).
    ///
    /// Rota: `GET /v1/healthz/notify` (pública)
    #[inline]
    pub fn healthz_notify(&self, x_health_key: &str) -> Call<HealthResponse> {
        let mut call = Call::json(&self.0, Method::GET, "/v1/healthz/notify", &[]).public();
        call.set_header("x-health-key", x_health_key);
        call
    }

    /// `GET /v1/healthz/pay` - saúde do módulo `pay`.
    ///
    /// Exige o header `X-Health-Key`: sem ele a resposta é `404` opaco.
    ///
    /// Rota: `GET /v1/healthz/pay` (pública)
    #[inline]
    pub fn healthz_pay(&self, x_health_key: &str) -> Call<HealthResponse> {
        let mut call = Call::json(&self.0, Method::GET, "/v1/healthz/pay", &[]).public();
        call.set_header("x-health-key", x_health_key);
        call
    }

    /// `GET /v1/healthz/reports` - saúde do módulo `reports` (api).
    ///
    /// Exige o header `X-Health-Key`: sem ele a resposta é `404` opaco.
    ///
    /// Rota: `GET /v1/healthz/reports` (pública)
    #[inline]
    pub fn healthz_reports(&self, x_health_key: &str) -> Call<HealthResponse> {
        let mut call = Call::json(&self.0, Method::GET, "/v1/healthz/reports", &[]).public();
        call.set_header("x-health-key", x_health_key);
        call
    }

    /// `GET /v1/healthz/scheduler` - saúde do módulo `scheduler`.
    ///
    /// Exige o header `X-Health-Key`: sem ele a resposta é `404` opaco.
    ///
    /// Rota: `GET /v1/healthz/scheduler` (pública)
    #[inline]
    pub fn healthz_scheduler(&self, x_health_key: &str) -> Call<HealthResponse> {
        let mut call = Call::json(&self.0, Method::GET, "/v1/healthz/scheduler", &[]).public();
        call.set_header("x-health-key", x_health_key);
        call
    }

    /// `GET /v1/healthz/shipping` - saúde do módulo `shipping`.
    ///
    /// Exige o header `X-Health-Key`: sem ele a resposta é `404` opaco.
    /// ⚠️ Um `shipping` morto não aparece como erro no produto: aparece como
    /// carrinho sem opção de frete, que o comprador lê como "não entregam aqui" e
    /// abandona sem reclamar com ninguém.
    ///
    /// Rota: `GET /v1/healthz/shipping` (pública)
    #[inline]
    pub fn healthz_shipping(&self, x_health_key: &str) -> Call<HealthResponse> {
        let mut call = Call::json(&self.0, Method::GET, "/v1/healthz/shipping", &[]).public();
        call.set_header("x-health-key", x_health_key);
        call
    }

    /// `GET /v1/healthz/social` - saúde do módulo `social_media`.
    ///
    /// Exige o header `X-Health-Key`: sem ele a resposta é `404` opaco. ⚠️ Um `social_media` morto não aparece como erro no produto:
    /// aparece como cliente do nosso cliente que escreveu no WhatsApp e nunca foi
    /// respondido, porque o inbox parou de receber e ninguém do lado de dentro tem
    /// motivo para olhar.
    ///
    /// Rota: `GET /v1/healthz/social` (pública)
    #[inline]
    pub fn healthz_social(&self, x_health_key: &str) -> Call<HealthResponse> {
        let mut call = Call::json(&self.0, Method::GET, "/v1/healthz/social", &[]).public();
        call.set_header("x-health-key", x_health_key);
        call
    }

    /// `GET /v1/healthz/stock` - saúde do módulo `stock`.
    ///
    /// Exige o header `X-Health-Key`, e **não** é gated por entitlement
    /// pelo mesmo motivo do catálogo.
    ///
    /// ⚠️ Esta rota não é cosmética. O `cargo watch` é o PID 1 do container de dev e
    /// **sobrevive ao binário que supervisiona**: o serviço morre e o `podman ps`
    /// segue mostrando `Up`. Foi exatamente assim que o `scheduler` ficou morto
    /// em todo boot sem ninguém ver, até ganhar a rota dele.
    ///
    /// Rota: `GET /v1/healthz/stock` (pública)
    #[inline]
    pub fn healthz_stock(&self, x_health_key: &str) -> Call<HealthResponse> {
        let mut call = Call::json(&self.0, Method::GET, "/v1/healthz/stock", &[]).public();
        call.set_header("x-health-key", x_health_key);
        call
    }
}
