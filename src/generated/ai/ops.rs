//! Chamadas com parâmetros opcionais do módulo `ai`.
// Gerado por scripts/generate.ts. Não edite.

use super::{
    AgentDocumentsPage, AgentGrantsPage, AgentLinksPage, AgentTurnsPage, AgentsPage, AiCapBoost,
    AiCapBoostList, AiChatConversationsPage, AiChatMessagesPage, AiChatMode, AiChatModels,
    AiChatSpend, AiChatUsage, AiGuideScreenDoc, AiGuideSpend, AiGuideUsage, AiUsageDto,
};
use crate::call::{operation, paginated};
use chrono::NaiveDate;

operation! {
    /// Chamada de `ai().agents().get_ai_usage`.
    AgentsGetAiUsage -> AiUsageDto
}
impl AgentsGetAiUsage {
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
    /// Chamada de `ai().agents().list_agent_grants`.
    AgentsListAgentGrants -> AgentGrantsPage
}
impl AgentsListAgentGrants {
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

    /// `true` traz também as revogadas (a trilha); ausente, só as vivas.
    #[inline]
    pub fn include_revoked(mut self, include_revoked: bool) -> Self {
        self.0.set_query("include_revoked", &include_revoked);
        self
    }
}
paginated!(AgentsListAgentGrants, AgentGrantsPage, items);

operation! {
    /// Chamada de `ai().agents().list_agent_links`.
    AgentsListAgentLinks -> AgentLinksPage
}
impl AgentsListAgentLinks {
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
paginated!(AgentsListAgentLinks, AgentLinksPage, items);

operation! {
    /// Chamada de `ai().agents().list_agent_requests`.
    AgentsListAgentRequests -> AgentLinksPage
}
impl AgentsListAgentRequests {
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
paginated!(AgentsListAgentRequests, AgentLinksPage, items);

operation! {
    /// Chamada de `ai().agents().list_agents`.
    AgentsListAgents -> AgentsPage
}
impl AgentsListAgents {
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
paginated!(AgentsListAgents, AgentsPage, items);

operation! {
    /// Chamada de `ai().agents().list_documents`.
    AgentsListDocuments -> AgentDocumentsPage
}
impl AgentsListDocuments {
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
paginated!(AgentsListDocuments, AgentDocumentsPage, items);

operation! {
    /// Chamada de `ai().agents().list_turns`.
    AgentsListTurns -> AgentTurnsPage
}
impl AgentsListTurns {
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
paginated!(AgentsListTurns, AgentTurnsPage, items);

operation! {
    /// Chamada de `ai().chat().chat_create`.
    ChatChatCreate -> AiCapBoost
}
impl ChatChatCreate {
    /// Opcional, 1 a 128 caracteres ASCII visíveis. Repetir com a mesma chave devolve o mesmo aumento, sem somar outro
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `ai().chat().chat_list`.
    ChatChatList -> AiCapBoostList
}
impl ChatChatList {
    /// Só os aumentos do teto deste membro.
    #[inline]
    pub fn member_id(mut self, member_id: &str) -> Self {
        self.0.set_query("member_id", &member_id);
        self
    }

    /// `true` = só os aumentos do teto da organização.
    #[inline]
    pub fn organization_only(mut self, organization_only: bool) -> Self {
        self.0.set_query("organization_only", &organization_only);
        self
    }
}

operation! {
    /// Chamada de `ai().chat().list_conversations`.
    ChatListConversations -> AiChatConversationsPage
}
impl ChatListConversations {
    /// `true` lista só as arquivadas; ausente ou `false`, só as ativas.
    #[inline]
    pub fn archived(mut self, archived: bool) -> Self {
        self.0.set_query("archived", &archived);
        self
    }

    /// Busca no título (sem diferenciar maiúsculas). Até 100 caracteres.
    #[inline]
    pub fn q(mut self, q: &str) -> Self {
        self.0.set_query("q", &q);
        self
    }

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
paginated!(ChatListConversations, AiChatConversationsPage, items);

operation! {
    /// Chamada de `ai().chat().list_messages`.
    ChatListMessages -> AiChatMessagesPage
}
impl ChatListMessages {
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
paginated!(ChatListMessages, AiChatMessagesPage, items);

operation! {
    /// Chamada de `ai().chat().list_models`.
    ChatListModels -> AiChatModels
}
impl ChatListModels {
    /// O modo. Ausente = `chat`.
    #[inline]
    pub fn mode(mut self, mode: AiChatMode) -> Self {
        self.0.set_query("mode", &mode);
        self
    }
}

operation! {
    /// Chamada de `ai().chat().list_usage`.
    ChatListUsage -> AiChatUsage
}
impl ChatListUsage {
    /// `AAAA-MM`: o ciclo de cobrança que começou nesse mês. Ausente = o ciclo
    /// aberto.
    #[inline]
    pub fn month(mut self, month: &str) -> Self {
        self.0.set_query("month", &month);
        self
    }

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
paginated!(ChatListUsage, AiChatUsage, items);

operation! {
    /// Chamada de `ai().chat().my_usage`.
    ChatMyUsage -> AiChatSpend
}
impl ChatMyUsage {
    /// `AAAA-MM`: o ciclo de cobrança que começou nesse mês. Ausente = o ciclo
    /// aberto.
    #[inline]
    pub fn month(mut self, month: &str) -> Self {
        self.0.set_query("month", &month);
        self
    }
}

operation! {
    /// Chamada de `ai().guide().get_screen`.
    GuideGetScreen -> AiGuideScreenDoc
}
impl GuideGetScreen {
    /// O número da tela no manual (`32.1`).
    #[inline]
    pub fn n(mut self, n: &str) -> Self {
        self.0.set_query("n", &n);
        self
    }

    /// O PADRÃO da rota (`/stock/products/[id]`), nunca o caminho com ids.
    #[inline]
    pub fn route(mut self, route: &str) -> Self {
        self.0.set_query("route", &route);
        self
    }

    /// O título visível da tela.
    #[inline]
    pub fn title(mut self, title: &str) -> Self {
        self.0.set_query("title", &title);
        self
    }
}

operation! {
    /// Chamada de `ai().guide().guide_create`.
    GuideGuideCreate -> AiCapBoost
}
impl GuideGuideCreate {
    /// Opcional, 1 a 128 caracteres ASCII visíveis. Repetir com a mesma chave devolve o mesmo aumento, sem somar outro
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `ai().guide().guide_list`.
    GuideGuideList -> AiCapBoostList
}
impl GuideGuideList {
    /// Só os aumentos do teto deste membro.
    #[inline]
    pub fn member_id(mut self, member_id: &str) -> Self {
        self.0.set_query("member_id", &member_id);
        self
    }

    /// `true` = só os aumentos do teto da organização.
    #[inline]
    pub fn organization_only(mut self, organization_only: bool) -> Self {
        self.0.set_query("organization_only", &organization_only);
        self
    }
}

operation! {
    /// Chamada de `ai().guide().list_conversations`.
    GuideListConversations -> AiChatConversationsPage
}
impl GuideListConversations {
    /// `true` lista só as arquivadas; ausente ou `false`, só as ativas.
    #[inline]
    pub fn archived(mut self, archived: bool) -> Self {
        self.0.set_query("archived", &archived);
        self
    }

    /// Busca no título (sem diferenciar maiúsculas). Até 100 caracteres.
    #[inline]
    pub fn q(mut self, q: &str) -> Self {
        self.0.set_query("q", &q);
        self
    }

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
paginated!(GuideListConversations, AiChatConversationsPage, items);

operation! {
    /// Chamada de `ai().guide().list_messages`.
    GuideListMessages -> AiChatMessagesPage
}
impl GuideListMessages {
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
paginated!(GuideListMessages, AiChatMessagesPage, items);

operation! {
    /// Chamada de `ai().guide().list_usage`.
    GuideListUsage -> AiGuideUsage
}
impl GuideListUsage {
    /// `AAAA-MM`: o ciclo de cobrança que começou nesse mês. Ausente = o ciclo
    /// aberto.
    #[inline]
    pub fn month(mut self, month: &str) -> Self {
        self.0.set_query("month", &month);
        self
    }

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
paginated!(GuideListUsage, AiGuideUsage, items);

operation! {
    /// Chamada de `ai().guide().my_usage`.
    GuideMyUsage -> AiGuideSpend
}
impl GuideMyUsage {
    /// `AAAA-MM`: o ciclo de cobrança que começou nesse mês. Ausente = o ciclo
    /// aberto.
    #[inline]
    pub fn month(mut self, month: &str) -> Self {
        self.0.set_query("month", &month);
        self
    }
}
