//! Chamadas com parâmetros opcionais do módulo `flow`.
// Gerado por scripts/generate.ts. Não edite.

use super::{
    EtlPipelineDto, EtlPipelinePageDto, EtlRunDto, EtlRunPageDto, EtlScheduleDto,
    EtlSchedulePageDto, FlowDto, FlowRunStatsDto, FlowRunsPageDto, FlowVersionsPageDto,
    FlowsPageDto, InboundEndpointDto, ManualRunStartedDto,
};
use crate::call::{operation, paginated};

operation! {
    /// Chamada de `flow().create_etl_pipeline`.
    CreateEtlPipeline -> EtlPipelineDto
}
impl CreateEtlPipeline {
    /// Chave de idempotencia da criacao (1 a 128 caracteres ASCII visiveis), da pessoa: o mesmo pedido repetido devolve a transformacao criada na primeira vez, e a mesma chave com outro nome, descricao, desenho ou localidade da 409 `idempotency_key_reused`
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `flow().create_etl_schedule`.
    CreateEtlSchedule -> EtlScheduleDto
}
impl CreateEtlSchedule {
    /// Chave de idempotencia da criacao (1 a 128 caracteres ASCII visiveis), da pessoa: o mesmo pedido repetido devolve a agenda criada na primeira vez, e a mesma chave com outra transformacao, cadencia, fuso, fontes ou estado da 409 `idempotency_key_reused`. Vale enquanto a agenda existir
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `flow().create_flow`.
    CreateFlow -> FlowDto
}
impl CreateFlow {
    /// Chave de idempotencia da criacao (1 a 128 caracteres ASCII visiveis), da pessoa: o mesmo pedido repetido devolve o fluxo criado na primeira vez, e a mesma chave com outro nome, escopo ou desenho da 409 `idempotency_key_reused`. Vale enquanto o fluxo existir
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `flow().list_etl_pipelines`.
    ListEtlPipelines -> EtlPipelinePageDto
}
impl ListEtlPipelines {
    /// `true` lista as arquivadas
    #[inline]
    pub fn archived(mut self, archived: bool) -> Self {
        self.0.set_query("archived", &archived);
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
paginated!(ListEtlPipelines, EtlPipelinePageDto, items);

operation! {
    /// Chamada de `flow().list_etl_runs`.
    ListEtlRuns -> EtlRunPageDto
}
impl ListEtlRuns {
    /// Só as execuções desta transformação
    #[inline]
    pub fn pipeline_id(mut self, pipeline_id: &str) -> Self {
        self.0.set_query("pipeline_id", &pipeline_id);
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
paginated!(ListEtlRuns, EtlRunPageDto, items);

operation! {
    /// Chamada de `flow().list_etl_schedules`.
    ListEtlSchedules -> EtlSchedulePageDto
}
impl ListEtlSchedules {
    /// Só as agendas desta transformação
    #[inline]
    pub fn pipeline_id(mut self, pipeline_id: &str) -> Self {
        self.0.set_query("pipeline_id", &pipeline_id);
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
paginated!(ListEtlSchedules, EtlSchedulePageDto, items);

operation! {
    /// Chamada de `flow().list_flow_runs`.
    ListFlowRuns -> FlowRunsPageDto
}
impl ListFlowRuns {
    /// Tamanho da página. Aparado pelo serviço (default 25, teto 100).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor **opaco**. O cliente devolve o que recebeu; nunca monta.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(ListFlowRuns, FlowRunsPageDto, items);

operation! {
    /// Chamada de `flow().list_flows`.
    ListFlows -> FlowsPageDto
}
impl ListFlows {
    /// Tamanho da página. Aparado pelo serviço (default 25, teto 100).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor **opaco**. O cliente devolve o que recebeu; nunca monta.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(ListFlows, FlowsPageDto, items);

operation! {
    /// Chamada de `flow().list_flow_versions`.
    ListFlowVersions -> FlowVersionsPageDto
}
impl ListFlowVersions {
    /// Tamanho da página. Aparado pelo serviço (default 25, teto 100).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor **opaco**. O cliente devolve o que recebeu; nunca monta.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(ListFlowVersions, FlowVersionsPageDto, items);

operation! {
    /// Chamada de `flow().list_runs`.
    ListRuns -> FlowRunsPageDto
}
impl ListRuns {
    /// Só as voltas deste fluxo.
    #[inline]
    pub fn flow_id(mut self, flow_id: &str) -> Self {
        self.0.set_query("flow_id", &flow_id);
        self
    }

    /// Só as voltas com este desfecho (`started`, `waiting`, `executed`,
    /// `filtered`, `suppressed`, `failed`).
    #[inline]
    pub fn outcome(mut self, outcome: &str) -> Self {
        self.0.set_query("outcome", &outcome);
        self
    }

    /// Só as voltas deste tipo de evento.
    #[inline]
    pub fn event_type(mut self, event_type: &str) -> Self {
        self.0.set_query("event_type", &event_type);
        self
    }

    /// Só as voltas deste fato (Snowflake do evento).
    #[inline]
    pub fn event_id(mut self, event_id: &str) -> Self {
        self.0.set_query("event_id", &event_id);
        self
    }

    /// Tamanho da página. Aparado pelo serviço (default 25, teto 100).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor **opaco**. O cliente devolve o que recebeu; nunca monta.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(ListRuns, FlowRunsPageDto, items);

operation! {
    /// Chamada de `flow().rotate_inbound_endpoint`.
    RotateInboundEndpoint -> InboundEndpointDto
}
impl RotateInboundEndpoint {
    /// Chave de idempotencia do giro (1 a 128 caracteres ASCII visiveis), da pessoa: o giro repetido com a mesma chave do ultimo giro devolve o endereco daquele giro, sem girar de novo. Sem ela, cada pedido gira
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `flow().run_flow_now`.
    RunFlowNow -> ManualRunStartedDto
}
impl RunFlowNow {
    /// Chave de idempotencia; vale o mesmo que `idempotency_key` no corpo, e os dois diferentes dao 422
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `flow().run_stats`.
    RunStats -> FlowRunStatsDto
}
impl RunStats {
    /// Dias para trás, de 1 a 90. Ausente = 30.
    #[inline]
    pub fn days(mut self, days: i32) -> Self {
        self.0.set_query("days", &days);
        self
    }
}

operation! {
    /// Chamada de `flow().start_etl_local_run`.
    StartEtlLocalRun -> EtlRunDto
}
impl StartEtlLocalRun {
    /// Como em `.../runs`
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `flow().start_etl_run`.
    StartEtlRun -> EtlRunDto
}
impl StartEtlRun {
    /// Chave do pedido (1 a 128 ASCII visíveis); obrigatória aqui ou em `idempotency_key` no corpo. Repetir devolve a mesma execução
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `flow().test_flow`.
    TestFlow -> ManualRunStartedDto
}
impl TestFlow {
    /// Chave de idempotencia; vale o mesmo que `idempotency_key` no corpo, e os dois diferentes dao 422
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}
