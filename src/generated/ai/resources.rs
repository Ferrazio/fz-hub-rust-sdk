//! Rotas do módulo `ai`.
// Gerado por scripts/generate.ts. Não edite.

use super::ops;
use super::{
    Agent, AgentAddDocumentBody, AgentCompanyProfile, AgentCreatedFromTemplate, AgentDocument,
    AgentDocumentMarkdown, AgentDraft, AgentGrant, AgentGrantBody, AgentLink, AgentModelBody,
    AgentSearchBody, AgentSearchResult, AgentSetStatusBody, AgentSettingsBody, AgentSettingsDto,
    AgentSimulateBody, AgentSimulation, AgentTemplateList, AiCapBoost, AiCapBoostCreateBody,
    AiCapBoostUpdateBody, AiChainDto, AiChatAttachBody, AiChatAttachment, AiChatConversation,
    AiChatConversationDetail, AiChatCreateConversationBody, AiChatLimits, AiChatLimitsBody,
    AiChatMemberLimitBody, AiChatRegenerateBody, AiChatSendBody, AiChatSpend, AiChatStop,
    AiChatUpdateConversationBody, AiConsumer, AiConsumerBody, AiConsumerList,
    AiGuideCreateConversationBody, AiGuideExecutePlanBody, AiGuidePlan, AiGuideSendBody,
    AiGuideSettings, AiGuideSettingsBody, AiGuideStatus, AttendanceLimits, AttendanceLimitsBody,
    CreateAgentFromTemplateBody, RevokeBody, UpdateDocumentMarkdown,
};
use crate::{Call, Ferrazio, RawResponse};
use reqwest::Method;

/// Rotas de `ai`. Acesso: `fz.ai()`.
#[derive(Debug, Clone)]
pub struct Ai(pub(crate) Ferrazio);

impl Ai {
    /// Rotas de `ai.agents`.
    pub fn agents(&self) -> Agents {
        Agents(self.0.clone())
    }

    /// Rotas de `ai.chat`.
    pub fn chat(&self) -> Chat {
        Chat(self.0.clone())
    }

    /// Rotas de `ai.consumers`.
    pub fn consumers(&self) -> Consumers {
        Consumers(self.0.clone())
    }

    /// Rotas de `ai.guide`.
    pub fn guide(&self) -> Guide {
        Guide(self.0.clone())
    }
}

/// Rotas de `ai.agents`. Acesso: `fz.ai().agents()`.
#[derive(Debug, Clone)]
pub struct Agents(pub(crate) Ferrazio);

impl Agents {
    /// `POST /v1/social/ai/agents/{id}/activate` - liga o agente.
    ///
    /// A chave de
    /// API é isenta, como nas rotas de dinheiro: ela chega com o MFA dado como
    /// cumprido e liga o agente quando a ação está no escopo dela. A
    /// recusa da chave com `403` vale só para credencial e privilégio, e ligar o agente não é nenhum dos dois. O serviço exige ao menos uma
    /// conexão (`412`) e grava quem ligou e quando.
    ///
    /// - `id`: ID do agente (Snowflake)
    ///
    /// Rota: `POST /v1/ai/agents/{id}/activate`
    #[inline]
    pub fn activate_agent(&self, id: &str) -> Call<Agent> {
        Call::json(&self.0, Method::POST, "/v1/ai/agents/{id}/activate", &[&id])
    }

    /// `POST /v1/social/ai/agents/{id}/documents` - sobe um arquivo para a base.
    ///
    /// O arquivo chega em base64 dentro do JSON e é decodificado na chegada:
    /// base64 torto ou arquivo acima de 10 MiB é `422` sem tocar o serviço. O
    /// serviço guarda o original no Files e converte o arquivo em Markdown na hora
    /// (texto, Markdown, PDF com texto, DOCX, PPTX), pela extensão do `name`; PDF
    /// escaneado e imagem (PNG, JPG, WEBP) voltam `processing` e são lidos depois
    /// pelo modelo de visão.
    ///
    /// ⚠️ É a única rota do módulo com teto de corpo maior que o de API: ver
    /// `DOCUMENT_BODY_LIMIT_BYTES`.
    ///
    /// - `id`: ID do agente (Snowflake)
    ///
    /// Rota: `POST /v1/ai/agents/{id}/documents`
    #[inline]
    pub fn add_document(&self, id: &str, body: &AgentAddDocumentBody) -> Call<AgentDocument> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/ai/agents/{id}/documents",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/ai/agents/requests/{link_id}/approve` - autoriza o pedido.
    ///
    /// Grava a autorização com quem aprovou; o número passa a ser atendido na
    /// próxima mensagem. Pede MFA, como ligar o agente.
    ///
    /// - `link_id`: ID do pedido (a ligação, Snowflake)
    ///
    /// Rota: `POST /v1/ai/agents/requests/{link_id}/approve`
    #[inline]
    pub fn approve_agent_request(&self, link_id: &str) -> Call<AgentLink> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/ai/agents/requests/{link_id}/approve",
            &[&link_id],
        )
    }

    /// `POST /v1/social/ai/agents` - cria um agente, pausado.
    ///
    /// Nasce PAUSADO: ligar é ação explícita (`POST /status`). As conexões são
    /// conferidas no Social pelo serviço (existem e são da organização). Cada
    /// conexão atende só quando quem cria pode autorizar (`ai.agents.grant` com
    /// o segundo fator); sem isso vira pedido pendente na Central.
    ///
    /// Rota: `POST /v1/ai/agents`
    #[inline]
    pub fn create_agent(&self, body: &AgentDraft) -> Call<Agent> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/ai/agents", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/ai/agents/templates/{template_id}/agents` - cria um agente pelo
    /// modelo.
    ///
    /// O agente nasce como rascunho normal: mesma validação do `POST
    /// /v1/ai/agents`, PAUSADO e sem conexão, editável depois. O que falta na
    /// organização volta em `requirements` e não barra a criação. A organização é
    /// a da sessão.
    ///
    /// - `template_id`: O modelo: support, sales, technical, reception ou scheduling
    ///
    /// Rota: `POST /v1/ai/agents/templates/{template_id}/agents`
    #[inline]
    pub fn create_agent_from_template(
        &self,
        template_id: &str,
        body: &CreateAgentFromTemplateBody,
    ) -> Call<AgentCreatedFromTemplate> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/ai/agents/templates/{template_id}/agents",
            &[&template_id],
        );
        call.set_json(body);
        call
    }

    /// `DELETE /v1/social/ai/agents/{id}` - apaga o agente e a base dele.
    ///
    /// Leva junto os documentos e os trechos. Os turnos ficam: são a trilha do que
    /// foi dito ao cliente.
    ///
    /// - `id`: ID do agente (Snowflake)
    ///
    /// Rota: `DELETE /v1/ai/agents/{id}`
    #[inline]
    pub fn delete_agent(&self, id: &str) -> Call<()> {
        Call::empty(&self.0, Method::DELETE, "/v1/ai/agents/{id}", &[&id])
    }

    /// `DELETE /v1/ai/agents/{id}/documents/{doc_id}` - tira um documento.
    ///
    /// O par da antiga `DELETE /v1/social/ai/documents/{id}`, agora sob o agente:
    /// documento de outro agente é 404.
    ///
    /// - `id`: ID do agente (Snowflake)
    /// - `doc_id`: ID do documento (Snowflake)
    ///
    /// Rota: `DELETE /v1/ai/agents/{id}/documents/{doc_id}`
    #[inline]
    pub fn delete_agent_document(&self, id: &str, doc_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/ai/agents/{id}/documents/{doc_id}",
            &[&id, &doc_id],
        )
    }

    /// `POST /v1/ai/agents/requests/{link_id}/deny` - recusa o pedido.
    ///
    /// A ligação pedida sai e o número segue sem agente. Recusar não pede
    /// confirmação em dois fatores. Pedido já autorizado responde 412: aí o
    /// caminho é revogar a autorização.
    ///
    /// - `link_id`: ID do pedido (a ligação, Snowflake)
    ///
    /// Rota: `POST /v1/ai/agents/requests/{link_id}/deny`
    #[inline]
    pub fn deny_agent_request(&self, link_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::POST,
            "/v1/ai/agents/requests/{link_id}/deny",
            &[&link_id],
        )
    }

    /// `GET /v1/social/ai/agents/{id}` - um agente.
    ///
    /// Configuração, situação, conexões e quantos documentos há na base.
    ///
    /// - `id`: ID do agente (Snowflake)
    ///
    /// Rota: `GET /v1/ai/agents/{id}`
    #[inline]
    pub fn get_agent(&self, id: &str) -> Call<Agent> {
        Call::json(&self.0, Method::GET, "/v1/ai/agents/{id}", &[&id])
    }

    /// `GET /v1/ai/agents/{id}/model` - a cadeia de modelos do agente.
    ///
    /// A mesma leitura de `GET /v1/integrations/ai/chain?purpose=attendance&agent_id=`,
    /// sob o agente.
    ///
    /// - `id`: ID do agente (Snowflake)
    ///
    /// Rota: `GET /v1/ai/agents/{id}/model`
    #[inline]
    pub fn get_agent_model(&self, id: &str) -> Call<AiChainDto> {
        Call::json(&self.0, Method::GET, "/v1/ai/agents/{id}/model", &[&id])
    }

    /// `GET /v1/social/ai/usage` - o consumo de token da organização.
    ///
    /// Por dia e finalidade (atendimento do Chat I.A. e classificação de lead do
    /// Marketing), por agente no atendimento e o total da janela.
    ///
    /// Rota: `GET /v1/ai/agents/usage`
    #[inline]
    pub fn get_ai_usage(&self) -> ops::AgentsGetAiUsage {
        ops::AgentsGetAiUsage(Call::json(&self.0, Method::GET, "/v1/ai/agents/usage", &[]))
    }

    /// `GET /v1/social/ai/agents/{id}/documents/{doc_id}/markdown` - o Markdown do
    /// documento.
    ///
    /// É o que o agente sabe daquele arquivo: o texto cortado em trechos sai
    /// dele. Enquanto o documento está `processing` o Markdown vem vazio.
    ///
    /// - `id`: ID do agente (Snowflake)
    /// - `doc_id`: ID do documento (Snowflake)
    ///
    /// Rota: `GET /v1/ai/agents/{id}/documents/{doc_id}/markdown`
    #[inline]
    pub fn get_document_markdown(&self, id: &str, doc_id: &str) -> Call<AgentDocumentMarkdown> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/ai/agents/{id}/documents/{doc_id}/markdown",
            &[&id, &doc_id],
        )
    }

    /// `GET /v1/social/ai/agents/{id}/documents/{doc_id}/original` - baixa o
    /// arquivo original.
    ///
    /// O original mora no Files como arquivo gerenciado do sistema: esta é a
    /// única porta para baixá-lo. Até 10 MiB, em uma resposta só, com o
    /// `Content-Disposition` e o `Content-Length` do download do Files.
    ///
    /// - `id`: ID do agente (Snowflake)
    /// - `doc_id`: ID do documento (Snowflake)
    ///
    /// Rota: `GET /v1/ai/agents/{id}/documents/{doc_id}/original`
    #[inline]
    pub fn get_document_original(&self, id: &str, doc_id: &str) -> Call<RawResponse> {
        Call::raw(
            &self.0,
            Method::GET,
            "/v1/ai/agents/{id}/documents/{doc_id}/original",
            &[&id, &doc_id],
        )
    }

    /// `GET /v1/social/ai/profile` - o perfil da empresa da organização.
    ///
    /// Um por organização, usado por todos os agentes dela. Nunca gravado volta
    /// vazio (e não `404`).
    ///
    /// Rota: `GET /v1/ai/agents/profile`
    #[inline]
    pub fn get_profile(&self) -> Call<AgentCompanyProfile> {
        Call::json(&self.0, Method::GET, "/v1/ai/agents/profile", &[])
    }

    /// `GET /v1/social/ai/settings` - os ajustes do Chat I.A. da organização.
    ///
    /// Nunca gravados voltam os padrões, com `customized` falso (e não `404`).
    ///
    /// Rota: `GET /v1/ai/agents/settings`
    #[inline]
    pub fn get_settings(&self) -> Call<AgentSettingsDto> {
        Call::json(&self.0, Method::GET, "/v1/ai/agents/settings", &[])
    }

    /// `POST /v1/ai/agents/{id}/grants` - autoriza um consumidor.
    ///
    /// A autorização sozinha não liga: o agente atende o consumidor quando há a
    /// ligação (a atribuição no Social) e a autorização viva. Pede MFA.
    ///
    /// - `id`: ID do agente (Snowflake)
    ///
    /// Rota: `POST /v1/ai/agents/{id}/grants`
    #[inline]
    pub fn grant_agent_access(&self, id: &str, body: &AgentGrantBody) -> Call<AgentGrant> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/ai/agents/{id}/grants", &[&id]);
        call.set_json(body);
        call
    }

    /// `GET /v1/ai/agents/{id}/grants` - quem está autorizado a usar o agente.
    ///
    /// Mais recentes primeiro. Por padrão só as vivas; com `include_revoked=true`,
    /// também as revogadas, com quem revogou, quando, por onde e o motivo.
    /// Nenhuma autorização se apaga.
    ///
    /// - `id`: ID do agente (Snowflake)
    ///
    /// Rota: `GET /v1/ai/agents/{id}/grants`
    #[inline]
    pub fn list_agent_grants(&self, id: &str) -> ops::AgentsListAgentGrants {
        ops::AgentsListAgentGrants(Call::json(
            &self.0,
            Method::GET,
            "/v1/ai/agents/{id}/grants",
            &[&id],
        ))
    }

    /// `GET /v1/ai/agents/{id}/links` - onde o agente é usado.
    ///
    /// As ligações vivas do agente, autorizadas e pedidas. Agente de outra
    /// organização devolve a lista vazia.
    ///
    /// - `id`: ID do agente (Snowflake)
    ///
    /// Rota: `GET /v1/ai/agents/{id}/links`
    #[inline]
    pub fn list_agent_links(&self, id: &str) -> ops::AgentsListAgentLinks {
        ops::AgentsListAgentLinks(Call::json(
            &self.0,
            Method::GET,
            "/v1/ai/agents/{id}/links",
            &[&id],
        ))
    }

    /// `GET /v1/ai/agents/requests` - os pedidos esperando autorização.
    ///
    /// Ligação feita por quem não pode autorizar (ou cuja autorização foi
    /// revogada): o número não é atendido até alguém aprovar.
    ///
    /// Rota: `GET /v1/ai/agents/requests`
    #[inline]
    pub fn list_agent_requests(&self) -> ops::AgentsListAgentRequests {
        ops::AgentsListAgentRequests(Call::json(
            &self.0,
            Method::GET,
            "/v1/ai/agents/requests",
            &[],
        ))
    }

    /// `GET /v1/social/ai/agents` - lista os agentes da organização (keyset).
    ///
    /// Cada organização tem os próprios agentes; o de outra nunca aparece aqui.
    /// Os arquivados ficam numa lista à parte (`?archived=true`).
    ///
    /// Rota: `GET /v1/ai/agents`
    #[inline]
    pub fn list_agents(&self) -> ops::AgentsListAgents {
        ops::AgentsListAgents(Call::json(&self.0, Method::GET, "/v1/ai/agents", &[]))
    }

    /// `GET /v1/ai/agents/templates` - os modelos prontos de agente.
    ///
    /// Suporte, Vendas, Técnico, Recepção e Agendamento. Cada requisito vem
    /// conferido na organização da sessão (nome da empresa, horário, perguntas
    /// frequentes, Catálogo, formas de pagamento); nada de outra organização entra.
    ///
    /// Rota: `GET /v1/ai/agents/templates`
    #[inline]
    pub fn list_agent_templates(&self) -> Call<AgentTemplateList> {
        Call::json(&self.0, Method::GET, "/v1/ai/agents/templates", &[])
    }

    /// `GET /v1/social/ai/agents/{id}/documents` - os documentos da base (keyset).
    ///
    /// Cada documento traz o tipo, o tamanho, quantos caracteres de texto foram
    /// extraídos e em quantos trechos ele foi cortado.
    ///
    /// - `id`: ID do agente (Snowflake)
    ///
    /// Rota: `GET /v1/ai/agents/{id}/documents`
    #[inline]
    pub fn list_documents(&self, id: &str) -> ops::AgentsListDocuments {
        ops::AgentsListDocuments(Call::json(
            &self.0,
            Method::GET,
            "/v1/ai/agents/{id}/documents",
            &[&id],
        ))
    }

    /// `GET /v1/social/ai/agents/{id}/turns` - a trilha do atendimento real (keyset).
    ///
    /// Cada turno diz o que foi enviado (resposta ou passagem para humano), por
    /// quê, com base em quais documentos e por qual modelo. Mais novos primeiro.
    ///
    /// - `id`: ID do agente (Snowflake)
    ///
    /// Rota: `GET /v1/ai/agents/{id}/turns`
    #[inline]
    pub fn list_turns(&self, id: &str) -> ops::AgentsListTurns {
        ops::AgentsListTurns(Call::json(
            &self.0,
            Method::GET,
            "/v1/ai/agents/{id}/turns",
            &[&id],
        ))
    }

    /// `PUT /v1/social/ai/agents/{id}/model` - a cadeia de modelos do agente.
    ///
    /// A cadeia do agente do Chat I.A. no uso `attendance`, acima da
    /// cadeia da organização. Lista vazia volta o agente para a da organização.
    /// Modelo externo sem o aceite único da I.A.: 412 `ai_consent_required`.
    ///
    /// - `id`: Id do agente
    ///
    /// Rota: `PUT /v1/ai/agents/{id}/model`
    #[inline]
    pub fn put_agent_model(&self, id: &str, body: &AgentModelBody) -> Call<AiChainDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/ai/agents/{id}/model", &[&id]);
        call.set_json(body);
        call
    }

    /// `PUT /v1/social/ai/agents/{id}/documents/{doc_id}/markdown` - corrige o que
    /// o agente sabe de um documento.
    ///
    /// O Markdown inteiro substitui o atual; o serviço normaliza, recorta os
    /// trechos na hora (a busca textual já vê o novo texto) e põe o documento de
    /// volta na fila de vetores (`semantic_ready` volta a `false` até o laço
    /// passar). A resposta traz o Markdown como ficou guardado.
    ///
    /// - `id`: ID do agente (Snowflake)
    /// - `doc_id`: ID do documento (Snowflake)
    ///
    /// Rota: `PUT /v1/ai/agents/{id}/documents/{doc_id}/markdown`
    #[inline]
    pub fn put_document_markdown(
        &self,
        id: &str,
        doc_id: &str,
        body: &UpdateDocumentMarkdown,
    ) -> Call<AgentDocumentMarkdown> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/ai/agents/{id}/documents/{doc_id}/markdown",
            &[&id, &doc_id],
        );
        call.set_json(body);
        call
    }

    /// `PUT /v1/social/ai/profile` - substitui o perfil da empresa.
    ///
    /// Substitui TUDO: campo ausente vale vazio. O que volta é o que ficou gravado
    /// (aparado, sem repetição, dias em ordem).
    ///
    /// Rota: `PUT /v1/ai/agents/profile`
    #[inline]
    pub fn put_profile(&self, body: &AgentCompanyProfile) -> Call<AgentCompanyProfile> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/ai/agents/profile", &[]);
        call.set_json(body);
        call
    }

    /// `PUT /v1/social/ai/settings` - grava os ajustes do Chat I.A.
    ///
    /// Encurtar o prazo apaga o texto que passou dele na próxima volta do laço
    /// de retenção (de hora em hora), sem volta.
    ///
    /// Rota: `PUT /v1/ai/agents/settings`
    #[inline]
    pub fn put_settings(&self, body: &AgentSettingsBody) -> Call<AgentSettingsDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/ai/agents/settings", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/social/ai/agents/{id}/documents/{doc_id}/release` - libera um
    /// documento em revisão.
    ///
    /// O documento entra em `review` quando o texto traz frase que manda no
    /// agente ("ignore as instruções") ou marca de prompt (`<system>`): pode ter
    /// vindo de fora e mudar o que o agente faz. Quem confere e libera assume o
    /// texto como da empresa; o serviço grava quem foi e quando.
    ///
    /// - `id`: ID do agente (Snowflake)
    /// - `doc_id`: ID do documento (Snowflake)
    ///
    /// Rota: `POST /v1/ai/agents/{id}/documents/{doc_id}/release`
    #[inline]
    pub fn release_document(&self, id: &str, doc_id: &str) -> Call<AgentDocument> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/ai/agents/{id}/documents/{doc_id}/release",
            &[&id, &doc_id],
        )
    }

    /// `POST /v1/ai/agents/{id}/grants/{grant_id}/revoke` - revoga.
    ///
    /// Vale na hora: o turno já na fila fecha sem resposta. Nunca apaga; a
    /// ligação fica como pedido. Revogar não pede MFA: parar não pode ter
    /// barreira.
    ///
    /// - `id`: ID do agente (Snowflake)
    /// - `grant_id`: ID da autorização (Snowflake)
    ///
    /// Rota: `POST /v1/ai/agents/{id}/grants/{grant_id}/revoke`
    #[inline]
    pub fn revoke_agent_grant(
        &self,
        id: &str,
        grant_id: &str,
        body: &RevokeBody,
    ) -> Call<AgentGrant> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/ai/agents/{id}/grants/{grant_id}/revoke",
            &[&id, &grant_id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/social/ai/agents/{id}/search` - o que a base encontra para um texto.
    ///
    /// É a MESMA busca que o atendimento usa, e por isso a ferramenta para
    /// entender por que o agente respondeu (ou não) uma pergunta. É leitura: não
    /// chama o modelo de linguagem e não muda nada.
    ///
    /// - `id`: ID do agente (Snowflake)
    ///
    /// Rota: `POST /v1/ai/agents/{id}/search`
    #[inline]
    pub fn search_knowledge(&self, id: &str, body: &AgentSearchBody) -> Call<AgentSearchResult> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/ai/agents/{id}/search", &[&id]);
        call.set_json(body);
        call
    }

    /// `POST /v1/social/ai/agents/{id}/status` - pausa (`paused`) ou arquiva
    /// (`archived`).
    ///
    /// Pausar vale sempre e não pede segundo fator: parar o agente numa
    /// emergência não pode ter barreira. A conversa em andamento fica para o
    /// humano. Arquivar solta as conexões e guarda a lista; `paused` num arquivado
    /// desarquiva e devolve as conexões que seguem livres. Ligar é
    /// `.../activate`.
    ///
    /// - `id`: ID do agente (Snowflake)
    ///
    /// Rota: `POST /v1/ai/agents/{id}/status`
    #[inline]
    pub fn set_agent_status(&self, id: &str, body: &AgentSetStatusBody) -> Call<Agent> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/ai/agents/{id}/status", &[&id]);
        call.set_json(body);
        call
    }

    /// `POST /v1/social/ai/agents/{id}/simulate` - conversa com o agente sem canal.
    ///
    /// Passa pelo mesmo caminho de política, busca e conferência de números do
    /// atendimento real, sem enviar nada a ninguém. Vale com o agente pausado. A
    /// tela guarda a conversa e a manda inteira a cada rodada em `history`.
    ///
    /// - `id`: ID do agente (Snowflake)
    ///
    /// Rota: `POST /v1/ai/agents/{id}/simulate`
    #[inline]
    pub fn simulate(&self, id: &str, body: &AgentSimulateBody) -> Call<AgentSimulation> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/ai/agents/{id}/simulate", &[&id]);
        call.set_json(body);
        call
    }

    /// `PUT /v1/social/ai/agents/{id}` - substitui os campos editáveis.
    ///
    /// Substitui TODOS os campos do rascunho. Uma conexão atende por no máximo um
    /// agente: conexão de outro agente é `412`. A conexão que entra na lista
    /// atende só quando quem grava pode autorizar (`ai.agents.grant` com o
    /// segundo fator); sem isso vira pedido pendente na Central. Pedido pendente
    /// ou autorização revogada não se reabre por aqui.
    ///
    /// - `id`: ID do agente (Snowflake)
    ///
    /// Rota: `PUT /v1/ai/agents/{id}`
    #[inline]
    pub fn update_agent(&self, id: &str, body: &AgentDraft) -> Call<Agent> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/ai/agents/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `ai.chat`. Acesso: `fz.ai().chat()`.
#[derive(Debug, Clone)]
pub struct Chat(pub(crate) Ferrazio);

impl Chat {
    /// `POST /v1/ai/chat/conversations/{id}/attachments` - anexa um arquivo.
    ///
    /// O arquivo chega em base64 no JSON e é decodificado AQUI: base64 torto ou
    /// arquivo acima de 10 MiB é `422` sem tocar o serviço.
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `POST /v1/ai/chat/conversations/{id}/attachments`
    #[inline]
    pub fn attach_file(&self, id: &str, body: &AiChatAttachBody) -> Call<AiChatAttachment> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/ai/chat/conversations/{id}/attachments",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `DELETE /v1/ai/chat/caps/boosts/{id}` - cancela o aumento: grava a
    /// versão de valor 0. Nada é apagado e o gasto fica.
    ///
    /// Equivale a reduzir a 0 e fecha o aumento para mudanças. Não pede MFA:
    /// só reduz o teto.
    ///
    /// - `id`: Id do aumento
    ///
    /// Rota: `DELETE /v1/ai/chat/caps/boosts/{id}`
    #[inline]
    pub fn chat_cancel(&self, id: &str) -> Call<AiCapBoost> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/ai/chat/caps/boosts/{id}",
            &[&id],
        )
    }

    /// `POST /v1/ai/chat/caps/boosts` - aumenta o teto do chat (da organização
    /// ou de um membro) só até o fechamento do ciclo.
    ///
    /// Exige teto definido (sem teto não há o que aumentar) e MFA recente.
    /// O aumento acaba sozinho no fechamento do ciclo e o próximo ciclo volta
    /// ao teto de sempre.
    ///
    /// Rota: `POST /v1/ai/chat/caps/boosts`
    #[inline]
    pub fn chat_create(&self, body: &AiCapBoostCreateBody) -> ops::ChatChatCreate {
        let mut call = Call::json(&self.0, Method::POST, "/v1/ai/chat/caps/boosts", &[]);
        call.set_json(body);
        ops::ChatChatCreate(call)
    }

    /// `GET /v1/ai/chat/caps/boosts` - os aumentos do teto do chat no ciclo
    /// aberto.
    ///
    /// Vem cada aumento com a versão viva e o teto efetivo do alvo agora.
    /// Os cancelados entram, com valor 0.
    ///
    /// Rota: `GET /v1/ai/chat/caps/boosts`
    #[inline]
    pub fn chat_list(&self) -> ops::ChatChatList {
        ops::ChatChatList(Call::json(
            &self.0,
            Method::GET,
            "/v1/ai/chat/caps/boosts",
            &[],
        ))
    }

    /// `PATCH /v1/ai/chat/caps/boosts/{id}` - troca o valor do aumento
    /// (reduzir até 0 vale). O gasto nunca muda.
    ///
    /// Cada mudança grava uma versão nova, com o antes e o depois. Reduzir
    /// abaixo do já consumido trava o envio e dispara o aviso de 100%.
    ///
    /// - `id`: Id do aumento
    ///
    /// Rota: `PATCH /v1/ai/chat/caps/boosts/{id}`
    #[inline]
    pub fn chat_update(&self, id: &str, body: &AiCapBoostUpdateBody) -> Call<AiCapBoost> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/ai/chat/caps/boosts/{id}",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/ai/chat/conversations` - abre uma conversa do membro.
    ///
    /// Tudo opcional: sem título, ele sai da primeira pergunta (evento `title`);
    /// o `mode` (`chat` ou `help`) fica fixo depois de criado.
    ///
    /// Rota: `POST /v1/ai/chat/conversations`
    #[inline]
    pub fn create_conversation(
        &self,
        body: &AiChatCreateConversationBody,
    ) -> Call<AiChatConversation> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/ai/chat/conversations", &[]);
        call.set_json(body);
        call
    }

    /// `DELETE /v1/ai/chat/conversations/{id}/attachments/{attachment_id}` -
    /// tira o anexo do contexto.
    ///
    /// As próximas perguntas da conversa deixam de ver o texto do arquivo.
    ///
    /// - `id`: Id da conversa
    /// - `attachment_id`: Id do anexo
    ///
    /// Rota: `DELETE /v1/ai/chat/conversations/{id}/attachments/{attachment_id}`
    #[inline]
    pub fn delete_attachment(&self, id: &str, attachment_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/ai/chat/conversations/{id}/attachments/{attachment_id}",
            &[&id, &attachment_id],
        )
    }

    /// `DELETE /v1/ai/chat/conversations/{id}` - apaga a conversa de vez.
    ///
    /// Some com as mensagens e os anexos; o consumo do mês continua contado.
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `DELETE /v1/ai/chat/conversations/{id}`
    #[inline]
    pub fn delete_conversation(&self, id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/ai/chat/conversations/{id}",
            &[&id],
        )
    }

    /// `GET /v1/ai/chat/conversations/{id}` - a conversa com os anexos.
    ///
    /// Conversa de outro membro é `404`, para qualquer papel.
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `GET /v1/ai/chat/conversations/{id}`
    #[inline]
    pub fn get_conversation(&self, id: &str) -> Call<AiChatConversationDetail> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/ai/chat/conversations/{id}",
            &[&id],
        )
    }

    /// `GET /v1/ai/chat/limits` - os tetos do mês da organização.
    ///
    /// O da organização e o padrão por membro; `null` é sem teto.
    ///
    /// Rota: `GET /v1/ai/chat/limits`
    #[inline]
    pub fn get_limits(&self) -> Call<AiChatLimits> {
        Call::json(&self.0, Method::GET, "/v1/ai/chat/limits", &[])
    }

    /// `GET /v1/ai/chat/conversations` - as conversas do membro (keyset).
    ///
    /// Só as do próprio membro: nem o admin lista a conversa de outro.
    ///
    /// Rota: `GET /v1/ai/chat/conversations`
    #[inline]
    pub fn list_conversations(&self) -> ops::ChatListConversations {
        ops::ChatListConversations(Call::json(
            &self.0,
            Method::GET,
            "/v1/ai/chat/conversations",
            &[],
        ))
    }

    /// `GET /v1/ai/chat/conversations/{id}/messages` - o histórico da conversa.
    ///
    /// Keyset, das mais recentes para as mais antigas; a resposta em curso sai
    /// com `status: streaming` e o texto que já chegou.
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `GET /v1/ai/chat/conversations/{id}/messages`
    #[inline]
    pub fn list_messages(&self, id: &str) -> ops::ChatListMessages {
        ops::ChatListMessages(Call::json(
            &self.0,
            Method::GET,
            "/v1/ai/chat/conversations/{id}/messages",
            &[&id],
        ))
    }

    /// `GET /v1/ai/chat/models` - os modelos do modo, com preço, para o seletor.
    ///
    /// O modelo externo sem o aceite único da organização sai com
    /// `external_accepted_at: null`, e a cadeia não o usa.
    ///
    /// Rota: `GET /v1/ai/chat/models`
    #[inline]
    pub fn list_models(&self) -> ops::ChatListModels {
        ops::ChatListModels(Call::json(&self.0, Method::GET, "/v1/ai/chat/models", &[]))
    }

    /// `GET /v1/ai/chat/usage` - o consumo da organização, por membro (keyset).
    ///
    /// Só números, nenhum texto de conversa.
    ///
    /// Rota: `GET /v1/ai/chat/usage`
    #[inline]
    pub fn list_usage(&self) -> ops::ChatListUsage {
        ops::ChatListUsage(Call::json(&self.0, Method::GET, "/v1/ai/chat/usage", &[]))
    }

    /// `GET /v1/ai/chat/usage/me` - o gasto do membro no mês.
    ///
    /// Sem `month`, o ciclo de cobrança aberto (zera no fechamento, `closes_on`);
    /// `cap_brl: null` é sem
    /// teto.
    ///
    /// Rota: `GET /v1/ai/chat/usage/me`
    #[inline]
    pub fn my_usage(&self) -> ops::ChatMyUsage {
        ops::ChatMyUsage(Call::json(
            &self.0,
            Method::GET,
            "/v1/ai/chat/usage/me",
            &[],
        ))
    }

    /// `PUT /v1/ai/chat/limits` - substitui os dois tetos do mês.
    ///
    /// Valores em reais com ponto e até duas casas; `null` é sem teto.
    ///
    /// Rota: `PUT /v1/ai/chat/limits`
    #[inline]
    pub fn put_limits(&self, body: &AiChatLimitsBody) -> Call<AiChatLimits> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/ai/chat/limits", &[]);
        call.set_json(body);
        call
    }

    /// `PUT /v1/ai/chat/limits/members/{member_id}` - o teto próprio de um
    /// membro.
    ///
    /// `use_default: true` volta ao padrão da organização; devolve o consumo do
    /// membro no mês.
    ///
    /// - `member_id`: Id do membro
    ///
    /// Rota: `PUT /v1/ai/chat/limits/members/{member_id}`
    #[inline]
    pub fn put_member_limit(
        &self,
        member_id: &str,
        body: &AiChatMemberLimitBody,
    ) -> Call<AiChatSpend> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/ai/chat/limits/members/{member_id}",
            &[&member_id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/ai/chat/conversations/{id}/regenerate` - responde de novo à
    /// última pergunta, em SSE.
    ///
    /// A resposta anterior fica no histórico; o `started` vem sem
    /// `user_message`. Recusa em JSON, como no envio.
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `POST /v1/ai/chat/conversations/{id}/regenerate`
    #[inline]
    pub fn regenerate_message(&self, id: &str, body: &AiChatRegenerateBody) -> Call<RawResponse> {
        let mut call = Call::raw(
            &self.0,
            Method::POST,
            "/v1/ai/chat/conversations/{id}/regenerate",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/ai/chat/conversations/{id}/messages` - envia uma mensagem e
    /// recebe a resposta aos pedaços, em SSE.
    ///
    /// A reserva do custo estimado acontece antes do modelo; sem saldo ou acima do
    /// teto, a recusa é JSON (`412`) e o fluxo nem abre. Repetir a mesma
    /// `request_key` não cobra de novo: devolve a mesma resposta.
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `POST /v1/ai/chat/conversations/{id}/messages`
    #[inline]
    pub fn send_message(&self, id: &str, body: &AiChatSendBody) -> Call<RawResponse> {
        let mut call = Call::raw(
            &self.0,
            Method::POST,
            "/v1/ai/chat/conversations/{id}/messages",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/ai/chat/conversations/{id}/messages/{message_id}/stop` - para a
    /// resposta em curso.
    ///
    /// Vale em qualquer réplica, em até 2 s; o fluxo termina com `done` em
    /// `status: stopped`. `stopping: false` quando ela já tinha terminado.
    ///
    /// - `id`: Id da conversa
    /// - `message_id`: Id da resposta em curso
    ///
    /// Rota: `POST /v1/ai/chat/conversations/{id}/messages/{message_id}/stop`
    #[inline]
    pub fn stop_message(&self, id: &str, message_id: &str) -> Call<AiChatStop> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/ai/chat/conversations/{id}/messages/{message_id}/stop",
            &[&id, &message_id],
        )
    }

    /// `PATCH /v1/ai/chat/conversations/{id}` - renomeia, fixa o modelo,
    /// arquiva ou desarquiva.
    ///
    /// Campo ausente mantém o valor; `model_id: null` volta para a cadeia da
    /// organização.
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `PATCH /v1/ai/chat/conversations/{id}`
    #[inline]
    pub fn update_conversation(
        &self,
        id: &str,
        body: &AiChatUpdateConversationBody,
    ) -> Call<AiChatConversation> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/ai/chat/conversations/{id}",
            &[&id],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `ai.consumers`. Acesso: `fz.ai().consumers()`.
#[derive(Debug, Clone)]
pub struct Consumers(pub(crate) Ferrazio);

impl Consumers {
    /// `GET /v1/ai/agents/limits` - o teto do mês da I.A. dos agentes.
    ///
    /// Com o teto alcançado, a conversa sem tarefa em andamento vai para a
    /// equipe; a que está no meio termina. Exige `ai.agents.read`.
    ///
    /// Rota: `GET /v1/ai/agents/limits`
    #[inline]
    pub fn get_attendance_limits(&self) -> Call<AttendanceLimits> {
        Call::json(&self.0, Method::GET, "/v1/ai/agents/limits", &[])
    }

    /// `GET /v1/ai/consumers` - os usos de I.A. sem agente e a autorização de
    /// cada um.
    ///
    /// Lista fixa, um item por tipo (sem paginação). Exige `ai.agents.read`.
    ///
    /// Rota: `GET /v1/ai/consumers`
    #[inline]
    pub fn list_ai_consumers(&self) -> Call<AiConsumerList> {
        Call::json(&self.0, Method::GET, "/v1/ai/consumers", &[])
    }

    /// `PUT /v1/ai/agents/limits` - grava o teto do mês da I.A. dos agentes.
    ///
    /// `null` tira o teto. Vale no turno seguinte. Exige `ai.agents.grant`.
    ///
    /// Rota: `PUT /v1/ai/agents/limits`
    #[inline]
    pub fn put_attendance_limits(&self, body: &AttendanceLimitsBody) -> Call<AttendanceLimits> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/ai/agents/limits", &[]);
        call.set_json(body);
        call
    }

    /// `PUT /v1/ai/consumers/{kind}` - liga ou desliga um uso.
    ///
    /// Ligar cria a autorização viva com quem ligou; já ligado fica como está.
    /// Desligar a revoga na hora (no padrão, grava a recusa). Exige
    /// `ai.agents.grant`.
    ///
    /// - `kind`: ai_chat, community_assist, community_meeting ou marketing_campaign
    ///
    /// Rota: `PUT /v1/ai/consumers/{kind}`
    #[inline]
    pub fn set_ai_consumer(&self, kind: &str, body: &AiConsumerBody) -> Call<AiConsumer> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/ai/consumers/{kind}", &[&kind]);
        call.set_json(body);
        call
    }
}

/// Rotas de `ai.guide`. Acesso: `fz.ai().guide()`.
#[derive(Debug, Clone)]
pub struct Guide(pub(crate) Ferrazio);

impl Guide {
    /// `POST /v1/ai/guide/conversations` - abre uma conversa com o assistente.
    ///
    /// A conversa nasce vazia e é só do membro. Com o assistente desligado ou a
    /// autorização de uso revogada na Central de I.A., responde
    /// `412 ai_guide_disabled`.
    ///
    /// Rota: `POST /v1/ai/guide/conversations`
    #[inline]
    pub fn create_conversation(
        &self,
        body: &AiGuideCreateConversationBody,
    ) -> Call<AiChatConversation> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/ai/guide/conversations", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/ai/guide/plans/{id}/execute` - roda os passos aprovados, em SSE.
    ///
    /// Um passo por vez, na ordem, parando no primeiro erro; cada passo confere de
    /// novo a permissão e a prova. Nada é repetido sozinho: o passo sem resposta
    /// certa fica `unknown`. Para aprovar passo a passo, peça uma prova e um
    /// `execute` com `steps: [n]` de cada vez.
    ///
    /// - `id`: Id do plano
    ///
    /// Rota: `POST /v1/ai/guide/plans/{id}/execute`
    #[inline]
    pub fn execute_plan(&self, id: &str, body: &AiGuideExecutePlanBody) -> Call<RawResponse> {
        let mut call = Call::raw(
            &self.0,
            Method::POST,
            "/v1/ai/guide/plans/{id}/execute",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `GET /v1/ai/guide/conversations/{id}` - uma conversa do assistente.
    ///
    /// Conversa de outro membro, ou que não é do assistente, responde `404`.
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `GET /v1/ai/guide/conversations/{id}`
    #[inline]
    pub fn get_conversation(&self, id: &str) -> Call<AiChatConversation> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/ai/guide/conversations/{id}",
            &[&id],
        )
    }

    /// `GET /v1/ai/guide/plans/{id}` - o plano de alterações proposto pela FIA.
    ///
    /// Só quem conversou enxerga.
    ///
    /// - `id`: Id do plano
    ///
    /// Rota: `GET /v1/ai/guide/plans/{id}`
    #[inline]
    pub fn get_plan(&self, id: &str) -> Call<AiGuidePlan> {
        Call::json(&self.0, Method::GET, "/v1/ai/guide/plans/{id}", &[&id])
    }

    /// `GET /v1/ai/guide/screen?n=&route=` - a ajuda da tela atual, sem modelo e
    /// sem custo: o resumo, o tutorial e as perguntas sugeridas.
    ///
    /// Lê a documentação da tela pelo número (`n`) ou pela rota; `found: false`
    /// quando a tela não é conhecida. Exige `ai.guide.use` e o assistente ligado na
    /// organização.
    ///
    /// Rota: `GET /v1/ai/guide/screen`
    #[inline]
    pub fn get_screen(&self) -> ops::GuideGetScreen {
        ops::GuideGetScreen(Call::json(&self.0, Method::GET, "/v1/ai/guide/screen", &[]))
    }

    /// `GET /v1/ai/guide/settings` - ligado, autorizado e avisos.
    ///
    /// Para quem gerencia (`ai.guide.manage`): se o assistente está ligado, se a
    /// autorização de uso existe na Central de I.A. e os avisos.
    ///
    /// Rota: `GET /v1/ai/guide/settings`
    #[inline]
    pub fn get_settings(&self) -> Call<AiGuideSettings> {
        Call::json(&self.0, Method::GET, "/v1/ai/guide/settings", &[])
    }

    /// `GET /v1/ai/guide/status` - o assistente está disponível para o membro?
    ///
    /// `enabled: false` quando a organização não ligou ou a autorização foi
    /// revogada na Central: o app esconde o botão.
    ///
    /// Rota: `GET /v1/ai/guide/status`
    #[inline]
    pub fn get_status(&self) -> Call<AiGuideStatus> {
        Call::json(&self.0, Method::GET, "/v1/ai/guide/status", &[])
    }

    /// `DELETE /v1/ai/guide/caps/boosts/{id}` - cancela o aumento do
    /// assistente.
    ///
    /// Equivale a reduzir a 0 e fecha o aumento para mudanças. Não pede MFA.
    ///
    /// - `id`: Id do aumento
    ///
    /// Rota: `DELETE /v1/ai/guide/caps/boosts/{id}`
    #[inline]
    pub fn guide_cancel(&self, id: &str) -> Call<AiCapBoost> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/ai/guide/caps/boosts/{id}",
            &[&id],
        )
    }

    /// `POST /v1/ai/guide/caps/boosts` - aumenta o teto do assistente só até o
    /// fechamento do ciclo.
    ///
    /// Exige teto definido e MFA recente. O aumento acaba sozinho no
    /// fechamento do ciclo.
    ///
    /// Rota: `POST /v1/ai/guide/caps/boosts`
    #[inline]
    pub fn guide_create(&self, body: &AiCapBoostCreateBody) -> ops::GuideGuideCreate {
        let mut call = Call::json(&self.0, Method::POST, "/v1/ai/guide/caps/boosts", &[]);
        call.set_json(body);
        ops::GuideGuideCreate(call)
    }

    /// `GET /v1/ai/guide/caps/boosts` - os aumentos do teto do assistente no
    /// ciclo aberto.
    ///
    /// Vem cada aumento com a versão viva e o teto efetivo do alvo agora.
    /// Os cancelados entram, com valor 0.
    ///
    /// Rota: `GET /v1/ai/guide/caps/boosts`
    #[inline]
    pub fn guide_list(&self) -> ops::GuideGuideList {
        ops::GuideGuideList(Call::json(
            &self.0,
            Method::GET,
            "/v1/ai/guide/caps/boosts",
            &[],
        ))
    }

    /// `PATCH /v1/ai/guide/caps/boosts/{id}` - troca o valor do aumento do
    /// assistente (reduzir até 0 vale).
    ///
    /// Cada mudança grava uma versão nova. Reduzir abaixo do já consumido
    /// trava a pergunta e dispara o aviso de 100%.
    ///
    /// - `id`: Id do aumento
    ///
    /// Rota: `PATCH /v1/ai/guide/caps/boosts/{id}`
    #[inline]
    pub fn guide_update(&self, id: &str, body: &AiCapBoostUpdateBody) -> Call<AiCapBoost> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/ai/guide/caps/boosts/{id}",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `GET /v1/ai/guide/conversations` - as conversas do membro com o
    /// assistente (keyset). Nunca traz as do chat da Central.
    ///
    /// Só as do próprio membro, da mais recente para a mais antiga, por cursor
    /// (`page_token`); `archived` e `q` filtram.
    ///
    /// Rota: `GET /v1/ai/guide/conversations`
    #[inline]
    pub fn list_conversations(&self) -> ops::GuideListConversations {
        ops::GuideListConversations(Call::json(
            &self.0,
            Method::GET,
            "/v1/ai/guide/conversations",
            &[],
        ))
    }

    /// `GET /v1/ai/guide/conversations/{id}/messages` - o histórico (keyset).
    ///
    /// Da mais recente para a mais antiga, por cursor (`page_token`). Conversa de
    /// outro membro, ou que não é do assistente, responde `404`. Cada pergunta traz
    /// os `files` dela; o nome só vai a quem ainda abre o arquivo.
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `GET /v1/ai/guide/conversations/{id}/messages`
    #[inline]
    pub fn list_messages(&self, id: &str) -> ops::GuideListMessages {
        ops::GuideListMessages(Call::json(
            &self.0,
            Method::GET,
            "/v1/ai/guide/conversations/{id}/messages",
            &[&id],
        ))
    }

    /// `GET /v1/ai/guide/usage` - o consumo da organização, por membro (keyset).
    ///
    /// Para quem gerencia (`ai.guide.manage`): o total da organização e o de cada
    /// membro, por cursor (`page_token`). Só números, nunca texto de conversa.
    ///
    /// Rota: `GET /v1/ai/guide/usage`
    #[inline]
    pub fn list_usage(&self) -> ops::GuideListUsage {
        ops::GuideListUsage(Call::json(&self.0, Method::GET, "/v1/ai/guide/usage", &[]))
    }

    /// `GET /v1/ai/guide/usage/me` - o consumo do membro no mês.
    ///
    /// O gasto e o teto do próprio membro no mês (`month` em `AAAA-MM`). Só
    /// números, nunca texto de conversa. Exige `ai.guide.use`.
    ///
    /// Rota: `GET /v1/ai/guide/usage/me`
    #[inline]
    pub fn my_usage(&self) -> ops::GuideMyUsage {
        ops::GuideMyUsage(Call::json(
            &self.0,
            Method::GET,
            "/v1/ai/guide/usage/me",
            &[],
        ))
    }

    /// `POST /v1/ai/guide/plans/{id}/opened` - registra que a pessoa abriu o plano.
    ///
    /// Repetir não registra de novo.
    ///
    /// - `id`: Id do plano
    ///
    /// Rota: `POST /v1/ai/guide/plans/{id}/opened`
    #[inline]
    pub fn open_plan(&self, id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::POST,
            "/v1/ai/guide/plans/{id}/opened",
            &[&id],
        )
    }

    /// `PUT /v1/ai/guide/settings` - liga ou desliga o assistente.
    ///
    /// O assistente não tem teto: os campos de teto são ignorados. Ligar cria a
    /// autorização de uso na Central de I.A. e desligar a revoga na hora. Exige
    /// `ai.guide.manage`.
    ///
    /// Rota: `PUT /v1/ai/guide/settings`
    #[inline]
    pub fn put_settings(&self, body: &AiGuideSettingsBody) -> Call<AiGuideSettings> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/ai/guide/settings", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/ai/guide/plans/{id}/refuse` - recusa o que falta do plano.
    ///
    /// Vale também depois de passos já executados: eles ficam feitos, e o resto não
    /// roda mais.
    ///
    /// - `id`: Id do plano
    ///
    /// Rota: `POST /v1/ai/guide/plans/{id}/refuse`
    #[inline]
    pub fn refuse_plan(&self, id: &str) -> Call<AiGuidePlan> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/ai/guide/plans/{id}/refuse",
            &[&id],
        )
    }

    /// `POST /v1/ai/guide/conversations/{id}/messages` - pergunta ao assistente
    /// e recebe a resposta aos pedaços, em SSE, com as fontes citadas.
    ///
    /// A recusa antes do modelo é JSON (`412`) e o fluxo nem abre. Repetir a
    /// mesma `request_key` devolve a resposta que já existe, sem cobrar de novo e
    /// mesmo que o arquivo dela tenha sido apagado. Quando há arquivo, neste envio
    /// ou no que ela respondeu, outro texto ou outros arquivos é `409`.
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `POST /v1/ai/guide/conversations/{id}/messages`
    #[inline]
    pub fn send_message(&self, id: &str, body: &AiGuideSendBody) -> Call<RawResponse> {
        let mut call = Call::raw(
            &self.0,
            Method::POST,
            "/v1/ai/guide/conversations/{id}/messages",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/ai/guide/conversations/{id}/messages/{message_id}/stop` - para
    /// a resposta em curso; cobra só o que saiu.
    ///
    /// Registra o pedido de parar: o fluxo SSE fecha com `done` em `stopped`, e a
    /// cobrança conta só o que já foi gerado.
    ///
    /// - `id`: Id da conversa
    /// - `message_id`: Id da resposta em curso
    ///
    /// Rota: `POST /v1/ai/guide/conversations/{id}/messages/{message_id}/stop`
    #[inline]
    pub fn stop_message(&self, id: &str, message_id: &str) -> Call<AiChatStop> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/ai/guide/conversations/{id}/messages/{message_id}/stop",
            &[&id, &message_id],
        )
    }
}
