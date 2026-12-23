//! Rotas do módulo `marketing`.
// Gerado por scripts/generate.ts. Não edite.

use super::ops;
use super::{
    LeadPackPurchaseResponseDto, MarketingAd, MarketingAddToBlocklistBody,
    MarketingAddToBlocklistResult, MarketingAdvertiser, MarketingAdvertiserDetail,
    MarketingBlockLeads, MarketingBulkUpdateLeads, MarketingBulkUpdateLeadsResult,
    MarketingCampaign, MarketingCampaignClassifier, MarketingCampaignConfig,
    MarketingCampaignCostBody, MarketingCampaignCostImportBody, MarketingCampaignCostImportResult,
    MarketingClassificationEstimate, MarketingClassificationEstimateBody,
    MarketingClassificationRun, MarketingClassificationRunBody, MarketingClassifierBody,
    MarketingCostMetrics, MarketingCreateIntelTerm, MarketingDataSubjectBody,
    MarketingDataSubjectSummary, MarketingDecideCandidatesBody, MarketingDecideCandidatesResult,
    MarketingDistribution, MarketingDistributionInput, MarketingDuplicateList,
    MarketingEnrollLeadsBody, MarketingEnrollResult, MarketingEnrollment,
    MarketingEraseDataSubjectBody, MarketingEraseDataSubjectResult, MarketingFunnel,
    MarketingFunnelCard, MarketingFunnelCards, MarketingFunnelInput, MarketingFunnelRename,
    MarketingFunnels, MarketingImportLeadsBody, MarketingImportReport, MarketingInstagramAreas,
    MarketingInstagramCapture, MarketingInstagramCaptureDetail, MarketingInstagramCaptureRequest,
    MarketingInstagramCaptureSeedsRequest, MarketingInstagramCaptureSeedsResult,
    MarketingInstagramCaptureTerms, MarketingInstagramGrant, MarketingInstagramGrantRequest,
    MarketingInstagramLineage, MarketingInstagramPurchaseRequest, MarketingInstagramSeeds,
    MarketingInstagramSeedsResult, MarketingIntelProfile, MarketingIntelTerm, MarketingIntelTerms,
    MarketingLandingPage, MarketingLead, MarketingLeadCardInput, MarketingLeadFacets,
    MarketingLeadForm, MarketingLeadFormConfig, MarketingLeadFormSubmissions, MarketingLeadInput,
    MarketingLeadInteraction, MarketingLeadNote, MarketingLeadPack, MarketingLeadPackQueue,
    MarketingLeadPairBody, MarketingLegitimateInterest, MarketingLegitimateInterestInput,
    MarketingLossReasons, MarketingLossReasonsInput, MarketingMarkAd, MarketingMarkAdvertiser,
    MarketingMergeReport, MarketingNiches, MarketingPackCredits, MarketingPreview,
    MarketingPreviewBody, MarketingPrioritizeNiche, MarketingPrivacy, MarketingPrivacyInput,
    MarketingPublicLeadForm, MarketingPublicLeadFormSubmission, MarketingRedeemPackCredits,
    MarketingRedeemedPacks, MarketingResolveNiche, MarketingResolvedNiche, MarketingScoringModel,
    MarketingScoringModelInput, MarketingStageInput, MarketingStageOrder, MarketingUpdateIntelTerm,
};
use crate::{Call, Ferrazio, RawResponse};
use chrono::{DateTime, Utc};
use reqwest::Method;
use serde_json::Value;

/// Rotas de `marketing`. Acesso: `fz.marketing()`.
#[derive(Debug, Clone)]
pub struct Marketing(pub(crate) Ferrazio);

impl Marketing {
    /// Rotas de `marketing.blocklist`.
    pub fn blocklist(&self) -> Blocklist {
        Blocklist(self.0.clone())
    }

    /// Rotas de `marketing.campaigns`.
    pub fn campaigns(&self) -> Campaigns {
        Campaigns(self.0.clone())
    }

    /// Rotas de `marketing.instagram`.
    pub fn instagram(&self) -> Instagram {
        Instagram(self.0.clone())
    }

    /// Rotas de `marketing.intel`.
    pub fn intel(&self) -> Intel {
        Intel(self.0.clone())
    }

    /// Rotas de `marketing.lead_packs`.
    pub fn lead_packs(&self) -> LeadPacks {
        LeadPacks(self.0.clone())
    }

    /// Rotas de `marketing.leads`.
    pub fn leads(&self) -> Leads {
        Leads(self.0.clone())
    }
}

/// Rotas de `marketing.blocklist`. Acesso: `fz.marketing().blocklist()`.
#[derive(Debug, Clone)]
pub struct Blocklist(pub(crate) Ferrazio);

impl Blocklist {
    /// `POST /v1/marketing/blocklist` - bloqueia identificadores.
    ///
    /// ⚠️ A chave é o IDENTIFICADOR, não o lead: reimportar o lead não ressuscita
    /// quem foi bloqueado. Bloquear para as inscrições em curso do identificador.
    ///
    /// Rota: `POST /v1/marketing/blocklist`
    #[inline]
    pub fn add_to_blocklist(
        &self,
        body: &MarketingAddToBlocklistBody,
    ) -> Call<MarketingAddToBlocklistResult> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/marketing/blocklist", &[]);
        call.set_json(body);
        call
    }

    /// `GET /v1/marketing/blocklist` - lista o bloqueio (keyset).
    ///
    /// Filtra por texto no identificador e pelo tipo (`phone`, `instagram`, `email`).
    ///
    /// Rota: `GET /v1/marketing/blocklist`
    #[inline]
    pub fn list_blocklist(&self) -> ops::BlocklistListBlocklist {
        ops::BlocklistListBlocklist(Call::json(
            &self.0,
            Method::GET,
            "/v1/marketing/blocklist",
            &[],
        ))
    }

    /// `DELETE /v1/marketing/blocklist/{id}` - tira da lista.
    ///
    /// ⚠️ NÃO reinscreve ninguém: voltar a receber pede nova inscrição, por decisão
    /// explícita de quem opera.
    ///
    /// - `id`: ID da entrada do bloqueio
    ///
    /// Rota: `DELETE /v1/marketing/blocklist/{id}`
    #[inline]
    pub fn remove_from_blocklist(&self, id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/marketing/blocklist/{id}",
            &[&id],
        )
    }
}

/// Rotas de `marketing.campaigns`. Acesso: `fz.marketing().campaigns()`.
#[derive(Debug, Clone)]
pub struct Campaigns(pub(crate) Ferrazio);

impl Campaigns {
    /// `POST /v1/marketing/campaigns/{id}/classification-runs/{run_id}/cancel` - cancela.
    ///
    /// O lote em andamento devolve a reserva; o que já foi julgado fica.
    ///
    /// - `id`: ID da campanha (Snowflake)
    /// - `run_id`: ID da rodada (Snowflake)
    ///
    /// Rota: `POST /v1/marketing/campaigns/{id}/classification-runs/{run_id}/cancel`
    #[inline]
    pub fn cancel_classification_run(
        &self,
        id: &str,
        run_id: &str,
    ) -> Call<MarketingClassificationRun> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/marketing/campaigns/{id}/classification-runs/{run_id}/cancel",
            &[&id, &run_id],
        )
    }

    /// `POST /v1/marketing/campaigns` - cria em `draft`.
    ///
    /// As conexões são conferidas no Social pelo serviço (existem no escopo e são
    /// de WhatsApp).
    ///
    /// Rota: `POST /v1/marketing/campaigns`
    #[inline]
    pub fn create_campaign(&self, body: &MarketingCampaignConfig) -> Call<MarketingCampaign> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/marketing/campaigns", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/marketing/campaigns/{id}/candidates/decide` - a decisão à mão.
    ///
    /// Aceitar vira inscrição (respeitando bloqueio e telefone); recusar encerra a
    /// inscrição ativa, e o que já foi enviado fica. Vale sobre a decisão da I.A.
    ///
    /// - `id`: ID da campanha (Snowflake)
    ///
    /// Rota: `POST /v1/marketing/campaigns/{id}/candidates/decide`
    #[inline]
    pub fn decide_candidates(
        &self,
        id: &str,
        body: &MarketingDecideCandidatesBody,
    ) -> Call<MarketingDecideCandidatesResult> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/marketing/campaigns/{id}/candidates/decide",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `DELETE /v1/marketing/campaigns/{id}` - apaga uma campanha que nunca rodou.
    ///
    /// Só rascunho sem envio: campanha que já rodou é encerrada, não apagada, para
    /// os envios feitos continuarem com dono.
    ///
    /// - `id`: ID da campanha (Snowflake)
    ///
    /// Rota: `DELETE /v1/marketing/campaigns/{id}`
    #[inline]
    pub fn delete_campaign(&self, id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/marketing/campaigns/{id}",
            &[&id],
        )
    }

    /// `DELETE /v1/marketing/campaigns/{id}/classifier` - tira o classificador.
    ///
    /// O lead novo volta a entrar direto como inscrição.
    ///
    /// - `id`: ID da campanha (Snowflake)
    ///
    /// Rota: `DELETE /v1/marketing/campaigns/{id}/classifier`
    #[inline]
    pub fn delete_campaign_classifier(&self, id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/marketing/campaigns/{id}/classifier",
            &[&id],
        )
    }

    /// `POST /v1/marketing/campaigns/{id}/enroll` - inscreve o público do filtro.
    ///
    /// Idempotente por (campanha, lead): quem já está inscrito é contado em
    /// `already_enrolled`, nunca inscrito duas vezes.
    ///
    /// - `id`: ID da campanha (Snowflake)
    ///
    /// Rota: `POST /v1/marketing/campaigns/{id}/enroll`
    #[inline]
    pub fn enroll_leads(
        &self,
        id: &str,
        body: &MarketingEnrollLeadsBody,
    ) -> Call<MarketingEnrollResult> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/marketing/campaigns/{id}/enroll",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/marketing/campaigns/{id}/classification-runs/estimate` - a conta.
    ///
    /// Quantos candidatos o escopo pega, os tokens e o valor. Só lê: nada é
    /// reservado nem cobrado. `price_defined = false` quando o preço ainda não
    /// existe, e o pedido da rodada é recusado com 412.
    ///
    /// - `id`: ID da campanha (Snowflake)
    ///
    /// Rota: `POST /v1/marketing/campaigns/{id}/classification-runs/estimate`
    #[inline]
    pub fn estimate_classification(
        &self,
        id: &str,
        body: &MarketingClassificationEstimateBody,
    ) -> Call<MarketingClassificationEstimate> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/marketing/campaigns/{id}/classification-runs/estimate",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/marketing/campaigns/{id}/finish` - encerra.
    ///
    /// ⚠️ Irreversível: as inscrições ativas viram `stopped`.
    ///
    /// - `id`: ID da campanha (Snowflake)
    ///
    /// Rota: `POST /v1/marketing/campaigns/{id}/finish`
    #[inline]
    pub fn finish_campaign(&self, id: &str) -> Call<MarketingCampaign> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/marketing/campaigns/{id}/finish",
            &[&id],
        )
    }

    /// `GET /v1/marketing/campaigns/{id}` - uma campanha.
    ///
    /// Configuração, situação e os números (inscritos, enviados, recusados).
    ///
    /// - `id`: ID da campanha (Snowflake)
    ///
    /// Rota: `GET /v1/marketing/campaigns/{id}`
    #[inline]
    pub fn get_campaign(&self, id: &str) -> Call<MarketingCampaign> {
        Call::json(&self.0, Method::GET, "/v1/marketing/campaigns/{id}", &[&id])
    }

    /// `GET /v1/marketing/campaigns/{id}/classifier` - o classificador.
    ///
    /// O prompt da organização, as saídas pedidas (`temperature`, `area`, `fit`,
    /// `next_action`), o corte `min_fit` e a `version`, que o `PUT` devolve em
    /// `expected_version`. Campanha sem classificador responde 404.
    ///
    /// - `id`: ID da campanha (Snowflake)
    ///
    /// Rota: `GET /v1/marketing/campaigns/{id}/classifier`
    #[inline]
    pub fn get_campaign_classifier(&self, id: &str) -> Call<MarketingCampaignClassifier> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/marketing/campaigns/{id}/classifier",
            &[&id],
        )
    }

    /// `GET /v1/marketing/campaigns/{id}/classification-runs/{run_id}` - uma rodada.
    ///
    /// O estado de agora: quantos já foram julgados, aceitos e recusados, o que
    /// foi gasto e por que parou, quando parou.
    ///
    /// - `id`: ID da campanha (Snowflake)
    /// - `run_id`: ID da rodada (Snowflake)
    ///
    /// Rota: `GET /v1/marketing/campaigns/{id}/classification-runs/{run_id}`
    #[inline]
    pub fn get_classification_run(
        &self,
        id: &str,
        run_id: &str,
    ) -> Call<MarketingClassificationRun> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/marketing/campaigns/{id}/classification-runs/{run_id}",
            &[&id, &run_id],
        )
    }

    /// `GET /v1/marketing/campaigns` - lista as campanhas (keyset).
    ///
    /// Filtra por situação, repetindo `status` na query.
    ///
    /// Rota: `GET /v1/marketing/campaigns`
    #[inline]
    pub fn list_campaigns(&self) -> ops::CampaignsListCampaigns {
        ops::CampaignsListCampaigns(Call::json(
            &self.0,
            Method::GET,
            "/v1/marketing/campaigns",
            &[],
        ))
    }

    /// `GET /v1/marketing/campaigns/{id}/candidates` - os candidatos da triagem.
    ///
    /// Com classificador, o lead que entra na campanha vira candidato `pending`, e só
    /// o `accepted` vira inscrição. Cada candidato traz o veredito corrente da I.A.
    /// para a decisão à mão.
    ///
    /// - `id`: ID da campanha (Snowflake)
    ///
    /// Rota: `GET /v1/marketing/campaigns/{id}/candidates`
    #[inline]
    pub fn list_candidates(&self, id: &str) -> ops::CampaignsListCandidates {
        ops::CampaignsListCandidates(Call::json(
            &self.0,
            Method::GET,
            "/v1/marketing/campaigns/{id}/candidates",
            &[&id],
        ))
    }

    /// `GET /v1/marketing/campaigns/{id}/classification-runs` - o histórico.
    ///
    /// As rodadas da campanha, da mais nova para a mais velha, com o progresso,
    /// os contadores e o gasto de cada uma.
    ///
    /// - `id`: ID da campanha (Snowflake)
    ///
    /// Rota: `GET /v1/marketing/campaigns/{id}/classification-runs`
    #[inline]
    pub fn list_classification_runs(&self, id: &str) -> ops::CampaignsListClassificationRuns {
        ops::CampaignsListClassificationRuns(Call::json(
            &self.0,
            Method::GET,
            "/v1/marketing/campaigns/{id}/classification-runs",
            &[&id],
        ))
    }

    /// `GET /v1/marketing/campaigns/{id}/enrollments` - os leads da campanha.
    ///
    /// Cada inscrição traz o passo seguinte, quando ele sai e a conexão fixada.
    ///
    /// - `id`: ID da campanha (Snowflake)
    ///
    /// Rota: `GET /v1/marketing/campaigns/{id}/enrollments`
    #[inline]
    pub fn list_enrollments(&self, id: &str) -> ops::CampaignsListEnrollments {
        ops::CampaignsListEnrollments(Call::json(
            &self.0,
            Method::GET,
            "/v1/marketing/campaigns/{id}/enrollments",
            &[&id],
        ))
    }

    /// `GET /v1/marketing/campaigns/{id}/touches` - os envios da campanha.
    ///
    /// Do mais novo para o mais antigo, com o texto que saiu e o motivo da recusa.
    ///
    /// - `id`: ID da campanha (Snowflake)
    ///
    /// Rota: `GET /v1/marketing/campaigns/{id}/touches`
    #[inline]
    pub fn list_touches(&self, id: &str) -> ops::CampaignsListTouches {
        ops::CampaignsListTouches(Call::json(
            &self.0,
            Method::GET,
            "/v1/marketing/campaigns/{id}/touches",
            &[&id],
        ))
    }

    /// `POST /v1/marketing/campaigns/{id}/pause` - `running` → `paused`.
    ///
    /// O que já foi reivindicado termina; nada novo sai.
    ///
    /// - `id`: ID da campanha (Snowflake)
    ///
    /// Rota: `POST /v1/marketing/campaigns/{id}/pause`
    #[inline]
    pub fn pause_campaign(&self, id: &str) -> Call<MarketingCampaign> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/marketing/campaigns/{id}/pause",
            &[&id],
        )
    }

    /// `POST /v1/marketing/preview` - renderiza um texto para um lead, sem enviar.
    ///
    /// É leitura (`marketing.campaigns.read`): o "ver como fica" da tela, enquanto o
    /// texto é escrito, e não toca em campanha gravada nenhuma.
    ///
    /// Rota: `POST /v1/marketing/preview`
    #[inline]
    pub fn preview_message(&self, body: &MarketingPreviewBody) -> Call<MarketingPreview> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/marketing/preview", &[]);
        call.set_json(body);
        call
    }

    /// `PUT /v1/marketing/campaigns/{id}/classifier` - cria ou troca.
    ///
    /// Com classificador, o lead que entra na campanha vira candidato, e só o
    /// aceito vira inscrição.
    ///
    /// - `id`: ID da campanha (Snowflake)
    ///
    /// Rota: `PUT /v1/marketing/campaigns/{id}/classifier`
    #[inline]
    pub fn put_campaign_classifier(
        &self,
        id: &str,
        body: &MarketingClassifierBody,
    ) -> Call<MarketingCampaignClassifier> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/marketing/campaigns/{id}/classifier",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/marketing/campaigns/{id}/classification-runs/{run_id}/resume` - retoma.
    ///
    /// Para a rodada pausada por falta de saldo, depois da recarga.
    ///
    /// - `id`: ID da campanha (Snowflake)
    /// - `run_id`: ID da rodada (Snowflake)
    ///
    /// Rota: `POST /v1/marketing/campaigns/{id}/classification-runs/{run_id}/resume`
    #[inline]
    pub fn resume_classification_run(
        &self,
        id: &str,
        run_id: &str,
    ) -> Call<MarketingClassificationRun> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/marketing/campaigns/{id}/classification-runs/{run_id}/resume",
            &[&id, &run_id],
        )
    }

    /// `POST /v1/marketing/campaigns/{id}/start` - `draft`/`paused` → `running`.
    ///
    /// Exige ao menos um passo e uma conexão; sem eles o serviço recusa com `412`.
    ///
    /// - `id`: ID da campanha (Snowflake)
    ///
    /// Rota: `POST /v1/marketing/campaigns/{id}/start`
    #[inline]
    pub fn start_campaign(&self, id: &str) -> Call<MarketingCampaign> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/marketing/campaigns/{id}/start",
            &[&id],
        )
    }

    /// `POST /v1/marketing/campaigns/{id}/classification-runs` - pede a rodada.
    ///
    /// A rodada entra na fila e anda em lotes conforme o modelo tem vaga. Cada
    /// lote reserva o saldo antes e acerta pelo gasto real depois.
    ///
    /// - `id`: ID da campanha (Snowflake)
    ///
    /// Rota: `POST /v1/marketing/campaigns/{id}/classification-runs`
    #[inline]
    pub fn start_classification_run(
        &self,
        id: &str,
        body: &MarketingClassificationRunBody,
    ) -> Call<MarketingClassificationRun> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/marketing/campaigns/{id}/classification-runs",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/marketing/campaigns/{id}/enrollments/{enrollment_id}/stop` - para um lead.
    ///
    /// Encerra a cadência daquele lead nesta campanha; as outras campanhas dele
    /// seguem.
    ///
    /// - `id`: ID da campanha (Snowflake)
    /// - `enrollment_id`: ID da inscricao (Snowflake)
    ///
    /// Rota: `POST /v1/marketing/campaigns/{id}/enrollments/{enrollment_id}/stop`
    #[inline]
    pub fn stop_enrollment(&self, id: &str, enrollment_id: &str) -> Call<MarketingEnrollment> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/marketing/campaigns/{id}/enrollments/{enrollment_id}/stop",
            &[&id, &enrollment_id],
        )
    }

    /// `PUT /v1/marketing/campaigns/{id}` - substitui a configuração.
    ///
    /// ⚠️ Só em `draft` ou `paused`: mudar passo com a campanha rodando mudaria a
    /// mensagem no meio da cadência de quem já está nela.
    ///
    /// - `id`: ID da campanha (Snowflake)
    ///
    /// Rota: `PUT /v1/marketing/campaigns/{id}`
    #[inline]
    pub fn update_campaign(
        &self,
        id: &str,
        body: &MarketingCampaignConfig,
    ) -> Call<MarketingCampaign> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/marketing/campaigns/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `marketing.instagram`. Acesso: `fz.marketing().instagram()`.
#[derive(Debug, Clone)]
pub struct Instagram(pub(crate) Ferrazio);

impl Instagram {
    /// `POST /v1/marketing/instagram/captures/{id}/seeds` - mais raízes.
    ///
    /// Devolve quantas entraram, quantas já estavam e quantas eram inválidas. A
    /// captação que tinha parado por falta de rede, com tempo sobrando, volta a
    /// procurar; parada por outro motivo é `412`.
    ///
    /// - `id`: Id da captacao
    ///
    /// Rota: `POST /v1/marketing/instagram/captures/{id}/seeds`
    #[inline]
    pub fn add_instagram_capture_seeds(
        &self,
        id: &str,
        body: &MarketingInstagramCaptureSeedsRequest,
    ) -> Call<MarketingInstagramCaptureSeedsResult> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/marketing/instagram/captures/{id}/seeds",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/marketing/instagram/seeds` - começa a captação por perfis.
    ///
    /// A semente é lida antes de tudo, e as listas dela (seguidos e seguidores)
    /// entram logo depois.
    ///
    /// Rota: `POST /v1/marketing/instagram/seeds`
    #[inline]
    pub fn add_instagram_seeds(
        &self,
        body: &MarketingInstagramSeeds,
    ) -> Call<MarketingInstagramSeedsResult> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/marketing/instagram/seeds", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/marketing/instagram/captures/{id}/cancel` - encerra de vez.
    ///
    /// Sem devolução: o pacote pago fica pago, e os leads que já entraram ficam.
    /// A captação ainda cobrando o pacote para sem cobrar.
    ///
    /// - `id`: Id da captacao
    ///
    /// Rota: `POST /v1/marketing/instagram/captures/{id}/cancel`
    #[inline]
    pub fn cancel_instagram_capture(&self, id: &str) -> Call<MarketingInstagramCapture> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/marketing/instagram/captures/{id}/cancel",
            &[&id],
        )
    }

    /// `POST /v1/marketing/instagram/captures` - compra o pacote (ou o
    /// personalizado, pelo orçamento) e começa.
    ///
    /// 🚨 Gasta saldo pré-pago: o preço inteiro, numa cobrança só e sem
    /// devolução. A captação roda até achar os leads comprados ou até o tempo
    /// acabar. Saldo que não paga é `412 capture_no_balance`; organização sem o
    /// Instagram conectado é `412 instagram_account_required`.
    ///
    /// Rota: `POST /v1/marketing/instagram/captures`
    #[inline]
    pub fn create_instagram_capture(
        &self,
        body: &MarketingInstagramCaptureRequest,
    ) -> ops::InstagramCreateInstagramCapture {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/marketing/instagram/captures",
            &[],
        );
        call.set_json(body);
        ops::InstagramCreateInstagramCapture(call)
    }

    /// `GET /v1/marketing/instagram/activity` - a captação andando.
    ///
    /// O ritmo de leitura (última hora e últimas 24 horas), os jobs abertos e os que
    /// falharam, a fila a ler por origem, as listas sendo lidas, as sementes e os
    /// perfis lidos por último. Outro tenant que não a casa recebe 404.
    ///
    /// Rota: `GET /v1/marketing/instagram/activity`
    #[inline]
    pub fn get_instagram_activity(&self) -> ops::InstagramGetInstagramActivity {
        ops::InstagramGetInstagramActivity(Call::json(
            &self.0,
            Method::GET,
            "/v1/marketing/instagram/activity",
            &[],
        ))
    }

    /// `GET /v1/marketing/instagram/captures/{id}` - a captação com os números.
    ///
    /// Camadas da árvore, rendimento por raiz, resultados, os tipos de perfil que
    /// casaram com o critério, o funil e os últimos leads. De outra organização é
    /// `404`.
    ///
    /// - `id`: Id da captacao
    ///
    /// Rota: `GET /v1/marketing/instagram/captures/{id}`
    #[inline]
    pub fn get_instagram_capture(&self, id: &str) -> Call<MarketingInstagramCaptureDetail> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/marketing/instagram/captures/{id}",
            &[&id],
        )
    }

    /// `GET /v1/marketing/instagram/captures/terms` - os termos de agora para
    /// criar uma captação.
    ///
    /// Os três pacotes (leads, tempo máximo e o preço que a captação nova paga),
    /// os preços e as faixas do personalizado, as faixas de raízes e de critério
    /// e, para quem tem
    /// `billing.invoices.read`, o saldo e se ele cobre cada pacote. A tela só lê
    /// e exibe. `412` quando o preço ainda não foi definido.
    ///
    /// Rota: `GET /v1/marketing/instagram/captures/terms`
    #[inline]
    pub fn get_instagram_capture_terms(&self) -> Call<MarketingInstagramCaptureTerms> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/marketing/instagram/captures/terms",
            &[],
        )
    }

    /// `GET /v1/marketing/instagram/profiles/{username}` - de onde veio um perfil.
    ///
    /// A cadeia da semente até o perfil e os perfis que ele trouxe (qualificados
    /// primeiro, até 50), com as contagens. O telefone não sai: só `has_phone`.
    ///
    /// - `username`: O @, sem a arroba
    ///
    /// Rota: `GET /v1/marketing/instagram/profiles/{username}`
    #[inline]
    pub fn get_instagram_lineage(&self, username: &str) -> Call<MarketingInstagramLineage> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/marketing/instagram/profiles/{username}",
            &[&username],
        )
    }

    /// `GET /v1/marketing/instagram/purchases/{purchase_id}` - estado da compra.
    ///
    /// ⚠️ **Não é só leitura**: se a cobrança pagou, a entrega é pedida antes de
    /// esta chamada responder. O efeito é idempotente.
    ///
    /// - `purchase_id`: Id da compra devolvido pela rota de compra
    ///
    /// Rota: `GET /v1/marketing/instagram/purchases/{purchase_id}`
    #[inline]
    pub fn get_instagram_purchase(&self, purchase_id: &str) -> Call<LeadPackPurchaseResponseDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/marketing/instagram/purchases/{purchase_id}",
            &[&purchase_id],
        )
    }

    /// `GET /v1/marketing/instagram/stats` - os números da captação.
    ///
    /// A fila de perfis (a ler, lida, desistida), a base (prováveis profissionais,
    /// confirmados, qualificados, descartados) e os mais citados, opcionalmente só
    /// de uma área. A base é comum e só a casa opera: outro tenant recebe 404.
    ///
    /// Rota: `GET /v1/marketing/instagram/stats`
    #[inline]
    pub fn get_instagram_stats(&self) -> ops::InstagramGetInstagramStats {
        ops::InstagramGetInstagramStats(Call::json(
            &self.0,
            Method::GET,
            "/v1/marketing/instagram/stats",
            &[],
        ))
    }

    /// `POST /v1/marketing/instagram/grants` - pede perfis como leads.
    ///
    /// Entrega o que a base já tem em lotes e o resto conforme a coleta qualifica.
    ///
    /// Rota: `POST /v1/marketing/instagram/grants`
    #[inline]
    pub fn grant_instagram_profiles(
        &self,
        body: &MarketingInstagramGrantRequest,
    ) -> Call<MarketingInstagramGrant> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/marketing/instagram/grants", &[]);
        call.set_json(body);
        call
    }

    /// `GET /v1/marketing/instagram/areas` - os tipos de perfil da busca nova.
    ///
    /// Grupos (Beleza e estética, Saúde e bem-estar...) com as áreas de cada um.
    /// O slug de um grupo ou de uma área vai no campo `area` da compra. Só os
    /// nomes: quantos perfis há em cada área não sai para o cliente.
    ///
    /// Rota: `GET /v1/marketing/instagram/areas`
    #[inline]
    pub fn list_instagram_areas(&self) -> Call<MarketingInstagramAreas> {
        Call::json(&self.0, Method::GET, "/v1/marketing/instagram/areas", &[])
    }

    /// `GET /v1/marketing/instagram/captures` - as captações da organização.
    ///
    /// Da mais nova para a mais antiga, cada uma com o pacote, o critério, o
    /// tempo que falta e os números.
    ///
    /// Rota: `GET /v1/marketing/instagram/captures`
    #[inline]
    pub fn list_instagram_captures(&self) -> ops::InstagramListInstagramCaptures {
        ops::InstagramListInstagramCaptures(Call::json(
            &self.0,
            Method::GET,
            "/v1/marketing/instagram/captures",
            &[],
        ))
    }

    /// `GET /v1/marketing/instagram/grants` - os pedidos de leads da organização.
    ///
    /// Cada pedido diz quantos perfis foram pedidos e quantos já viraram lead, e
    /// a situação: `delivering`, `delivered`, `expired` (o que faltou voltou ao
    /// saldo) ou `stopped`, e se dá para parar (`can_stop`).
    ///
    /// Rota: `GET /v1/marketing/instagram/grants`
    #[inline]
    pub fn list_instagram_grants(&self) -> ops::InstagramListInstagramGrants {
        ops::InstagramListInstagramGrants(Call::json(
            &self.0,
            Method::GET,
            "/v1/marketing/instagram/grants",
            &[],
        ))
    }

    /// `GET /v1/marketing/instagram/searches` - as buscas salvas da organização.
    ///
    /// Cada busca diz quantos perfis foram comprados, quantos chegaram, quantos
    /// voltaram ao saldo, quantas compras ainda correm e até quando a busca aceita
    /// "continuar" (6 meses depois da última compra). Mais recente primeiro.
    ///
    /// Rota: `GET /v1/marketing/instagram/searches`
    #[inline]
    pub fn list_instagram_searches(&self) -> ops::InstagramListInstagramSearches {
        ops::InstagramListInstagramSearches(Call::json(
            &self.0,
            Method::GET,
            "/v1/marketing/instagram/searches",
            &[],
        ))
    }

    /// `POST /v1/marketing/instagram/purchases` - compra blocos de 200 perfis
    /// numa busca nova ou numa existente.
    ///
    /// 🚨 Cobrança **real**. Os perfis chegam em lotes conforme a busca
    /// qualifica, em até 30 dias, e cada lote entra na campanha da busca. O que faltar no prazo volta ao saldo pré-pago, R$ 0,25 por
    /// perfil.
    ///
    /// Idempotente enquanto houver compra pendente do mesmo pedido: o segundo
    /// clique devolve a MESMA compra.
    ///
    /// Rota: `POST /v1/marketing/instagram/purchases`
    #[inline]
    pub fn purchase_instagram_blocks(
        &self,
        body: &MarketingInstagramPurchaseRequest,
    ) -> ops::InstagramPurchaseInstagramBlocks {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/marketing/instagram/purchases",
            &[],
        );
        call.set_json(body);
        ops::InstagramPurchaseInstagramBlocks(call)
    }

    /// `POST /v1/marketing/instagram/grants/{id}/stop` - para a entrega.
    ///
    /// O que já virou lead fica; nada mais é entregue, e os perfis que faltavam
    /// seguem na base. Parar de novo, ou parar o que já terminou, devolve o
    /// pedido como está.
    ///
    /// - `id`: Id do pedido de leads
    ///
    /// Rota: `POST /v1/marketing/instagram/grants/{id}/stop`
    #[inline]
    pub fn stop_instagram_grant(&self, id: &str) -> Call<MarketingInstagramGrant> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/marketing/instagram/grants/{id}/stop",
            &[&id],
        )
    }
}

/// Rotas de `marketing.intel`. Acesso: `fz.marketing().intel()`.
#[derive(Debug, Clone)]
pub struct Intel(pub(crate) Ferrazio);

impl Intel {
    /// `POST /v1/marketing/intel/terms` - acompanha um termo ou uma Página.
    ///
    /// Enfileira a primeira rodada na hora.
    ///
    /// Rota: `POST /v1/marketing/intel/terms`
    #[inline]
    pub fn create_intel_term(&self, body: &MarketingCreateIntelTerm) -> Call<MarketingIntelTerm> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/marketing/intel/terms", &[]);
        call.set_json(body);
        call
    }

    /// `DELETE /v1/marketing/intel/terms/{id}` - deixa de acompanhar.
    ///
    /// Os anúncios e anunciantes já lidos continuam.
    ///
    /// - `id`: ID do termo (Snowflake)
    ///
    /// Rota: `DELETE /v1/marketing/intel/terms/{id}`
    #[inline]
    pub fn delete_intel_term(&self, id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/marketing/intel/terms/{id}",
            &[&id],
        )
    }

    /// `GET /v1/marketing/intel/media/{id}` - os bytes de uma mídia de anúncio.
    ///
    /// Cabe na memória (até 8 MiB no serviço): lida inteira, com prazo total, e
    /// devolvida com cache privado. O tipo é filtrado por `safe_media_type`.
    ///
    /// - `id`: ID da midia (o `id` de `media` no anuncio)
    ///
    /// Rota: `GET /v1/marketing/intel/media/{id}`
    #[inline]
    pub fn get_ad_media(&self, id: &str) -> Call<RawResponse> {
        Call::raw(
            &self.0,
            Method::GET,
            "/v1/marketing/intel/media/{id}",
            &[&id],
        )
    }

    /// `GET /v1/marketing/intel/advertisers/{id}` - um anunciante com os anúncios.
    ///
    /// Os anúncios vêm do mais novo para o mais antigo.
    ///
    /// - `id`: ID do anunciante (Snowflake)
    ///
    /// Rota: `GET /v1/marketing/intel/advertisers/{id}`
    #[inline]
    pub fn get_advertiser(&self, id: &str) -> Call<MarketingAdvertiserDetail> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/marketing/intel/advertisers/{id}",
            &[&id],
        )
    }

    /// `GET /v1/marketing/intel/profile` - o que a organização vende, as palavras
    /// do produto e os ângulos de venda.
    ///
    /// Organização sem perfil recebe o perfil vazio, com os ângulos padrão.
    ///
    /// Rota: `GET /v1/marketing/intel/profile`
    #[inline]
    pub fn get_intel_profile(&self) -> Call<MarketingIntelProfile> {
        Call::json(&self.0, Method::GET, "/v1/marketing/intel/profile", &[])
    }

    /// `GET /v1/marketing/intel/landing-pages/{id}/screenshot` - a captura da página.
    ///
    /// Os bytes da primeira dobra (JPEG do coletor), com as mesmas travas da mídia
    /// do anúncio: prazo total, tipo filtrado por `safe_media_type` e cache
    /// privado. 404 quando a página não tem captura ou não é da organização.
    ///
    /// - `id`: ID da pagina de destino (Snowflake)
    ///
    /// Rota: `GET /v1/marketing/intel/landing-pages/{id}/screenshot`
    #[inline]
    pub fn get_landing_screenshot(&self, id: &str) -> Call<RawResponse> {
        Call::raw(
            &self.0,
            Method::GET,
            "/v1/marketing/intel/landing-pages/{id}/screenshot",
            &[&id],
        )
    }

    /// `GET /v1/marketing/intel/insights` - a visão geral dos anúncios lidos.
    ///
    /// Os números saem do serviço; a API só traduz.
    ///
    /// Rota: `GET /v1/marketing/intel/insights`
    #[inline]
    pub fn intel_insights(&self) -> ops::IntelIntelInsights {
        ops::IntelIntelInsights(Call::json(
            &self.0,
            Method::GET,
            "/v1/marketing/intel/insights",
            &[],
        ))
    }

    /// `GET /v1/marketing/intel/ads` - os anúncios vistos (keyset).
    ///
    /// Filtra por termo, anunciante, classe, dias no ar, ameaça e favorito.
    ///
    /// Rota: `GET /v1/marketing/intel/ads`
    #[inline]
    pub fn list_ads(&self) -> ops::IntelListAds {
        ops::IntelListAds(Call::json(
            &self.0,
            Method::GET,
            "/v1/marketing/intel/ads",
            &[],
        ))
    }

    /// `GET /v1/marketing/intel/advertisers` - os anunciantes vistos (keyset).
    ///
    /// Traz a contagem por classe para as abas da tela.
    ///
    /// Rota: `GET /v1/marketing/intel/advertisers`
    #[inline]
    pub fn list_advertisers(&self) -> ops::IntelListAdvertisers {
        ops::IntelListAdvertisers(Call::json(
            &self.0,
            Method::GET,
            "/v1/marketing/intel/advertisers",
            &[],
        ))
    }

    /// `GET /v1/marketing/intel/terms` - os termos e Páginas acompanhados.
    ///
    /// Cada um traz o rendimento e a rodada em curso, quando há.
    ///
    /// Rota: `GET /v1/marketing/intel/terms`
    #[inline]
    pub fn list_intel_terms(&self) -> Call<MarketingIntelTerms> {
        Call::json(&self.0, Method::GET, "/v1/marketing/intel/terms", &[])
    }

    /// `GET /v1/marketing/intel/landing-pages` - as páginas de destino dos anúncios.
    ///
    /// Keyset, as mais novas primeiro. Filtros por texto, estado, rastreador e
    /// anunciante; página de anunciante bloqueado não aparece. Cada página traz a
    /// leitura do coletor (título, headline, CTAs, formulário, WhatsApp, preços e
    /// rastreadores) e quantos anúncios mandam para ela.
    ///
    /// Rota: `GET /v1/marketing/intel/landing-pages`
    #[inline]
    pub fn list_landing_pages(&self) -> ops::IntelListLandingPages {
        ops::IntelListLandingPages(Call::json(
            &self.0,
            Method::GET,
            "/v1/marketing/intel/landing-pages",
            &[],
        ))
    }

    /// `POST /v1/marketing/intel/ads/{id}/mark` - favorito e anotação.
    ///
    /// Campo ausente fica como está.
    ///
    /// - `id`: ID do anuncio (Snowflake)
    ///
    /// Rota: `POST /v1/marketing/intel/ads/{id}/mark`
    #[inline]
    pub fn mark_ad(&self, id: &str, body: &MarketingMarkAd) -> Call<MarketingAd> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/marketing/intel/ads/{id}/mark",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/marketing/intel/advertisers/{id}/mark` - classe manual e anotação.
    ///
    /// ⚠️ `blocked` apaga a mídia do anunciante e as próximas rodadas não baixam
    /// de novo. Sem `class`, o anunciante volta à regra automática.
    ///
    /// - `id`: ID do anunciante (Snowflake)
    ///
    /// Rota: `POST /v1/marketing/intel/advertisers/{id}/mark`
    #[inline]
    pub fn mark_advertiser(
        &self,
        id: &str,
        body: &MarketingMarkAdvertiser,
    ) -> Call<MarketingAdvertiser> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/marketing/intel/advertisers/{id}/mark",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/marketing/intel/landing-pages/{id}/retry` - lê a página de novo.
    ///
    /// Põe a página de volta na fila do coletor, com as tentativas zeradas, e
    /// enfileira o job de páginas da organização se não houver um vivo. A leitura
    /// anterior (e a captura) fica até a nova chegar.
    ///
    /// - `id`: ID da pagina de destino (Snowflake)
    ///
    /// Rota: `POST /v1/marketing/intel/landing-pages/{id}/retry`
    #[inline]
    pub fn retry_landing_page(&self, id: &str) -> Call<MarketingLandingPage> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/marketing/intel/landing-pages/{id}/retry",
            &[&id],
        )
    }

    /// `POST /v1/marketing/intel/terms/{id}/run` - enfileira uma rodada agora.
    ///
    /// Idempotente: com rodada na fila ou rodando, devolve a mesma.
    ///
    /// - `id`: ID do termo (Snowflake)
    ///
    /// Rota: `POST /v1/marketing/intel/terms/{id}/run`
    #[inline]
    pub fn run_intel_term(&self, id: &str) -> Call<MarketingIntelTerm> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/marketing/intel/terms/{id}/run",
            &[&id],
        )
    }

    /// `PUT /v1/marketing/intel/profile` - substitui o perfil.
    ///
    /// Vale para as rodadas seguintes; as classes já gravadas são recalculadas
    /// pelo serviço.
    ///
    /// Rota: `PUT /v1/marketing/intel/profile`
    #[inline]
    pub fn update_intel_profile(
        &self,
        body: &MarketingIntelProfile,
    ) -> Call<MarketingIntelProfile> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/marketing/intel/profile", &[]);
        call.set_json(body);
        call
    }

    /// `PATCH /v1/marketing/intel/terms/{id}` - troca o grupo do termo.
    ///
    /// O que o termo já achou passa a contar no grupo novo.
    ///
    /// - `id`: ID do termo (Snowflake)
    ///
    /// Rota: `PATCH /v1/marketing/intel/terms/{id}`
    #[inline]
    pub fn update_intel_term(
        &self,
        id: &str,
        body: &MarketingUpdateIntelTerm,
    ) -> Call<MarketingIntelTerm> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/marketing/intel/terms/{id}",
            &[&id],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `marketing.lead_packs`. Acesso: `fz.marketing().lead_packs()`.
#[derive(Debug, Clone)]
pub struct LeadPacks(pub(crate) Ferrazio);

impl LeadPacks {
    /// `DELETE /v1/marketing/niches/{slug}` - tira a tag de busca da lista da
    /// organização.
    ///
    /// Idempotente. O nicho continua existindo para quem mais o usa, e os
    /// pacotes já comprados não mudam.
    ///
    /// - `slug`: Chave do nicho (`caminhao-de-mudanca`)
    ///
    /// Rota: `DELETE /v1/marketing/niches/{slug}`
    #[inline]
    pub fn forget_niche(&self, slug: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/marketing/niches/{slug}",
            &[&slug],
        )
    }

    /// `GET /v1/marketing/lead-packs/{id}` - um pacote, com o andamento.
    ///
    /// É o que a tela consulta enquanto o pacote espera a coleta.
    ///
    /// - `id`: ID do pacote (Snowflake)
    ///
    /// Rota: `GET /v1/marketing/lead-packs/{id}`
    #[inline]
    pub fn get_lead_pack(&self, id: &str) -> Call<MarketingLeadPack> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/marketing/lead-packs/{id}",
            &[&id],
        )
    }

    /// `GET /v1/marketing/lead-packs/coverage` - a cobertura de cada par.
    ///
    /// Rota: `GET /v1/marketing/lead-packs/coverage`
    #[inline]
    pub fn lead_pack_coverage(
        &self,
        pair: impl IntoIterator<Item = impl Into<String>>,
    ) -> ops::LeadPacksLeadPackCoverage {
        let mut call = Call::json(
            &self.0,
            Method::GET,
            "/v1/marketing/lead-packs/coverage",
            &[],
        );
        call.set_query_list("pair", pair.into_iter().map(Into::<String>::into));
        ops::LeadPacksLeadPackCoverage(call)
    }

    /// `GET /v1/marketing/lead-packs/queue` - os nichos com pacotes da
    /// organização esperando coleta.
    ///
    /// Para cada nicho: quantos pacotes esperam, quantos a organização pôs na
    /// frente e quantos estão coletando agora. Os escolhidos vêm primeiro.
    ///
    /// Rota: `GET /v1/marketing/lead-packs/queue`
    #[inline]
    pub fn lead_pack_queue(&self) -> Call<MarketingLeadPackQueue> {
        Call::json(&self.0, Method::GET, "/v1/marketing/lead-packs/queue", &[])
    }

    /// `GET /v1/marketing/lead-packs` - os pacotes da organização (keyset).
    ///
    /// Cada pacote traz a coleta do par, com os contadores de andamento.
    ///
    /// Rota: `GET /v1/marketing/lead-packs`
    #[inline]
    pub fn list_lead_packs(&self) -> ops::LeadPacksListLeadPacks {
        ops::LeadPacksListLeadPacks(Call::json(
            &self.0,
            Method::GET,
            "/v1/marketing/lead-packs",
            &[],
        ))
    }

    /// `GET /v1/marketing/niches` - o catálogo de nichos (dado de referência) e
    /// as tags de busca da organização.
    ///
    /// Não tem preço: o preço do pacote é do billing.
    ///
    /// Rota: `GET /v1/marketing/niches`
    #[inline]
    pub fn list_niches(&self) -> Call<MarketingNiches> {
        Call::json(&self.0, Method::GET, "/v1/marketing/niches", &[])
    }

    /// `GET /v1/marketing/lead-packs/credits` - quantos pares a organização
    /// ainda pode pedir sem pagar.
    ///
    /// Cada pacote pago que terminou sem leads deixa um crédito, e cada crédito
    /// paga um par novo qualquer pelo resgate.
    ///
    /// Rota: `GET /v1/marketing/lead-packs/credits`
    #[inline]
    pub fn pack_credits(&self) -> Call<MarketingPackCredits> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/marketing/lead-packs/credits",
            &[],
        )
    }

    /// `PUT /v1/marketing/lead-packs/queue/{slug}` - põe os pacotes do nicho que
    /// esperam coleta na frente da fila, ou os devolve à ordem de chegada.
    ///
    /// Vale para os pacotes que esperam agora. A escolha reordena só a
    /// organização entre os pacotes da mesma posição: a concessão escolhida nunca
    /// passa na frente de um pacote pago. Idempotente.
    ///
    /// - `slug`: Chave do nicho (`dentistas`)
    ///
    /// Rota: `PUT /v1/marketing/lead-packs/queue/{slug}`
    #[inline]
    pub fn prioritize_niche(
        &self,
        slug: &str,
        body: &MarketingPrioritizeNiche,
    ) -> Call<MarketingLeadPackQueue> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/marketing/lead-packs/queue/{slug}",
            &[&slug],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/marketing/lead-packs/redeem` - paga pares com o crédito que os
    /// pacotes pagos e não entregues deixaram.
    ///
    /// Qualquer par, o mesmo que falhou ou outro. Tudo ou nada: sem crédito para
    /// todos os pares, nenhum pacote nasce.
    ///
    /// Rota: `POST /v1/marketing/lead-packs/redeem`
    #[inline]
    pub fn redeem_pack_credits(
        &self,
        body: &MarketingRedeemPackCredits,
    ) -> Call<MarketingRedeemedPacks> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/marketing/lead-packs/redeem",
            &[],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/marketing/niches/resolve` - o nicho que o catálogo não mostra.
    ///
    /// Casa com o catálogo pelo nome ou termo de busca; senão cria o nicho,
    /// fora da vitrine, buscado como foi escrito.
    ///
    /// Rota: `POST /v1/marketing/niches/resolve`
    #[inline]
    pub fn resolve_niche(&self, body: &MarketingResolveNiche) -> Call<MarketingResolvedNiche> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/marketing/niches/resolve", &[]);
        call.set_json(body);
        call
    }
}

/// Rotas de `marketing.leads`. Acesso: `fz.marketing().leads()`.
#[derive(Debug, Clone)]
pub struct Leads(pub(crate) Ferrazio);

impl Leads {
    /// `POST /v1/marketing/leads/{id}/cards` - põe o lead num funil.
    ///
    /// Sem `stage_id`, o cartão nasce na etapa de entrada do funil. Se o lead já
    /// está no funil, devolve 200 com o cartão como está.
    ///
    /// - `id`: ID do lead (Snowflake)
    ///
    /// Rota: `POST /v1/marketing/leads/{id}/cards`
    #[inline]
    pub fn add_lead_card(
        &self,
        id: &str,
        body: &MarketingLeadCardInput,
    ) -> Call<MarketingFunnelCard> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/marketing/leads/{id}/cards",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/marketing/leads/{id}/interactions` - ligação, reunião, visita ou
    /// e-mail que aconteceu fora do sistema, com o canal e a data.
    ///
    /// Não mexe no status nem na etapa do lead: quem vende muda os dois na gaveta.
    /// Com `Idempotency-Key`, a repetição devolve a mesma interação.
    ///
    /// - `id`: ID do lead (Snowflake)
    ///
    /// Rota: `POST /v1/marketing/leads/{id}/interactions`
    #[inline]
    pub fn add_lead_interaction(
        &self,
        id: &str,
        body: &MarketingLeadInteraction,
    ) -> ops::LeadsAddLeadInteraction {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/marketing/leads/{id}/interactions",
            &[&id],
        );
        call.set_json(body);
        ops::LeadsAddLeadInteraction(call)
    }

    /// `POST /v1/marketing/leads/{id}/notes` - anotação livre na linha do tempo.
    ///
    /// Não mexe no campo `notes` do lead: é um evento com autor e hora. Com
    /// `Idempotency-Key`, o clique repetido devolve a mesma nota.
    ///
    /// - `id`: ID do lead (Snowflake)
    ///
    /// Rota: `POST /v1/marketing/leads/{id}/notes`
    #[inline]
    pub fn add_lead_note(&self, id: &str, body: &MarketingLeadNote) -> ops::LeadsAddLeadNote {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/marketing/leads/{id}/notes",
            &[&id],
        );
        call.set_json(body);
        ops::LeadsAddLeadNote(call)
    }

    /// `POST /v1/marketing/leads/block` - bloqueia o telefone, o @ e o e-mail dos
    /// leads (o "Bloquear" da linha e do lote).
    ///
    /// ⚠️ É a MESMA lista de bloqueio de sempre, por isso exige
    /// `marketing.blocklist.write` e não a escrita de lead.
    ///
    /// Rota: `POST /v1/marketing/leads/block`
    #[inline]
    pub fn block_leads(&self, body: &MarketingBlockLeads) -> Call<MarketingAddToBlocklistResult> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/marketing/leads/block", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/marketing/leads/bulk` - muda etapa, status, etiquetas,
    /// responsável, próxima ação e prioridade de muitos leads de uma vez.
    ///
    /// Cada lead que mudou de etapa ou de status ganha um evento na linha do
    /// tempo.
    ///
    /// Rota: `POST /v1/marketing/leads/bulk`
    #[inline]
    pub fn bulk_update_leads(
        &self,
        body: &MarketingBulkUpdateLeads,
    ) -> Call<MarketingBulkUpdateLeadsResult> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/marketing/leads/bulk", &[]);
        call.set_json(body);
        call
    }

    /// `GET /v1/marketing/leads/count` - quantos leads casam o filtro.
    ///
    /// É o número que a tela mostra antes de inscrever um público numa campanha,
    /// com quantos deles têm telefone.
    ///
    /// Rota: `GET /v1/marketing/leads/count`
    #[inline]
    pub fn count_leads(&self) -> ops::LeadsCountLeads {
        ops::LeadsCountLeads(Call::json(
            &self.0,
            Method::GET,
            "/v1/marketing/leads/count",
            &[],
        ))
    }

    /// `POST /v1/marketing/costs` - grava um gasto digitado.
    ///
    /// O valor vai para a medição do custo por lead, repartido pelos dias do
    /// período. Período invertido ou valor negativo responde 422. Com
    /// `Idempotency-Key`, a repetição devolve o gasto já gravado:
    /// a segunda linha dobraria o CAC na medição.
    ///
    /// Rota: `POST /v1/marketing/costs`
    #[inline]
    pub fn create_campaign_cost(
        &self,
        body: &MarketingCampaignCostBody,
    ) -> ops::LeadsCreateCampaignCost {
        let mut call = Call::json(&self.0, Method::POST, "/v1/marketing/costs", &[]);
        call.set_json(body);
        ops::LeadsCreateCampaignCost(call)
    }

    /// `POST /v1/marketing/funnels` - cria um funil.
    ///
    /// Nasce com as etapas padrão, ou com as de `copy_from` copiadas (nome, cor,
    /// tipo, gatilho, prazo de parado, probabilidade e tarefa ao entrar).
    ///
    /// Rota: `POST /v1/marketing/funnels`
    #[inline]
    pub fn create_funnel(&self, body: &MarketingFunnelInput) -> Call<MarketingFunnels> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/marketing/funnels", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/marketing/leads` - cadastra um lead.
    ///
    /// ⚠️ Telefone ou @ já cadastrado na organização é `409` com
    /// `details.existing_id`, nunca um segundo lead: a tela oferece abrir o que já
    /// existe.
    ///
    /// Rota: `POST /v1/marketing/leads`
    #[inline]
    pub fn create_lead(&self, body: &MarketingLeadInput) -> Call<MarketingLead> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/marketing/leads", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/marketing/forms` - cria um formulário.
    ///
    /// O token público nasce junto. Exige nome, texto de consentimento e pelo menos
    /// um contato pedido; etapa e campanha, quando dadas, precisam existir na
    /// organização.
    ///
    /// Rota: `POST /v1/marketing/forms`
    #[inline]
    pub fn create_lead_form(&self, body: &MarketingLeadFormConfig) -> Call<MarketingLeadForm> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/marketing/forms", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/marketing/stages` - cria uma etapa no fim do funil.
    ///
    /// Devolve `201` com o funil inteiro. Dar o gatilho (`auto_on`) à etapa nova
    /// o tira de quem o tinha: cada fato de contato leva a um lugar só.
    ///
    /// Rota: `POST /v1/marketing/stages`
    #[inline]
    pub fn create_stage(&self, body: &MarketingStageInput) -> ops::LeadsCreateStage {
        let mut call = Call::json(&self.0, Method::POST, "/v1/marketing/stages", &[]);
        call.set_json(body);
        ops::LeadsCreateStage(call)
    }

    /// `DELETE /v1/marketing/costs/{id}` - apaga um gasto.
    ///
    /// A medição recalcula na próxima leitura; os leads não mudam.
    ///
    /// - `id`: ID do gasto
    ///
    /// Rota: `DELETE /v1/marketing/costs/{id}`
    #[inline]
    pub fn delete_campaign_cost(&self, id: &str) -> Call<()> {
        Call::empty(&self.0, Method::DELETE, "/v1/marketing/costs/{id}", &[&id])
    }

    /// `DELETE /v1/marketing/funnels/{id}` - remove um funil que não é o padrão.
    ///
    /// A campanha que só tinha ele passa a usar o padrão; os cartões dele saem
    /// das telas.
    ///
    /// - `id`: ID do funil (Snowflake)
    ///
    /// Rota: `DELETE /v1/marketing/funnels/{id}`
    #[inline]
    pub fn delete_funnel(&self, id: &str) -> Call<MarketingFunnels> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/marketing/funnels/{id}",
            &[&id],
        )
    }

    /// `DELETE /v1/marketing/leads/{id}` - remove da base (soft delete).
    ///
    /// ⚠️ Remover não bloqueia: quem pediu para sair vai para o bloqueio, que é
    /// por identificador e sobrevive a uma reimportação.
    ///
    /// - `id`: ID do lead (Snowflake)
    ///
    /// Rota: `DELETE /v1/marketing/leads/{id}`
    #[inline]
    pub fn delete_lead(&self, id: &str) -> Call<()> {
        Call::empty(&self.0, Method::DELETE, "/v1/marketing/leads/{id}", &[&id])
    }

    /// `DELETE /v1/marketing/forms/{id}` - apaga (a origem dos leads fica).
    ///
    /// O token passa a 404 na hora. Os leads e as atribuições que ele gerou
    /// continuam.
    ///
    /// - `id`: Id do formulario
    ///
    /// Rota: `DELETE /v1/marketing/forms/{id}`
    #[inline]
    pub fn delete_lead_form(&self, id: &str) -> Call<()> {
        Call::empty(&self.0, Method::DELETE, "/v1/marketing/forms/{id}", &[&id])
    }

    /// `DELETE /v1/marketing/stages/{id}?move_to=<id>` - remove a etapa.
    ///
    /// Os leads dela vão para `move_to`, cada um com a troca na linha do tempo.
    /// O destino vem na query: corpo em `DELETE` não passa por todo proxy.
    ///
    /// - `id`: ID da etapa (Snowflake)
    ///
    /// Rota: `DELETE /v1/marketing/stages/{id}`
    #[inline]
    pub fn delete_stage(&self, id: &str, move_to: &str) -> Call<MarketingFunnel> {
        let mut call = Call::json(&self.0, Method::DELETE, "/v1/marketing/stages/{id}", &[&id]);
        call.set_query("move_to", &move_to);
        call
    }

    /// `POST /v1/marketing/leads/duplicates/dismiss` - "não são o mesmo".
    ///
    /// O par descartado não volta a ser sugerido. Responde 204.
    ///
    /// Rota: `POST /v1/marketing/leads/duplicates/dismiss`
    #[inline]
    pub fn dismiss_duplicate_leads(&self, body: &MarketingLeadPairBody) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::POST,
            "/v1/marketing/leads/duplicates/dismiss",
            &[],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/marketing/data-subjects/erase` - elimina os dados do titular.
    ///
    /// ⚠️ Irreversível: a ficha perde nome, contato, endereço, notas e campos
    /// livres, e a linha do tempo perde o texto. Fica o que a medição do funil usa
    /// (origem, etapa, status, motivo de perda, valor, nota, responsável, datas).
    ///
    /// Rota: `POST /v1/marketing/data-subjects/erase`
    #[inline]
    pub fn erase_data_subject(
        &self,
        body: &MarketingEraseDataSubjectBody,
    ) -> Call<MarketingEraseDataSubjectResult> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/marketing/data-subjects/erase",
            &[],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/marketing/data-subjects/export` - o documento de acesso do titular.
    ///
    /// Um JSON para baixar com as fichas, a linha do tempo, os toques, as
    /// inscrições e os bloqueios do titular. O serviço grava a trilha
    /// `SUBJECT_ACCESS_EXPORTED` antes do primeiro byte, e o corpo vem em fluxo.
    ///
    /// Rota: `POST /v1/marketing/data-subjects/export`
    #[inline]
    pub fn export_data_subject(&self, body: &MarketingDataSubjectBody) -> Call<Value> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/marketing/data-subjects/export",
            &[],
        );
        call.set_json(body);
        call
    }

    /// `GET /v1/marketing/leads/export` - exporta a base (com o filtro da lista)
    /// ou os inscritos de uma campanha, em CSV no formato do modelo.
    ///
    /// Os bytes saem em fluxo, sem buffer na API: o serviço manda um cabeçalho
    /// (linhas e colunas) e depois os pedaços, e o status só sai depois do
    /// cabeçalho, que é quando o teto de 100 mil linhas já foi conferido.
    ///
    /// Rota: `GET /v1/marketing/leads/export`
    #[inline]
    pub fn export_leads(&self) -> ops::LeadsExportLeads {
        ops::LeadsExportLeads(Call::text(
            &self.0,
            Method::GET,
            "/v1/marketing/leads/export",
            &[],
        ))
    }

    /// `GET /v1/marketing/metrics/costs` - a medição do custo.
    ///
    /// Os leads que entraram no período, por origem: quantos receberam toque,
    /// responderam e ganharam, o gasto atribuído (a fração dos dias de cada gasto
    /// que cai no período) e o custo por lead, por conversa e por ganho. Leitura
    /// na hora, período de até 366 dias.
    ///
    /// Rota: `GET /v1/marketing/metrics/costs`
    #[inline]
    pub fn get_cost_metrics(
        &self,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
    ) -> Call<MarketingCostMetrics> {
        let mut call = Call::json(&self.0, Method::GET, "/v1/marketing/metrics/costs", &[]);
        call.set_query("from", &from);
        call.set_query("to", &to);
        call
    }

    /// `GET /v1/marketing/metrics/funnel` - o painel de métricas do funil.
    ///
    /// Conta os leads que entraram no período e segue cada um até hoje, pelas
    /// etapas de hoje: quantos chegaram a cada etapa em andamento, quantos
    /// passaram dela, quantos foram perdidos parados nela e quanto tempo as
    /// passagens encerradas ficaram ali (mediana). Traz também o ciclo até o
    /// primeiro ganho, o ranking dos motivos de perda e a resposta aos toques
    /// enviados no período, por variação e por conexão. Leitura na hora, sem
    /// fila: o período vai até 366 dias.
    ///
    /// Rota: `GET /v1/marketing/metrics/funnel`
    #[inline]
    pub fn get_funnel_metrics(
        &self,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
    ) -> ops::LeadsGetFunnelMetrics {
        let mut call = Call::json(&self.0, Method::GET, "/v1/marketing/metrics/funnel", &[]);
        call.set_query("from", &from);
        call.set_query("to", &to);
        ops::LeadsGetFunnelMetrics(call)
    }

    /// `GET /v1/marketing/leads/{id}` - um lead.
    ///
    /// Traz se o telefone, o @ ou o e-mail está no bloqueio.
    ///
    /// - `id`: ID do lead (Snowflake)
    ///
    /// Rota: `GET /v1/marketing/leads/{id}`
    #[inline]
    pub fn get_lead(&self, id: &str) -> Call<MarketingLead> {
        Call::json(&self.0, Method::GET, "/v1/marketing/leads/{id}", &[&id])
    }

    /// `GET /v1/marketing/distribution` - a roda de distribuição da organização.
    ///
    /// Quem nunca gravou recebe a roda desligada e vazia, versão 0. Cada lugar
    /// traz o peso, se está fora agora, quantos leads recebeu desde que entrou na
    /// roda e quando recebeu o último.
    ///
    /// Rota: `GET /v1/marketing/distribution`
    #[inline]
    pub fn get_lead_distribution(&self) -> Call<MarketingDistribution> {
        Call::json(&self.0, Method::GET, "/v1/marketing/distribution", &[])
    }

    /// `GET /v1/marketing/forms/{id}` - um formulário.
    ///
    /// Formulário de outra organização ou apagado responde 404, igual ao que nunca
    /// existiu.
    ///
    /// - `id`: Id do formulario
    ///
    /// Rota: `GET /v1/marketing/forms/{id}`
    #[inline]
    pub fn get_lead_form(&self, id: &str) -> Call<MarketingLeadForm> {
        Call::json(&self.0, Method::GET, "/v1/marketing/forms/{id}", &[&id])
    }

    /// `GET /v1/marketing/privacy` - a privacidade da organização.
    ///
    /// Quem nunca gravou recebe o padrão (180 dias e o aviso padrão), versão 0.
    /// `assessment` é `null` enquanto nenhum teste foi registrado.
    ///
    /// Rota: `GET /v1/marketing/privacy`
    #[inline]
    pub fn get_privacy_settings(&self) -> Call<MarketingPrivacy> {
        Call::json(&self.0, Method::GET, "/v1/marketing/privacy", &[])
    }

    /// `GET /v1/marketing/public/forms/{token}` - o formulário. **Sem sessão.**
    ///
    /// O que a página desenha: campos, textos e o carimbo de tempo assinado que o
    /// envio devolve. Token desconhecido, girado, desligado ou de organização sem o
    /// módulo marketing pleno responde 404.
    ///
    /// - `token`: Token opaco do formulario
    ///
    /// Rota: `GET /v1/marketing/public/forms/{token}` (pública)
    #[inline]
    pub fn get_public_lead_form(&self, token: &str) -> Call<MarketingPublicLeadForm> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/marketing/public/forms/{token}",
            &[&token],
        )
        .public()
    }

    /// `GET /v1/marketing/scoring` - a régua da nota do lead da organização.
    ///
    /// Na primeira leitura o serviço semeia a régua padrão (celular, nota e
    /// avaliações da empresa, nicho prioritário, diagnóstico, resposta, toques sem
    /// resposta e os vetos de inválido e bloqueado; morno 40, quente 70).
    ///
    /// Rota: `GET /v1/marketing/scoring`
    #[inline]
    pub fn get_scoring_model(&self) -> Call<MarketingScoringModel> {
        Call::json(&self.0, Method::GET, "/v1/marketing/scoring", &[])
    }

    /// `POST /v1/marketing/costs/import` - importa a exportação do Gerenciador
    /// de Anúncios da Meta.
    ///
    /// Tudo ou nada: uma linha ruim recusa o arquivo inteiro.
    ///
    /// Rota: `POST /v1/marketing/costs/import`
    #[inline]
    pub fn import_campaign_costs(
        &self,
        body: &MarketingCampaignCostImportBody,
    ) -> Call<MarketingCampaignCostImportResult> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/marketing/costs/import", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/marketing/leads/import` - importa uma planilha CSV ou uma lista
    /// JSON de leads, opcionalmente direto para uma campanha.
    ///
    /// Cada linha é conferida sozinha pelo serviço: a ruim entra no relatório com o
    /// motivo e as boas entram. Reimportar o mesmo arquivo não duplica.
    ///
    /// ⚠️ É a única rota do módulo com teto de corpo maior que o de API (arquivo de
    /// até 5 MiB): ver `IMPORT_BODY_LIMIT_BYTES`. Com `campaign_id` ela também
    /// inscreve, e por isso exige `IMPORT_INTO_CAMPAIGN_ACTION` além da ação da
    /// rota (a mesma da inscrição por filtro), conferida também contra o escopo da
    /// chave de API.
    ///
    /// Rota: `POST /v1/marketing/leads/import`
    #[inline]
    pub fn import_leads(&self, body: &MarketingImportLeadsBody) -> Call<MarketingImportReport> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/marketing/leads/import", &[]);
        call.set_json(body);
        call
    }

    /// `GET /v1/marketing/leads/facets` - os valores distintos da base.
    ///
    /// Cidade, UF, nicho e etiqueta com a contagem de cada um, para os filtros da
    /// tela serem escolha e não digitação.
    ///
    /// Rota: `GET /v1/marketing/leads/facets`
    #[inline]
    pub fn lead_facets(&self) -> Call<MarketingLeadFacets> {
        Call::json(&self.0, Method::GET, "/v1/marketing/leads/facets", &[])
    }

    /// `GET /v1/marketing/costs` - os gastos de marketing (keyset).
    ///
    /// Digitados e importados juntos, do mais novo ao mais velho, com origem,
    /// período e valor em decimal como texto.
    ///
    /// Rota: `GET /v1/marketing/costs`
    #[inline]
    pub fn list_campaign_costs(&self) -> ops::LeadsListCampaignCosts {
        ops::LeadsListCampaignCosts(Call::json(&self.0, Method::GET, "/v1/marketing/costs", &[]))
    }

    /// `GET /v1/marketing/leads/duplicates` - os pares que parecem o mesmo lead.
    ///
    /// Pares por nome na mesma cidade, e-mail ou site, que a chave única não pega;
    /// até 50, sem os descartados. `keep` é sempre a ficha que fica na mescla.
    ///
    /// Rota: `GET /v1/marketing/leads/duplicates`
    #[inline]
    pub fn list_duplicate_leads(&self) -> Call<MarketingDuplicateList> {
        Call::json(&self.0, Method::GET, "/v1/marketing/leads/duplicates", &[])
    }

    /// `GET /v1/marketing/forms/{id}/submissions` - quem respondeu o formulário.
    ///
    /// Página por página (keyset), do envio mais novo ao mais velho; cada um traz
    /// o lead (para abrir a ficha) e as respostas com o rótulo do momento do
    /// envio. Lead apagado some da lista.
    ///
    /// - `id`: Id do formulario
    ///
    /// Rota: `GET /v1/marketing/forms/{id}/submissions`
    #[inline]
    pub fn list_form_submissions(&self, id: &str) -> ops::LeadsListFormSubmissions {
        ops::LeadsListFormSubmissions(Call::json(
            &self.0,
            Method::GET,
            "/v1/marketing/forms/{id}/submissions",
            &[&id],
        ))
    }

    /// `GET /v1/marketing/funnels` - os funis da organização.
    ///
    /// Na primeira leitura o serviço semeia o funil padrão.
    ///
    /// Rota: `GET /v1/marketing/funnels`
    #[inline]
    pub fn list_funnels(&self) -> Call<MarketingFunnels> {
        Call::json(&self.0, Method::GET, "/v1/marketing/funnels", &[])
    }

    /// `GET /v1/marketing/leads/{id}/activities` - a linha do tempo do lead.
    ///
    /// Status, anotações, responsável, bloqueio, entrega de pacote e toques.
    ///
    /// - `id`: ID do lead (Snowflake)
    ///
    /// Rota: `GET /v1/marketing/leads/{id}/activities`
    #[inline]
    pub fn list_lead_activities(&self, id: &str) -> ops::LeadsListLeadActivities {
        ops::LeadsListLeadActivities(Call::json(
            &self.0,
            Method::GET,
            "/v1/marketing/leads/{id}/activities",
            &[&id],
        ))
    }

    /// `GET /v1/marketing/leads/{id}/cards` - em que funis o lead está e em que
    /// etapa de cada um.
    ///
    /// O cartão do funil padrão vem primeiro e tem o id do lead; os outros
    /// trazem a campanha que pôs o lead lá, quando foi uma.
    ///
    /// - `id`: ID do lead (Snowflake)
    ///
    /// Rota: `GET /v1/marketing/leads/{id}/cards`
    #[inline]
    pub fn list_lead_cards(&self, id: &str) -> Call<MarketingFunnelCards> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/marketing/leads/{id}/cards",
            &[&id],
        )
    }

    /// `GET /v1/marketing/forms` - os formulários da organização (keyset).
    ///
    /// Cada formulário vem com o endereço público (token), a configuração, quantos
    /// envios aceitos recebeu e quando foi o último.
    ///
    /// Rota: `GET /v1/marketing/forms`
    #[inline]
    pub fn list_lead_forms(&self) -> ops::LeadsListLeadForms {
        ops::LeadsListLeadForms(Call::json(&self.0, Method::GET, "/v1/marketing/forms", &[]))
    }

    /// `GET /v1/marketing/leads/{id}/form-answers` - o que o lead respondeu.
    ///
    /// Cada envio de formulário com as respostas do formulário personalizado (o
    /// rótulo do momento do envio), a mensagem e a origem da campanha.
    ///
    /// - `id`: Id do lead
    ///
    /// Rota: `GET /v1/marketing/leads/{id}/form-answers`
    #[inline]
    pub fn list_lead_form_submissions(&self, id: &str) -> Call<MarketingLeadFormSubmissions> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/marketing/leads/{id}/form-answers",
            &[&id],
        )
    }

    /// `GET /v1/marketing/leads` - lista a base com o filtro de público (keyset).
    ///
    /// Bloqueados ficam FORA por padrão: a lista é de quem se pode abordar, e o
    /// bloqueio se consulta com `only_blocked=true`.
    ///
    /// Rota: `GET /v1/marketing/leads`
    #[inline]
    pub fn list_leads(&self) -> ops::LeadsListLeads {
        ops::LeadsListLeads(Call::json(&self.0, Method::GET, "/v1/marketing/leads", &[]))
    }

    /// `GET /v1/marketing/privacy/legitimate-interest` - as versões do teste
    /// (keyset), da mais nova para a mais antiga.
    ///
    /// A primeira é a vigente, a que o início de campanha exige. As anteriores
    /// ficam como prova do que valia quando cada campanha rodou.
    ///
    /// Rota: `GET /v1/marketing/privacy/legitimate-interest`
    #[inline]
    pub fn list_legitimate_interest(&self) -> ops::LeadsListLegitimateInterest {
        ops::LeadsListLegitimateInterest(Call::json(
            &self.0,
            Method::GET,
            "/v1/marketing/privacy/legitimate-interest",
            &[],
        ))
    }

    /// `GET /v1/marketing/loss-reasons` - os motivos de perda da organização.
    ///
    /// Na primeira leitura o serviço semeia a lista padrão (Sem verba, Fechou com
    /// outro, Sem interesse, Fora do perfil, Sem resposta, Outro).
    ///
    /// Rota: `GET /v1/marketing/loss-reasons`
    #[inline]
    pub fn list_loss_reasons(&self) -> Call<MarketingLossReasons> {
        Call::json(&self.0, Method::GET, "/v1/marketing/loss-reasons", &[])
    }

    /// `GET /v1/marketing/stages` - as etapas de um funil (sem `funnel_id`, o
    /// padrão).
    ///
    /// Na primeira leitura o serviço semeia o funil padrão (Novo, Contato,
    /// Conversa, Diagnóstico entregue, Proposta, Ganho, Perdido).
    ///
    /// Rota: `GET /v1/marketing/stages`
    #[inline]
    pub fn list_stages(&self) -> ops::LeadsListStages {
        ops::LeadsListStages(Call::json(
            &self.0,
            Method::GET,
            "/v1/marketing/stages",
            &[],
        ))
    }

    /// `POST /v1/marketing/data-subjects/lookup` - quem o pedido do titular alcança.
    ///
    /// Não muda nada: devolve os identificadores normalizados do titular, quantos
    /// leads da organização casam com eles (os apagados inclusive) e quantos já
    /// estão nos Bloqueios. É a contagem que a confirmação mostra antes de eliminar.
    ///
    /// Rota: `POST /v1/marketing/data-subjects/lookup`
    #[inline]
    pub fn lookup_data_subject(
        &self,
        body: &MarketingDataSubjectBody,
    ) -> Call<MarketingDataSubjectSummary> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/marketing/data-subjects/lookup",
            &[],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/marketing/leads/merge` - mescla dois leads.
    ///
    /// A ficha mais antiga fica, qualquer que seja a ordem do pedido.
    ///
    /// Rota: `POST /v1/marketing/leads/merge`
    #[inline]
    pub fn merge_leads(&self, body: &MarketingLeadPairBody) -> Call<MarketingMergeReport> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/marketing/leads/merge", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/marketing/leads/{id}/quote` - abre no módulo de vendas o
    /// orçamento do último ganho do lead: vazio, com a pessoa do
    /// cadastro como cliente e o responsável do lead como vendedor.
    ///
    /// Idempotente: o ganho que já tem orçamento devolve o lead como está.
    ///
    /// - `id`: ID do lead (Snowflake)
    ///
    /// Rota: `POST /v1/marketing/leads/{id}/quote`
    #[inline]
    pub fn open_lead_quote(&self, id: &str) -> Call<MarketingLead> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/marketing/leads/{id}/quote",
            &[&id],
        )
    }

    /// `POST /v1/marketing/privacy/legitimate-interest` - registra uma versão
    /// nova do teste de legítimo interesse.
    ///
    /// Nunca reescreve a anterior: cada registro é prova do que valia quando a
    /// campanha rodou.
    ///
    /// Rota: `POST /v1/marketing/privacy/legitimate-interest`
    #[inline]
    pub fn record_legitimate_interest(
        &self,
        body: &MarketingLegitimateInterestInput,
    ) -> Call<MarketingLegitimateInterest> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/marketing/privacy/legitimate-interest",
            &[],
        );
        call.set_json(body);
        call
    }

    /// `DELETE /v1/marketing/leads/{id}/cards/{funnel_id}` - tira o lead de um funil.
    ///
    /// Cartão ausente é 204, como se tivesse saído agora; o último cartão do lead
    /// é 412, porque lead sem funil nenhum some das telas.
    ///
    /// - `id`: ID do lead (Snowflake)
    /// - `funnel_id`: ID do funil (Snowflake)
    ///
    /// Rota: `DELETE /v1/marketing/leads/{id}/cards/{funnel_id}`
    #[inline]
    pub fn remove_lead_card(&self, id: &str, funnel_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/marketing/leads/{id}/cards/{funnel_id}",
            &[&id, &funnel_id],
        )
    }

    /// `PUT /v1/marketing/funnels/{id}` - renomeia um funil.
    ///
    /// O nome segue único sem caixa entre os funis vivos da organização; o
    /// padrão também se renomeia, mas segue sendo o padrão.
    ///
    /// - `id`: ID do funil (Snowflake)
    ///
    /// Rota: `PUT /v1/marketing/funnels/{id}`
    #[inline]
    pub fn rename_funnel(&self, id: &str, body: &MarketingFunnelRename) -> Call<MarketingFunnels> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/marketing/funnels/{id}", &[&id]);
        call.set_json(body);
        call
    }

    /// `PUT /v1/marketing/stages/order` - reordena o funil inteiro.
    ///
    /// A lista tem de ter cada etapa do funil exatamente uma vez. A primeira etapa
    /// em andamento na ordem nova passa a ser a entrada dos leads novos.
    ///
    /// Rota: `PUT /v1/marketing/stages/order`
    #[inline]
    pub fn reorder_stages(&self, body: &MarketingStageOrder) -> ops::LeadsReorderStages {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/marketing/stages/order", &[]);
        call.set_json(body);
        ops::LeadsReorderStages(call)
    }

    /// `POST /v1/marketing/leads/{id}/handoff/retry` - põe de volta na fila a
    /// passagem do lead ganho ao cadastro que desistiu, com as
    /// tentativas zeradas.
    ///
    /// O ganho grava a intenção e um laço passa o contato ao cadastro; esgotadas
    /// as tentativas, a ficha mostra `handoff_status = dead` e oferece esta rota.
    ///
    /// - `id`: ID do lead (Snowflake)
    ///
    /// Rota: `POST /v1/marketing/leads/{id}/handoff/retry`
    #[inline]
    pub fn retry_lead_handoff(&self, id: &str) -> Call<MarketingLead> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/marketing/leads/{id}/handoff/retry",
            &[&id],
        )
    }

    /// `POST /v1/marketing/forms/{id}/rotate` - troca o endereço público.
    ///
    /// Para quando o endereço vazou ou está recebendo spam: o token antigo passa a
    /// 404 na hora e a página do cliente precisa do novo. Com `Idempotency-Key`,
    /// o clique repetido devolve o token da primeira troca em vez de matar o link
    /// que ela entregou.
    ///
    /// - `id`: Id do formulario
    ///
    /// Rota: `POST /v1/marketing/forms/{id}/rotate`
    #[inline]
    pub fn rotate_lead_form_token(&self, id: &str) -> ops::LeadsRotateLeadFormToken {
        ops::LeadsRotateLeadFormToken(Call::json(
            &self.0,
            Method::POST,
            "/v1/marketing/forms/{id}/rotate",
            &[&id],
        ))
    }

    /// `PUT /v1/marketing/distribution` - grava a roda inteira, na ordem.
    ///
    /// Quem continua mantém a vez e a contagem; quem saiu, sai com as duas. O
    /// corpo leva a `version` lida: outra gravação depois dela responde 409, e a
    /// tela relê. Ligada, a roda precisa de pelo menos um lugar que não esteja
    /// fora, e cada membro precisa de vínculo ativo na organização.
    ///
    /// Rota: `PUT /v1/marketing/distribution`
    #[inline]
    pub fn save_lead_distribution(
        &self,
        body: &MarketingDistributionInput,
    ) -> Call<MarketingDistribution> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/marketing/distribution", &[]);
        call.set_json(body);
        call
    }

    /// `PUT /v1/marketing/loss-reasons` - grava a lista inteira, na ordem.
    ///
    /// Com id renomeia, sem id cria, e a opção que ficou de fora sai da lista (o
    /// lead que a tem continua com ela).
    ///
    /// Rota: `PUT /v1/marketing/loss-reasons`
    #[inline]
    pub fn save_loss_reasons(
        &self,
        body: &MarketingLossReasonsInput,
    ) -> Call<MarketingLossReasons> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/marketing/loss-reasons", &[]);
        call.set_json(body);
        call
    }

    /// `PUT /v1/marketing/privacy` - grava o prazo de retenção e o aviso.
    ///
    /// O corpo leva a `version` lida: outra gravação depois dela responde 409, e
    /// a tela relê.
    ///
    /// Rota: `PUT /v1/marketing/privacy`
    #[inline]
    pub fn save_privacy_settings(&self, body: &MarketingPrivacyInput) -> Call<MarketingPrivacy> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/marketing/privacy", &[]);
        call.set_json(body);
        call
    }

    /// `PUT /v1/marketing/scoring` - grava a régua inteira, na ordem.
    ///
    /// As notas da organização são refeitas pelo laço do serviço, sem publicar
    /// `marketing.lead.qualified`.
    ///
    /// Rota: `PUT /v1/marketing/scoring`
    #[inline]
    pub fn save_scoring_model(
        &self,
        body: &MarketingScoringModelInput,
    ) -> Call<MarketingScoringModel> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/marketing/scoring", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/marketing/public/forms/{token}/submit` - o envio. **Sem sessão.**
    ///
    /// Responde 202 vazio para lead novo, lead que já existia, contato bloqueado e
    /// robô descartado, para o formulário não revelar quem já é lead. 422 aponta o
    /// campo a corrigir; 429 traz Retry-After.
    ///
    /// - `token`: Token opaco do formulario
    ///
    /// Rota: `POST /v1/marketing/public/forms/{token}/submit` (pública)
    #[inline]
    pub fn submit_public_lead_form(
        &self,
        token: &str,
        body: &MarketingPublicLeadFormSubmission,
    ) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::POST,
            "/v1/marketing/public/forms/{token}/submit",
            &[&token],
        )
        .public();
        call.set_json(body);
        call
    }

    /// `PUT /v1/marketing/leads/{id}` - substitui os campos editáveis.
    ///
    /// ⚠️ É o estado desejado: o que vier vazio é apagado.
    ///
    /// - `id`: ID do lead (Snowflake)
    ///
    /// Rota: `PUT /v1/marketing/leads/{id}`
    #[inline]
    pub fn update_lead(&self, id: &str, body: &MarketingLeadInput) -> Call<MarketingLead> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/marketing/leads/{id}", &[&id]);
        call.set_json(body);
        call
    }

    /// `PUT /v1/marketing/forms/{id}` - troca a configuração inteira.
    ///
    /// O token não muda. O texto de consentimento novo vale só para os envios
    /// seguintes: o lead guarda o texto que aceitou.
    ///
    /// - `id`: Id do formulario
    ///
    /// Rota: `PUT /v1/marketing/forms/{id}`
    #[inline]
    pub fn update_lead_form(
        &self,
        id: &str,
        body: &MarketingLeadFormConfig,
    ) -> Call<MarketingLeadForm> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/marketing/forms/{id}", &[&id]);
        call.set_json(body);
        call
    }

    /// `PUT /v1/marketing/stages/{id}` - edita nome, tipo, cor e gatilho.
    ///
    /// Sair do tipo `lost` apaga o motivo de perda dos leads da etapa.
    ///
    /// - `id`: ID da etapa (Snowflake)
    ///
    /// Rota: `PUT /v1/marketing/stages/{id}`
    #[inline]
    pub fn update_stage(&self, id: &str, body: &MarketingStageInput) -> Call<MarketingFunnel> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/marketing/stages/{id}", &[&id]);
        call.set_json(body);
        call
    }
}
