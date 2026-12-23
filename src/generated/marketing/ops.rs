//! Chamadas com parâmetros opcionais do módulo `marketing`.
// Gerado por scripts/generate.ts. Não edite.

use super::{
    LeadPackPurchaseResponseDto, MarketingAdsPage, MarketingAdvertisersPage,
    MarketingBlocklistPage, MarketingCampaignCost, MarketingCampaignCostPage,
    MarketingCampaignsPage, MarketingCandidatesPage, MarketingClassificationRunsPage,
    MarketingEnrollmentsPage, MarketingFormSubmissionPage, MarketingFunnel, MarketingFunnelMetrics,
    MarketingInstagramActivity, MarketingInstagramCapture, MarketingInstagramCapturesPage,
    MarketingInstagramGrantsPage, MarketingInstagramSearchesPage, MarketingInstagramStats,
    MarketingIntelInsights, MarketingLandingPagesPage, MarketingLeadActivitiesPage,
    MarketingLeadActivity, MarketingLeadCount, MarketingLeadForm, MarketingLeadFormPage,
    MarketingLeadPackCoverage, MarketingLeadPacksPage, MarketingLeadsPage,
    MarketingLegitimateInterestPage, MarketingTouchesPage,
};
use crate::call::{operation, paginated};

operation! {
    /// Chamada de `marketing().blocklist().list_blocklist`.
    BlocklistListBlocklist -> MarketingBlocklistPage
}
impl BlocklistListBlocklist {
    /// Busca no identificador
    #[inline]
    pub fn query(mut self, query: &str) -> Self {
        self.0.set_query("query", &query);
        self
    }

    /// `phone`, `instagram` ou `email`
    #[inline]
    pub fn kind(mut self, kind: &str) -> Self {
        self.0.set_query("kind", &kind);
        self
    }

    /// Tamanho da pagina (aparado pelo servico)
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da pagina seguinte
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(BlocklistListBlocklist, MarketingBlocklistPage, items);

operation! {
    /// Chamada de `marketing().campaigns().list_campaigns`.
    CampaignsListCampaigns -> MarketingCampaignsPage
}
impl CampaignsListCampaigns {
    /// `draft`, `running`, `paused` ou `finished`; repetivel
    #[inline]
    pub fn status(mut self, status: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.0
            .set_query_list("status", status.into_iter().map(Into::<String>::into));
        self
    }

    /// Tamanho da pagina (aparado pelo servico)
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da pagina seguinte
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(CampaignsListCampaigns, MarketingCampaignsPage, items);

operation! {
    /// Chamada de `marketing().campaigns().list_candidates`.
    CampaignsListCandidates -> MarketingCandidatesPage
}
impl CampaignsListCandidates {
    /// `pending`, `accepted`, `rejected` ou `error`; repetivel
    #[inline]
    pub fn status(mut self, status: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.0
            .set_query_list("status", status.into_iter().map(Into::<String>::into));
        self
    }

    /// `hot`, `warm` ou `cold` do veredito corrente; repetivel
    #[inline]
    pub fn temperature(mut self, temperature: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.0.set_query_list(
            "temperature",
            temperature.into_iter().map(Into::<String>::into),
        );
        self
    }

    /// Encaixe minimo do veredito corrente (0 a 100)
    #[inline]
    pub fn min_fit(mut self, min_fit: i32) -> Self {
        self.0.set_query("min_fit", &min_fit);
        self
    }

    /// Encaixe maximo do veredito corrente (0 a 100)
    #[inline]
    pub fn max_fit(mut self, max_fit: i32) -> Self {
        self.0.set_query("max_fit", &max_fit);
        self
    }

    /// Area exata do veredito corrente; repetivel
    #[inline]
    pub fn area(mut self, area: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.0
            .set_query_list("area", area.into_iter().map(Into::<String>::into));
        self
    }

    /// Tamanho da pagina (aparado pelo servico)
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da pagina seguinte
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(CampaignsListCandidates, MarketingCandidatesPage, items);

operation! {
    /// Chamada de `marketing().campaigns().list_classification_runs`.
    CampaignsListClassificationRuns -> MarketingClassificationRunsPage
}
impl CampaignsListClassificationRuns {
    /// Tamanho da pagina (aparado pelo servico)
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da pagina seguinte
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(
    CampaignsListClassificationRuns,
    MarketingClassificationRunsPage,
    items
);

operation! {
    /// Chamada de `marketing().campaigns().list_enrollments`.
    CampaignsListEnrollments -> MarketingEnrollmentsPage
}
impl CampaignsListEnrollments {
    /// `active`, `completed`, `replied`, `stopped`, `blocked` ou `failed`; repetivel
    #[inline]
    pub fn status(mut self, status: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.0
            .set_query_list("status", status.into_iter().map(Into::<String>::into));
        self
    }

    /// Tamanho da pagina (aparado pelo servico)
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da pagina seguinte
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(CampaignsListEnrollments, MarketingEnrollmentsPage, items);

operation! {
    /// Chamada de `marketing().campaigns().list_touches`.
    CampaignsListTouches -> MarketingTouchesPage
}
impl CampaignsListTouches {
    /// `queued`, `pending`, `sent`, `rejected` ou `unknown`; repetivel
    #[inline]
    pub fn status(mut self, status: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.0
            .set_query_list("status", status.into_iter().map(Into::<String>::into));
        self
    }

    /// Tamanho da pagina (aparado pelo servico)
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da pagina seguinte
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(CampaignsListTouches, MarketingTouchesPage, items);

operation! {
    /// Chamada de `marketing().instagram().create_instagram_capture`.
    InstagramCreateInstagramCapture -> MarketingInstagramCapture
}
impl InstagramCreateInstagramCapture {
    /// Opcional quando `capture_ref` vem no corpo; com os dois, iguais
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `marketing().instagram().get_instagram_activity`.
    InstagramGetInstagramActivity -> MarketingInstagramActivity
}
impl InstagramGetInstagramActivity {
    /// Sementes a devolver (padrao 30, teto 100)
    #[inline]
    pub fn seeds(mut self, seeds: i32) -> Self {
        self.0.set_query("seeds", &seeds);
        self
    }

    /// Perfis lidos por ultimo (padrao 30, teto 100)
    #[inline]
    pub fn recent(mut self, recent: i32) -> Self {
        self.0.set_query("recent", &recent);
        self
    }
}

operation! {
    /// Chamada de `marketing().instagram().get_instagram_stats`.
    InstagramGetInstagramStats -> MarketingInstagramStats
}
impl InstagramGetInstagramStats {
    /// Slug da area: os mais citados so dela
    #[inline]
    pub fn area(mut self, area: &str) -> Self {
        self.0.set_query("area", &area);
        self
    }

    /// Mais citados a devolver (padrao 20, teto 100)
    #[inline]
    pub fn top(mut self, top: i32) -> Self {
        self.0.set_query("top", &top);
        self
    }
}

operation! {
    /// Chamada de `marketing().instagram().list_instagram_captures`.
    InstagramListInstagramCaptures -> MarketingInstagramCapturesPage
}
impl InstagramListInstagramCaptures {
    /// Tamanho da pagina (aparado pelo servico)
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da pagina seguinte
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(
    InstagramListInstagramCaptures,
    MarketingInstagramCapturesPage,
    items
);

operation! {
    /// Chamada de `marketing().instagram().list_instagram_grants`.
    InstagramListInstagramGrants -> MarketingInstagramGrantsPage
}
impl InstagramListInstagramGrants {
    /// Tamanho da pagina (aparado pelo servico)
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da pagina seguinte
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(
    InstagramListInstagramGrants,
    MarketingInstagramGrantsPage,
    items
);

operation! {
    /// Chamada de `marketing().instagram().list_instagram_searches`.
    InstagramListInstagramSearches -> MarketingInstagramSearchesPage
}
impl InstagramListInstagramSearches {
    /// Tamanho da pagina (aparado pelo servico)
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da pagina seguinte
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(
    InstagramListInstagramSearches,
    MarketingInstagramSearchesPage,
    items
);

operation! {
    /// Chamada de `marketing().instagram().purchase_instagram_blocks`.
    InstagramPurchaseInstagramBlocks -> LeadPackPurchaseResponseDto
}
impl InstagramPurchaseInstagramBlocks {
    /// Opcional. Repetir o pedido com a mesma chave devolve a mesma compra, mesmo depois de paga, sem cobrar de novo
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `marketing().intel().intel_insights`.
    IntelIntelInsights -> MarketingIntelInsights
}
impl IntelIntelInsights {
    /// `catalog` (padrao), `all` ou `outside`
    #[inline]
    pub fn scope(mut self, scope: &str) -> Self {
        self.0.set_query("scope", &scope);
        self
    }

    /// So os anuncios vistos por algum termo do grupo (`direct`, `adjacent`, `substitute`, `brand`, `pain`)
    #[inline]
    pub fn group(mut self, group: &str) -> Self {
        self.0.set_query("group", &group);
        self
    }
}

operation! {
    /// Chamada de `marketing().intel().list_ads`.
    IntelListAds -> MarketingAdsPage
}
impl IntelListAds {
    /// Busca nos textos
    #[inline]
    pub fn query(mut self, query: &str) -> Self {
        self.0.set_query("query", &query);
        self
    }

    /// So os vistos neste termo
    #[inline]
    pub fn term_id(mut self, term_id: &str) -> Self {
        self.0.set_query("term_id", &term_id);
        self
    }

    /// So os vistos por algum termo do grupo (`direct`, `adjacent`, `substitute`, `brand`, `pain`)
    #[inline]
    pub fn group(mut self, group: &str) -> Self {
        self.0.set_query("group", &group);
        self
    }

    /// So deste anunciante
    #[inline]
    pub fn advertiser_id(mut self, advertiser_id: &str) -> Self {
        self.0.set_query("advertiser_id", &advertiser_id);
        self
    }

    /// Uma classe; ausente usa `scope`
    #[inline]
    pub fn class(mut self, class: &str) -> Self {
        self.0.set_query("class", &class);
        self
    }

    /// `catalog` (padrao), `all` ou `outside`
    #[inline]
    pub fn scope(mut self, scope: &str) -> Self {
        self.0.set_query("scope", &scope);
        self
    }

    /// Minimo de dias no ar
    #[inline]
    pub fn min_days(mut self, min_days: i32) -> Self {
        self.0.set_query("min_days", &min_days);
        self
    }

    /// Maximo de dias no ar
    #[inline]
    pub fn max_days(mut self, max_days: i32) -> Self {
        self.0.set_query("max_days", &max_days);
        self
    }

    /// Ameaca minima (1 a 5)
    #[inline]
    pub fn min_threat(mut self, min_threat: i32) -> Self {
        self.0.set_query("min_threat", &min_threat);
        self
    }

    /// `true` so os favoritos
    #[inline]
    pub fn only_favorites(mut self, only_favorites: bool) -> Self {
        self.0.set_query("only_favorites", &only_favorites);
        self
    }

    /// `newest` (padrao), `oldest` ou `threat`
    #[inline]
    pub fn sort(mut self, sort: &str) -> Self {
        self.0.set_query("sort", &sort);
        self
    }

    /// Tamanho da pagina (aparado pelo servico)
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da pagina seguinte
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(IntelListAds, MarketingAdsPage, items);

operation! {
    /// Chamada de `marketing().intel().list_advertisers`.
    IntelListAdvertisers -> MarketingAdvertisersPage
}
impl IntelListAdvertisers {
    /// Busca no nome e nos textos
    #[inline]
    pub fn query(mut self, query: &str) -> Self {
        self.0.set_query("query", &query);
        self
    }

    /// So os vistos neste termo
    #[inline]
    pub fn term_id(mut self, term_id: &str) -> Self {
        self.0.set_query("term_id", &term_id);
        self
    }

    /// So os vistos por algum termo do grupo (`direct`, `adjacent`, `substitute`, `brand`, `pain`)
    #[inline]
    pub fn group(mut self, group: &str) -> Self {
        self.0.set_query("group", &group);
        self
    }

    /// Uma classe (`competitor`, `platform`, `course`, `software`, `blocked`, `no_offer`, `product_store`, `no_product`); ausente usa `scope`
    #[inline]
    pub fn class(mut self, class: &str) -> Self {
        self.0.set_query("class", &class);
        self
    }

    /// `catalog` (padrao: concorrente, plataforma, curso e software), `all` ou `outside`
    #[inline]
    pub fn scope(mut self, scope: &str) -> Self {
        self.0.set_query("scope", &scope);
        self
    }

    /// Ameaca minima (1 a 5)
    #[inline]
    pub fn min_threat(mut self, min_threat: i32) -> Self {
        self.0.set_query("min_threat", &min_threat);
        self
    }

    /// `ads` (padrao), `threat`, `oldest` ou `newest`
    #[inline]
    pub fn sort(mut self, sort: &str) -> Self {
        self.0.set_query("sort", &sort);
        self
    }

    /// Tamanho da pagina (aparado pelo servico)
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da pagina seguinte
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(IntelListAdvertisers, MarketingAdvertisersPage, items);

operation! {
    /// Chamada de `marketing().intel().list_landing_pages`.
    IntelListLandingPages -> MarketingLandingPagesPage
}
impl IntelListLandingPages {
    /// Busca na URL, no titulo e na headline
    #[inline]
    pub fn query(mut self, query: &str) -> Self {
        self.0.set_query("query", &query);
        self
    }

    /// `pending`, `done` ou `failed`
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// So as deste anunciante
    #[inline]
    pub fn advertiser_id(mut self, advertiser_id: &str) -> Self {
        self.0.set_query("advertiser_id", &advertiser_id);
        self
    }

    /// So as que carregam o rastreador (`ga4`, `meta_pixel`...)
    #[inline]
    pub fn tracker(mut self, tracker: &str) -> Self {
        self.0.set_query("tracker", &tracker);
        self
    }

    /// Uma pagina so (o `landing_page_id` do anuncio)
    #[inline]
    pub fn id(mut self, id: &str) -> Self {
        self.0.set_query("id", &id);
        self
    }

    /// Tamanho da pagina (aparado pelo servico)
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da pagina seguinte
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(IntelListLandingPages, MarketingLandingPagesPage, items);

operation! {
    /// Chamada de `marketing().lead_packs().lead_pack_coverage`.
    LeadPacksLeadPackCoverage -> MarketingLeadPackCoverage
}
impl LeadPacksLeadPackCoverage {
    /// Campanha da compra; quando vem, a campanha precisa ser da organizacao e estar aberta
    #[inline]
    pub fn campaign_id(mut self, campaign_id: &str) -> Self {
        self.0.set_query("campaign_id", &campaign_id);
        self
    }
}

operation! {
    /// Chamada de `marketing().lead_packs().list_lead_packs`.
    LeadPacksListLeadPacks -> MarketingLeadPacksPage
}
impl LeadPacksListLeadPacks {
    /// `waiting_collection`, `delivering`, `delivered` ou `failed`; repetivel
    #[inline]
    pub fn status(mut self, status: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.0
            .set_query_list("status", status.into_iter().map(Into::<String>::into));
        self
    }

    /// Tamanho da pagina (aparado pelo servico)
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da pagina seguinte
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(LeadPacksListLeadPacks, MarketingLeadPacksPage, items);

operation! {
    /// Chamada de `marketing().leads().add_lead_interaction`.
    LeadsAddLeadInteraction -> MarketingLeadActivity
}
impl LeadsAddLeadInteraction {
    /// Opcional, 1 a 128 caracteres ASCII visiveis. Repetir o pedido com a mesma chave devolve o mesmo registro, sem outro na linha do tempo
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `marketing().leads().add_lead_note`.
    LeadsAddLeadNote -> MarketingLeadActivity
}
impl LeadsAddLeadNote {
    /// Opcional, 1 a 128 caracteres ASCII visiveis. Repetir o pedido com a mesma chave devolve o mesmo registro, sem outro na linha do tempo
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `marketing().leads().count_leads`.
    LeadsCountLeads -> MarketingLeadCount
}
impl LeadsCountLeads {
    /// Busca em nome, empresa, telefone, e-mail e @
    #[inline]
    pub fn query(mut self, query: &str) -> Self {
        self.0.set_query("query", &query);
        self
    }

    /// Cidade; repetivel
    #[inline]
    pub fn city(mut self, city: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.0
            .set_query_list("city", city.into_iter().map(Into::<String>::into));
        self
    }

    /// UF; repetivel
    #[inline]
    pub fn state(mut self, state: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.0
            .set_query_list("state", state.into_iter().map(Into::<String>::into));
        self
    }

    /// Nicho; repetivel
    #[inline]
    pub fn niche(mut self, niche: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.0
            .set_query_list("niche", niche.into_iter().map(Into::<String>::into));
        self
    }

    /// Origem; repetivel
    #[inline]
    pub fn source(mut self, source: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.0
            .set_query_list("source", source.into_iter().map(Into::<String>::into));
        self
    }

    /// Fato de contato; repetivel
    #[inline]
    pub fn status(mut self, status: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.0
            .set_query_list("status", status.into_iter().map(Into::<String>::into));
        self
    }

    /// Etapa do funil; repetivel
    #[inline]
    pub fn stage_id(mut self, stage_id: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.0
            .set_query_list("stage_id", stage_id.into_iter().map(Into::<String>::into));
        self
    }

    /// Etiqueta; repetivel
    #[inline]
    pub fn tag(mut self, tag: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.0
            .set_query_list("tag", tag.into_iter().map(Into::<String>::into));
        self
    }

    /// `yes` ou `no`
    #[inline]
    pub fn has_phone(mut self, has_phone: &str) -> Self {
        self.0.set_query("has_phone", &has_phone);
        self
    }

    /// `yes` ou `no`
    #[inline]
    pub fn has_email(mut self, has_email: &str) -> Self {
        self.0.set_query("has_email", &has_email);
        self
    }

    /// `yes` ou `no`
    #[inline]
    pub fn has_instagram(mut self, has_instagram: &str) -> Self {
        self.0.set_query("has_instagram", &has_instagram);
        self
    }

    /// `yes` ou `no`
    #[inline]
    pub fn has_website(mut self, has_website: &str) -> Self {
        self.0.set_query("has_website", &has_website);
        self
    }

    /// Nota minima (decimal em texto)
    #[inline]
    pub fn min_rating(mut self, min_rating: &str) -> Self {
        self.0.set_query("min_rating", &min_rating);
        self
    }

    /// Nota maxima (decimal em texto)
    #[inline]
    pub fn max_rating(mut self, max_rating: &str) -> Self {
        self.0.set_query("max_rating", &max_rating);
        self
    }

    /// Minimo de avaliacoes
    #[inline]
    pub fn min_reviews(mut self, min_reviews: i32) -> Self {
        self.0.set_query("min_reviews", &min_reviews);
        self
    }

    /// Maximo de avaliacoes
    #[inline]
    pub fn max_reviews(mut self, max_reviews: i32) -> Self {
        self.0.set_query("max_reviews", &max_reviews);
        self
    }

    /// `true` conta so os bloqueados
    #[inline]
    pub fn only_blocked(mut self, only_blocked: bool) -> Self {
        self.0.set_query("only_blocked", &only_blocked);
        self
    }

    /// Prioridade (`high`, `medium`, `low`); repetivel
    #[inline]
    pub fn priority(mut self, priority: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.0
            .set_query_list("priority", priority.into_iter().map(Into::<String>::into));
        self
    }

    /// Anuncia na Meta: `yes` ou `no`
    #[inline]
    pub fn advertises_meta(mut self, advertises_meta: &str) -> Self {
        self.0.set_query("advertises_meta", &advertises_meta);
        self
    }

    /// Membro responsavel; repetivel
    #[inline]
    pub fn owner(mut self, owner: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.0
            .set_query_list("owner", owner.into_iter().map(Into::<String>::into));
        self
    }

    /// So os leads com cartao neste funil (`GET /v1/marketing/funnels`); a etapa e `stage_id` passam a ser as do cartao la. Ausente = o padrao
    #[inline]
    pub fn funnel_id(mut self, funnel_id: &str) -> Self {
        self.0.set_query("funnel_id", &funnel_id);
        self
    }

    /// So os leads entregues por este pacote
    #[inline]
    pub fn lead_pack_id(mut self, lead_pack_id: &str) -> Self {
        self.0.set_query("lead_pack_id", &lead_pack_id);
        self
    }

    /// `true` so quem tem celular
    #[inline]
    pub fn only_mobile(mut self, only_mobile: bool) -> Self {
        self.0.set_query("only_mobile", &only_mobile);
        self
    }

    /// `true` so os esquecidos (etapa em andamento sem tarefa aberta)
    #[inline]
    pub fn only_forgotten(mut self, only_forgotten: bool) -> Self {
        self.0.set_query("only_forgotten", &only_forgotten);
        self
    }

    /// `true` so os parados na etapa alem do limite
    #[inline]
    pub fn only_stale(mut self, only_stale: bool) -> Self {
        self.0.set_query("only_stale", &only_stale);
        self
    }

    /// `true` so os que estao entrando no funil
    #[inline]
    pub fn only_entering(mut self, only_entering: bool) -> Self {
        self.0.set_query("only_entering", &only_entering);
        self
    }

    /// Faixa da nota (`cold`, `warm`, `hot`); repetivel
    #[inline]
    pub fn score_band(mut self, score_band: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.0.set_query_list(
            "score_band",
            score_band.into_iter().map(Into::<String>::into),
        );
        self
    }
}

operation! {
    /// Chamada de `marketing().leads().create_campaign_cost`.
    LeadsCreateCampaignCost -> MarketingCampaignCost
}
impl LeadsCreateCampaignCost {
    /// Opcional, 1 a 128 caracteres ASCII visiveis. Repetir o pedido com a mesma chave devolve o mesmo gasto, sem gravar outra linha
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `marketing().leads().create_stage`.
    LeadsCreateStage -> MarketingFunnel
}
impl LeadsCreateStage {
    /// O funil (Snowflake). Ausente ou vazio = o funil padrão.
    #[inline]
    pub fn funnel_id(mut self, funnel_id: &str) -> Self {
        self.0.set_query("funnel_id", &funnel_id);
        self
    }
}

operation! {
    /// Chamada de `marketing().leads().export_leads`.
    LeadsExportLeads -> String
}
impl LeadsExportLeads {
    /// So os leads inscritos nesta campanha (bloqueados inclusive). Ausente = a base
    #[inline]
    pub fn campaign_id(mut self, campaign_id: &str) -> Self {
        self.0.set_query("campaign_id", &campaign_id);
        self
    }

    /// Busca em nome, empresa, telefone, e-mail e @
    #[inline]
    pub fn query(mut self, query: &str) -> Self {
        self.0.set_query("query", &query);
        self
    }

    /// Cidade; repetivel
    #[inline]
    pub fn city(mut self, city: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.0
            .set_query_list("city", city.into_iter().map(Into::<String>::into));
        self
    }

    /// UF; repetivel
    #[inline]
    pub fn state(mut self, state: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.0
            .set_query_list("state", state.into_iter().map(Into::<String>::into));
        self
    }

    /// Nicho; repetivel
    #[inline]
    pub fn niche(mut self, niche: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.0
            .set_query_list("niche", niche.into_iter().map(Into::<String>::into));
        self
    }

    /// Origem; repetivel
    #[inline]
    pub fn source(mut self, source: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.0
            .set_query_list("source", source.into_iter().map(Into::<String>::into));
        self
    }

    /// Fato de contato; repetivel
    #[inline]
    pub fn status(mut self, status: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.0
            .set_query_list("status", status.into_iter().map(Into::<String>::into));
        self
    }

    /// Etapa do funil; repetivel
    #[inline]
    pub fn stage_id(mut self, stage_id: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.0
            .set_query_list("stage_id", stage_id.into_iter().map(Into::<String>::into));
        self
    }

    /// Etiqueta; repetivel
    #[inline]
    pub fn tag(mut self, tag: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.0
            .set_query_list("tag", tag.into_iter().map(Into::<String>::into));
        self
    }

    /// `yes` ou `no`
    #[inline]
    pub fn has_phone(mut self, has_phone: &str) -> Self {
        self.0.set_query("has_phone", &has_phone);
        self
    }

    /// `yes` ou `no`
    #[inline]
    pub fn has_email(mut self, has_email: &str) -> Self {
        self.0.set_query("has_email", &has_email);
        self
    }

    /// `yes` ou `no`
    #[inline]
    pub fn has_instagram(mut self, has_instagram: &str) -> Self {
        self.0.set_query("has_instagram", &has_instagram);
        self
    }

    /// `yes` ou `no`
    #[inline]
    pub fn has_website(mut self, has_website: &str) -> Self {
        self.0.set_query("has_website", &has_website);
        self
    }

    /// Nota minima (decimal em texto)
    #[inline]
    pub fn min_rating(mut self, min_rating: &str) -> Self {
        self.0.set_query("min_rating", &min_rating);
        self
    }

    /// Nota maxima (decimal em texto)
    #[inline]
    pub fn max_rating(mut self, max_rating: &str) -> Self {
        self.0.set_query("max_rating", &max_rating);
        self
    }

    /// Minimo de avaliacoes
    #[inline]
    pub fn min_reviews(mut self, min_reviews: i32) -> Self {
        self.0.set_query("min_reviews", &min_reviews);
        self
    }

    /// Maximo de avaliacoes
    #[inline]
    pub fn max_reviews(mut self, max_reviews: i32) -> Self {
        self.0.set_query("max_reviews", &max_reviews);
        self
    }

    /// `true` exporta so os bloqueados
    #[inline]
    pub fn only_blocked(mut self, only_blocked: bool) -> Self {
        self.0.set_query("only_blocked", &only_blocked);
        self
    }

    /// Prioridade (`high`, `medium`, `low`); repetivel
    #[inline]
    pub fn priority(mut self, priority: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.0
            .set_query_list("priority", priority.into_iter().map(Into::<String>::into));
        self
    }

    /// Anuncia na Meta: `yes` ou `no`
    #[inline]
    pub fn advertises_meta(mut self, advertises_meta: &str) -> Self {
        self.0.set_query("advertises_meta", &advertises_meta);
        self
    }

    /// Membro responsavel; repetivel
    #[inline]
    pub fn owner(mut self, owner: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.0
            .set_query_list("owner", owner.into_iter().map(Into::<String>::into));
        self
    }

    /// So os leads com cartao neste funil (`GET /v1/marketing/funnels`); a etapa e `stage_id` passam a ser as do cartao la. Ausente = o padrao
    #[inline]
    pub fn funnel_id(mut self, funnel_id: &str) -> Self {
        self.0.set_query("funnel_id", &funnel_id);
        self
    }

    /// So os leads entregues por este pacote
    #[inline]
    pub fn lead_pack_id(mut self, lead_pack_id: &str) -> Self {
        self.0.set_query("lead_pack_id", &lead_pack_id);
        self
    }

    /// `true` so quem tem celular
    #[inline]
    pub fn only_mobile(mut self, only_mobile: bool) -> Self {
        self.0.set_query("only_mobile", &only_mobile);
        self
    }

    /// `true` so os esquecidos (etapa em andamento sem tarefa aberta)
    #[inline]
    pub fn only_forgotten(mut self, only_forgotten: bool) -> Self {
        self.0.set_query("only_forgotten", &only_forgotten);
        self
    }

    /// `true` so os parados na etapa alem do limite
    #[inline]
    pub fn only_stale(mut self, only_stale: bool) -> Self {
        self.0.set_query("only_stale", &only_stale);
        self
    }

    /// `true` so os que estao entrando no funil
    #[inline]
    pub fn only_entering(mut self, only_entering: bool) -> Self {
        self.0.set_query("only_entering", &only_entering);
        self
    }

    /// Faixa da nota (`cold`, `warm`, `hot`); repetivel
    #[inline]
    pub fn score_band(mut self, score_band: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.0.set_query_list(
            "score_band",
            score_band.into_iter().map(Into::<String>::into),
        );
        self
    }
}

operation! {
    /// Chamada de `marketing().leads().get_funnel_metrics`.
    LeadsGetFunnelMetrics -> MarketingFunnelMetrics
}
impl LeadsGetFunnelMetrics {
    /// Só os leads desta origem (`manual`, `import`, `business_search`...).
    /// Ausente = todas.
    #[inline]
    pub fn source(mut self, source: &str) -> Self {
        self.0.set_query("source", &source);
        self
    }

    /// Só os leads deste responsável. Ausente = todos.
    #[inline]
    pub fn owner_member_id(mut self, owner_member_id: &str) -> Self {
        self.0.set_query("owner_member_id", &owner_member_id);
        self
    }

    /// O funil lido (`GET /v1/marketing/funnels`). Ausente = o padrão.
    #[inline]
    pub fn funnel_id(mut self, funnel_id: &str) -> Self {
        self.0.set_query("funnel_id", &funnel_id);
        self
    }
}

operation! {
    /// Chamada de `marketing().leads().list_campaign_costs`.
    LeadsListCampaignCosts -> MarketingCampaignCostPage
}
impl LeadsListCampaignCosts {
    /// Tamanho da pagina (aparado pelo servico)
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da pagina seguinte
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(LeadsListCampaignCosts, MarketingCampaignCostPage, items);

operation! {
    /// Chamada de `marketing().leads().list_form_submissions`.
    LeadsListFormSubmissions -> MarketingFormSubmissionPage
}
impl LeadsListFormSubmissions {
    /// Tamanho da pagina (aparado pelo servico)
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da pagina seguinte
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(LeadsListFormSubmissions, MarketingFormSubmissionPage, items);

operation! {
    /// Chamada de `marketing().leads().list_lead_activities`.
    LeadsListLeadActivities -> MarketingLeadActivitiesPage
}
impl LeadsListLeadActivities {
    /// Tamanho da pagina (aparado pelo servico)
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da pagina seguinte
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(LeadsListLeadActivities, MarketingLeadActivitiesPage, items);

operation! {
    /// Chamada de `marketing().leads().list_lead_forms`.
    LeadsListLeadForms -> MarketingLeadFormPage
}
impl LeadsListLeadForms {
    /// Tamanho da pagina (aparado pelo servico)
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da pagina seguinte
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(LeadsListLeadForms, MarketingLeadFormPage, items);

operation! {
    /// Chamada de `marketing().leads().list_leads`.
    LeadsListLeads -> MarketingLeadsPage
}
impl LeadsListLeads {
    /// Busca em nome, empresa, telefone, e-mail e @
    #[inline]
    pub fn query(mut self, query: &str) -> Self {
        self.0.set_query("query", &query);
        self
    }

    /// Cidade; repita a chave para varias (`city=a&city=b`)
    #[inline]
    pub fn city(mut self, city: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.0
            .set_query_list("city", city.into_iter().map(Into::<String>::into));
        self
    }

    /// UF; repetivel
    #[inline]
    pub fn state(mut self, state: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.0
            .set_query_list("state", state.into_iter().map(Into::<String>::into));
        self
    }

    /// Nicho; repetivel
    #[inline]
    pub fn niche(mut self, niche: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.0
            .set_query_list("niche", niche.into_iter().map(Into::<String>::into));
        self
    }

    /// Origem (`manual`, `import`, `business_search`, `instagram`, `meta_ads`, `cnpj`, `referral`, `other`); repetivel
    #[inline]
    pub fn source(mut self, source: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.0
            .set_query_list("source", source.into_iter().map(Into::<String>::into));
        self
    }

    /// Fato de contato (`new`, `contacted`, `replied`, `invalid`); repetivel. O funil e `stage_id`
    #[inline]
    pub fn status(mut self, status: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.0
            .set_query_list("status", status.into_iter().map(Into::<String>::into));
        self
    }

    /// Etiqueta; repetivel, casa quem tem qualquer uma
    #[inline]
    pub fn tag(mut self, tag: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.0
            .set_query_list("tag", tag.into_iter().map(Into::<String>::into));
        self
    }

    /// `yes` ou `no`; ausente = tanto faz
    #[inline]
    pub fn has_phone(mut self, has_phone: &str) -> Self {
        self.0.set_query("has_phone", &has_phone);
        self
    }

    /// `yes` ou `no`; ausente = tanto faz
    #[inline]
    pub fn has_email(mut self, has_email: &str) -> Self {
        self.0.set_query("has_email", &has_email);
        self
    }

    /// `yes` ou `no`; ausente = tanto faz
    #[inline]
    pub fn has_instagram(mut self, has_instagram: &str) -> Self {
        self.0.set_query("has_instagram", &has_instagram);
        self
    }

    /// `yes` ou `no`; ausente = tanto faz
    #[inline]
    pub fn has_website(mut self, has_website: &str) -> Self {
        self.0.set_query("has_website", &has_website);
        self
    }

    /// Nota minima da empresa (decimal em texto)
    #[inline]
    pub fn min_rating(mut self, min_rating: &str) -> Self {
        self.0.set_query("min_rating", &min_rating);
        self
    }

    /// Nota maxima da empresa (decimal em texto)
    #[inline]
    pub fn max_rating(mut self, max_rating: &str) -> Self {
        self.0.set_query("max_rating", &max_rating);
        self
    }

    /// Minimo de avaliacoes
    #[inline]
    pub fn min_reviews(mut self, min_reviews: i32) -> Self {
        self.0.set_query("min_reviews", &min_reviews);
        self
    }

    /// Maximo de avaliacoes
    #[inline]
    pub fn max_reviews(mut self, max_reviews: i32) -> Self {
        self.0.set_query("max_reviews", &max_reviews);
        self
    }

    /// `true` mostra so os bloqueados
    #[inline]
    pub fn only_blocked(mut self, only_blocked: bool) -> Self {
        self.0.set_query("only_blocked", &only_blocked);
        self
    }

    /// Prioridade (`high`, `medium`, `low`); repetivel
    #[inline]
    pub fn priority(mut self, priority: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.0
            .set_query_list("priority", priority.into_iter().map(Into::<String>::into));
        self
    }

    /// Anuncia na Meta: `yes` ou `no`; ausente = tanto faz
    #[inline]
    pub fn advertises_meta(mut self, advertises_meta: &str) -> Self {
        self.0.set_query("advertises_meta", &advertises_meta);
        self
    }

    /// Membro responsavel; repetivel
    #[inline]
    pub fn owner(mut self, owner: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.0
            .set_query_list("owner", owner.into_iter().map(Into::<String>::into));
        self
    }

    /// Etapa do funil (`GET /v1/marketing/stages`); repetivel
    #[inline]
    pub fn stage_id(mut self, stage_id: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.0
            .set_query_list("stage_id", stage_id.into_iter().map(Into::<String>::into));
        self
    }

    /// So os leads com cartao neste funil (`GET /v1/marketing/funnels`); a etapa e `stage_id` passam a ser as do cartao la. Ausente = o padrao
    #[inline]
    pub fn funnel_id(mut self, funnel_id: &str) -> Self {
        self.0.set_query("funnel_id", &funnel_id);
        self
    }

    /// So os leads entregues por este pacote
    #[inline]
    pub fn lead_pack_id(mut self, lead_pack_id: &str) -> Self {
        self.0.set_query("lead_pack_id", &lead_pack_id);
        self
    }

    /// `true` mostra so quem tem celular
    #[inline]
    pub fn only_mobile(mut self, only_mobile: bool) -> Self {
        self.0.set_query("only_mobile", &only_mobile);
        self
    }

    /// `true` mostra so os esquecidos: etapa em andamento e nenhuma tarefa aberta (`/v1/work/tasks`)
    #[inline]
    pub fn only_forgotten(mut self, only_forgotten: bool) -> Self {
        self.0.set_query("only_forgotten", &only_forgotten);
        self
    }

    /// `true` mostra so os parados: etapa em andamento com limite (`stale_after_days`) e o lead nela ha mais dias que ele
    #[inline]
    pub fn only_stale(mut self, only_stale: bool) -> Self {
        self.0.set_query("only_stale", &only_stale);
        self
    }

    /// `true` mostra so os que estao entrando no funil: o funil ja esta no quadro de referencia e o lead ainda nao tem cartao la
    #[inline]
    pub fn only_entering(mut self, only_entering: bool) -> Self {
        self.0.set_query("only_entering", &only_entering);
        self
    }

    /// Faixa da nota (`cold`, `warm`, `hot`); repetivel. O lead ainda sem nota nao casa
    #[inline]
    pub fn score_band(mut self, score_band: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.0.set_query_list(
            "score_band",
            score_band.into_iter().map(Into::<String>::into),
        );
        self
    }

    /// `recent` (padrao), `reviews`, `rating`, `updated` ou `score` (maior nota primeiro, sem nota por ultimo). O cursor so vale para a mesma ordem
    #[inline]
    pub fn sort(mut self, sort: &str) -> Self {
        self.0.set_query("sort", &sort);
        self
    }

    /// Tamanho da pagina (aparado pelo servico)
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da pagina seguinte
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(LeadsListLeads, MarketingLeadsPage, items);

operation! {
    /// Chamada de `marketing().leads().list_legitimate_interest`.
    LeadsListLegitimateInterest -> MarketingLegitimateInterestPage
}
impl LeadsListLegitimateInterest {
    /// Tamanho da pagina (aparado pelo servico)
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da pagina seguinte
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(
    LeadsListLegitimateInterest,
    MarketingLegitimateInterestPage,
    items
);

operation! {
    /// Chamada de `marketing().leads().list_stages`.
    LeadsListStages -> MarketingFunnel
}
impl LeadsListStages {
    /// O funil (Snowflake). Ausente ou vazio = o funil padrão.
    #[inline]
    pub fn funnel_id(mut self, funnel_id: &str) -> Self {
        self.0.set_query("funnel_id", &funnel_id);
        self
    }
}

operation! {
    /// Chamada de `marketing().leads().reorder_stages`.
    LeadsReorderStages -> MarketingFunnel
}
impl LeadsReorderStages {
    /// O funil (Snowflake). Ausente ou vazio = o funil padrão.
    #[inline]
    pub fn funnel_id(mut self, funnel_id: &str) -> Self {
        self.0.set_query("funnel_id", &funnel_id);
        self
    }
}

operation! {
    /// Chamada de `marketing().leads().rotate_lead_form_token`.
    LeadsRotateLeadFormToken -> MarketingLeadForm
}
impl LeadsRotateLeadFormToken {
    /// Opcional, 1 a 128 caracteres ASCII visiveis. Repetir a troca com a chave da ultima devolve o token que ela gerou, sem girar de novo
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}
