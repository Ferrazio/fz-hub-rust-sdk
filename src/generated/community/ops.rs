//! Chamadas com parâmetros opcionais do módulo `community`.
// Gerado por scripts/generate.ts. Não edite.

use super::{
    ChatConversationPage, ChatConversationSummary, ChatMessagePage, ChatPinnedPage,
    ChatReactorPage, ChatRepliesPage, ChatSavedPage, ChatScheduledPage, ChatSearchPage,
    ChatSection, ChatThreadPage, CommunityCalendar, CommunityCalendarList, CommunityChatKind,
    CommunityChatScheduledStatus, CommunityEditScope, CommunityEvent, CommunityEventSearchPage,
    CommunityFreeBusy, CommunityImportMode, CommunityImportReport, CommunityOccurrenceList,
    CommunitySchedule, CommunityTrash, MailMessagesPageDto, MailOutgoingDto, MailOutgoingFileDto,
    MailSearchDto, MailSendDto, MeetRecordingPage, MeetTranscriptPage,
};
use crate::RawResponse;
use crate::call::{operation, paginated};
use chrono::{DateTime, Utc};

operation! {
    /// Chamada de `community().availability().create_schedule`.
    AvailabilityCreateSchedule -> CommunitySchedule
}
impl AvailabilityCreateSchedule {
    /// Opcional, 1 a 128 caracteres ASCII visiveis. Repetir com a mesma chave devolve a grade ja criada por quem pede, sem criar outra
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `community().availability().query_free_busy`.
    AvailabilityQueryFreeBusy -> CommunityFreeBusy
}
impl AvailabilityQueryFreeBusy {
    /// Membros separados por vírgula. Vazio = quem pede. No máximo 50.
    #[inline]
    pub fn member_ids(mut self, member_ids: &str) -> Self {
        self.0.set_query("member_ids", &member_ids);
        self
    }
}

operation! {
    /// Chamada de `community().calendar().create_calendar`.
    CalendarCreateCalendar -> CommunityCalendar
}
impl CalendarCreateCalendar {
    /// Opcional, 1 a 128 caracteres ASCII visiveis. Repetir com a mesma chave devolve o calendario ja criado por quem pede, sem criar outro
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `community().calendar().create_event`.
    CalendarCreateEvent -> CommunityEvent
}
impl CalendarCreateEvent {
    /// Chave de idempotencia; vale o mesmo que `idempotency_key` no corpo, e os dois diferentes dao 422
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `community().calendar().delete_event`.
    CalendarDeleteEvent -> ()
}
impl CalendarDeleteEvent {
    /// Alcance numa série. Padrão: `all`.
    #[inline]
    pub fn scope(mut self, scope: CommunityEditScope) -> Self {
        self.0.set_query("scope", &scope);
        self
    }

    /// Início original da ocorrência.
    #[inline]
    pub fn instance_start(mut self, instance_start: DateTime<Utc>) -> Self {
        self.0.set_query("instance_start", &instance_start);
        self
    }
}

operation! {
    /// Chamada de `community().calendar().import_ics`.
    CalendarImportIcs -> CommunityImportReport
}
impl CalendarImportIcs {
    /// `analyze`, `partial` (padrão) ou `cancel`.
    #[inline]
    pub fn mode(mut self, mode: CommunityImportMode) -> Self {
        self.0.set_query("mode", &mode);
        self
    }
}

operation! {
    /// Chamada de `community().calendar().list_calendars`.
    CalendarListCalendars -> CommunityCalendarList
}
impl CalendarListCalendars {
    /// Tamanho da página (padrão 100, teto 200).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// O `next_page_token` da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(CalendarListCalendars, CommunityCalendarList, items);

operation! {
    /// Chamada de `community().calendar().list_occurrences`.
    CalendarListOccurrences -> CommunityOccurrenceList
}
impl CalendarListOccurrences {
    /// Calendários separados por vírgula. Vazio = todos os que vê.
    #[inline]
    pub fn calendar_ids(mut self, calendar_ids: &str) -> Self {
        self.0.set_query("calendar_ids", &calendar_ids);
        self
    }

    /// Também os convites de calendários que não vê.
    #[inline]
    pub fn include_invitations(mut self, include_invitations: bool) -> Self {
        self.0
            .set_query("include_invitations", &include_invitations);
        self
    }

    /// Também os cancelados.
    #[inline]
    pub fn include_canceled(mut self, include_canceled: bool) -> Self {
        self.0.set_query("include_canceled", &include_canceled);
        self
    }
}

operation! {
    /// Chamada de `community().calendar().list_trash`.
    CalendarListTrash -> CommunityTrash
}
impl CalendarListTrash {
    /// Tamanho da página (padrão 100, teto 200).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// O `next_page_token` da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(CalendarListTrash, CommunityTrash);

operation! {
    /// Chamada de `community().calendar().search_events`.
    CalendarSearchEvents -> CommunityEventSearchPage
}
impl CalendarSearchEvents {
    /// Calendários separados por vírgula. Vazio = todos os que vê.
    #[inline]
    pub fn calendar_ids(mut self, calendar_ids: &str) -> Self {
        self.0.set_query("calendar_ids", &calendar_ids);
        self
    }

    /// Também os convites de calendários que não vê.
    #[inline]
    pub fn include_invitations(mut self, include_invitations: bool) -> Self {
        self.0
            .set_query("include_invitations", &include_invitations);
        self
    }

    /// Tamanho da página (padrão 25, teto 100).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// O `next_page_token` da página anterior.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(CalendarSearchEvents, CommunityEventSearchPage, items);

operation! {
    /// Chamada de `community().chat().browse_channels`.
    ChatBrowseChannels -> ChatConversationPage
}
impl ChatBrowseChannels {
    /// Trecho do título.
    #[inline]
    pub fn q(mut self, q: &str) -> Self {
        self.0.set_query("q", &q);
        self
    }

    /// Itens por página (padrão 50, teto 100).
    #[inline]
    pub fn limit(mut self, limit: i32) -> Self {
        self.0.set_query("limit", &limit);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn cursor(mut self, cursor: &str) -> Self {
        self.0.set_query("cursor", &cursor);
        self
    }
}

operation! {
    /// Chamada de `community().chat().create_broadcast`.
    ChatCreateBroadcast -> ChatConversationSummary
}
impl ChatCreateBroadcast {
    /// Opcional, 1 a 128 caracteres ASCII visiveis. Repetir com a mesma chave devolve a conversa ja criada por quem pede, sem criar outra
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `community().chat().create_channel`.
    ChatCreateChannel -> ChatConversationSummary
}
impl ChatCreateChannel {
    /// Opcional, 1 a 128 caracteres ASCII visiveis. Repetir com a mesma chave devolve a conversa ja criada por quem pede, sem criar outra
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `community().chat().create_group`.
    ChatCreateGroup -> ChatConversationSummary
}
impl ChatCreateGroup {
    /// Opcional, 1 a 128 caracteres ASCII visiveis. Repetir com a mesma chave devolve a conversa ja criada por quem pede, sem criar outra
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `community().chat().create_section`.
    ChatCreateSection -> ChatSection
}
impl ChatCreateSection {
    /// Opcional, 1 a 128 caracteres ASCII visiveis. Repetir com a mesma chave devolve o agrupamento ja criado por quem pede, sem criar outro
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `community().chat().list_conversations`.
    ChatListConversations -> ChatConversationPage
}
impl ChatListConversations {
    /// `direct`, `group`, `channel` ou `broadcast` (vazio = todos).
    #[inline]
    pub fn kind(mut self, kind: CommunityChatKind) -> Self {
        self.0.set_query("kind", &kind);
        self
    }

    /// `true` lista só as arquivadas. Padrão: `false`.
    #[inline]
    pub fn archived(mut self, archived: bool) -> Self {
        self.0.set_query("archived", &archived);
        self
    }

    /// Itens por página (padrão 50, teto 100).
    #[inline]
    pub fn limit(mut self, limit: i32) -> Self {
        self.0.set_query("limit", &limit);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn cursor(mut self, cursor: &str) -> Self {
        self.0.set_query("cursor", &cursor);
        self
    }
}

operation! {
    /// Chamada de `community().chat().list_messages`.
    ChatListMessages -> ChatMessagePage
}
impl ChatListMessages {
    /// Itens (padrão 50, teto 100).
    #[inline]
    pub fn limit(mut self, limit: i32) -> Self {
        self.0.set_query("limit", &limit);
        self
    }

    /// Cursor opaco recebido em `older_cursor` ou `newer_cursor`. Ausente =
    /// as mais recentes (ou a janela de `around`).
    #[inline]
    pub fn cursor(mut self, cursor: &str) -> Self {
        self.0.set_query("cursor", &cursor);
        self
    }

    /// `true` anda para as seguintes (com o `newer_cursor`); sem cursor, do
    /// começo da conversa. Padrão: `false`, as anteriores.
    #[inline]
    pub fn newer(mut self, newer: bool) -> Self {
        self.0.set_query("newer", &newer);
        self
    }

    /// Abre a janela em volta desta mensagem (ela e as vizinhas, metade da
    /// página para cada lado). Não combina com `cursor`.
    #[inline]
    pub fn around(mut self, around: &str) -> Self {
        self.0.set_query("around", &around);
        self
    }
}

operation! {
    /// Chamada de `community().chat().list_pins`.
    ChatListPins -> ChatPinnedPage
}
impl ChatListPins {
    /// Itens por página (padrão 50, teto 100).
    #[inline]
    pub fn limit(mut self, limit: i32) -> Self {
        self.0.set_query("limit", &limit);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn cursor(mut self, cursor: &str) -> Self {
        self.0.set_query("cursor", &cursor);
        self
    }
}

operation! {
    /// Chamada de `community().chat().list_reactions`.
    ChatListReactions -> ChatReactorPage
}
impl ChatListReactions {
    /// Itens por página (padrão 50, teto 100).
    #[inline]
    pub fn limit(mut self, limit: i32) -> Self {
        self.0.set_query("limit", &limit);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn cursor(mut self, cursor: &str) -> Self {
        self.0.set_query("cursor", &cursor);
        self
    }
}

operation! {
    /// Chamada de `community().chat().list_replies`.
    ChatListReplies -> ChatRepliesPage
}
impl ChatListReplies {
    /// Itens (padrão 50, teto 100).
    #[inline]
    pub fn limit(mut self, limit: i32) -> Self {
        self.0.set_query("limit", &limit);
        self
    }

    /// Cursor opaco recebido em `older_cursor`. Ausente = as mais recentes.
    #[inline]
    pub fn cursor(mut self, cursor: &str) -> Self {
        self.0.set_query("cursor", &cursor);
        self
    }
}

operation! {
    /// Chamada de `community().chat().list_saved`.
    ChatListSaved -> ChatSavedPage
}
impl ChatListSaved {
    /// Itens por página (padrão 50, teto 100).
    #[inline]
    pub fn limit(mut self, limit: i32) -> Self {
        self.0.set_query("limit", &limit);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn cursor(mut self, cursor: &str) -> Self {
        self.0.set_query("cursor", &cursor);
        self
    }
}

operation! {
    /// Chamada de `community().chat().list_scheduled`.
    ChatListScheduled -> ChatScheduledPage
}
impl ChatListScheduled {
    /// `pending`, `sent`, `canceled`, `refused` ou `dead` (vazio = todas).
    #[inline]
    pub fn status(mut self, status: CommunityChatScheduledStatus) -> Self {
        self.0.set_query("status", &status);
        self
    }

    /// Itens por página (padrão 50, teto 100).
    #[inline]
    pub fn limit(mut self, limit: i32) -> Self {
        self.0.set_query("limit", &limit);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn cursor(mut self, cursor: &str) -> Self {
        self.0.set_query("cursor", &cursor);
        self
    }
}

operation! {
    /// Chamada de `community().chat().list_threads`.
    ChatListThreads -> ChatThreadPage
}
impl ChatListThreads {
    /// Itens por página (padrão 50, teto 100).
    #[inline]
    pub fn limit(mut self, limit: i32) -> Self {
        self.0.set_query("limit", &limit);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn cursor(mut self, cursor: &str) -> Self {
        self.0.set_query("cursor", &cursor);
        self
    }
}

operation! {
    /// Chamada de `community().chat().search_messages`.
    ChatSearchMessages -> ChatSearchPage
}
impl ChatSearchMessages {
    /// Só nesta conversa.
    #[inline]
    pub fn conversation_id(mut self, conversation_id: &str) -> Self {
        self.0.set_query("conversation_id", &conversation_id);
        self
    }

    /// Só deste autor.
    #[inline]
    pub fn author_id(mut self, author_id: &str) -> Self {
        self.0.set_query("author_id", &author_id);
        self
    }

    /// A partir deste instante (RFC 3339, inclusive).
    #[inline]
    pub fn from(mut self, from: DateTime<Utc>) -> Self {
        self.0.set_query("from", &from);
        self
    }

    /// Antes deste instante (RFC 3339).
    #[inline]
    pub fn to(mut self, to: DateTime<Utc>) -> Self {
        self.0.set_query("to", &to);
        self
    }

    /// Itens por página (padrão 20, teto 50).
    #[inline]
    pub fn limit(mut self, limit: i32) -> Self {
        self.0.set_query("limit", &limit);
        self
    }

    /// Cursor opaco da página anterior.
    #[inline]
    pub fn cursor(mut self, cursor: &str) -> Self {
        self.0.set_query("cursor", &cursor);
        self
    }
}

operation! {
    /// Chamada de `community().chat().stream`.
    ChatStream -> RawResponse
}
impl ChatStream {
    /// O `id` do último aviso recebido: a reconexão recebe o que se perdeu, ou começa com `kind: resync` quando não dá para retomar
    #[inline]
    pub fn last_event_id(mut self, last_event_id: &str) -> Self {
        self.0.set_header("last-event-id", last_event_id);
        self
    }
}

operation! {
    /// Chamada de `community().mail().me_messages`.
    MailMeMessages -> MailMessagesPageDto
}
impl MailMeMessages {
    /// `all` (padrão), `unread` ou `important` (estrela ou prioridade alta).
    #[inline]
    pub fn filter(mut self, filter: &str) -> Self {
        self.0.set_query("filter", &filter);
        self
    }

    /// Itens por página (padrão 50, teto 100).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor devolvido em `next_page_token`.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(MailMeMessages, MailMessagesPageDto, items);

operation! {
    /// Chamada de `community().mail().me_outgoing_cancel`.
    MailMeOutgoingCancel -> MailOutgoingDto
}
impl MailMeOutgoingCancel {
    /// `true` confirma que a mensagem incerta (`unknown`) pode ter saído e
    /// deve mesmo voltar a rascunho. Sem ela, a incerta é
    /// recusada com `412 mail_outgoing_maybe_sent`.
    #[inline]
    pub fn confirm_unknown(mut self, confirm_unknown: bool) -> Self {
        self.0.set_query("confirm_unknown", &confirm_unknown);
        self
    }
}

operation! {
    /// Chamada de `community().mail().me_outgoing_upload`.
    MailMeOutgoingUpload -> MailOutgoingFileDto
}
impl MailMeOutgoingUpload {
    /// Imagem no meio do texto (o HTML a referencia por `cid:`).
    #[inline]
    pub fn inline(mut self, inline: bool) -> Self {
        self.0.set_query("inline", &inline);
        self
    }

    /// `Content-ID` da imagem no meio do texto (obrigatório com `inline`).
    #[inline]
    pub fn content_id(mut self, content_id: &str) -> Self {
        self.0.set_query("content_id", &content_id);
        self
    }
}

operation! {
    /// Chamada de `community().mail().me_search`.
    MailMeSearch -> MailSearchDto
}
impl MailMeSearch {
    /// Pasta (papel ou número); ausente = todas menos Spam e Lixeira.
    #[inline]
    pub fn folder(mut self, folder: &str) -> Self {
        self.0.set_query("folder", &folder);
        self
    }
}

operation! {
    /// Chamada de `community().mail().me_send`.
    MailMeSend -> MailSendDto
}
impl MailMeSend {
    /// Chave de idempotencia; vale o mesmo que `idempotency_key` no corpo, e os dois diferentes dao 422
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `community().mail().oauth_callback`.
    MailOauthCallback -> RawResponse
}
impl MailOauthCallback {
    /// O `state` emitido no início.
    #[inline]
    pub fn state(mut self, state: &str) -> Self {
        self.0.set_query("state", &state);
        self
    }

    /// Código de autorização.
    #[inline]
    pub fn code(mut self, code: &str) -> Self {
        self.0.set_query("code", &code);
        self
    }

    /// Erro do provedor (ex.: `access_denied`).
    #[inline]
    pub fn error(mut self, error: &str) -> Self {
        self.0.set_query("error", &error);
        self
    }
}

operation! {
    /// Chamada de `community().mail().shared_messages`.
    MailSharedMessages -> MailMessagesPageDto
}
impl MailSharedMessages {
    /// `all` (padrão), `unread` ou `important` (estrela ou prioridade alta).
    #[inline]
    pub fn filter(mut self, filter: &str) -> Self {
        self.0.set_query("filter", &filter);
        self
    }

    /// Itens por página (padrão 50, teto 100).
    #[inline]
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.0.set_query("page_size", &page_size);
        self
    }

    /// Cursor devolvido em `next_page_token`.
    #[inline]
    pub fn page_token(mut self, page_token: &str) -> Self {
        self.0.set_query("page_token", &page_token);
        self
    }
}
paginated!(MailSharedMessages, MailMessagesPageDto, items);

operation! {
    /// Chamada de `community().mail().shared_outgoing_cancel`.
    MailSharedOutgoingCancel -> MailOutgoingDto
}
impl MailSharedOutgoingCancel {
    /// `true` confirma que a mensagem incerta (`unknown`) pode ter saído e
    /// deve mesmo voltar a rascunho. Sem ela, a incerta é
    /// recusada com `412 mail_outgoing_maybe_sent`.
    #[inline]
    pub fn confirm_unknown(mut self, confirm_unknown: bool) -> Self {
        self.0.set_query("confirm_unknown", &confirm_unknown);
        self
    }
}

operation! {
    /// Chamada de `community().mail().shared_outgoing_upload`.
    MailSharedOutgoingUpload -> MailOutgoingFileDto
}
impl MailSharedOutgoingUpload {
    /// Imagem no meio do texto (o HTML a referencia por `cid:`).
    #[inline]
    pub fn inline(mut self, inline: bool) -> Self {
        self.0.set_query("inline", &inline);
        self
    }

    /// `Content-ID` da imagem no meio do texto (obrigatório com `inline`).
    #[inline]
    pub fn content_id(mut self, content_id: &str) -> Self {
        self.0.set_query("content_id", &content_id);
        self
    }
}

operation! {
    /// Chamada de `community().mail().shared_search`.
    MailSharedSearch -> MailSearchDto
}
impl MailSharedSearch {
    /// Pasta (papel ou número); ausente = todas menos Spam e Lixeira.
    #[inline]
    pub fn folder(mut self, folder: &str) -> Self {
        self.0.set_query("folder", &folder);
        self
    }
}

operation! {
    /// Chamada de `community().mail().shared_send`.
    MailSharedSend -> MailSendDto
}
impl MailSharedSend {
    /// Chave de idempotencia; vale o mesmo que `idempotency_key` no corpo, e os dois diferentes dao 422
    #[inline]
    pub fn idempotency_key(mut self, idempotency_key: &str) -> Self {
        self.0.set_header("idempotency-key", idempotency_key);
        self
    }
}

operation! {
    /// Chamada de `community().meetings().get_transcript`.
    MeetingsGetTranscript -> MeetTranscriptPage
}
impl MeetingsGetTranscript {
    /// Pedaços de 1 minuto (padrão 30, teto 60).
    #[inline]
    pub fn limit(mut self, limit: i32) -> Self {
        self.0.set_query("limit", &limit);
        self
    }

    /// Cursor opaco recebido em `next_cursor`. Ausente = do começo.
    #[inline]
    pub fn cursor(mut self, cursor: &str) -> Self {
        self.0.set_query("cursor", &cursor);
        self
    }
}

operation! {
    /// Chamada de `community().meetings().guest_chat_messages`.
    MeetingsGuestChatMessages -> ChatMessagePage
}
impl MeetingsGuestChatMessages {
    /// Itens (padrão 50, teto 100).
    #[inline]
    pub fn limit(mut self, limit: i32) -> Self {
        self.0.set_query("limit", &limit);
        self
    }

    /// Cursor opaco recebido em `older_cursor` ou `newer_cursor`. Ausente =
    /// as mais recentes (ou a janela de `around`).
    #[inline]
    pub fn cursor(mut self, cursor: &str) -> Self {
        self.0.set_query("cursor", &cursor);
        self
    }

    /// `true` anda para as seguintes (com o `newer_cursor`); sem cursor, do
    /// começo da conversa. Padrão: `false`, as anteriores.
    #[inline]
    pub fn newer(mut self, newer: bool) -> Self {
        self.0.set_query("newer", &newer);
        self
    }

    /// Abre a janela em volta desta mensagem (ela e as vizinhas, metade da
    /// página para cada lado). Não combina com `cursor`.
    #[inline]
    pub fn around(mut self, around: &str) -> Self {
        self.0.set_query("around", &around);
        self
    }
}

operation! {
    /// Chamada de `community().meetings().guest_stream`.
    MeetingsGuestStream -> RawResponse
}
impl MeetingsGuestStream {
    /// O `seat_id` deste aparelho: o stream fecha quando ESTE lugar sai.
    /// Sem ele, fecha na saída de qualquer aparelho de quem pede.
    #[inline]
    pub fn seat_id(mut self, seat_id: &str) -> Self {
        self.0.set_query("seat_id", &seat_id);
        self
    }
}

operation! {
    /// Chamada de `community().meetings().list_recordings`.
    MeetingsListRecordings -> MeetRecordingPage
}
impl MeetingsListRecordings {
    /// Itens (padrão 20, teto 50).
    #[inline]
    pub fn limit(mut self, limit: i32) -> Self {
        self.0.set_query("limit", &limit);
        self
    }

    /// Cursor opaco recebido em `next_cursor`. Ausente = as mais novas.
    #[inline]
    pub fn cursor(mut self, cursor: &str) -> Self {
        self.0.set_query("cursor", &cursor);
        self
    }
}

operation! {
    /// Chamada de `community().meetings().meeting_chat_messages`.
    MeetingsMeetingChatMessages -> ChatMessagePage
}
impl MeetingsMeetingChatMessages {
    /// Itens (padrão 50, teto 100).
    #[inline]
    pub fn limit(mut self, limit: i32) -> Self {
        self.0.set_query("limit", &limit);
        self
    }

    /// Cursor opaco recebido em `older_cursor` ou `newer_cursor`. Ausente =
    /// as mais recentes (ou a janela de `around`).
    #[inline]
    pub fn cursor(mut self, cursor: &str) -> Self {
        self.0.set_query("cursor", &cursor);
        self
    }

    /// `true` anda para as seguintes (com o `newer_cursor`); sem cursor, do
    /// começo da conversa. Padrão: `false`, as anteriores.
    #[inline]
    pub fn newer(mut self, newer: bool) -> Self {
        self.0.set_query("newer", &newer);
        self
    }

    /// Abre a janela em volta desta mensagem (ela e as vizinhas, metade da
    /// página para cada lado). Não combina com `cursor`.
    #[inline]
    pub fn around(mut self, around: &str) -> Self {
        self.0.set_query("around", &around);
        self
    }
}

operation! {
    /// Chamada de `community().meetings().stream`.
    MeetingsStream -> RawResponse
}
impl MeetingsStream {
    /// O `seat_id` deste aparelho: o stream fecha quando ESTE lugar sai.
    /// Sem ele, fecha na saída de qualquer aparelho de quem pede.
    #[inline]
    pub fn seat_id(mut self, seat_id: &str) -> Self {
        self.0.set_query("seat_id", &seat_id);
        self
    }
}
