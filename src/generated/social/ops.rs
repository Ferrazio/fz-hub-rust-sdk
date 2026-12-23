//! Chamadas com parâmetros opcionais do módulo `social`.
// Gerado por scripts/generate.ts. Não edite.

use super::{
    AgentDocumentsPage, AgentLinksPage, AgentTurnsPage, AgentsPage, AiUsageDto, BotFiringsPage,
    BotRulesPage, ConnectionDto, ConnectionEventsPageDto, ConnectionHealthPageDto,
    ConnectionsPageDto, ConversationsPageDto, HelpdeskArticlePageDto, HelpdeskCategoryListDto,
    HelpdeskTicketEntryPageDto, HelpdeskTicketOpenedDto, HelpdeskTicketPageDto, InstagramLoginDto,
    InteractionDto, InteractionsPageDto, MessagesPageDto, NotesPageDto, SendMessageResultDto,
    SocialContactOwnersPageDto, SocialConversationBox, SocialPostDto, SocialPostsPageDto,
    SocialReplyPrivateDto, SocialServiceSessionsDto, SocialTemplatesPageDto, SuppressionsPageDto,
};
use crate::RawResponse;
use crate::call::{operation, paginated};
use chrono::NaiveDate;

operation! {
    /// Chamada de `social().cancel_post`.
    CancelPost -> SocialPostDto
}
impl CancelPost {
    /// Só o destino desta conexão. Ausente = todos os destinos que ainda
    /// podem mudar (rascunho, agendado ou falho).
    #[inline]
    pub fn connection_id(mut self, connection_id: &str) -> Self {
        self.0.set_query("connection_id", &connection_id);
        self
    }
}

operation! {
    /// Chamada de `social().create_post`.
    CreatePost -> SocialPostDto
}
impl CreatePost {
    /// Chave de idempotencia da criacao; vale o mesmo que `idempotency_key` no corpo
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `social().forward_message`.
    ForwardMessage -> SendMessageResultDto
}
impl ForwardMessage {
    /// Chave de idempotencia, obrigatoria aqui ou em `idempotency_key` no corpo
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `social().get_connection`.
    GetConnection -> ConnectionDto
}
impl GetConnection {
    /// Com o uso, a conexão que não o tem responde `404`, como se não
    /// existisse. Ausente = qualquer uso.
    #[inline]
    pub fn usage(mut self, usage: &str) -> Self {
        self.0.set_query("usage", &usage);
        self
    }
}

operation! {
    /// Chamada de `social().get_connection_instagram_login`.
    GetConnectionInstagramLogin -> InstagramLoginDto
}
impl GetConnectionInstagramLogin {
    /// A ultima tela que quem pergunta ja tem
    #[inline]
    pub fn after_seq(mut self, after_seq: i64) -> Self {
        self.0.set_query("after_seq", &after_seq);
        self
    }
}

operation! {
    /// Chamada de `social().get_instagram_login`.
    GetInstagramLogin -> InstagramLoginDto
}
impl GetInstagramLogin {
    /// A ultima tela que quem pergunta ja tem
    #[inline]
    pub fn after_seq(mut self, after_seq: i64) -> Self {
        self.0.set_query("after_seq", &after_seq);
        self
    }
}

operation! {
    /// Chamada de `social().list_connection_events`.
    ListConnectionEvents -> ConnectionEventsPageDto
}
impl ListConnectionEvents {
    /// Tamanho da página. Aparado pelo serviço (default 25, teto 100).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página seguinte.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(ListConnectionEvents, ConnectionEventsPageDto, items);

operation! {
    /// Chamada de `social().list_connection_health`.
    ListConnectionHealth -> ConnectionHealthPageDto
}
impl ListConnectionHealth {
    /// Tamanho da página. Aparado pelo serviço (default 25, teto 100).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página seguinte.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(ListConnectionHealth, ConnectionHealthPageDto, items);

operation! {
    /// Chamada de `social().list_connections`.
    ListConnections -> ConnectionsPageDto
}
impl ListConnections {
    /// Só desta organização. Estreita, nunca alarga: a sessão
    /// sem organização pode pedir uma do tenant, a de uma organização só pode
    /// repetir a própria (outra é recusada com `422`). Ausente = o alcance da
    /// sessão. Trocar de organização é o cabeçalho `X-Organization-Id`.
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// `whatsapp_cloud` | `whatsapp_baileys` | `instagram` | `facebook_page` | `instagram_session` | `telegram`. Ausente = qualquer.
    #[inline]
    pub fn provider(mut self, provider: &str) -> Self {
        self.0.set_query("provider", &provider);
        self
    }

    /// `pending` | `linking` | `connected` | `paused` | `tripped` |
    /// `disconnected` | `reauth_required`. Ausente = qualquer.
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Só as conexões com este uso: `capture` | `campaign` |
    /// `ai_attendance` | `chatbot` | `inbox`. Ausente = qualquer uso.
    #[inline]
    pub fn usage(mut self, usage: &str) -> Self {
        self.0.set_query("usage", &usage);
        self
    }

    /// Tamanho da página. Aparado pelo serviço (default 25, teto 100).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor **opaco** da página seguinte. O cliente devolve o que recebeu.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(ListConnections, ConnectionsPageDto, items);

operation! {
    /// Chamada de `social().list_contact_owners`.
    ListContactOwners -> SocialContactOwnersPageDto
}
impl ListContactOwners {
    /// Só os contatos deste membro.
    #[inline]
    pub fn owner_member_id(mut self, owner_member_id: &str) -> Self {
        self.0.set_query("owner_member_id", &owner_member_id);
        self
    }

    /// `true` = só os contatos sem responsável. Ausente = `false`.
    #[inline]
    pub fn orphaned_only(mut self, orphaned_only: bool) -> Self {
        self.0.set_query("orphaned_only", &orphaned_only);
        self
    }

    /// Só os contatos sem responsável que eram deste membro.
    #[inline]
    pub fn orphaned_from_member_id(mut self, orphaned_from_member_id: &str) -> Self {
        self.0
            .set_query("orphaned_from_member_id", &orphaned_from_member_id);
        self
    }

    /// Tamanho da página. Aparado pelo serviço (default 50, teto 200).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor **opaco** da página seguinte. O cliente devolve o que recebeu.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(ListContactOwners, SocialContactOwnersPageDto, items);

operation! {
    /// Chamada de `social().list_conversations`.
    ListConversations -> ConversationsPageDto
}
impl ListConversations {
    /// Só desta conexão.
    #[inline]
    pub fn connection_id(mut self, connection_id: &str) -> Self {
        self.0.set_query("connection_id", &connection_id);
        self
    }

    /// Só desta organização. Estreita, nunca alarga: a sessão
    /// sem organização pode pedir uma do tenant, a de uma organização só pode
    /// repetir a própria (outra é recusada com `422`). Ausente = o alcance da
    /// sessão.
    #[inline]
    pub fn organization_id(mut self, organization_id: &str) -> Self {
        self.0.set_query("organization_id", &organization_id);
        self
    }

    /// Só as que ninguém pegou: a fila de quem vai atender agora.
    #[inline]
    pub fn unassigned_only(mut self, unassigned_only: bool) -> Self {
        self.0.set_query("unassigned_only", &unassigned_only);
        self
    }

    /// Só as deste membro.
    #[inline]
    pub fn assigned_member_id(mut self, assigned_member_id: &str) -> Self {
        self.0.set_query("assigned_member_id", &assigned_member_id);
        self
    }

    /// Só as desta equipe. Com `unassigned_only=true`, a fila da
    /// equipe.
    #[inline]
    pub fn assigned_unit_id(mut self, assigned_unit_id: &str) -> Self {
        self.0.set_query("assigned_unit_id", &assigned_unit_id);
        self
    }

    /// `open` ou `resolved`. Ausente = os dois estados.
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Só as que têm esta etiqueta.
    #[inline]
    pub fn label_id(mut self, label_id: &str) -> Self {
        self.0.set_query("label_id", &label_id);
        self
    }

    /// Só as que estão esperando resposta: a fila do SLA.
    #[inline]
    pub fn awaiting_only(mut self, awaiting_only: bool) -> Self {
        self.0.set_query("awaiting_only", &awaiting_only);
        self
    }

    /// Procura no nome e no identificador do contato e no corpo das mensagens.
    #[inline]
    pub fn search(mut self, search: &str) -> Self {
        self.0.set_query("search", &search);
        self
    }

    /// A caixa de quem pede: `inbox` (sem as que ele arquivou e
    /// sem as ignoradas pela equipe) ou `archived` (as que ele arquivou e as
    /// ignoradas). Ausente = as duas juntas.
    #[inline]
    pub fn r#box(mut self, r#box: SocialConversationBox) -> Self {
        self.0.set_query("box", &r#box);
        self
    }

    /// `true` = só as que têm mensagem não lida; `false` = só as lidas.
    /// Ausente = as duas.
    #[inline]
    pub fn unread(mut self, unread: bool) -> Self {
        self.0.set_query("unread", &unread);
        self
    }

    /// Tamanho da página. Aparado pelo serviço (default 25, teto 100).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor **opaco** da página seguinte. O cliente devolve o que recebeu.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(ListConversations, ConversationsPageDto, items);

operation! {
    /// Chamada de `social().list_conversation_service_sessions`.
    ListConversationServiceSessions -> SocialServiceSessionsDto
}
impl ListConversationServiceSessions {
    /// Quantos atendimentos, do mais novo. Aparado pelo serviço (default 20,
    /// teto 100).
    #[inline]
    pub fn limit(mut self, limit: i32) -> Self {
        self.0.set_query("limit", &limit);
        self
    }
}

operation! {
    /// Chamada de `social().list_interactions`.
    ListInteractions -> InteractionsPageDto
}
impl ListInteractions {
    /// Só desta conexão.
    #[inline]
    pub fn connection_id(mut self, connection_id: &str) -> Self {
        self.0.set_query("connection_id", &connection_id);
        self
    }

    /// Só as que ainda não foram tratadas: a fila do dia.
    #[inline]
    pub fn pending_only(mut self, pending_only: bool) -> Self {
        self.0.set_query("pending_only", &pending_only);
        self
    }

    /// Tamanho da página. Aparado pelo serviço (default 25, teto 100).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor **opaco** da página seguinte. O cliente devolve o que recebeu.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(ListInteractions, InteractionsPageDto, items);

operation! {
    /// Chamada de `social().list_messages`.
    ListMessages -> MessagesPageDto
}
impl ListMessages {
    /// Tamanho da página. Aparado pelo serviço (default 25, teto 100).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página seguinte.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(ListMessages, MessagesPageDto, items);

operation! {
    /// Chamada de `social().list_notes`.
    ListNotes -> NotesPageDto
}
impl ListNotes {
    /// Tamanho da página. Aparado pelo serviço (default 25, teto 100).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página seguinte.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(ListNotes, NotesPageDto, items);

operation! {
    /// Chamada de `social().list_posts`.
    ListPosts -> SocialPostsPageDto
}
impl ListPosts {
    /// Só desta conexão. Ausente = todas do tenant.
    #[inline]
    pub fn connection_id(mut self, connection_id: &str) -> Self {
        self.0.set_query("connection_id", &connection_id);
        self
    }

    /// `draft`, `scheduled`, `publishing`, `published`, `failed` ou
    /// `cancelled`. Ausente = todos; desconhecido é recusado pelo serviço.
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Tamanho da página. Aparado pelo serviço (default 25, teto 100).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página seguinte.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(ListPosts, SocialPostsPageDto, items);

operation! {
    /// Chamada de `social().list_suppressions`.
    ListSuppressions -> SuppressionsPageDto
}
impl ListSuppressions {
    /// Só deste provider. Ausente = todos.
    #[inline]
    pub fn provider(mut self, provider: &str) -> Self {
        self.0.set_query("provider", &provider);
        self
    }

    /// Tamanho da página. Aparado pelo serviço (default 25, teto 100).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor **opaco** da página seguinte. O cliente devolve o que recebeu.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(ListSuppressions, SuppressionsPageDto, items);

operation! {
    /// Chamada de `social().list_templates`.
    ListTemplates -> SocialTemplatesPageDto
}
impl ListTemplates {
    /// Tamanho da página. Aparado pelo serviço (default 25, teto 100).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página seguinte.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(ListTemplates, SocialTemplatesPageDto, items);

operation! {
    /// Chamada de `social().meta_login_callback`.
    MetaLoginCallback -> RawResponse
}
impl MetaLoginCallback {
    /// O state sorteado na abertura
    #[inline]
    pub fn state(mut self, state: &str) -> Self {
        self.0.set_query("state", &state);
        self
    }

    /// Codigo de autorizacao
    #[inline]
    pub fn code(mut self, code: &str) -> Self {
        self.0.set_query("code", &code);
        self
    }

    /// Erro devolvido pela Meta
    #[inline]
    pub fn error(mut self, error: &str) -> Self {
        self.0.set_query("error", &error);
        self
    }

    /// Motivo do erro
    #[inline]
    pub fn error_reason(mut self, error_reason: &str) -> Self {
        self.0.set_query("error_reason", &error_reason);
        self
    }
}

operation! {
    /// Chamada de `social().reply_private`.
    ReplyPrivate -> SocialReplyPrivateDto
}
impl ReplyPrivate {
    /// Chave de idempotencia, obrigatoria com texto (aqui ou no corpo)
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `social().reply_to_comment`.
    ReplyToComment -> InteractionDto
}
impl ReplyToComment {
    /// Chave de idempotencia da resposta; vale o mesmo que `idempotency_key` no corpo
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `social().send_message`.
    SendMessage -> SendMessageResultDto
}
impl SendMessage {
    /// Chave de idempotencia, obrigatoria aqui ou em `idempotency_key` no corpo (sem nenhuma das duas, 422); os dois diferentes dao 422
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `social().stream`.
    Stream -> RawResponse
}
impl Stream {
    /// O `id` do último aviso recebido: a reconexão recebe o que se perdeu, ou começa com `kind: resync` quando não dá para retomar
    #[inline]
    pub fn last_event_id(mut self, last_event_id: &str) -> Self {
        self.0.set_header("last-event-id", last_event_id);
        self
    }
}

operation! {
    /// Chamada de `social().ai().agents().get_ai_usage`.
    AiAgentsGetAiUsage -> AiUsageDto
}
impl AiAgentsGetAiUsage {
    /// Primeiro dia, inclusive (`AAAA-MM-DD`).
    #[inline]
    pub fn from(mut self, from: NaiveDate) -> Self {
        self.0.set_query("from", &from);
        self
    }

    /// Último dia, inclusive (`AAAA-MM-DD`).
    #[inline]
    pub fn to(mut self, to: NaiveDate) -> Self {
        self.0.set_query("to", &to);
        self
    }

    /// Fuso IANA que separa os dias. Ausente: `America/Sao_Paulo`.
    #[inline]
    pub fn timezone(mut self, timezone: &str) -> Self {
        self.0.set_query("timezone", &timezone);
        self
    }

    /// `current` ou `previous`: o ciclo de cobrança da organização (o mesmo
    /// da fatura); não se mistura com `from`, `to` nem `timezone` (400).
    #[inline]
    pub fn cycle(mut self, cycle: &str) -> Self {
        self.0.set_query("cycle", &cycle);
        self
    }
}

operation! {
    /// Chamada de `social().ai().agents().list_agents`.
    AiAgentsListAgents -> AgentsPage
}
impl AiAgentsListAgents {
    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página seguinte.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }

    /// `true` lista só os arquivados; ausente ou `false`, só os outros.
    #[inline]
    pub fn archived(mut self, archived: bool) -> Self {
        self.0.set_query("archived", &archived);
        self
    }
}
paginated!(AiAgentsListAgents, AgentsPage, items);

operation! {
    /// Chamada de `social().ai().conversations().list_turns`.
    AiConversationsListTurns -> AgentTurnsPage
}
impl AiConversationsListTurns {
    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página seguinte.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(AiConversationsListTurns, AgentTurnsPage, items);

operation! {
    /// Chamada de `social().ai().knowledge().list_documents`.
    AiKnowledgeListDocuments -> AgentDocumentsPage
}
impl AiKnowledgeListDocuments {
    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página seguinte.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(AiKnowledgeListDocuments, AgentDocumentsPage, items);

operation! {
    /// Chamada de `social().ai_agents().list_agent_assignments`.
    AiAgentsRootListAgentAssignments -> AgentLinksPage
}
impl AiAgentsRootListAgentAssignments {
    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página seguinte.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(AiAgentsRootListAgentAssignments, AgentLinksPage, items);

operation! {
    /// Chamada de `social().bot().rules().list_bot_rule_firings`.
    BotRulesListBotRuleFirings -> BotFiringsPage
}
impl BotRulesListBotRuleFirings {
    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página seguinte.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(BotRulesListBotRuleFirings, BotFiringsPage, items);

operation! {
    /// Chamada de `social().bot().rules().list_bot_rules`.
    BotRulesListBotRules -> BotRulesPage
}
impl BotRulesListBotRules {
    /// Tamanho da página. Aparado pelo serviço.
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor opaco da página seguinte.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(BotRulesListBotRules, BotRulesPage, items);

operation! {
    /// Chamada de `social().helpdesk().list_articles`.
    HelpdeskListArticles -> HelpdeskArticlePageDto
}
impl HelpdeskListArticles {
    /// draft ou published
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Categoria
    #[inline]
    pub fn category_id(mut self, category_id: &str) -> Self {
        self.0.set_query("category_id", &category_id);
        self
    }

    /// Busca em português
    #[inline]
    pub fn q(mut self, q: &str) -> Self {
        self.0.set_query("q", &q);
        self
    }

    /// Tamanho da página (padrão 25, máximo 100)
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
paginated!(HelpdeskListArticles, HelpdeskArticlePageDto, items);

operation! {
    /// Chamada de `social().helpdesk().list_categories`.
    HelpdeskListCategories -> HelpdeskCategoryListDto
}
impl HelpdeskListCategories {
    /// Traz também as inativas
    #[inline]
    pub fn include_inactive(mut self, include_inactive: bool) -> Self {
        self.0.set_query("include_inactive", &include_inactive);
        self
    }
}

operation! {
    /// Chamada de `social().helpdesk().list_entries`.
    HelpdeskListEntries -> HelpdeskTicketEntryPageDto
}
impl HelpdeskListEntries {
    /// Tamanho da página (padrão 25, máximo 100)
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
paginated!(HelpdeskListEntries, HelpdeskTicketEntryPageDto, items);

operation! {
    /// Chamada de `social().helpdesk().list_tickets`.
    HelpdeskListTickets -> HelpdeskTicketPageDto
}
impl HelpdeskListTickets {
    /// open, pending, resolved, closed ou active
    #[inline]
    pub fn status(mut self, status: &str) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// low, normal, high ou urgent
    #[inline]
    pub fn priority(mut self, priority: &str) -> Self {
        self.0.set_query("priority", &priority);
        self
    }

    /// Categoria
    #[inline]
    pub fn category_id(mut self, category_id: &str) -> Self {
        self.0.set_query("category_id", &category_id);
        self
    }

    /// Atendente; none = sem atendente
    #[inline]
    pub fn assigned_member_id(mut self, assigned_member_id: &str) -> Self {
        self.0.set_query("assigned_member_id", &assigned_member_id);
        self
    }

    /// Conversa do Inbox
    #[inline]
    pub fn conversation_id(mut self, conversation_id: &str) -> Self {
        self.0.set_query("conversation_id", &conversation_id);
        self
    }

    /// Assunto, nome de quem pediu ou protocolo exato
    #[inline]
    pub fn search(mut self, search: &str) -> Self {
        self.0.set_query("search", &search);
        self
    }

    /// Tamanho da página (padrão 25, máximo 100)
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
paginated!(HelpdeskListTickets, HelpdeskTicketPageDto, items);

operation! {
    /// Chamada de `social().helpdesk().open_ticket`.
    HelpdeskOpenTicket -> HelpdeskTicketOpenedDto
}
impl HelpdeskOpenTicket {
    /// Chave de idempotencia; vale o mesmo que `idempotency_key` no corpo, e os dois diferentes dao 422
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}
