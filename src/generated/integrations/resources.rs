//! Rotas do módulo `integrations`.
// Gerado por scripts/generate.ts. Não edite.

use super::ops;
use super::{
    AiChainDto, AiConsentDto, AiModelOptionDto, AiModelOptionsDto, AiProvidersDto, AiPurposeDto,
    AiPurposeOptionsDto, AllowedAiModelsBody, ChooseAiModelBody, IntegrationCatalogDto,
    SetAiChainBody,
};
use crate::{Call, Ferrazio};
use reqwest::Method;

/// Rotas de `integrations`. Acesso: `fz.integrations()`.
#[derive(Debug, Clone)]
pub struct Integrations(pub(crate) Ferrazio);

impl Integrations {
    /// Rotas de `integrations.ai`.
    pub fn ai(&self) -> Ai {
        Ai(self.0.clone())
    }

    /// Catálogo de provedores da central de integrações.
    ///
    /// Cada provedor que as fontes declaram, como se conecta, se está configurado
    /// neste ambiente e o módulo que exige.
    ///
    /// Rota: `GET /v1/integrations/catalog`
    #[inline]
    pub fn get_catalog(&self) -> Call<IntegrationCatalogDto> {
        Call::json(&self.0, Method::GET, "/v1/integrations/catalog", &[])
    }

    /// Conexões da organização que pedem atenção.
    ///
    /// Só as que pedem uma ação (reautorizar, certificado a vencer, falhando,
    /// recusada, entregas mortas), a mais antiga primeiro.
    ///
    /// Rota: `GET /v1/integrations/attention`
    #[inline]
    pub fn list_attention(&self) -> ops::ListAttention {
        ops::ListAttention(Call::json(
            &self.0,
            Method::GET,
            "/v1/integrations/attention",
            &[],
        ))
    }

    /// As conexões da organização em todas as fontes.
    ///
    /// Fonte que falha não derruba a lista: as conexões dela voltam com
    /// `stale = true` e o `sources` diz qual falhou. As desconectadas ficam de
    /// fora, a não ser com `include_disconnected=true`.
    ///
    /// Rota: `GET /v1/integrations/connections`
    #[inline]
    pub fn list_connections(&self) -> ops::ListConnections {
        ops::ListConnections(Call::json(
            &self.0,
            Method::GET,
            "/v1/integrations/connections",
            &[],
        ))
    }
}

/// Rotas de `integrations.ai`. Acesso: `fz.integrations().ai()`.
#[derive(Debug, Clone)]
pub struct Ai(pub(crate) Ferrazio);

impl Ai {
    /// `POST /v1/integrations/ai/consent` - aceita a I.A. pela organização.
    ///
    /// Um aceite vale para todos os modelos, os da Ferrazio e os externos. Só o
    /// dono ou um administrador aceita (`ai_consent.manage`); aceitar de novo
    /// renova a data e quem aceitou.
    ///
    /// Rota: `POST /v1/integrations/ai/consent`
    #[inline]
    pub fn accept_ai(&self) -> Call<AiConsentDto> {
        Call::json(&self.0, Method::POST, "/v1/integrations/ai/consent", &[])
    }

    /// `PUT /v1/integrations/ai/models/{purpose}` - escolhe o modelo de um uso.
    ///
    /// Escolher não é aceitar: o uso com dado do cliente só roda com o aceite
    /// único (`POST /v1/integrations/ai/consent`), conferido na hora de chamar o
    /// modelo. Escolha que deixa de valer (modelo desligado) cai para o padrão da
    /// Ferrazio, sem erro.
    ///
    /// - `purpose`: O uso
    ///
    /// Rota: `PUT /v1/integrations/ai/models/{purpose}`
    #[inline]
    pub fn choose_ai_model(
        &self,
        purpose: AiPurposeDto,
        body: &ChooseAiModelBody,
    ) -> Call<AiModelOptionDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/integrations/ai/models/{purpose}",
            &[&purpose],
        );
        call.set_json(body);
        call
    }

    /// `GET /v1/integrations/ai/chain` - a cadeia de reserva de um uso.
    ///
    /// Devolve a cadeia salva (`model_ids`, quem montou e quando) e a que vale de
    /// fato (`effective`): o que a rota tenta, em ordem, com o preço e a origem de
    /// cada degrau (`agent`, `organization`, `choice`, `default`, `automatic`).
    /// Com `agent_id` (só `attendance`), a cadeia do agente do Chat I.A.
    ///
    /// Rota: `GET /v1/integrations/ai/chain`
    #[inline]
    pub fn get_ai_chain(&self, purpose: AiPurposeDto) -> ops::AiGetAiChain {
        let mut call = Call::json(&self.0, Method::GET, "/v1/integrations/ai/chain", &[]);
        call.set_query("purpose", &purpose);
        ops::AiGetAiChain(call)
    }

    /// `GET /v1/integrations/ai/consent` - o aceite único da I.A.
    ///
    /// Um aceite da organização vale para todo modelo, da Ferrazio e de fora.
    /// Sem ele, as rotas de atendimento, agentes, chat e classificação de lead
    /// recusam com 412 `ai_consent_required`; a FIA responde sempre.
    ///
    /// Rota: `GET /v1/integrations/ai/consent`
    #[inline]
    pub fn get_ai_consent(&self) -> Call<AiConsentDto> {
        Call::json(&self.0, Method::GET, "/v1/integrations/ai/consent", &[])
    }

    /// `GET /v1/integrations/ai/models` - os modelos de I.A. de cada uso.
    ///
    /// Só entra modelo com preço; o preço é calculado pelo `ia`.
    ///
    /// Rota: `GET /v1/integrations/ai/models`
    #[inline]
    pub fn list_ai_model_options(&self) -> Call<AiModelOptionsDto> {
        Call::json(&self.0, Method::GET, "/v1/integrations/ai/models", &[])
    }

    /// `GET /v1/integrations/ai/providers` - os provedores e o aceite.
    ///
    /// Os provedores habilitados do catálogo, com o nome, se é externo e o aceite
    /// da organização. Nunca leva chave nem base.
    ///
    /// Rota: `GET /v1/integrations/ai/providers`
    #[inline]
    pub fn list_ai_providers(&self) -> Call<AiProvidersDto> {
        Call::json(&self.0, Method::GET, "/v1/integrations/ai/providers", &[])
    }

    /// `PUT /v1/integrations/ai/chain` - troca a cadeia de reserva de um uso.
    ///
    /// Cada modelo é tentado uma vez, na ordem, dentro do prazo do turno; o
    /// padrão proprietário da Ferrazio fecha a cadeia sempre.
    ///
    /// Rota: `PUT /v1/integrations/ai/chain`
    #[inline]
    pub fn put_ai_chain(&self, body: &SetAiChainBody) -> Call<AiChainDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/integrations/ai/chain", &[]);
        call.set_json(body);
        call
    }

    /// `PUT /v1/integrations/ai/models/{purpose}/allowed` - os modelos permitidos num uso.
    ///
    /// Lista vazia permite todos. O modelo da Ferrazio que é o padrão do uso
    /// vale sempre. O que já estava escolhido e saiu da lista deixa de valer na
    /// hora.
    ///
    /// - `purpose`: O uso
    ///
    /// Rota: `PUT /v1/integrations/ai/models/{purpose}/allowed`
    #[inline]
    pub fn put_allowed_ai_models(
        &self,
        purpose: AiPurposeDto,
        body: &AllowedAiModelsBody,
    ) -> Call<AiPurposeOptionsDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/integrations/ai/models/{purpose}/allowed",
            &[&purpose],
        );
        call.set_json(body);
        call
    }

    /// `DELETE /v1/integrations/ai/consent` - revoga o aceite único.
    ///
    /// Atendimento, agentes, chat e classificação de lead param na hora com 412
    /// `ai_consent_required`; a FIA segue respondendo. As escolhas de modelo ficam
    /// guardadas para um novo aceite.
    ///
    /// Rota: `DELETE /v1/integrations/ai/consent`
    #[inline]
    pub fn revoke_ai(&self) -> Call<AiConsentDto> {
        Call::json(&self.0, Method::DELETE, "/v1/integrations/ai/consent", &[])
    }
}
