//! Rotas do módulo `community`.
// Gerado por scripts/generate.ts. Não edite.

use super::ops;
use super::{
    ChatAssist, ChatAssistAskBody, ChatAssistRewriteBody, ChatAssistScopeBody,
    ChatAssistSearchBody, ChatAttachmentDto, ChatBroadcastBody, ChatChannelBody,
    ChatConversationDetail, ChatConversationPatch, ChatConversationSummary, ChatDirectBody,
    ChatEditBody, ChatGroupBody, ChatLinkPreviewDto, ChatMembersBody, ChatMembersDto,
    ChatMessageDto, ChatMuteBody, ChatPlaceChannelsBody, ChatPresenceBody, ChatPresenceList,
    ChatReadBody, ChatScheduleBody, ChatScheduled, ChatScheduledPatchBody, ChatSection,
    ChatSectionBody, ChatSectionList, ChatSectionOrderBody, ChatSendBody, ChatTypingBody,
    CommunityAudienceList, CommunityCalendar, CommunityCalendarBody, CommunityCalendarFeed,
    CommunityCreateEventBody, CommunityEvent, CommunityMeetRecordingTrack, CommunityPreferences,
    CommunityPublicInvite, CommunityPublicRespondBody, CommunityRespondBody, CommunitySchedule,
    CommunityScheduleBody, CommunityScheduleList, CommunitySettings, CommunitySettingsBody,
    CommunityUpdateEventBody, ConnectMailboxBody, CreateMailFolderBody, CreateMailOutgoingBody,
    DeleteMailFolderDto, DeleteMailboxResultDto, FinishMailOAuthBody, FinishMailOAuthDto,
    MailByAddressDto, MailDraftContentDto, MailFolderDto, MailFolderListDto, MailMessageDto,
    MailMessageHeaderDto, MailOutgoingDto, MailOutgoingListDto, MailOutgoingRemovedDto, MailboxDto,
    MailboxListDto, MailboxSettingsBody, MailboxTestDto, MeetAskBody, MeetAudioLockBody,
    MeetConnection, MeetConnectionBody, MeetGuestAskBody, MeetHandBody, MeetHeartbeatBody,
    MeetHost, MeetHostCommands, MeetHostCommandsBody, MeetHostRegisterBody, MeetHostReplyBody,
    MeetIceServers, MeetJoin, MeetJoinBody, MeetKeysBody, MeetLobbyAdmitted, MeetLobbyAsk,
    MeetLobbyEntry, MeetLobbyList, MeetMuteAllBody, MeetMuteBody, MeetMutedAll, MeetNegotiateBody,
    MeetParticipantList, MeetPauseBody, MeetPostSummaryBody, MeetPowChallenge, MeetPresenterBody,
    MeetPublishBody, MeetPublished, MeetQualityBody, MeetReactionBody, MeetRecording,
    MeetRecordingDetail, MeetRecordingPart, MeetRecordingPartMeta, MeetRecordingSummary, MeetReply,
    MeetSeatBody, MeetSpotlightBody, MeetStartRecordingBody, MeetSubscribeBody, MeetSubscribed,
    MeetSummarizeBody, MeetUnsubscribeBody, Meeting, MeetingChat, MeetingChatSendBody,
    MeetingDefaults, MeetingDefaultsBody, MeetingPatch, MoveMailMessageBody, MoveMailMessageDto,
    PublicMeeting, RenameMailFolderBody, ScheduleMailOutgoingBody, SendMailBody,
    StartMailOAuthBody, StartMailOAuthDto, TestMailboxBody, UpdateMailMessageBody,
    UpdateMailboxBody,
};
use crate::{Call, Ferrazio, FilePart, RawResponse};
use chrono::{DateTime, Utc};
use reqwest::Method;

/// Rotas de `community`. Acesso: `fz.community()`.
#[derive(Debug, Clone)]
pub struct Community(pub(crate) Ferrazio);

impl Community {
    /// Rotas de `community.availability`.
    pub fn availability(&self) -> Availability {
        Availability(self.0.clone())
    }

    /// Rotas de `community.calendar`.
    pub fn calendar(&self) -> Calendar {
        Calendar(self.0.clone())
    }

    /// Rotas de `community.chat`.
    pub fn chat(&self) -> Chat {
        Chat(self.0.clone())
    }

    /// Rotas de `community.mail`.
    pub fn mail(&self) -> Mail {
        Mail(self.0.clone())
    }

    /// Rotas de `community.meetings`.
    pub fn meetings(&self) -> Meetings {
        Meetings(self.0.clone())
    }

    /// Rotas de `community.public`.
    pub fn public(&self) -> Public {
        Public(self.0.clone())
    }

    /// Rotas de `community.settings`.
    pub fn settings(&self) -> Settings {
        Settings(self.0.clone())
    }
}

/// Rotas de `community.availability`. Acesso: `fz.community().availability()`.
#[derive(Debug, Clone)]
pub struct Availability(pub(crate) Ferrazio);

impl Availability {
    /// `POST /v1/community/schedules` - cria uma grade.
    ///
    /// Fuso vazio vira o das preferências. Horários sobrepostos no mesmo dia são
    /// recusados. Marcar `is_default` faz dela a grade do livre e ocupado.
    ///
    /// Rota: `POST /v1/community/schedules`
    #[inline]
    pub fn create_schedule(&self, body: &CommunityScheduleBody) -> ops::AvailabilityCreateSchedule {
        let mut call = Call::json(&self.0, Method::POST, "/v1/community/schedules", &[]);
        call.set_json(body);
        ops::AvailabilityCreateSchedule(call)
    }

    /// `DELETE /v1/community/schedules/{id}` - apaga uma grade que não é a padrão.
    ///
    /// Para apagar a padrão, marque outra como padrão antes.
    ///
    /// - `id`: Id da grade
    ///
    /// Rota: `DELETE /v1/community/schedules/{id}`
    #[inline]
    pub fn delete_schedule(&self, id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/community/schedules/{id}",
            &[&id],
        )
    }

    /// `GET /v1/community/schedules` - as grades de horário de quem pede.
    ///
    /// A grade diz em que horários da semana o membro está disponível; a marcada
    /// como padrão é a que o livre e ocupado usa.
    ///
    /// Rota: `GET /v1/community/schedules`
    #[inline]
    pub fn list_schedules(&self) -> Call<CommunityScheduleList> {
        Call::json(&self.0, Method::GET, "/v1/community/schedules", &[])
    }

    /// `GET /v1/community/free-busy?from=&to=&member_ids=` - o livre e ocupado.
    ///
    /// Para cada membro pedido (até 50, numa janela de até 62 dias): os intervalos
    /// ocupados, unidos e em ordem, e os disponíveis pela grade padrão. Não mostra
    /// o conteúdo dos eventos. Sem `member_ids`, devolve o de quem pede.
    ///
    /// Rota: `GET /v1/community/free-busy`
    #[inline]
    pub fn query_free_busy(
        &self,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
    ) -> ops::AvailabilityQueryFreeBusy {
        let mut call = Call::json(&self.0, Method::GET, "/v1/community/free-busy", &[]);
        call.set_query("from", &from);
        call.set_query("to", &to);
        ops::AvailabilityQueryFreeBusy(call)
    }

    /// `PUT /v1/community/schedules/{id}` - troca uma grade.
    ///
    /// Troca a grade inteira, com as mesmas regras da criação. Grade de outro
    /// membro responde 404.
    ///
    /// - `id`: Id da grade
    ///
    /// Rota: `PUT /v1/community/schedules/{id}`
    #[inline]
    pub fn update_schedule(
        &self,
        id: &str,
        body: &CommunityScheduleBody,
    ) -> Call<CommunitySchedule> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/community/schedules/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `community.calendar`. Acesso: `fz.community().calendar()`.
#[derive(Debug, Clone)]
pub struct Calendar(pub(crate) Ferrazio);

impl Calendar {
    /// `POST /v1/community/calendars` - cria um calendário do próprio membro.
    ///
    /// Cor vazia vira `blue` e fuso vazio vira o das preferências. Há um teto de
    /// calendários próprios por membro: passar dele é 412.
    ///
    /// Rota: `POST /v1/community/calendars`
    #[inline]
    pub fn create_calendar(&self, body: &CommunityCalendarBody) -> ops::CalendarCreateCalendar {
        let mut call = Call::json(&self.0, Method::POST, "/v1/community/calendars", &[]);
        call.set_json(body);
        ops::CalendarCreateCalendar(call)
    }

    /// `POST /v1/community/events` - cria um evento único ou uma série.
    ///
    /// Instantes em RFC 3339 com deslocamento e o fuso IANA do evento; dia inteiro
    /// é `YYYY-MM-DD` com fim exclusivo. Os convidados passam pela política da
    /// organização, e convidar uma organização ou o tenant inteiro exige
    /// `community.invite.broad`.
    ///
    /// Rota: `POST /v1/community/events`
    #[inline]
    pub fn create_event(&self, body: &CommunityCreateEventBody) -> ops::CalendarCreateEvent {
        let mut call = Call::json(&self.0, Method::POST, "/v1/community/events", &[]);
        call.set_json(body);
        ops::CalendarCreateEvent(call)
    }

    /// `DELETE /v1/community/calendars/{id}` - apaga o calendário e os eventos.
    ///
    /// Só o dono apaga (403 para quem gere calendários). O calendário pessoal
    /// padrão de cada membro não se apaga (409, `code = personal_calendar_undeletable`).
    ///
    /// - `id`: Id do calendario
    ///
    /// Rota: `DELETE /v1/community/calendars/{id}`
    #[inline]
    pub fn delete_calendar(&self, id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/community/calendars/{id}",
            &[&id],
        )
    }

    /// `DELETE /v1/community/calendars/{id}/feed` - revoga o link de assinatura.
    ///
    /// Idempotente: sem link ativo, também 204. Depois disso o endereço antigo
    /// responde 404 ao Google ou ao Outlook.
    ///
    /// - `id`: Id do calendario
    ///
    /// Rota: `DELETE /v1/community/calendars/{id}/feed`
    #[inline]
    pub fn delete_calendar_feed(&self, id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/community/calendars/{id}/feed",
            &[&id],
        )
    }

    /// `DELETE /v1/community/events/{id}?scope=&instance_start=&expected_version=` - apaga.
    ///
    /// Mesmo alcance da edição: `this`, `following` ou `all` (padrão), com
    /// `instance_start` nos dois primeiros. Exige ser o organizador ou ter escrita
    /// no calendário.
    ///
    /// - `id`: Id do evento
    ///
    /// Rota: `DELETE /v1/community/events/{id}`
    #[inline]
    pub fn delete_event(&self, id: &str, expected_version: i64) -> ops::CalendarDeleteEvent {
        let mut call = Call::empty(&self.0, Method::DELETE, "/v1/community/events/{id}", &[&id]);
        call.set_query("expected_version", &expected_version);
        ops::CalendarDeleteEvent(call)
    }

    /// `GET /v1/community/events/{id}/ics` - baixa o evento como `.ics`.
    ///
    /// O evento que quem pede só vê como "ocupado" sai mascarado.
    ///
    /// - `id`: Id do evento
    ///
    /// Rota: `GET /v1/community/events/{id}/ics`
    #[inline]
    pub fn export_event(&self, id: &str) -> Call<RawResponse> {
        Call::raw(
            &self.0,
            Method::GET,
            "/v1/community/events/{id}/ics",
            &[&id],
        )
    }

    /// `GET /v1/community/calendars/{id}/feed` - a assinatura de quem pede neste calendário.
    ///
    /// Diz se há link ativo, quando foi criado e a última leitura. O token nunca
    /// volta aqui: só na criação ou no giro (`POST`).
    ///
    /// - `id`: Id do calendario
    ///
    /// Rota: `GET /v1/community/calendars/{id}/feed`
    #[inline]
    pub fn get_calendar_feed(&self, id: &str) -> Call<CommunityCalendarFeed> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/community/calendars/{id}/feed",
            &[&id],
        )
    }

    /// `GET /v1/community/events/{id}` - um evento.
    ///
    /// Evento que quem pede não vê responde 404. Evento privado de outra pessoa vem
    /// mascarado.
    ///
    /// - `id`: Id do evento
    ///
    /// Rota: `GET /v1/community/events/{id}`
    #[inline]
    pub fn get_event(&self, id: &str) -> Call<CommunityEvent> {
        Call::json(&self.0, Method::GET, "/v1/community/events/{id}", &[&id])
    }

    /// `GET /v1/community/preferences` - fuso, início da semana, visão e duração.
    ///
    /// Preferências do próprio membro: fuso padrão, dia em que a semana começa,
    /// visão inicial da agenda e duração padrão de um evento novo.
    ///
    /// Rota: `GET /v1/community/preferences`
    #[inline]
    pub fn get_preferences(&self) -> Call<CommunityPreferences> {
        Call::json(&self.0, Method::GET, "/v1/community/preferences", &[])
    }

    /// `POST /v1/community/calendars/{id}/import` - importa um `.ics` (multipart, campo `file`).
    ///
    /// `VEVENT` com `RRULE`, `EXDATE` e `RECURRENCE-ID`. Idempotente pelo `UID`:
    /// importar o mesmo arquivo de novo atualiza, não duplica. Teto de eventos por
    /// arquivo; cada recusa volta com a linha do `BEGIN:VEVENT`. Em duas etapas:
    /// `?mode=analyze` devolve o resumo sem gravar; depois `?mode=partial` grava
    /// só os válidos numa transação, ou `?mode=cancel` não grava nada. Sem
    /// `mode`, `partial` (contrato anterior).
    ///
    /// - `id`: Id do calendario em que quem pede escreve
    ///
    /// Rota: `POST /v1/community/calendars/{id}/import`
    #[inline]
    pub fn import_ics(&self, id: &str, file: FilePart) -> ops::CalendarImportIcs {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/calendars/{id}/import",
            &[&id],
        );
        call.set_multipart(None::<&()>, file);
        ops::CalendarImportIcs(call)
    }

    /// `GET /v1/community/calendars` - os calendários que quem pede vê.
    ///
    /// Os próprios e os que outros compartilharam com quem pede, cada um dizendo o
    /// que quem pede vê dos eventos (`access`) e se pode escrever nele
    /// (`can_write`). Com `community.calendar.manage` o membro também escreve nos
    /// compartilhados de outros. Paginada por cursor (`page_size`, `page_token`).
    ///
    /// Rota: `GET /v1/community/calendars`
    #[inline]
    pub fn list_calendars(&self) -> ops::CalendarListCalendars {
        ops::CalendarListCalendars(Call::json(
            &self.0,
            Method::GET,
            "/v1/community/calendars",
            &[],
        ))
    }

    /// `GET /v1/community/occurrences?from=&to=` - a leitura das visões ano,
    /// mês, semana e dia.
    ///
    /// Expande as séries na janela pedida (até 400 dias) e devolve cada ocorrência
    /// com início e fim. Evento privado de outra pessoa vem mascarado. Convites de
    /// calendários que quem pede não vê só vêm com `include_invitations`.
    ///
    /// Rota: `GET /v1/community/occurrences`
    #[inline]
    pub fn list_occurrences(
        &self,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
    ) -> ops::CalendarListOccurrences {
        let mut call = Call::json(&self.0, Method::GET, "/v1/community/occurrences", &[]);
        call.set_query("from", &from);
        call.set_query("to", &to);
        ops::CalendarListOccurrences(call)
    }

    /// `GET /v1/community/trash` - a lixeira de quem pede.
    ///
    /// Os calendários dele e os eventos que ele organiza ou que estão num
    /// calendário dele, apagados nos últimos 15 dias. O evento apagado junto com o
    /// calendário vem só no calendário (volta com ele). Passados 15 dias, sai de vez.
    /// Paginada por cursor (`page_size`, `page_token`), do mais recente para o
    /// mais antigo.
    ///
    /// Rota: `GET /v1/community/trash`
    #[inline]
    pub fn list_trash(&self) -> ops::CalendarListTrash {
        ops::CalendarListTrash(Call::json(&self.0, Method::GET, "/v1/community/trash", &[]))
    }

    /// `POST /v1/community/calendars/{id}/feed` - cria ou gira o link de assinatura.
    ///
    /// O link mostra o que QUEM O CRIOU vê do calendário, com a máscara do
    /// "ocupado". O token só sai nesta resposta; o serviço guarda o hash.
    ///
    /// - `id`: Id do calendario
    ///
    /// Rota: `POST /v1/community/calendars/{id}/feed`
    #[inline]
    pub fn put_calendar_feed(&self, id: &str) -> Call<CommunityCalendarFeed> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/community/calendars/{id}/feed",
            &[&id],
        )
    }

    /// `PUT /v1/community/preferences` - grava as preferências.
    ///
    /// Troca todas de uma vez. O fuso daqui é o padrão de calendário e grade criados
    /// sem fuso.
    ///
    /// Rota: `PUT /v1/community/preferences`
    #[inline]
    pub fn put_preferences(&self, body: &CommunityPreferences) -> Call<CommunityPreferences> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/community/preferences", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/community/events/{id}/response` - a resposta ao convite.
    ///
    /// `accepted`, `declined` ou `tentative`. Numa ocorrência que foi movida, o id é
    /// o da exceção. Quem não é convidado recebe 412.
    ///
    /// - `id`: Id do evento (a excecao, numa ocorrencia movida)
    ///
    /// Rota: `POST /v1/community/events/{id}/response`
    #[inline]
    pub fn respond_event(&self, id: &str, body: &CommunityRespondBody) -> Call<CommunityEvent> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/events/{id}/response",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/community/calendars/{id}/restore` - tira o calendário da lixeira.
    ///
    /// Só o dono, até 15 dias depois de apagar; os eventos apagados junto com o
    /// calendário voltam com ele. Acima do limite de calendários: 409
    /// `calendar_limit`.
    ///
    /// - `id`: Id do calendario na lixeira
    ///
    /// Rota: `POST /v1/community/calendars/{id}/restore`
    #[inline]
    pub fn restore_calendar(&self, id: &str) -> Call<CommunityCalendar> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/community/calendars/{id}/restore",
            &[&id],
        )
    }

    /// `POST /v1/community/events/{id}/restore` - tira o evento da lixeira.
    ///
    /// Só o dono do calendário ou quem organiza, até 15 dias depois de apagar.
    /// As ocorrências editadas voltam junto e os convidados recebem o convite de
    /// novo. Calendário ainda na lixeira: 409 `calendar_in_trash`.
    ///
    /// - `id`: Id do evento (unico ou serie) na lixeira
    ///
    /// Rota: `POST /v1/community/events/{id}/restore`
    #[inline]
    pub fn restore_event(&self, id: &str) -> Call<CommunityEvent> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/community/events/{id}/restore",
            &[&id],
        )
    }

    /// `GET /v1/community/audiences?q=` - unidades, grupos e times para convidar
    /// ou para dar acesso a um calendário.
    ///
    /// Busca por parte do nome em `q`. Cada achado diz o tipo (`unit`, `group` ou `team`),
    /// o id e o nome.
    ///
    /// Rota: `GET /v1/community/audiences`
    #[inline]
    pub fn search_audiences(&self, q: &str) -> Call<CommunityAudienceList> {
        let mut call = Call::json(&self.0, Method::GET, "/v1/community/audiences", &[]);
        call.set_query("q", &q);
        call
    }

    /// `GET /v1/community/events/search?q=` - busca eventos pelo texto.
    ///
    /// Título, local e descrição. Entram os calendários que quem pede vê (ou os de
    /// `calendar_ids`) e, com `include_invitations`, os convites dele. O evento que
    /// ele só vê como "ocupado" não entra. Paginação por cursor.
    ///
    /// Rota: `GET /v1/community/events/search`
    #[inline]
    pub fn search_events(&self, q: &str) -> ops::CalendarSearchEvents {
        let mut call = Call::json(&self.0, Method::GET, "/v1/community/events/search", &[]);
        call.set_query("q", &q);
        ops::CalendarSearchEvents(call)
    }

    /// `PUT /v1/community/calendars/{id}` - troca nome, cor, fuso e
    /// compartilhamento (este só o dono).
    ///
    /// Calendário de outro membro responde 403, e com quem ele é compartilhado só o
    /// dono decide.
    ///
    /// - `id`: Id do calendario
    ///
    /// Rota: `PUT /v1/community/calendars/{id}`
    #[inline]
    pub fn update_calendar(
        &self,
        id: &str,
        body: &CommunityCalendarBody,
    ) -> Call<CommunityCalendar> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/community/calendars/{id}", &[&id]);
        call.set_json(body);
        call
    }

    /// `PUT /v1/community/events/{id}` - edita um evento, uma ocorrência, as
    /// seguintes ou a série.
    ///
    /// `scope` diz o alcance numa série: `this` (só a ocorrência de
    /// `instance_start`), `following` (ela e as seguintes) ou `all` (padrão).
    /// `expected_version` (a `version` do evento do caminho) é obrigatória: um
    /// evento alterado depois de lido responde 412 com `code = stale_version`.
    ///
    /// - `id`: Id do evento
    ///
    /// Rota: `PUT /v1/community/events/{id}`
    #[inline]
    pub fn update_event(&self, id: &str, body: &CommunityUpdateEventBody) -> Call<CommunityEvent> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/community/events/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `community.chat`. Acesso: `fz.community().chat()`.
#[derive(Debug, Clone)]
pub struct Chat(pub(crate) Ferrazio);

impl Chat {
    /// `POST /v1/community/chat/conversations/{id}/members` - inclui pessoas.
    ///
    /// Inclui pessoas do tenant: no grupo qualquer participante, no canal quem
    /// administra. Respeita o teto de participantes do tipo.
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `POST /v1/community/chat/conversations/{id}/members`
    #[inline]
    pub fn add_members(&self, id: &str, body: &ChatMembersBody) -> Call<ChatMembersDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/chat/conversations/{id}/members",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PUT /v1/community/chat/messages/{id}/reactions/{emoji}` - reage (idempotente).
    ///
    /// Uma reacao por pessoa por emoji por mensagem. O stream avisa
    /// `reaction.added` so quando mudou.
    ///
    /// - `id`: Id da mensagem
    /// - `emoji`: O emoji, codificado no caminho (ate 32 bytes)
    ///
    /// Rota: `PUT /v1/community/chat/messages/{id}/reactions/{emoji}`
    #[inline]
    pub fn add_reaction(&self, id: &str, emoji: &str) -> Call<ChatMessageDto> {
        Call::json(
            &self.0,
            Method::PUT,
            "/v1/community/chat/messages/{id}/reactions/{emoji}",
            &[&id, &emoji],
        )
    }

    /// `POST /v1/community/chat/assist/conversations/{id}/ask` - pergunta sobre a conversa.
    ///
    /// Responde a uma pergunta sobre a conversa e cita as mensagens usadas.
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `POST /v1/community/chat/assist/conversations/{id}/ask`
    #[inline]
    pub fn assist_ask(&self, id: &str, body: &ChatAssistAskBody) -> Call<ChatAssist> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/chat/assist/conversations/{id}/ask",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/community/chat/assist/conversations/{id}/reply` - sugere uma resposta.
    ///
    /// Sugere um rascunho de resposta. Quem envia e a pessoa, depois de revisar.
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `POST /v1/community/chat/assist/conversations/{id}/reply`
    #[inline]
    pub fn assist_reply(&self, id: &str, body: &ChatAssistScopeBody) -> Call<ChatAssist> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/chat/assist/conversations/{id}/reply",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/community/chat/assist/rewrite` - reescreve o rascunho.
    ///
    /// Reescreve o rascunho de quem pede no tom escolhido.
    ///
    /// Rota: `POST /v1/community/chat/assist/rewrite`
    #[inline]
    pub fn assist_rewrite(&self, body: &ChatAssistRewriteBody) -> Call<ChatAssist> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/chat/assist/rewrite",
            &[],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/community/chat/assist/search` - pergunta sobre o chat inteiro.
    ///
    /// Procura nas conversas de quem pede (ultimos 180 dias) e responde citando as
    /// mensagens achadas.
    ///
    /// Rota: `POST /v1/community/chat/assist/search`
    #[inline]
    pub fn assist_search(&self, body: &ChatAssistSearchBody) -> Call<ChatAssist> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/chat/assist/search",
            &[],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/community/chat/assist/conversations/{id}/summary` - resume a conversa.
    ///
    /// Resume a conversa (ou a thread) com as mensagens que quem pede le. Nada e
    /// enviado nem gravado.
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `POST /v1/community/chat/assist/conversations/{id}/summary`
    #[inline]
    pub fn assist_summary(&self, id: &str, body: &ChatAssistScopeBody) -> Call<ChatAssist> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/chat/assist/conversations/{id}/summary",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `GET /v1/community/chat/channels/browse` - canais abertos para entrar.
    ///
    /// Canais abertos da organizacao da sessao em que a pessoa ainda nao
    /// entrou, com busca literal no titulo. Exige organizacao na sessao.
    ///
    /// Rota: `GET /v1/community/chat/channels/browse`
    #[inline]
    pub fn browse_channels(&self) -> ops::ChatBrowseChannels {
        ops::ChatBrowseChannels(Call::json(
            &self.0,
            Method::GET,
            "/v1/community/chat/channels/browse",
            &[],
        ))
    }

    /// `DELETE /v1/community/chat/scheduled/{id}` - cancela antes de sair.
    ///
    /// Pede so leitura: quem perdeu a escrita ainda consegue cancelar a propria
    /// agendada.
    ///
    /// - `id`: Id da agendada
    ///
    /// Rota: `DELETE /v1/community/chat/scheduled/{id}`
    #[inline]
    pub fn cancel_scheduled(&self, id: &str) -> Call<ChatScheduled> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/community/chat/scheduled/{id}",
            &[&id],
        )
    }

    /// `POST /v1/community/chat/broadcasts` - cria uma lista de transmissao.
    ///
    /// So quem cria ve a lista. Cada mensagem mandada nela vai para a conversa
    /// direta de quem criou com cada destinatario, como se fosse mandada uma a
    /// uma; as respostas chegam na direta. A lista guarda o historico com quantos
    /// receberam e quantos leram.
    ///
    /// Rota: `POST /v1/community/chat/broadcasts`
    #[inline]
    pub fn create_broadcast(&self, body: &ChatBroadcastBody) -> ops::ChatCreateBroadcast {
        let mut call = Call::json(&self.0, Method::POST, "/v1/community/chat/broadcasts", &[]);
        call.set_json(body);
        ops::ChatCreateBroadcast(call)
    }

    /// `POST /v1/community/chat/channels` - cria um canal (exige `community.chat.manage` pela tabela de rotas).
    ///
    /// Cria um canal da organizacao da sessao, aberto ou privado, com quem pede
    /// como admin. Exige `community.chat.manage`.
    ///
    /// Rota: `POST /v1/community/chat/channels`
    #[inline]
    pub fn create_channel(&self, body: &ChatChannelBody) -> ops::ChatCreateChannel {
        let mut call = Call::json(&self.0, Method::POST, "/v1/community/chat/channels", &[]);
        call.set_json(body);
        ops::ChatCreateChannel(call)
    }

    /// `POST /v1/community/chat/groups` - cria um grupo.
    ///
    /// Cria um grupo com quem pede como admin e as pessoas indicadas (ate 50 no
    /// total). Grupo nao pertence a organizacao.
    ///
    /// Rota: `POST /v1/community/chat/groups`
    #[inline]
    pub fn create_group(&self, body: &ChatGroupBody) -> ops::ChatCreateGroup {
        let mut call = Call::json(&self.0, Method::POST, "/v1/community/chat/groups", &[]);
        call.set_json(body);
        ops::ChatCreateGroup(call)
    }

    /// `POST /v1/community/chat/sections` - cria um agrupamento (exige `community.chat.manage` pela tabela de rotas).
    ///
    /// Cria um agrupamento de canais na organizacao da sessao, no fim da ordem.
    /// Ate 50 por organizacao.
    ///
    /// Rota: `POST /v1/community/chat/sections`
    #[inline]
    pub fn create_section(&self, body: &ChatSectionBody) -> ops::ChatCreateSection {
        let mut call = Call::json(&self.0, Method::POST, "/v1/community/chat/sections", &[]);
        call.set_json(body);
        ops::ChatCreateSection(call)
    }

    /// `DELETE /v1/community/chat/messages/{id}` - apaga (fica "mensagem apagada").
    ///
    /// Apaga uma mensagem: o autor, ou quem administra a conversa. O texto e os
    /// anexos somem; o lugar na conversa fica.
    ///
    /// - `id`: Id da mensagem
    ///
    /// Rota: `DELETE /v1/community/chat/messages/{id}`
    #[inline]
    pub fn delete_message(&self, id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/community/chat/messages/{id}",
            &[&id],
        )
    }

    /// `DELETE /v1/community/chat/sections/{id}` - apaga um agrupamento (exige `community.chat.manage` pela tabela de rotas).
    ///
    /// Apaga o agrupamento e solta os canais dele. Nenhum canal e apagado.
    ///
    /// - `id`: Id do agrupamento
    ///
    /// Rota: `DELETE /v1/community/chat/sections/{id}`
    #[inline]
    pub fn delete_section(&self, id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/community/chat/sections/{id}",
            &[&id],
        )
    }

    /// `GET /v1/community/chat/attachments/{id}` - baixa um anexo, se quem pede lê a conversa dele.
    ///
    /// Baixa o anexo de uma conversa que quem pede le. Imagem (menos SVG) vem
    /// `inline`; o resto como `attachment`, sempre com `nosniff`.
    ///
    /// - `id`: Id do anexo
    ///
    /// Rota: `GET /v1/community/chat/attachments/{id}`
    #[inline]
    pub fn download_attachment(&self, id: &str) -> Call<RawResponse> {
        Call::raw(
            &self.0,
            Method::GET,
            "/v1/community/chat/attachments/{id}",
            &[&id],
        )
    }

    /// `PATCH /v1/community/chat/messages/{id}` - edita a própria mensagem.
    ///
    /// Troca o texto e as mencoes de uma mensagem propria (as mencoes mandadas
    /// substituem as anteriores). Mensagem apagada nao se edita.
    ///
    /// - `id`: Id da mensagem
    ///
    /// Rota: `PATCH /v1/community/chat/messages/{id}`
    #[inline]
    pub fn edit_message(&self, id: &str, body: &ChatEditBody) -> Call<ChatMessageDto> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/community/chat/messages/{id}",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PUT /v1/community/chat/messages/{id}/follow` - segue a thread.
    ///
    /// Quem escreveu a raiz, quem respondeu e quem foi mencionado na thread ja
    /// seguem sozinhos.
    ///
    /// - `id`: Id da mensagem raiz
    ///
    /// Rota: `PUT /v1/community/chat/messages/{id}/follow`
    #[inline]
    pub fn follow_thread(&self, id: &str) -> Call<ChatMessageDto> {
        Call::json(
            &self.0,
            Method::PUT,
            "/v1/community/chat/messages/{id}/follow",
            &[&id],
        )
    }

    /// `GET /v1/community/chat/conversations/{id}` - a conversa e os participantes.
    ///
    /// A conversa com a lista de participantes ativos e o papel de cada um.
    /// Canal aberto da organizacao se le sem ter entrado.
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `GET /v1/community/chat/conversations/{id}`
    #[inline]
    pub fn get_conversation(&self, id: &str) -> Call<ChatConversationDetail> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/community/chat/conversations/{id}",
            &[&id],
        )
    }

    /// `GET /v1/community/chat/messages/{id}/link-preview` - previa do link.
    ///
    /// O link sai do texto da mensagem, nunca do pedido: a rota nao busca URL
    /// arbitraria. A pagina e buscada pelo servico, pela peneira de SSRF, e
    /// guardada; a proxima leitura nao busca de novo.
    ///
    /// - `id`: Id da mensagem
    ///
    /// Rota: `GET /v1/community/chat/messages/{id}/link-preview`
    #[inline]
    pub fn get_link_preview(&self, id: &str) -> Call<ChatLinkPreviewDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/community/chat/messages/{id}/link-preview",
            &[&id],
        )
    }

    /// `GET /v1/community/chat/messages/{id}` - uma mensagem.
    ///
    /// A mensagem com reacoes, fixada, salva e seguida do ponto de vista de quem
    /// pede: a releitura depois de um aviso `reaction.*` ou `pin.*` do stream.
    ///
    /// - `id`: Id da mensagem
    ///
    /// Rota: `GET /v1/community/chat/messages/{id}`
    #[inline]
    pub fn get_message(&self, id: &str) -> Call<ChatMessageDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/community/chat/messages/{id}",
            &[&id],
        )
    }

    /// `GET /v1/community/chat/presence` - presença de até 100 pessoas.
    ///
    /// Quem nao divide uma conversa ativa com quem pede fica de fora da
    /// resposta. Offline depois de 150 s sem sinal.
    ///
    /// Rota: `GET /v1/community/chat/presence`
    #[inline]
    pub fn get_presence(&self, user_ids: &str) -> Call<ChatPresenceList> {
        let mut call = Call::json(&self.0, Method::GET, "/v1/community/chat/presence", &[]);
        call.set_query("user_ids", &user_ids);
        call
    }

    /// `POST /v1/community/chat/conversations/{id}/join` - entra num canal aberto.
    ///
    /// Entra num canal aberto da organizacao. A pessoa entra sem historico de nao lidas.
    ///
    /// - `id`: Id do canal
    ///
    /// Rota: `POST /v1/community/chat/conversations/{id}/join`
    #[inline]
    pub fn join_conversation(&self, id: &str) -> Call<ChatConversationSummary> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/community/chat/conversations/{id}/join",
            &[&id],
        )
    }

    /// `POST /v1/community/chat/conversations/{id}/leave` - sai do grupo ou canal.
    ///
    /// Sai da conversa e deixa de ler o historico. O ultimo admin que sai passa
    /// o papel a quem entrou primeiro. Direta nao tem saida.
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `POST /v1/community/chat/conversations/{id}/leave`
    #[inline]
    pub fn leave_conversation(&self, id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::POST,
            "/v1/community/chat/conversations/{id}/leave",
            &[&id],
        )
    }

    /// `GET /v1/community/chat/conversations` - as conversas de quem pede.
    ///
    /// Diretas, grupos e canais de que a pessoa participa, ordenados pela
    /// ultima atividade, com a contagem de nao lidas e de mencoes (ate 999).
    /// Filtra por tipo e por arquivadas; pagina por cursor.
    ///
    /// Rota: `GET /v1/community/chat/conversations`
    #[inline]
    pub fn list_conversations(&self) -> ops::ChatListConversations {
        ops::ChatListConversations(Call::json(
            &self.0,
            Method::GET,
            "/v1/community/chat/conversations",
            &[],
        ))
    }

    /// `GET /v1/community/chat/conversations/{id}/messages` - a linha principal.
    ///
    /// A linha principal da conversa (sem as respostas de thread), pelo
    /// contrato único de página: sem cursor as mais recentes, com o
    /// `older_cursor` as anteriores, com o `newer_cursor` e `newer=true` as
    /// seguintes, e com `around` a janela em volta de uma mensagem.
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `GET /v1/community/chat/conversations/{id}/messages`
    #[inline]
    pub fn list_messages(&self, id: &str) -> ops::ChatListMessages {
        ops::ChatListMessages(Call::json(
            &self.0,
            Method::GET,
            "/v1/community/chat/conversations/{id}/messages",
            &[&id],
        ))
    }

    /// `GET /v1/community/chat/conversations/{id}/pins` - as fixadas da conversa.
    ///
    /// Mensagem apagada sai da lista.
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `GET /v1/community/chat/conversations/{id}/pins`
    #[inline]
    pub fn list_pins(&self, id: &str) -> ops::ChatListPins {
        ops::ChatListPins(Call::json(
            &self.0,
            Method::GET,
            "/v1/community/chat/conversations/{id}/pins",
            &[&id],
        ))
    }

    /// `GET /v1/community/chat/messages/{id}/reactions` - quem reagiu.
    ///
    /// Quem reagiu com um emoji, paginado pelo contrato unico.
    ///
    /// - `id`: Id da mensagem
    ///
    /// Rota: `GET /v1/community/chat/messages/{id}/reactions`
    #[inline]
    pub fn list_reactions(&self, id: &str, emoji: &str) -> ops::ChatListReactions {
        let mut call = Call::json(
            &self.0,
            Method::GET,
            "/v1/community/chat/messages/{id}/reactions",
            &[&id],
        );
        call.set_query("emoji", &emoji);
        ops::ChatListReactions(call)
    }

    /// `GET /v1/community/chat/messages/{id}/replies` - as respostas de uma thread.
    ///
    /// A mensagem raiz e uma página das respostas da thread dela, em ordem
    /// crescente de id: sem cursor as mais recentes, e o `older_cursor` traz as
    /// anteriores. A thread inteira é seguir o cursor até ele faltar.
    ///
    /// - `id`: Id da mensagem raiz
    ///
    /// Rota: `GET /v1/community/chat/messages/{id}/replies`
    #[inline]
    pub fn list_replies(&self, id: &str) -> ops::ChatListReplies {
        ops::ChatListReplies(Call::json(
            &self.0,
            Method::GET,
            "/v1/community/chat/messages/{id}/replies",
            &[&id],
        ))
    }

    /// `GET /v1/community/chat/saved` - as mensagens salvas.
    ///
    /// So as que quem pede ainda ve: conversa de que saiu e mensagem apagada
    /// ficam de fora.
    ///
    /// Rota: `GET /v1/community/chat/saved`
    #[inline]
    pub fn list_saved(&self) -> ops::ChatListSaved {
        ops::ChatListSaved(Call::json(
            &self.0,
            Method::GET,
            "/v1/community/chat/saved",
            &[],
        ))
    }

    /// `GET /v1/community/chat/scheduled` - as agendadas de quem pede.
    ///
    /// Filtro opcional por situacao.
    ///
    /// Rota: `GET /v1/community/chat/scheduled`
    #[inline]
    pub fn list_scheduled(&self) -> ops::ChatListScheduled {
        ops::ChatListScheduled(Call::json(
            &self.0,
            Method::GET,
            "/v1/community/chat/scheduled",
            &[],
        ))
    }

    /// `GET /v1/community/chat/sections` - os agrupamentos de canais da organização.
    ///
    /// Como a categoria do Discord: o agrupamento e da organizacao e todo mundo
    /// dela ve os mesmos. O lugar de cada canal sai na propria conversa
    /// (`section_id`, `section_position`).
    ///
    /// Rota: `GET /v1/community/chat/sections`
    #[inline]
    pub fn list_sections(&self) -> Call<ChatSectionList> {
        Call::json(&self.0, Method::GET, "/v1/community/chat/sections", &[])
    }

    /// `GET /v1/community/chat/threads` - as threads seguidas.
    ///
    /// So as das conversas de que quem pede participa agora.
    ///
    /// Rota: `GET /v1/community/chat/threads`
    #[inline]
    pub fn list_threads(&self) -> ops::ChatListThreads {
        ops::ChatListThreads(Call::json(
            &self.0,
            Method::GET,
            "/v1/community/chat/threads",
            &[],
        ))
    }

    /// `POST /v1/community/chat/conversations/{id}/read` - avança a última lida.
    ///
    /// Avanca a ultima lida de quem pede ate a mensagem indicada. Nunca volta para tras.
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `POST /v1/community/chat/conversations/{id}/read`
    #[inline]
    pub fn mark_read(&self, id: &str, body: &ChatReadBody) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::POST,
            "/v1/community/chat/conversations/{id}/read",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PUT /v1/community/chat/conversations/{id}/mute` - silencia (até um instante ou para sempre).
    ///
    /// Sem sininho da conversa, nem de mencao. Nao lidas e mencoes seguem
    /// contando na lista.
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `PUT /v1/community/chat/conversations/{id}/mute`
    #[inline]
    pub fn mute_conversation(
        &self,
        id: &str,
        body: &ChatMuteBody,
    ) -> Call<ChatConversationSummary> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/community/chat/conversations/{id}/mute",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/community/chat/directs` - abre a direta com outra pessoa.
    ///
    /// Abre a conversa direta com outra pessoa do tenant, ou devolve a que ja
    /// existe: o par e unico, qualquer que seja quem abriu.
    ///
    /// Rota: `POST /v1/community/chat/directs`
    #[inline]
    pub fn open_direct(&self, body: &ChatDirectBody) -> Call<ChatConversationSummary> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/community/chat/directs", &[]);
        call.set_json(body);
        call
    }

    /// `PUT /v1/community/chat/sections/order` - reordena os agrupamentos (exige `community.chat.manage` pela tabela de rotas).
    ///
    /// Recebe a lista inteira da organizacao na ordem nova. Lista diferente da
    /// atual e recusada com 409, e a tela recarrega.
    ///
    /// Rota: `PUT /v1/community/chat/sections/order`
    #[inline]
    pub fn order_sections(&self, body: &ChatSectionOrderBody) -> Call<ChatSectionList> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/community/chat/sections/order",
            &[],
        );
        call.set_json(body);
        call
    }

    /// `PUT /v1/community/chat/messages/{id}/pin` - fixa na conversa.
    ///
    /// Quem escreve na conversa fixa (ate 50 por conversa). O stream avisa
    /// `pin.added` a todos da conversa.
    ///
    /// - `id`: Id da mensagem
    ///
    /// Rota: `PUT /v1/community/chat/messages/{id}/pin`
    #[inline]
    pub fn pin_message(&self, id: &str) -> Call<ChatMessageDto> {
        Call::json(
            &self.0,
            Method::PUT,
            "/v1/community/chat/messages/{id}/pin",
            &[&id],
        )
    }

    /// `PUT /v1/community/chat/sections/channels` - põe canais num agrupamento (exige `community.chat.manage` pela tabela de rotas).
    ///
    /// Poe os canais no agrupamento (sem `section_id`, soltos) na ordem dada. A
    /// tela manda a lista inteira do destino depois de arrastar. Tudo ou nada.
    ///
    /// Rota: `PUT /v1/community/chat/sections/channels`
    #[inline]
    pub fn place_channels(&self, body: &ChatPlaceChannelsBody) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::PUT,
            "/v1/community/chat/sections/channels",
            &[],
        );
        call.set_json(body);
        call
    }

    /// `DELETE /v1/community/chat/conversations/{id}/members/{user_id}` - tira uma pessoa.
    ///
    /// Tira uma pessoa da conversa. So quem administra.
    ///
    /// - `id`: Id da conversa
    /// - `user_id`: Usuario a tirar
    ///
    /// Rota: `DELETE /v1/community/chat/conversations/{id}/members/{user_id}`
    #[inline]
    pub fn remove_member(&self, id: &str, user_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/community/chat/conversations/{id}/members/{user_id}",
            &[&id, &user_id],
        )
    }

    /// `DELETE /v1/community/chat/messages/{id}/reactions/{emoji}` - tira a própria reação (idempotente).
    ///
    /// Tira a reacao de quem pede. O stream avisa `reaction.removed` so quando
    /// mudou.
    ///
    /// - `id`: Id da mensagem
    /// - `emoji`: O emoji, codificado no caminho
    ///
    /// Rota: `DELETE /v1/community/chat/messages/{id}/reactions/{emoji}`
    #[inline]
    pub fn remove_reaction(&self, id: &str, emoji: &str) -> Call<ChatMessageDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/community/chat/messages/{id}/reactions/{emoji}",
            &[&id, &emoji],
        )
    }

    /// `PUT /v1/community/chat/messages/{id}/saved` - salva para depois.
    ///
    /// Lista pessoal: some quando a pessoa perde acesso a conversa ou a mensagem
    /// e apagada.
    ///
    /// - `id`: Id da mensagem
    ///
    /// Rota: `PUT /v1/community/chat/messages/{id}/saved`
    #[inline]
    pub fn save_message(&self, id: &str) -> Call<ChatMessageDto> {
        Call::json(
            &self.0,
            Method::PUT,
            "/v1/community/chat/messages/{id}/saved",
            &[&id],
        )
    }

    /// `POST /v1/community/chat/conversations/{id}/scheduled` - agenda uma mensagem (idempotente por `client_id`).
    ///
    /// Sai no horario pelo mesmo caminho do envio normal (mencoes, anexos,
    /// sininho, stream). Se quem agendou perdeu acesso a conversa, nao sai: fica
    /// `refused` com o motivo.
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `POST /v1/community/chat/conversations/{id}/scheduled`
    #[inline]
    pub fn schedule_message(&self, id: &str, body: &ChatScheduleBody) -> Call<ChatScheduled> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/chat/conversations/{id}/scheduled",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `GET /v1/community/chat/search` - busca nas mensagens.
    ///
    /// So nas conversas de que quem pede participa agora; mensagem apagada nunca
    /// aparece. Todos os termos precisam estar na mensagem, sem acento e sem
    /// caixa, pedaco de palavra vale.
    ///
    /// Rota: `GET /v1/community/chat/search`
    #[inline]
    pub fn search_messages(&self, q: &str) -> ops::ChatSearchMessages {
        let mut call = Call::json(&self.0, Method::GET, "/v1/community/chat/search", &[]);
        call.set_query("q", &q);
        ops::ChatSearchMessages(call)
    }

    /// `POST /v1/community/chat/conversations/{id}/messages` - envia (idempotente por `client_id`).
    ///
    /// Manda uma mensagem ou uma resposta de thread, com mencoes e anexos ja
    /// subidos. O `client_id` torna o envio idempotente: repetido, devolve a
    /// mesma mensagem com 200 em vez de 201.
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `POST /v1/community/chat/conversations/{id}/messages`
    #[inline]
    pub fn send_message(&self, id: &str, body: &ChatSendBody) -> Call<ChatMessageDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/chat/conversations/{id}/messages",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/community/chat/conversations/{id}/typing` - avisa "digitando".
    ///
    /// Efemero: so o aviso `typing` pelo stream, nada gravado. No maximo um a
    /// cada 3 s por pessoa e conversa; o cliente apaga o aviso depois de 6 s
    /// sem outro.
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `POST /v1/community/chat/conversations/{id}/typing`
    #[inline]
    pub fn send_typing(&self, id: &str, body: &ChatTypingBody) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::POST,
            "/v1/community/chat/conversations/{id}/typing",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PUT /v1/community/chat/presence` - declara `online`, `away`, `busy` ou `offline`.
    ///
    /// O stream aberto ja mantem a pessoa com o sinal vivo; esta rota troca o
    /// estado (ausente, ocupado, aparecer offline, ou volta a online) sem fechar o
    /// stream. A troca que muda a presenca vista sai como `presence.changed` no
    /// stream de quem divide conversa com ela.
    ///
    /// Rota: `PUT /v1/community/chat/presence`
    #[inline]
    pub fn set_presence(&self, body: &ChatPresenceBody) -> Call<()> {
        let mut call = Call::empty(&self.0, Method::PUT, "/v1/community/chat/presence", &[]);
        call.set_json(body);
        call
    }

    /// `GET /v1/community/chat/stream` - os avisos das conversas de quem pede, em SSE.
    ///
    /// Server-Sent Events com os avisos das conversas de quem pede: evento
    /// `chat`, `id` com a sequencia e `data` com `kind`, `conversation_id`,
    /// `message_id` e `parent_id`. Keep-alive a cada 25 s. O stream fecha em 30
    /// minutos, quando a pessoa abre mais de 8 e quando a sessão deixa de valer
    /// (conferida a cada minuto). O cliente reconecta com o `Last-Event-ID` e
    /// recebe o que perdeu; `kind: resync` diz que não deu e ele rele pela rota
    /// normal.
    ///
    /// Rota: `GET /v1/community/chat/stream`
    #[inline]
    pub fn stream(&self) -> ops::ChatStream {
        ops::ChatStream(Call::raw(
            &self.0,
            Method::GET,
            "/v1/community/chat/stream",
            &[],
        ))
    }

    /// `DELETE /v1/community/chat/messages/{id}/follow` - deixa de seguir a thread.
    ///
    /// A thread sai de "Threads" e da conta de nao lidas de la.
    ///
    /// - `id`: Id da mensagem raiz
    ///
    /// Rota: `DELETE /v1/community/chat/messages/{id}/follow`
    #[inline]
    pub fn unfollow_thread(&self, id: &str) -> Call<ChatMessageDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/community/chat/messages/{id}/follow",
            &[&id],
        )
    }

    /// `DELETE /v1/community/chat/conversations/{id}/mute` - reativa os avisos.
    ///
    /// Tira o silencio de quem pede.
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `DELETE /v1/community/chat/conversations/{id}/mute`
    #[inline]
    pub fn unmute_conversation(&self, id: &str) -> Call<ChatConversationSummary> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/community/chat/conversations/{id}/mute",
            &[&id],
        )
    }

    /// `DELETE /v1/community/chat/messages/{id}/pin` - desafixa.
    ///
    /// Quem escreve na conversa desafixa. O stream avisa `pin.removed`.
    ///
    /// - `id`: Id da mensagem
    ///
    /// Rota: `DELETE /v1/community/chat/messages/{id}/pin`
    #[inline]
    pub fn unpin_message(&self, id: &str) -> Call<ChatMessageDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/community/chat/messages/{id}/pin",
            &[&id],
        )
    }

    /// `DELETE /v1/community/chat/messages/{id}/saved` - tira das salvas.
    ///
    /// Tira a mensagem da lista pessoal de quem pede.
    ///
    /// - `id`: Id da mensagem
    ///
    /// Rota: `DELETE /v1/community/chat/messages/{id}/saved`
    #[inline]
    pub fn unsave_message(&self, id: &str) -> Call<ChatMessageDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/community/chat/messages/{id}/saved",
            &[&id],
        )
    }

    /// `PATCH /v1/community/chat/conversations/{id}` - título, descrição e arquivamento.
    ///
    /// Muda titulo, descricao ou arquivamento. So quem administra: o admin do
    /// grupo, ou no canal quem tem `community.chat.manage`. Campo ausente fica
    /// como esta.
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `PATCH /v1/community/chat/conversations/{id}`
    #[inline]
    pub fn update_conversation(
        &self,
        id: &str,
        body: &ChatConversationPatch,
    ) -> Call<ChatConversationSummary> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/community/chat/conversations/{id}",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PATCH /v1/community/chat/scheduled/{id}` - edita antes de sair.
    ///
    /// Texto, mencoes (a lista substitui a antiga) e horario, com a versao lida.
    ///
    /// - `id`: Id da agendada
    ///
    /// Rota: `PATCH /v1/community/chat/scheduled/{id}`
    #[inline]
    pub fn update_scheduled(&self, id: &str, body: &ChatScheduledPatchBody) -> Call<ChatScheduled> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/community/chat/scheduled/{id}",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PATCH /v1/community/chat/sections/{id}` - renomeia um agrupamento (exige `community.chat.manage` pela tabela de rotas).
    ///
    /// Troca o titulo do agrupamento da organizacao da sessao.
    ///
    /// - `id`: Id do agrupamento
    ///
    /// Rota: `PATCH /v1/community/chat/sections/{id}`
    #[inline]
    pub fn update_section(&self, id: &str, body: &ChatSectionBody) -> Call<ChatSection> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/community/chat/sections/{id}",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/community/chat/conversations/{id}/attachments` - sobe um anexo (multipart, campo `file`), em fluxo até o `archive`.
    ///
    /// O anexo fica pendente, ligado a quem subiu e a conversa, ate entrar numa
    /// mensagem. Espera o veredito do antivirus; exige organizacao na sessao.
    /// Teto de 64 MiB.
    ///
    /// - `id`: Id da conversa
    ///
    /// Rota: `POST /v1/community/chat/conversations/{id}/attachments`
    #[inline]
    pub fn upload_attachment(&self, id: &str, file: FilePart) -> Call<ChatAttachmentDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/chat/conversations/{id}/attachments",
            &[&id],
        );
        call.set_multipart(None::<&()>, file);
        call
    }
}

/// Rotas de `community.mail`. Acesso: `fz.community().mail()`.
#[derive(Debug, Clone)]
pub struct Mail(pub(crate) Ferrazio);

impl Mail {
    /// Baixa um anexo da mensagem, direto do servidor da caixa.
    ///
    /// Caixas pessoais de quem pede (`community.mail.read`).
    ///
    /// - `id`: Id da caixa
    /// - `folder`: Pasta: papel ou número
    /// - `uid`: UID da mensagem
    /// - `index`: Posição do anexo
    ///
    /// Rota: `GET /v1/community/mail/me/mailboxes/{id}/messages/{folder}/{uid}/attachments/{index}`
    #[inline]
    pub fn me_attachment(&self, id: &str, folder: &str, uid: i32, index: i32) -> Call<RawResponse> {
        Call::raw(
            &self.0,
            Method::GET,
            "/v1/community/mail/me/mailboxes/{id}/messages/{folder}/{uid}/attachments/{index}",
            &[&id, &folder, &uid, &index],
        )
    }

    /// Lista as mensagens guardadas nas caixas do escopo de ou para um endereço (ficha do cadastro).
    ///
    /// Caixas pessoais de quem pede (`community.mail.read`).
    ///
    /// Rota: `GET /v1/community/mail/me/by-address`
    #[inline]
    pub fn me_by_address(&self, address: &str) -> Call<MailByAddressDto> {
        let mut call = Call::json(
            &self.0,
            Method::GET,
            "/v1/community/mail/me/by-address",
            &[],
        );
        call.set_query("address", &address);
        call
    }

    /// Liga uma caixa com a senha no Cofre: liga o cofre à caixa e, se ele já autoriza o Mailer, testa IMAP e SMTP antes de gravar; senão a caixa fica pendente até o admin do cofre autorizar.
    ///
    /// Caixas pessoais de quem pede (`community.mail.read`).
    ///
    /// Rota: `POST /v1/community/mail/me/mailboxes`
    #[inline]
    pub fn me_connect(&self, body: &ConnectMailboxBody) -> Call<MailboxDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/mail/me/mailboxes",
            &[],
        );
        call.set_json(body);
        call
    }

    /// Cria uma pasta no servidor, no topo ou dentro de outra.
    ///
    /// Caixas pessoais de quem pede (`community.mail.read`).
    ///
    /// - `id`: Id da caixa
    ///
    /// Rota: `POST /v1/community/mail/me/mailboxes/{id}/folders`
    #[inline]
    pub fn me_create_folder(&self, id: &str, body: &CreateMailFolderBody) -> Call<MailFolderDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/mail/me/mailboxes/{id}/folders",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Desliga uma caixa e apaga os cabeçalhos guardados.
    ///
    /// Caixas pessoais de quem pede (`community.mail.read`).
    ///
    /// - `id`: Id da caixa
    ///
    /// Rota: `DELETE /v1/community/mail/me/mailboxes/{id}`
    #[inline]
    pub fn me_delete(&self, id: &str) -> Call<DeleteMailboxResultDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/community/mail/me/mailboxes/{id}",
            &[&id],
        )
    }

    /// Apaga uma pasta da pessoa, só se estiver vazia e sem pastas dentro.
    ///
    /// Caixas pessoais de quem pede (`community.mail.read`).
    ///
    /// - `id`: Id da caixa
    /// - `folder`: Número da pasta
    ///
    /// Rota: `DELETE /v1/community/mail/me/mailboxes/{id}/folders/{folder}`
    #[inline]
    pub fn me_delete_folder(&self, id: &str, folder: &str) -> Call<DeleteMailFolderDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/community/mail/me/mailboxes/{id}/folders/{folder}",
            &[&id, &folder],
        )
    }

    /// Marca todas as mensagens da pasta como lidas, no servidor.
    ///
    /// Caixas pessoais de quem pede (`community.mail.read`).
    ///
    /// - `id`: Id da caixa
    /// - `folder`: Pasta: papel ou número
    ///
    /// Rota: `POST /v1/community/mail/me/mailboxes/{id}/folders/{folder}/read`
    #[inline]
    pub fn me_folder_read(&self, id: &str, folder: &str) -> Call<MailFolderDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/community/mail/me/mailboxes/{id}/folders/{folder}/read",
            &[&id, &folder],
        )
    }

    /// Lista as pastas da caixa, com total e não lidas.
    ///
    /// Caixas pessoais de quem pede (`community.mail.read`).
    ///
    /// - `id`: Id da caixa
    ///
    /// Rota: `GET /v1/community/mail/me/mailboxes/{id}/folders`
    #[inline]
    pub fn me_folders(&self, id: &str) -> Call<MailFolderListDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/community/mail/me/mailboxes/{id}/folders",
            &[&id],
        )
    }

    /// Lista as caixas ligadas e os provedores de login disponíveis.
    ///
    /// Caixas pessoais de quem pede (`community.mail.read`).
    ///
    /// Rota: `GET /v1/community/mail/me/mailboxes`
    #[inline]
    pub fn me_list(&self) -> Call<MailboxListDto> {
        Call::json(&self.0, Method::GET, "/v1/community/mail/me/mailboxes", &[])
    }

    /// Lista os cabeçalhos de uma pasta (últimas 300), do mais novo ao mais velho.
    ///
    /// Caixas pessoais de quem pede (`community.mail.read`).
    ///
    /// - `id`: Id da caixa
    ///
    /// Rota: `GET /v1/community/mail/me/mailboxes/{id}/messages`
    #[inline]
    pub fn me_messages(&self, id: &str, folder: &str) -> ops::MailMeMessages {
        let mut call = Call::json(
            &self.0,
            Method::GET,
            "/v1/community/mail/me/mailboxes/{id}/messages",
            &[&id],
        );
        call.set_query("folder", &folder);
        ops::MailMeMessages(call)
    }

    /// Move uma mensagem para outra pasta (Spam, Lixeira, Entrada ou da pessoa), no servidor.
    ///
    /// Caixas pessoais de quem pede (`community.mail.read`).
    ///
    /// - `id`: Id da caixa
    /// - `folder`: Pasta: papel ou número
    /// - `uid`: UID da mensagem
    ///
    /// Rota: `POST /v1/community/mail/me/mailboxes/{id}/messages/{folder}/{uid}/move`
    #[inline]
    pub fn me_move(
        &self,
        id: &str,
        folder: &str,
        uid: i32,
        body: &MoveMailMessageBody,
    ) -> Call<MoveMailMessageDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/mail/me/mailboxes/{id}/messages/{folder}/{uid}/move",
            &[&id, &folder, &uid],
        );
        call.set_json(body);
        call
    }

    /// Conclui o login com Google ou Microsoft com o bilhete da volta do provedor: só a sessão de quem começou o login liga a caixa.
    ///
    /// Caixas pessoais de quem pede (`community.mail.read`).
    ///
    /// Rota: `POST /v1/community/mail/me/oauth/finish`
    #[inline]
    pub fn me_oauth_finish(&self, body: &FinishMailOAuthBody) -> Call<FinishMailOAuthDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/mail/me/oauth/finish",
            &[],
        );
        call.set_json(body);
        call
    }

    /// Começa o login com Google ou Microsoft: devolve a URL do provedor.
    ///
    /// Caixas pessoais de quem pede (`community.mail.read`).
    ///
    /// Rota: `POST /v1/community/mail/me/oauth/start`
    #[inline]
    pub fn me_oauth_start(&self, body: &StartMailOAuthBody) -> Call<StartMailOAuthDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/mail/me/oauth/start",
            &[],
        );
        call.set_json(body);
        call
    }

    /// Abre uma mensagem no servidor (corpo e anexos) e a marca como lida.
    ///
    /// Caixas pessoais de quem pede (`community.mail.read`).
    ///
    /// - `id`: Id da caixa
    /// - `folder`: Pasta: papel ou número
    /// - `uid`: UID da mensagem
    ///
    /// Rota: `GET /v1/community/mail/me/mailboxes/{id}/messages/{folder}/{uid}`
    #[inline]
    pub fn me_open(&self, id: &str, folder: &str, uid: i32) -> Call<MailMessageDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/community/mail/me/mailboxes/{id}/messages/{folder}/{uid}",
            &[&id, &folder, &uid],
        )
    }

    /// Desfazer ou cancelar: a agendada, a recusada ou a incerta (com `confirm_unknown=true`) volta a rascunho.
    ///
    /// Caixas pessoais de quem pede (`community.mail.read`).
    ///
    /// - `id`: Id da caixa
    /// - `oid`: Id da mensagem escrita aqui
    ///
    /// Rota: `POST /v1/community/mail/me/mailboxes/{id}/outgoing/{oid}/cancel`
    #[inline]
    pub fn me_outgoing_cancel(&self, id: &str, oid: &str) -> ops::MailMeOutgoingCancel {
        ops::MailMeOutgoingCancel(Call::json(
            &self.0,
            Method::POST,
            "/v1/community/mail/me/mailboxes/{id}/outgoing/{oid}/cancel",
            &[&id, &oid],
        ))
    }

    /// Começa um rascunho: novo, resposta, encaminhamento (com os anexos da original) ou continuação de um rascunho do servidor. Idempotente pela chave.
    ///
    /// Caixas pessoais de quem pede (`community.mail.read`).
    ///
    /// - `id`: Id da caixa
    ///
    /// Rota: `POST /v1/community/mail/me/mailboxes/{id}/outgoing`
    #[inline]
    pub fn me_outgoing_create(
        &self,
        id: &str,
        body: &CreateMailOutgoingBody,
    ) -> Call<MailOutgoingDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/mail/me/mailboxes/{id}/outgoing",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Apaga um rascunho ou uma mensagem que não saiu (e a cópia na pasta Rascunhos do servidor).
    ///
    /// Caixas pessoais de quem pede (`community.mail.read`).
    ///
    /// - `id`: Id da caixa
    /// - `oid`: Id da mensagem escrita aqui
    ///
    /// Rota: `DELETE /v1/community/mail/me/mailboxes/{id}/outgoing/{oid}`
    #[inline]
    pub fn me_outgoing_discard(&self, id: &str, oid: &str) -> Call<MailOutgoingRemovedDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/community/mail/me/mailboxes/{id}/outgoing/{oid}",
            &[&id, &oid],
        )
    }

    /// Baixa um anexo do rascunho.
    ///
    /// Caixas pessoais de quem pede (`community.mail.read`).
    ///
    /// - `id`: Id da caixa
    /// - `oid`: Id da mensagem escrita aqui
    /// - `file_id`: Id do anexo
    ///
    /// Rota: `GET /v1/community/mail/me/mailboxes/{id}/outgoing/{oid}/files/{file_id}`
    #[inline]
    pub fn me_outgoing_file(&self, id: &str, oid: &str, file_id: &str) -> Call<RawResponse> {
        Call::raw(
            &self.0,
            Method::GET,
            "/v1/community/mail/me/mailboxes/{id}/outgoing/{oid}/files/{file_id}",
            &[&id, &oid, &file_id],
        )
    }

    /// Tira um anexo do rascunho.
    ///
    /// Caixas pessoais de quem pede (`community.mail.read`).
    ///
    /// - `id`: Id da caixa
    /// - `oid`: Id da mensagem escrita aqui
    /// - `file_id`: Id do anexo
    ///
    /// Rota: `DELETE /v1/community/mail/me/mailboxes/{id}/outgoing/{oid}/files/{file_id}`
    #[inline]
    pub fn me_outgoing_file_remove(
        &self,
        id: &str,
        oid: &str,
        file_id: &str,
    ) -> Call<MailOutgoingRemovedDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/community/mail/me/mailboxes/{id}/outgoing/{oid}/files/{file_id}",
            &[&id, &oid, &file_id],
        )
    }

    /// Abre uma mensagem escrita aqui, com o corpo e os anexos.
    ///
    /// Caixas pessoais de quem pede (`community.mail.read`).
    ///
    /// - `id`: Id da caixa
    /// - `oid`: Id da mensagem escrita aqui
    ///
    /// Rota: `GET /v1/community/mail/me/mailboxes/{id}/outgoing/{oid}`
    #[inline]
    pub fn me_outgoing_get(&self, id: &str, oid: &str) -> Call<MailOutgoingDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/community/mail/me/mailboxes/{id}/outgoing/{oid}",
            &[&id, &oid],
        )
    }

    /// Lista as mensagens escritas aqui: rascunhos, saída (agendadas, recusadas, incertas) ou enviadas.
    ///
    /// Caixas pessoais de quem pede (`community.mail.read`).
    ///
    /// - `id`: Id da caixa
    ///
    /// Rota: `GET /v1/community/mail/me/mailboxes/{id}/outgoing`
    #[inline]
    pub fn me_outgoing_list(&self, id: &str, view: &str) -> Call<MailOutgoingListDto> {
        let mut call = Call::json(
            &self.0,
            Method::GET,
            "/v1/community/mail/me/mailboxes/{id}/outgoing",
            &[&id],
        );
        call.set_query("view", &view);
        call
    }

    /// Enviar (sem data: sai depois da espera da caixa, o tempo de desfazer) ou Agendar (com data, até um ano).
    ///
    /// Caixas pessoais de quem pede (`community.mail.read`).
    ///
    /// - `id`: Id da caixa
    /// - `oid`: Id da mensagem escrita aqui
    ///
    /// Rota: `POST /v1/community/mail/me/mailboxes/{id}/outgoing/{oid}/schedule`
    #[inline]
    pub fn me_outgoing_schedule(
        &self,
        id: &str,
        oid: &str,
        body: &ScheduleMailOutgoingBody,
    ) -> Call<MailOutgoingDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/mail/me/mailboxes/{id}/outgoing/{oid}/schedule",
            &[&id, &oid],
        );
        call.set_json(body);
        call
    }

    /// Troca o que está escrito num rascunho (salvamento automático).
    ///
    /// Caixas pessoais de quem pede (`community.mail.read`).
    ///
    /// - `id`: Id da caixa
    /// - `oid`: Id da mensagem escrita aqui
    ///
    /// Rota: `PUT /v1/community/mail/me/mailboxes/{id}/outgoing/{oid}`
    #[inline]
    pub fn me_outgoing_update(
        &self,
        id: &str,
        oid: &str,
        body: &MailDraftContentDto,
    ) -> Call<MailOutgoingDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/community/mail/me/mailboxes/{id}/outgoing/{oid}",
            &[&id, &oid],
        );
        call.set_json(body);
        call
    }

    /// Anexa um arquivo ou imagem colada ao rascunho (multipart, campo `file`).
    ///
    /// Caixas pessoais de quem pede (`community.mail.read`).
    ///
    /// - `id`: Id da caixa
    /// - `oid`: Id da mensagem escrita aqui
    ///
    /// Rota: `POST /v1/community/mail/me/mailboxes/{id}/outgoing/{oid}/files`
    #[inline]
    pub fn me_outgoing_upload(
        &self,
        id: &str,
        oid: &str,
        file: FilePart,
    ) -> ops::MailMeOutgoingUpload {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/mail/me/mailboxes/{id}/outgoing/{oid}/files",
            &[&id, &oid],
        );
        call.set_multipart(None::<&()>, file);
        ops::MailMeOutgoingUpload(call)
    }

    /// Renomeia uma pasta da pessoa (Entrada, Enviados, Spam e as demais de papel não).
    ///
    /// Caixas pessoais de quem pede (`community.mail.read`).
    ///
    /// - `id`: Id da caixa
    /// - `folder`: Número da pasta
    ///
    /// Rota: `PATCH /v1/community/mail/me/mailboxes/{id}/folders/{folder}`
    #[inline]
    pub fn me_rename_folder(
        &self,
        id: &str,
        folder: &str,
        body: &RenameMailFolderBody,
    ) -> Call<MailFolderDto> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/community/mail/me/mailboxes/{id}/folders/{folder}",
            &[&id, &folder],
        );
        call.set_json(body);
        call
    }

    /// Busca no servidor da caixa, além das 300 guardadas: numa pasta ou em todas menos Spam e Lixeira.
    ///
    /// Caixas pessoais de quem pede (`community.mail.read`).
    ///
    /// - `id`: Id da caixa
    ///
    /// Rota: `GET /v1/community/mail/me/mailboxes/{id}/search`
    #[inline]
    pub fn me_search(&self, id: &str, q: &str) -> ops::MailMeSearch {
        let mut call = Call::json(
            &self.0,
            Method::GET,
            "/v1/community/mail/me/mailboxes/{id}/search",
            &[&id],
        );
        call.set_query("q", &q);
        ops::MailMeSearch(call)
    }

    /// Envia pelo SMTP da caixa (novo, resposta ou encaminhamento). Idempotente pela chave.
    ///
    /// Caixas pessoais de quem pede (`community.mail.read`).
    ///
    /// - `id`: Id da caixa
    ///
    /// Rota: `POST /v1/community/mail/me/mailboxes/{id}/send`
    #[inline]
    pub fn me_send(&self, id: &str, body: &SendMailBody) -> ops::MailMeSend {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/mail/me/mailboxes/{id}/send",
            &[&id],
        );
        call.set_json(body);
        ops::MailMeSend(call)
    }

    /// Grava a assinatura, a espera do Enviar (tempo de desfazer) e o aviso de e-mail novo da caixa.
    ///
    /// Caixas pessoais de quem pede (`community.mail.read`).
    ///
    /// - `id`: Id da caixa
    ///
    /// Rota: `PUT /v1/community/mail/me/mailboxes/{id}/settings`
    #[inline]
    pub fn me_settings(&self, id: &str, body: &MailboxSettingsBody) -> Call<MailboxDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/community/mail/me/mailboxes/{id}/settings",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Pede sincronização já (o worker lê o servidor em segundos).
    ///
    /// Caixas pessoais de quem pede (`community.mail.read`).
    ///
    /// - `id`: Id da caixa
    ///
    /// Rota: `POST /v1/community/mail/me/mailboxes/{id}/sync`
    #[inline]
    pub fn me_sync(&self, id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::POST,
            "/v1/community/mail/me/mailboxes/{id}/sync",
            &[&id],
        )
    }

    /// Testa a leitura (IMAP) e o envio (SMTP) com os dados do formulário, sem gravar nem enviar nada.
    ///
    /// Caixas pessoais de quem pede (`community.mail.read`).
    ///
    /// Rota: `POST /v1/community/mail/me/test`
    #[inline]
    pub fn me_test(&self, body: &TestMailboxBody) -> Call<MailboxTestDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/community/mail/me/test", &[]);
        call.set_json(body);
        call
    }

    /// Altera nome, servidores ou a senha no Cofre de uma caixa (servidor novo é testado antes, quando o cofre já autoriza o Mailer).
    ///
    /// Caixas pessoais de quem pede (`community.mail.read`).
    ///
    /// - `id`: Id da caixa
    ///
    /// Rota: `PATCH /v1/community/mail/me/mailboxes/{id}`
    #[inline]
    pub fn me_update(&self, id: &str, body: &UpdateMailboxBody) -> Call<MailboxDto> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/community/mail/me/mailboxes/{id}",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Marca uma mensagem como lida ou não lida e liga ou desliga a estrela, no servidor.
    ///
    /// Caixas pessoais de quem pede (`community.mail.read`).
    ///
    /// - `id`: Id da caixa
    /// - `folder`: Pasta: papel ou número
    /// - `uid`: UID da mensagem
    ///
    /// Rota: `PATCH /v1/community/mail/me/mailboxes/{id}/messages/{folder}/{uid}`
    #[inline]
    pub fn me_update_message(
        &self,
        id: &str,
        folder: &str,
        uid: i32,
        body: &UpdateMailMessageBody,
    ) -> Call<MailMessageHeaderDto> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/community/mail/me/mailboxes/{id}/messages/{folder}/{uid}",
            &[&id, &folder, &uid],
        );
        call.set_json(body);
        call
    }

    /// Retorno do login com Google ou Microsoft (público).
    ///
    /// Quem chega é o navegador vindo do provedor; o `state` de uso único amarra
    /// o login à pessoa que o começou. Sempre responde `303` para a tela
    /// configurada, com o desfecho na query. Não liga a caixa: o
    /// desfecho bom é o bilhete que a tela entrega, com sessão, ao `finish`.
    ///
    /// Rota: `GET /v1/community/mail/oauth/callback` (pública)
    #[inline]
    pub fn oauth_callback(&self) -> ops::MailOauthCallback {
        ops::MailOauthCallback(
            Call::raw(
                &self.0,
                Method::GET,
                "/v1/community/mail/oauth/callback",
                &[],
            )
            .public(),
        )
    }

    /// Baixa um anexo da mensagem, direto do servidor da caixa.
    ///
    /// Caixas compartilhadas da organização da sessão.
    ///
    /// - `id`: Id da caixa
    /// - `folder`: Pasta: papel ou número
    /// - `uid`: UID da mensagem
    /// - `index`: Posição do anexo
    ///
    /// Rota: `GET /v1/community/mail/shared/mailboxes/{id}/messages/{folder}/{uid}/attachments/{index}`
    #[inline]
    pub fn shared_attachment(
        &self,
        id: &str,
        folder: &str,
        uid: i32,
        index: i32,
    ) -> Call<RawResponse> {
        Call::raw(
            &self.0,
            Method::GET,
            "/v1/community/mail/shared/mailboxes/{id}/messages/{folder}/{uid}/attachments/{index}",
            &[&id, &folder, &uid, &index],
        )
    }

    /// Lista as mensagens guardadas nas caixas do escopo de ou para um endereço (ficha do cadastro).
    ///
    /// Caixas compartilhadas da organização da sessão.
    ///
    /// Rota: `GET /v1/community/mail/shared/by-address`
    #[inline]
    pub fn shared_by_address(&self, address: &str) -> Call<MailByAddressDto> {
        let mut call = Call::json(
            &self.0,
            Method::GET,
            "/v1/community/mail/shared/by-address",
            &[],
        );
        call.set_query("address", &address);
        call
    }

    /// Liga uma caixa com a senha no Cofre: liga o cofre à caixa e, se ele já autoriza o Mailer, testa IMAP e SMTP antes de gravar; senão a caixa fica pendente até o admin do cofre autorizar.
    ///
    /// Caixas compartilhadas da organização da sessão.
    ///
    /// Rota: `POST /v1/community/mail/shared/mailboxes`
    #[inline]
    pub fn shared_connect(&self, body: &ConnectMailboxBody) -> Call<MailboxDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/mail/shared/mailboxes",
            &[],
        );
        call.set_json(body);
        call
    }

    /// Cria uma pasta no servidor, no topo ou dentro de outra.
    ///
    /// Caixas compartilhadas da organização da sessão.
    ///
    /// - `id`: Id da caixa
    ///
    /// Rota: `POST /v1/community/mail/shared/mailboxes/{id}/folders`
    #[inline]
    pub fn shared_create_folder(
        &self,
        id: &str,
        body: &CreateMailFolderBody,
    ) -> Call<MailFolderDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/mail/shared/mailboxes/{id}/folders",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Desliga uma caixa e apaga os cabeçalhos guardados.
    ///
    /// Caixas compartilhadas da organização da sessão.
    ///
    /// - `id`: Id da caixa
    ///
    /// Rota: `DELETE /v1/community/mail/shared/mailboxes/{id}`
    #[inline]
    pub fn shared_delete(&self, id: &str) -> Call<DeleteMailboxResultDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/community/mail/shared/mailboxes/{id}",
            &[&id],
        )
    }

    /// Apaga uma pasta da pessoa, só se estiver vazia e sem pastas dentro.
    ///
    /// Caixas compartilhadas da organização da sessão.
    ///
    /// - `id`: Id da caixa
    /// - `folder`: Número da pasta
    ///
    /// Rota: `DELETE /v1/community/mail/shared/mailboxes/{id}/folders/{folder}`
    #[inline]
    pub fn shared_delete_folder(&self, id: &str, folder: &str) -> Call<DeleteMailFolderDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/community/mail/shared/mailboxes/{id}/folders/{folder}",
            &[&id, &folder],
        )
    }

    /// Marca todas as mensagens da pasta como lidas, no servidor.
    ///
    /// Caixas compartilhadas da organização da sessão.
    ///
    /// - `id`: Id da caixa
    /// - `folder`: Pasta: papel ou número
    ///
    /// Rota: `POST /v1/community/mail/shared/mailboxes/{id}/folders/{folder}/read`
    #[inline]
    pub fn shared_folder_read(&self, id: &str, folder: &str) -> Call<MailFolderDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/community/mail/shared/mailboxes/{id}/folders/{folder}/read",
            &[&id, &folder],
        )
    }

    /// Lista as pastas da caixa, com total e não lidas.
    ///
    /// Caixas compartilhadas da organização da sessão.
    ///
    /// - `id`: Id da caixa
    ///
    /// Rota: `GET /v1/community/mail/shared/mailboxes/{id}/folders`
    #[inline]
    pub fn shared_folders(&self, id: &str) -> Call<MailFolderListDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/community/mail/shared/mailboxes/{id}/folders",
            &[&id],
        )
    }

    /// Lista as caixas ligadas e os provedores de login disponíveis.
    ///
    /// Caixas compartilhadas da organização da sessão.
    ///
    /// Rota: `GET /v1/community/mail/shared/mailboxes`
    #[inline]
    pub fn shared_list(&self) -> Call<MailboxListDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/community/mail/shared/mailboxes",
            &[],
        )
    }

    /// Lista os cabeçalhos de uma pasta (últimas 300), do mais novo ao mais velho.
    ///
    /// Caixas compartilhadas da organização da sessão.
    ///
    /// - `id`: Id da caixa
    ///
    /// Rota: `GET /v1/community/mail/shared/mailboxes/{id}/messages`
    #[inline]
    pub fn shared_messages(&self, id: &str, folder: &str) -> ops::MailSharedMessages {
        let mut call = Call::json(
            &self.0,
            Method::GET,
            "/v1/community/mail/shared/mailboxes/{id}/messages",
            &[&id],
        );
        call.set_query("folder", &folder);
        ops::MailSharedMessages(call)
    }

    /// Move uma mensagem para outra pasta (Spam, Lixeira, Entrada ou da pessoa), no servidor.
    ///
    /// Caixas compartilhadas da organização da sessão.
    ///
    /// - `id`: Id da caixa
    /// - `folder`: Pasta: papel ou número
    /// - `uid`: UID da mensagem
    ///
    /// Rota: `POST /v1/community/mail/shared/mailboxes/{id}/messages/{folder}/{uid}/move`
    #[inline]
    pub fn shared_move(
        &self,
        id: &str,
        folder: &str,
        uid: i32,
        body: &MoveMailMessageBody,
    ) -> Call<MoveMailMessageDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/mail/shared/mailboxes/{id}/messages/{folder}/{uid}/move",
            &[&id, &folder, &uid],
        );
        call.set_json(body);
        call
    }

    /// Conclui o login com Google ou Microsoft com o bilhete da volta do provedor: só a sessão de quem começou o login liga a caixa.
    ///
    /// Caixas compartilhadas da organização da sessão.
    ///
    /// Rota: `POST /v1/community/mail/shared/oauth/finish`
    #[inline]
    pub fn shared_oauth_finish(&self, body: &FinishMailOAuthBody) -> Call<FinishMailOAuthDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/mail/shared/oauth/finish",
            &[],
        );
        call.set_json(body);
        call
    }

    /// Começa o login com Google ou Microsoft: devolve a URL do provedor.
    ///
    /// Caixas compartilhadas da organização da sessão.
    ///
    /// Rota: `POST /v1/community/mail/shared/oauth/start`
    #[inline]
    pub fn shared_oauth_start(&self, body: &StartMailOAuthBody) -> Call<StartMailOAuthDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/mail/shared/oauth/start",
            &[],
        );
        call.set_json(body);
        call
    }

    /// Abre uma mensagem no servidor (corpo e anexos) e a marca como lida.
    ///
    /// Caixas compartilhadas da organização da sessão.
    ///
    /// - `id`: Id da caixa
    /// - `folder`: Pasta: papel ou número
    /// - `uid`: UID da mensagem
    ///
    /// Rota: `GET /v1/community/mail/shared/mailboxes/{id}/messages/{folder}/{uid}`
    #[inline]
    pub fn shared_open(&self, id: &str, folder: &str, uid: i32) -> Call<MailMessageDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/community/mail/shared/mailboxes/{id}/messages/{folder}/{uid}",
            &[&id, &folder, &uid],
        )
    }

    /// Desfazer ou cancelar: a agendada, a recusada ou a incerta (com `confirm_unknown=true`) volta a rascunho.
    ///
    /// Caixas compartilhadas da organização da sessão.
    ///
    /// - `id`: Id da caixa
    /// - `oid`: Id da mensagem escrita aqui
    ///
    /// Rota: `POST /v1/community/mail/shared/mailboxes/{id}/outgoing/{oid}/cancel`
    #[inline]
    pub fn shared_outgoing_cancel(&self, id: &str, oid: &str) -> ops::MailSharedOutgoingCancel {
        ops::MailSharedOutgoingCancel(Call::json(
            &self.0,
            Method::POST,
            "/v1/community/mail/shared/mailboxes/{id}/outgoing/{oid}/cancel",
            &[&id, &oid],
        ))
    }

    /// Começa um rascunho: novo, resposta, encaminhamento (com os anexos da original) ou continuação de um rascunho do servidor. Idempotente pela chave.
    ///
    /// Caixas compartilhadas da organização da sessão.
    ///
    /// - `id`: Id da caixa
    ///
    /// Rota: `POST /v1/community/mail/shared/mailboxes/{id}/outgoing`
    #[inline]
    pub fn shared_outgoing_create(
        &self,
        id: &str,
        body: &CreateMailOutgoingBody,
    ) -> Call<MailOutgoingDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/mail/shared/mailboxes/{id}/outgoing",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Apaga um rascunho ou uma mensagem que não saiu (e a cópia na pasta Rascunhos do servidor).
    ///
    /// Caixas compartilhadas da organização da sessão.
    ///
    /// - `id`: Id da caixa
    /// - `oid`: Id da mensagem escrita aqui
    ///
    /// Rota: `DELETE /v1/community/mail/shared/mailboxes/{id}/outgoing/{oid}`
    #[inline]
    pub fn shared_outgoing_discard(&self, id: &str, oid: &str) -> Call<MailOutgoingRemovedDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/community/mail/shared/mailboxes/{id}/outgoing/{oid}",
            &[&id, &oid],
        )
    }

    /// Baixa um anexo do rascunho.
    ///
    /// Caixas compartilhadas da organização da sessão.
    ///
    /// - `id`: Id da caixa
    /// - `oid`: Id da mensagem escrita aqui
    /// - `file_id`: Id do anexo
    ///
    /// Rota: `GET /v1/community/mail/shared/mailboxes/{id}/outgoing/{oid}/files/{file_id}`
    #[inline]
    pub fn shared_outgoing_file(&self, id: &str, oid: &str, file_id: &str) -> Call<RawResponse> {
        Call::raw(
            &self.0,
            Method::GET,
            "/v1/community/mail/shared/mailboxes/{id}/outgoing/{oid}/files/{file_id}",
            &[&id, &oid, &file_id],
        )
    }

    /// Tira um anexo do rascunho.
    ///
    /// Caixas compartilhadas da organização da sessão.
    ///
    /// - `id`: Id da caixa
    /// - `oid`: Id da mensagem escrita aqui
    /// - `file_id`: Id do anexo
    ///
    /// Rota: `DELETE /v1/community/mail/shared/mailboxes/{id}/outgoing/{oid}/files/{file_id}`
    #[inline]
    pub fn shared_outgoing_file_remove(
        &self,
        id: &str,
        oid: &str,
        file_id: &str,
    ) -> Call<MailOutgoingRemovedDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/community/mail/shared/mailboxes/{id}/outgoing/{oid}/files/{file_id}",
            &[&id, &oid, &file_id],
        )
    }

    /// Abre uma mensagem escrita aqui, com o corpo e os anexos.
    ///
    /// Caixas compartilhadas da organização da sessão.
    ///
    /// - `id`: Id da caixa
    /// - `oid`: Id da mensagem escrita aqui
    ///
    /// Rota: `GET /v1/community/mail/shared/mailboxes/{id}/outgoing/{oid}`
    #[inline]
    pub fn shared_outgoing_get(&self, id: &str, oid: &str) -> Call<MailOutgoingDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/community/mail/shared/mailboxes/{id}/outgoing/{oid}",
            &[&id, &oid],
        )
    }

    /// Lista as mensagens escritas aqui: rascunhos, saída (agendadas, recusadas, incertas) ou enviadas.
    ///
    /// Caixas compartilhadas da organização da sessão.
    ///
    /// - `id`: Id da caixa
    ///
    /// Rota: `GET /v1/community/mail/shared/mailboxes/{id}/outgoing`
    #[inline]
    pub fn shared_outgoing_list(&self, id: &str, view: &str) -> Call<MailOutgoingListDto> {
        let mut call = Call::json(
            &self.0,
            Method::GET,
            "/v1/community/mail/shared/mailboxes/{id}/outgoing",
            &[&id],
        );
        call.set_query("view", &view);
        call
    }

    /// Enviar (sem data: sai depois da espera da caixa, o tempo de desfazer) ou Agendar (com data, até um ano).
    ///
    /// Caixas compartilhadas da organização da sessão.
    ///
    /// - `id`: Id da caixa
    /// - `oid`: Id da mensagem escrita aqui
    ///
    /// Rota: `POST /v1/community/mail/shared/mailboxes/{id}/outgoing/{oid}/schedule`
    #[inline]
    pub fn shared_outgoing_schedule(
        &self,
        id: &str,
        oid: &str,
        body: &ScheduleMailOutgoingBody,
    ) -> Call<MailOutgoingDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/mail/shared/mailboxes/{id}/outgoing/{oid}/schedule",
            &[&id, &oid],
        );
        call.set_json(body);
        call
    }

    /// Troca o que está escrito num rascunho (salvamento automático).
    ///
    /// Caixas compartilhadas da organização da sessão.
    ///
    /// - `id`: Id da caixa
    /// - `oid`: Id da mensagem escrita aqui
    ///
    /// Rota: `PUT /v1/community/mail/shared/mailboxes/{id}/outgoing/{oid}`
    #[inline]
    pub fn shared_outgoing_update(
        &self,
        id: &str,
        oid: &str,
        body: &MailDraftContentDto,
    ) -> Call<MailOutgoingDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/community/mail/shared/mailboxes/{id}/outgoing/{oid}",
            &[&id, &oid],
        );
        call.set_json(body);
        call
    }

    /// Anexa um arquivo ou imagem colada ao rascunho (multipart, campo `file`).
    ///
    /// Caixas compartilhadas da organização da sessão.
    ///
    /// - `id`: Id da caixa
    /// - `oid`: Id da mensagem escrita aqui
    ///
    /// Rota: `POST /v1/community/mail/shared/mailboxes/{id}/outgoing/{oid}/files`
    #[inline]
    pub fn shared_outgoing_upload(
        &self,
        id: &str,
        oid: &str,
        file: FilePart,
    ) -> ops::MailSharedOutgoingUpload {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/mail/shared/mailboxes/{id}/outgoing/{oid}/files",
            &[&id, &oid],
        );
        call.set_multipart(None::<&()>, file);
        ops::MailSharedOutgoingUpload(call)
    }

    /// Renomeia uma pasta da pessoa (Entrada, Enviados, Spam e as demais de papel não).
    ///
    /// Caixas compartilhadas da organização da sessão.
    ///
    /// - `id`: Id da caixa
    /// - `folder`: Número da pasta
    ///
    /// Rota: `PATCH /v1/community/mail/shared/mailboxes/{id}/folders/{folder}`
    #[inline]
    pub fn shared_rename_folder(
        &self,
        id: &str,
        folder: &str,
        body: &RenameMailFolderBody,
    ) -> Call<MailFolderDto> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/community/mail/shared/mailboxes/{id}/folders/{folder}",
            &[&id, &folder],
        );
        call.set_json(body);
        call
    }

    /// Busca no servidor da caixa, além das 300 guardadas: numa pasta ou em todas menos Spam e Lixeira.
    ///
    /// Caixas compartilhadas da organização da sessão.
    ///
    /// - `id`: Id da caixa
    ///
    /// Rota: `GET /v1/community/mail/shared/mailboxes/{id}/search`
    #[inline]
    pub fn shared_search(&self, id: &str, q: &str) -> ops::MailSharedSearch {
        let mut call = Call::json(
            &self.0,
            Method::GET,
            "/v1/community/mail/shared/mailboxes/{id}/search",
            &[&id],
        );
        call.set_query("q", &q);
        ops::MailSharedSearch(call)
    }

    /// Envia pelo SMTP da caixa (novo, resposta ou encaminhamento). Idempotente pela chave.
    ///
    /// Caixas compartilhadas da organização da sessão.
    ///
    /// - `id`: Id da caixa
    ///
    /// Rota: `POST /v1/community/mail/shared/mailboxes/{id}/send`
    #[inline]
    pub fn shared_send(&self, id: &str, body: &SendMailBody) -> ops::MailSharedSend {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/mail/shared/mailboxes/{id}/send",
            &[&id],
        );
        call.set_json(body);
        ops::MailSharedSend(call)
    }

    /// Grava a assinatura, a espera do Enviar (tempo de desfazer) e o aviso de e-mail novo da caixa.
    ///
    /// Caixas compartilhadas da organização da sessão.
    ///
    /// - `id`: Id da caixa
    ///
    /// Rota: `PUT /v1/community/mail/shared/mailboxes/{id}/settings`
    #[inline]
    pub fn shared_settings(&self, id: &str, body: &MailboxSettingsBody) -> Call<MailboxDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/community/mail/shared/mailboxes/{id}/settings",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Pede sincronização já (o worker lê o servidor em segundos).
    ///
    /// Caixas compartilhadas da organização da sessão.
    ///
    /// - `id`: Id da caixa
    ///
    /// Rota: `POST /v1/community/mail/shared/mailboxes/{id}/sync`
    #[inline]
    pub fn shared_sync(&self, id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::POST,
            "/v1/community/mail/shared/mailboxes/{id}/sync",
            &[&id],
        )
    }

    /// Testa a leitura (IMAP) e o envio (SMTP) com os dados do formulário, sem gravar nem enviar nada.
    ///
    /// Caixas compartilhadas da organização da sessão.
    ///
    /// Rota: `POST /v1/community/mail/shared/test`
    #[inline]
    pub fn shared_test(&self, body: &TestMailboxBody) -> Call<MailboxTestDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/community/mail/shared/test", &[]);
        call.set_json(body);
        call
    }

    /// Altera nome, servidores ou a senha no Cofre de uma caixa (servidor novo é testado antes, quando o cofre já autoriza o Mailer).
    ///
    /// Caixas compartilhadas da organização da sessão.
    ///
    /// - `id`: Id da caixa
    ///
    /// Rota: `PATCH /v1/community/mail/shared/mailboxes/{id}`
    #[inline]
    pub fn shared_update(&self, id: &str, body: &UpdateMailboxBody) -> Call<MailboxDto> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/community/mail/shared/mailboxes/{id}",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Marca uma mensagem como lida ou não lida e liga ou desliga a estrela, no servidor.
    ///
    /// Caixas compartilhadas da organização da sessão.
    ///
    /// - `id`: Id da caixa
    /// - `folder`: Pasta: papel ou número
    /// - `uid`: UID da mensagem
    ///
    /// Rota: `PATCH /v1/community/mail/shared/mailboxes/{id}/messages/{folder}/{uid}`
    #[inline]
    pub fn shared_update_message(
        &self,
        id: &str,
        folder: &str,
        uid: i32,
        body: &UpdateMailMessageBody,
    ) -> Call<MailMessageHeaderDto> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/community/mail/shared/mailboxes/{id}/messages/{folder}/{uid}",
            &[&id, &folder, &uid],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `community.meetings`. Acesso: `fz.community().meetings()`.
#[derive(Debug, Clone)]
pub struct Meetings(pub(crate) Ferrazio);

impl Meetings {
    /// `POST /v1/community/meetings/{code}/lobby/admit-all` - admite todos os que esperam.
    ///
    /// Admite todos os que esperam, de uma vez, se a `approval_policy` deixa quem pede aprovar. Com a reunião trancada é recusado.
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `POST /v1/community/meetings/{code}/lobby/admit-all`
    #[inline]
    pub fn admit_all_lobby(&self, code: &str) -> Call<MeetLobbyAdmitted> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/community/meetings/{code}/lobby/admit-all",
            &[&code],
        )
    }

    /// `POST /v1/community/meetings/{code}/lobby/{request_id}/admit` - admite.
    ///
    /// Admite um pedido que espera; ele tem 15 min para entrar. Só quem a `approval_policy` deixa aprovar.
    ///
    /// - `code`: O código do link da reunião
    /// - `request_id`: O pedido
    ///
    /// Rota: `POST /v1/community/meetings/{code}/lobby/{request_id}/admit`
    #[inline]
    pub fn admit_lobby(&self, code: &str, request_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::POST,
            "/v1/community/meetings/{code}/lobby/{request_id}/admit",
            &[&code, &request_id],
        )
    }

    /// `POST /v1/community/public/meetings/{code}/lobby` - o convidado pede entrada. **Sem sessão.**
    ///
    /// Exige o par `challenge_id`/`nonce` de um desafio de `POST.../challenges` resolvido, e só vale com o link público ligado. Devolve o `guest_token`, que não volta em nenhuma outra resposta: vai no cabeçalho `X-Meeting-Guest-Token` das chamadas seguintes. Quem aprova vê o pedido em `lobby.waiting`.
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `POST /v1/community/public/meetings/{code}/lobby` (pública)
    #[inline]
    pub fn ask_as_guest(&self, code: &str, body: &MeetGuestAskBody) -> Call<MeetLobbyAsk> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/public/meetings/{code}/lobby",
            &[&code],
        )
        .public();
        call.set_json(body);
        call
    }

    /// `POST /v1/community/meetings/{code}/lobby` - pede entrada pela sala de espera.
    ///
    /// Para a pessoa logada que a política manda esperar (`entry = lobby`).
    /// Espera o `lobby.admitted` no stream de `.../lobby/me/stream` e então chama
    /// `join` normalmente (tem 15 min).
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `POST /v1/community/meetings/{code}/lobby`
    #[inline]
    pub fn ask_lobby(&self, code: &str) -> Call<MeetLobbyAsk> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/community/meetings/{code}/lobby",
            &[&code],
        )
    }

    /// `POST /v1/community/meetings/{code}/participants/{participant_id}/ask` - pede que ligue câmera ou microfone.
    ///
    /// Só um pedido: o servidor nunca liga nada sozinho, a pessoa decide.
    ///
    /// - `code`: O código do link da reunião
    /// - `participant_id`: Qualquer lugar vivo da pessoa
    ///
    /// Rota: `POST /v1/community/meetings/{code}/participants/{participant_id}/ask`
    #[inline]
    pub fn ask_participant(
        &self,
        code: &str,
        participant_id: &str,
        body: &MeetAskBody,
    ) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::POST,
            "/v1/community/meetings/{code}/participants/{participant_id}/ask",
            &[&code, &participant_id],
        );
        call.set_json(body);
        call
    }

    /// `DELETE /v1/community/meetings/{code}/lobby/me` - desiste do pedido.
    ///
    /// Quem espera desiste do pedido; quem aprova recebe `lobby.canceled`.
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `DELETE /v1/community/meetings/{code}/lobby/me`
    #[inline]
    pub fn cancel_lobby(&self, code: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/community/meetings/{code}/lobby/me",
            &[&code],
        )
    }

    /// `GET /v1/community/chat/conversations/{id}/meeting` - a reunião aberta da conversa.
    ///
    /// O que o cliente pede ao receber `meeting.ringing` no stream do chat.
    ///
    /// - `id`: A conversa
    ///
    /// Rota: `GET /v1/community/chat/conversations/{id}/meeting`
    #[inline]
    pub fn chat_meeting(&self, id: &str) -> Call<Meeting> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/community/chat/conversations/{id}/meeting",
            &[&id],
        )
    }

    /// `DELETE /v1/community/meetings/{code}/recordings/{recording_id}` - exclui a gravação parada.
    ///
    /// Só quem gere a reunião. As partes vão para a Lixeira do Files e a
    /// transcrição e o resumo saem junto; repetir a exclusão é sucesso.
    ///
    /// - `code`: O código do link da reunião
    /// - `recording_id`: Id da gravação
    ///
    /// Rota: `DELETE /v1/community/meetings/{code}/recordings/{recording_id}`
    #[inline]
    pub fn delete_recording(&self, code: &str, recording_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/community/meetings/{code}/recordings/{recording_id}",
            &[&code, &recording_id],
        )
    }

    /// `POST /v1/community/meetings/{code}/lobby/{request_id}/deny` - recusa.
    ///
    /// Recusa um pedido que espera; quem foi recusado só pede de novo depois de 10 min.
    ///
    /// - `code`: O código do link da reunião
    /// - `request_id`: O pedido
    ///
    /// Rota: `POST /v1/community/meetings/{code}/lobby/{request_id}/deny`
    #[inline]
    pub fn deny_lobby(&self, code: &str, request_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::POST,
            "/v1/community/meetings/{code}/lobby/{request_id}/deny",
            &[&code, &request_id],
        )
    }

    /// `GET /v1/community/meetings/{code}/recordings/{recording_id}/parts/{track}/{seq}` - baixa uma parte.
    ///
    /// Para quem pode assistir: quem gere a reunião e quem esteve com conta na
    /// sessão gravada. Vem `inline`, sempre com `nosniff`.
    ///
    /// - `code`: O código do link da reunião
    /// - `recording_id`: Id da gravação
    /// - `track`: video ou audio
    /// - `seq`: A posição na trilha, a partir de 0
    ///
    /// Rota: `GET /v1/community/meetings/{code}/recordings/{recording_id}/parts/{track}/{seq}`
    #[inline]
    pub fn download_part(
        &self,
        code: &str,
        recording_id: &str,
        track: CommunityMeetRecordingTrack,
        seq: i32,
    ) -> Call<RawResponse> {
        Call::raw(
            &self.0,
            Method::GET,
            "/v1/community/meetings/{code}/recordings/{recording_id}/parts/{track}/{seq}",
            &[&code, &recording_id, &track, &seq],
        )
    }

    /// `POST /v1/community/meetings/{code}/end` - encerra para todos.
    ///
    /// Fecha a sessão no ar: todos saem com `ended` e o stream avisa
    /// `meeting.ended`. A reunião continua aberta para a próxima vez (o link do
    /// evento segue valendo).
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `POST /v1/community/meetings/{code}/end`
    #[inline]
    pub fn end_meeting(&self, code: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::POST,
            "/v1/community/meetings/{code}/end",
            &[&code],
        )
    }

    /// `GET /v1/community/meetings/{code}` - a reunião pelo código do link.
    ///
    /// Diz como quem pede entra (`direct` ou `lobby`) e, para quem entra direto
    /// ou administra, o detalhe (organizador, política, se está no ar).
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `GET /v1/community/meetings/{code}`
    #[inline]
    pub fn get_meeting(&self, code: &str) -> Call<Meeting> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/community/meetings/{code}",
            &[&code],
        )
    }

    /// `GET /v1/community/meetings/{code}/recordings/{recording_id}` - a gravação e as partes.
    ///
    /// Quem gere a reunião vê qualquer gravação dela; o resto, só as das sessões
    /// em que esteve. As partes vêm em ordem por trilha, com o tempo de cada uma,
    /// para o player tocar em sequência.
    ///
    /// - `code`: O código do link da reunião
    /// - `recording_id`: Id da gravação
    ///
    /// Rota: `GET /v1/community/meetings/{code}/recordings/{recording_id}`
    #[inline]
    pub fn get_recording(&self, code: &str, recording_id: &str) -> Call<MeetRecordingDetail> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/community/meetings/{code}/recordings/{recording_id}",
            &[&code, &recording_id],
        )
    }

    /// `GET /v1/community/meetings/{code}/recordings/{recording_id}/summary` - o resumo.
    ///
    /// O último resumo pedido ao assistente, com as tarefas e quem ficou com
    /// cada uma, para quem assiste a gravação. Sem resumo ainda, `204`.
    ///
    /// - `code`: O código do link da reunião
    /// - `recording_id`: Id da gravação
    ///
    /// Rota: `GET /v1/community/meetings/{code}/recordings/{recording_id}/summary`
    #[inline]
    pub fn get_summary(
        &self,
        code: &str,
        recording_id: &str,
    ) -> Call<Option<MeetRecordingSummary>> {
        Call::json_or_empty(
            &self.0,
            Method::GET,
            "/v1/community/meetings/{code}/recordings/{recording_id}/summary",
            &[&code, &recording_id],
        )
    }

    /// `GET /v1/community/meetings/{code}/recordings/{recording_id}/transcript` - a transcrição.
    ///
    /// O servidor de fala transcreve cada pedaço de áudio depois que ele chega; quem falou vem da linha do tempo que o navegador de quem
    /// gravou mandou, não de reconhecimento de voz.
    ///
    /// - `code`: O código do link da reunião
    /// - `recording_id`: Id da gravação
    ///
    /// Rota: `GET /v1/community/meetings/{code}/recordings/{recording_id}/transcript`
    #[inline]
    pub fn get_transcript(&self, code: &str, recording_id: &str) -> ops::MeetingsGetTranscript {
        ops::MeetingsGetTranscript(Call::json(
            &self.0,
            Method::GET,
            "/v1/community/meetings/{code}/recordings/{recording_id}/transcript",
            &[&code, &recording_id],
        ))
    }

    /// `POST.../public/meetings/{code}/lobby/admit-all` - o convidado dentro admite todos (política `anyone`).
    ///
    /// Rota do convidado sem login: a mesma da rota autenticada de mesmo nome, com o token do pedido aprovado no cabeçalho `X-Meeting-Guest-Token` no lugar da sessão. O convidado nunca organiza; o que ele pode é decidido no serviço.
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `POST /v1/community/public/meetings/{code}/lobby/admit-all` (pública)
    #[inline]
    pub fn guest_admit_all(&self, code: &str) -> Call<MeetLobbyAdmitted> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/community/public/meetings/{code}/lobby/admit-all",
            &[&code],
        )
        .public()
    }

    /// `POST.../public/meetings/{code}/lobby/{request_id}/admit` - o convidado dentro admite (política `anyone`).
    ///
    /// Rota do convidado sem login: a mesma da rota autenticada de mesmo nome, com o token do pedido aprovado no cabeçalho `X-Meeting-Guest-Token` no lugar da sessão. O convidado nunca organiza; o que ele pode é decidido no serviço.
    ///
    /// - `code`: O código do link da reunião
    /// - `request_id`: O pedido
    ///
    /// Rota: `POST /v1/community/public/meetings/{code}/lobby/{request_id}/admit` (pública)
    #[inline]
    pub fn guest_admit_lobby(&self, code: &str, request_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::POST,
            "/v1/community/public/meetings/{code}/lobby/{request_id}/admit",
            &[&code, &request_id],
        )
        .public()
    }

    /// `DELETE.../public/meetings/{code}/lobby/me` - o convidado desiste.
    ///
    /// Rota do convidado sem login: a mesma da rota autenticada de mesmo nome, com o token do pedido aprovado no cabeçalho `X-Meeting-Guest-Token` no lugar da sessão. O convidado nunca organiza; o que ele pode é decidido no serviço.
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `DELETE /v1/community/public/meetings/{code}/lobby/me` (pública)
    #[inline]
    pub fn guest_cancel_lobby(&self, code: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/community/public/meetings/{code}/lobby/me",
            &[&code],
        )
        .public()
    }

    /// `GET.../public/meetings/{code}/chat/messages` - a linha principal do chat da sala para o convidado.
    ///
    /// Rota do convidado sem login: a mesma da rota autenticada de mesmo nome, com o token do pedido no cabeçalho `X-Meeting-Guest-Token`. Contrato único de página (`cursor`, `newer`, `around`).
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `GET /v1/community/public/meetings/{code}/chat/messages` (pública)
    #[inline]
    pub fn guest_chat_messages(&self, code: &str) -> ops::MeetingsGuestChatMessages {
        ops::MeetingsGuestChatMessages(
            Call::json(
                &self.0,
                Method::GET,
                "/v1/community/public/meetings/{code}/chat/messages",
                &[&code],
            )
            .public(),
        )
    }

    /// `POST.../public/meetings/{code}/lobby/{request_id}/deny` - o convidado dentro recusa (política `anyone`).
    ///
    /// Rota do convidado sem login: a mesma da rota autenticada de mesmo nome, com o token do pedido aprovado no cabeçalho `X-Meeting-Guest-Token` no lugar da sessão. O convidado nunca organiza; o que ele pode é decidido no serviço.
    ///
    /// - `code`: O código do link da reunião
    /// - `request_id`: O pedido
    ///
    /// Rota: `POST /v1/community/public/meetings/{code}/lobby/{request_id}/deny` (pública)
    #[inline]
    pub fn guest_deny(&self, code: &str, request_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::POST,
            "/v1/community/public/meetings/{code}/lobby/{request_id}/deny",
            &[&code, &request_id],
        )
        .public()
    }

    /// `POST.../public/meetings/{code}/heartbeat` - o batimento do convidado.
    ///
    /// Rota do convidado sem login: a mesma da rota autenticada de mesmo nome, com o token do pedido aprovado no cabeçalho `X-Meeting-Guest-Token` no lugar da sessão. O convidado nunca organiza; o que ele pode é decidido no serviço.
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `POST /v1/community/public/meetings/{code}/heartbeat` (pública)
    #[inline]
    pub fn guest_heartbeat(&self, code: &str, body: &MeetHeartbeatBody) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::POST,
            "/v1/community/public/meetings/{code}/heartbeat",
            &[&code],
        )
        .public();
        call.set_json(body);
        call
    }

    /// `POST.../public/meetings/{code}/join` - o convidado admitido entra.
    ///
    /// Rota do convidado sem login: a mesma da rota autenticada de mesmo nome, com o token do pedido aprovado no cabeçalho `X-Meeting-Guest-Token` no lugar da sessão. O convidado nunca organiza; o que ele pode é decidido no serviço.
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `POST /v1/community/public/meetings/{code}/join` (pública)
    #[inline]
    pub fn guest_join(&self, code: &str, body: &MeetJoinBody) -> Call<MeetJoin> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/public/meetings/{code}/join",
            &[&code],
        )
        .public();
        call.set_json(body);
        call
    }

    /// `POST.../public/meetings/{code}/leave` - o convidado sai.
    ///
    /// Rota do convidado sem login: a mesma da rota autenticada de mesmo nome, com o token do pedido aprovado no cabeçalho `X-Meeting-Guest-Token` no lugar da sessão. O convidado nunca organiza; o que ele pode é decidido no serviço.
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `POST /v1/community/public/meetings/{code}/leave` (pública)
    #[inline]
    pub fn guest_leave(&self, code: &str, body: &MeetSeatBody) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::POST,
            "/v1/community/public/meetings/{code}/leave",
            &[&code],
        )
        .public();
        call.set_json(body);
        call
    }

    /// `GET.../public/meetings/{code}/lobby` - quem espera (convidado dentro, na política `anyone`; sem e-mail).
    ///
    /// Rota do convidado sem login: a mesma da rota autenticada de mesmo nome, com o token do pedido aprovado no cabeçalho `X-Meeting-Guest-Token` no lugar da sessão. O convidado nunca organiza; o que ele pode é decidido no serviço.
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `GET /v1/community/public/meetings/{code}/lobby` (pública)
    #[inline]
    pub fn guest_list_lobby(&self, code: &str) -> Call<MeetLobbyList> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/community/public/meetings/{code}/lobby",
            &[&code],
        )
        .public()
    }

    /// `GET.../public/meetings/{code}/lobby/me/stream` - o convidado espera a decisão, em SSE.
    ///
    /// Rota do convidado sem login: a mesma da rota autenticada de mesmo nome, com o token do pedido aprovado no cabeçalho `X-Meeting-Guest-Token` no lugar da sessão. O convidado nunca organiza; o que ele pode é decidido no serviço.
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `GET /v1/community/public/meetings/{code}/lobby/me/stream` (pública)
    #[inline]
    pub fn guest_lobby_stream(&self, code: &str) -> Call<RawResponse> {
        Call::raw(
            &self.0,
            Method::GET,
            "/v1/community/public/meetings/{code}/lobby/me/stream",
            &[&code],
        )
        .public()
    }

    /// `GET.../public/meetings/{code}/chat` - a conversa da sala para o convidado.
    ///
    /// Rota do convidado sem login: a mesma da rota autenticada de mesmo nome, com o token do pedido no cabeçalho `X-Meeting-Guest-Token`. O convidado lê e escreve só enquanto está na sala (admitido e ainda entrando, ou com lugar vivo).
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `GET /v1/community/public/meetings/{code}/chat` (pública)
    #[inline]
    pub fn guest_meeting_chat(&self, code: &str) -> Call<MeetingChat> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/community/public/meetings/{code}/chat",
            &[&code],
        )
        .public()
    }

    /// `GET.../public/meetings/{code}/lobby/me` - o pedido do convidado.
    ///
    /// Rota do convidado sem login: a mesma da rota autenticada de mesmo nome, com o token do pedido aprovado no cabeçalho `X-Meeting-Guest-Token` no lugar da sessão. O convidado nunca organiza; o que ele pode é decidido no serviço.
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `GET /v1/community/public/meetings/{code}/lobby/me` (pública)
    #[inline]
    pub fn guest_my_lobby(&self, code: &str) -> Call<MeetLobbyEntry> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/community/public/meetings/{code}/lobby/me",
            &[&code],
        )
        .public()
    }

    /// `POST.../connections/{connection_id}/negotiate` - uma volta da negociação.
    ///
    /// Rota do convidado sem login: a mesma da rota autenticada de mesmo nome, com o token do pedido aprovado no cabeçalho `X-Meeting-Guest-Token` no lugar da sessão. O convidado nunca organiza; o que ele pode é decidido no serviço.
    ///
    /// - `code`: O código do link da reunião
    /// - `connection_id`: A conexão
    ///
    /// Rota: `POST /v1/community/public/meetings/{code}/connections/{connection_id}/negotiate` (pública)
    #[inline]
    pub fn guest_negotiate(
        &self,
        code: &str,
        connection_id: &str,
        body: &MeetNegotiateBody,
    ) -> Call<MeetReply> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/public/meetings/{code}/connections/{connection_id}/negotiate",
            &[&code, &connection_id],
        )
        .public();
        call.set_json(body);
        call
    }

    /// `POST.../public/meetings/{code}/connections` - a conexão de mídia do convidado.
    ///
    /// Rota do convidado sem login: a mesma da rota autenticada de mesmo nome, com o token do pedido aprovado no cabeçalho `X-Meeting-Guest-Token` no lugar da sessão. O convidado nunca organiza; o que ele pode é decidido no serviço.
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `POST /v1/community/public/meetings/{code}/connections` (pública)
    #[inline]
    pub fn guest_open_connection(
        &self,
        code: &str,
        body: &MeetConnectionBody,
    ) -> Call<MeetConnection> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/public/meetings/{code}/connections",
            &[&code],
        )
        .public();
        call.set_json(body);
        call
    }

    /// `GET.../public/meetings/{code}/participants` - quem está dentro.
    ///
    /// Rota do convidado sem login: a mesma da rota autenticada de mesmo nome, com o token do pedido aprovado no cabeçalho `X-Meeting-Guest-Token` no lugar da sessão. O convidado nunca organiza; o que ele pode é decidido no serviço.
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `GET /v1/community/public/meetings/{code}/participants` (pública)
    #[inline]
    pub fn guest_participants(&self, code: &str) -> Call<MeetParticipantList> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/community/public/meetings/{code}/participants",
            &[&code],
        )
        .public()
    }

    /// `POST.../connections/{connection_id}/pause` - pausa ou retoma.
    ///
    /// Rota do convidado sem login: a mesma da rota autenticada de mesmo nome, com o token do pedido aprovado no cabeçalho `X-Meeting-Guest-Token` no lugar da sessão. O convidado nunca organiza; o que ele pode é decidido no serviço.
    ///
    /// - `code`: O código do link da reunião
    /// - `connection_id`: A conexão
    ///
    /// Rota: `POST /v1/community/public/meetings/{code}/connections/{connection_id}/pause` (pública)
    #[inline]
    pub fn guest_pause(&self, code: &str, connection_id: &str, body: &MeetPauseBody) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::POST,
            "/v1/community/public/meetings/{code}/connections/{connection_id}/pause",
            &[&code, &connection_id],
        )
        .public();
        call.set_json(body);
        call
    }

    /// `POST.../connections/{connection_id}/tracks` - publica uma faixa.
    ///
    /// Rota do convidado sem login: a mesma da rota autenticada de mesmo nome, com o token do pedido aprovado no cabeçalho `X-Meeting-Guest-Token` no lugar da sessão. O convidado nunca organiza; o que ele pode é decidido no serviço.
    ///
    /// - `code`: O código do link da reunião
    /// - `connection_id`: A conexão
    ///
    /// Rota: `POST /v1/community/public/meetings/{code}/connections/{connection_id}/tracks` (pública)
    #[inline]
    pub fn guest_publish(
        &self,
        code: &str,
        connection_id: &str,
        body: &MeetPublishBody,
    ) -> Call<MeetPublished> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/public/meetings/{code}/connections/{connection_id}/tracks",
            &[&code, &connection_id],
        )
        .public();
        call.set_json(body);
        call
    }

    /// `POST.../connections/{connection_id}/quality` - teto de qualidade.
    ///
    /// Rota do convidado sem login: a mesma da rota autenticada de mesmo nome, com o token do pedido aprovado no cabeçalho `X-Meeting-Guest-Token` no lugar da sessão. O convidado nunca organiza; o que ele pode é decidido no serviço.
    ///
    /// - `code`: O código do link da reunião
    /// - `connection_id`: A conexão
    ///
    /// Rota: `POST /v1/community/public/meetings/{code}/connections/{connection_id}/quality` (pública)
    #[inline]
    pub fn guest_quality(
        &self,
        code: &str,
        connection_id: &str,
        body: &MeetQualityBody,
    ) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::POST,
            "/v1/community/public/meetings/{code}/connections/{connection_id}/quality",
            &[&code, &connection_id],
        )
        .public();
        call.set_json(body);
        call
    }

    /// `POST.../public/meetings/{code}/hand` - o convidado levanta ou baixa a mão.
    ///
    /// Rota do convidado sem login: a mesma da rota autenticada de mesmo nome, com o token do pedido aprovado no cabeçalho `X-Meeting-Guest-Token` no lugar da sessão. O convidado nunca organiza; o que ele pode é decidido no serviço.
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `POST /v1/community/public/meetings/{code}/hand` (pública)
    #[inline]
    pub fn guest_raise_hand(&self, code: &str, body: &MeetHandBody) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::POST,
            "/v1/community/public/meetings/{code}/hand",
            &[&code],
        )
        .public();
        call.set_json(body);
        call
    }

    /// `POST.../public/meetings/{code}/reactions` - a reação rápida do convidado.
    ///
    /// Rota do convidado sem login: a mesma da rota autenticada de mesmo nome, com o token do pedido aprovado no cabeçalho `X-Meeting-Guest-Token` no lugar da sessão. O convidado nunca organiza; o que ele pode é decidido no serviço.
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `POST /v1/community/public/meetings/{code}/reactions` (pública)
    #[inline]
    pub fn guest_react(&self, code: &str, body: &MeetReactionBody) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::POST,
            "/v1/community/public/meetings/{code}/reactions",
            &[&code],
        )
        .public();
        call.set_json(body);
        call
    }

    /// `POST.../public/meetings/{code}/keys` - o convidado repassa a chave da sala.
    ///
    /// Rota do convidado sem login: a mesma da rota autenticada de mesmo nome, com o token do pedido aprovado no cabeçalho `X-Meeting-Guest-Token` no lugar da sessão. O convidado nunca organiza; o que ele pode é decidido no serviço.
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `POST /v1/community/public/meetings/{code}/keys` (pública)
    #[inline]
    pub fn guest_relay_keys(&self, code: &str, body: &MeetKeysBody) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::POST,
            "/v1/community/public/meetings/{code}/keys",
            &[&code],
        )
        .public();
        call.set_json(body);
        call
    }

    /// `POST.../connections/{connection_id}/ice` - renova a credencial do TURN.
    ///
    /// Rota do convidado sem login: a mesma da rota autenticada de mesmo nome, com o token do pedido aprovado no cabeçalho `X-Meeting-Guest-Token` no lugar da sessão. O convidado nunca organiza; o que ele pode é decidido no serviço.
    ///
    /// - `code`: O código do link da reunião
    /// - `connection_id`: A conexão
    ///
    /// Rota: `POST /v1/community/public/meetings/{code}/connections/{connection_id}/ice` (pública)
    #[inline]
    pub fn guest_renew_ice(&self, code: &str, connection_id: &str) -> Call<MeetIceServers> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/community/public/meetings/{code}/connections/{connection_id}/ice",
            &[&code, &connection_id],
        )
        .public()
    }

    /// `POST.../public/meetings/{code}/keys/request` - o convidado pede a chave da sala.
    ///
    /// Rota do convidado sem login: a mesma da rota autenticada de mesmo nome, com o token do pedido aprovado no cabeçalho `X-Meeting-Guest-Token` no lugar da sessão. O convidado nunca organiza; o que ele pode é decidido no serviço.
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `POST /v1/community/public/meetings/{code}/keys/request` (pública)
    #[inline]
    pub fn guest_request_key(&self, code: &str, body: &MeetSeatBody) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::POST,
            "/v1/community/public/meetings/{code}/keys/request",
            &[&code],
        )
        .public();
        call.set_json(body);
        call
    }

    /// `POST.../public/meetings/{code}/chat/messages` - o convidado escreve no chat da sala.
    ///
    /// Rota do convidado sem login: a mesma da rota autenticada de mesmo nome. A mensagem sai com o nome que o convidado digitou no pedido (`author.guest = true`); ele não vira conta nem participante da conversa.
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `POST /v1/community/public/meetings/{code}/chat/messages` (pública)
    #[inline]
    pub fn guest_send_chat_message(
        &self,
        code: &str,
        body: &MeetingChatSendBody,
    ) -> Call<ChatMessageDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/public/meetings/{code}/chat/messages",
            &[&code],
        )
        .public();
        call.set_json(body);
        call
    }

    /// `GET.../public/meetings/{code}/stream` - os avisos da reunião, em SSE.
    ///
    /// Rota do convidado sem login: a mesma da rota autenticada de mesmo nome, com o token do pedido aprovado no cabeçalho `X-Meeting-Guest-Token` no lugar da sessão. O convidado nunca organiza; o que ele pode é decidido no serviço.
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `GET /v1/community/public/meetings/{code}/stream` (pública)
    #[inline]
    pub fn guest_stream(&self, code: &str) -> ops::MeetingsGuestStream {
        ops::MeetingsGuestStream(
            Call::raw(
                &self.0,
                Method::GET,
                "/v1/community/public/meetings/{code}/stream",
                &[&code],
            )
            .public(),
        )
    }

    /// `POST.../connections/{connection_id}/subscriptions` - assina faixas.
    ///
    /// Rota do convidado sem login: a mesma da rota autenticada de mesmo nome, com o token do pedido aprovado no cabeçalho `X-Meeting-Guest-Token` no lugar da sessão. O convidado nunca organiza; o que ele pode é decidido no serviço.
    ///
    /// - `code`: O código do link da reunião
    /// - `connection_id`: A conexão
    ///
    /// Rota: `POST /v1/community/public/meetings/{code}/connections/{connection_id}/subscriptions` (pública)
    #[inline]
    pub fn guest_subscribe(
        &self,
        code: &str,
        connection_id: &str,
        body: &MeetSubscribeBody,
    ) -> Call<MeetSubscribed> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/public/meetings/{code}/connections/{connection_id}/subscriptions",
            &[&code, &connection_id],
        )
        .public();
        call.set_json(body);
        call
    }

    /// `DELETE.../connections/{connection_id}/tracks/{track_id}` - tira uma faixa.
    ///
    /// Rota do convidado sem login: a mesma da rota autenticada de mesmo nome, com o token do pedido aprovado no cabeçalho `X-Meeting-Guest-Token` no lugar da sessão. O convidado nunca organiza; o que ele pode é decidido no serviço.
    ///
    /// - `code`: O código do link da reunião
    /// - `connection_id`: A conexão
    /// - `track_id`: A faixa
    ///
    /// Rota: `DELETE /v1/community/public/meetings/{code}/connections/{connection_id}/tracks/{track_id}` (pública)
    #[inline]
    pub fn guest_unpublish(&self, code: &str, connection_id: &str, track_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/community/public/meetings/{code}/connections/{connection_id}/tracks/{track_id}",
            &[&code, &connection_id, &track_id],
        )
        .public()
    }

    /// `POST.../connections/{connection_id}/unsubscribe` - deixa de assinar.
    ///
    /// Rota do convidado sem login: a mesma da rota autenticada de mesmo nome, com o token do pedido aprovado no cabeçalho `X-Meeting-Guest-Token` no lugar da sessão. O convidado nunca organiza; o que ele pode é decidido no serviço.
    ///
    /// - `code`: O código do link da reunião
    /// - `connection_id`: A conexão
    ///
    /// Rota: `POST /v1/community/public/meetings/{code}/connections/{connection_id}/unsubscribe` (pública)
    #[inline]
    pub fn guest_unsubscribe(
        &self,
        code: &str,
        connection_id: &str,
        body: &MeetUnsubscribeBody,
    ) -> Call<MeetReply> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/public/meetings/{code}/connections/{connection_id}/unsubscribe",
            &[&code, &connection_id],
        )
        .public();
        call.set_json(body);
        call
    }

    /// `POST /v1/community/meetings/{code}/heartbeat` - o batimento do lugar.
    ///
    /// A cada `heartbeat_secs` (15 s); sem batimento por 45 s a pessoa sai com
    /// `timeout`. A cada 30 s leva as medidas do cliente.
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `POST /v1/community/meetings/{code}/heartbeat`
    #[inline]
    pub fn heartbeat(&self, code: &str, body: &MeetHeartbeatBody) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::POST,
            "/v1/community/meetings/{code}/heartbeat",
            &[&code],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/community/public/meet-hosts/{id}/commands` - o nó busca os comandos. **Sem sessão.**
    ///
    /// - `id`: O host_id
    ///
    /// Rota: `POST /v1/community/public/meet-hosts/{id}/commands` (pública)
    #[inline]
    pub fn host_commands(
        &self,
        id: &str,
        body: &MeetHostCommandsBody,
        x_meet_host_token: &str,
    ) -> Call<MeetHostCommands> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/public/meet-hosts/{id}/commands",
            &[&id],
        )
        .public();
        call.set_json(body);
        call.set_header("x-meet-host-token", x_meet_host_token);
        call
    }

    /// `POST /v1/community/public/meet-hosts/{id}/replies` - o nó responde um comando. **Sem sessão.**
    ///
    /// - `id`: O host_id
    ///
    /// Rota: `POST /v1/community/public/meet-hosts/{id}/replies` (pública)
    #[inline]
    pub fn host_reply(
        &self,
        id: &str,
        body: &MeetHostReplyBody,
        x_meet_host_token: &str,
    ) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::POST,
            "/v1/community/public/meet-hosts/{id}/replies",
            &[&id],
        )
        .public();
        call.set_json(body);
        call.set_header("x-meet-host-token", x_meet_host_token);
        call
    }

    /// `POST /v1/community/public/meetings/challenges` - o desafio do pedido anônimo. **Sem sessão.**
    ///
    /// O navegador procura `nonce` tal que `SHA-256(seed + ":" + nonce)` comece
    /// com `difficulty` bits zero e manda o par no pedido de entrada.
    ///
    /// Rota: `POST /v1/community/public/meetings/challenges` (pública)
    #[inline]
    pub fn issue_challenge(&self) -> Call<MeetPowChallenge> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/community/public/meetings/challenges",
            &[],
        )
        .public()
    }

    /// `POST /v1/community/meetings/{code}/join` - entra na reunião.
    ///
    /// Entra direto quando a política deixa; quem iria para a sala de
    /// espera recebe 409 `meeting_lobby_required` nesta fase. Um lugar por
    /// aparelho: quem já está dentro manda `device_mode` (`add` ou
    /// `transfer`); sem ele, 409 `already_in_meeting` com os aparelhos vivos.
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `POST /v1/community/meetings/{code}/join`
    #[inline]
    pub fn join_meeting(&self, code: &str, body: &MeetJoinBody) -> Call<MeetJoin> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/meetings/{code}/join",
            &[&code],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/community/meetings/{code}/leave` - sai da reunião.
    ///
    /// Solta o lugar deste aparelho e a conexão de mídia dele; os outros
    /// aparelhos da pessoa ficam. O stream avisa `participant.left`.
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `POST /v1/community/meetings/{code}/leave`
    #[inline]
    pub fn leave_meeting(&self, code: &str, body: &MeetSeatBody) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::POST,
            "/v1/community/meetings/{code}/leave",
            &[&code],
        );
        call.set_json(body);
        call
    }

    /// `GET /v1/community/meetings/{code}/lobby` - quem espera.
    ///
    /// Só quem a `approval_policy` deixa aprovar: `organizer` (organizador e
    /// coorganizadores, dentro ou fora), `organization` (também quem está dentro
    /// e é da organização) ou `anyone` (também qualquer um que está dentro).
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `GET /v1/community/meetings/{code}/lobby`
    #[inline]
    pub fn list_lobby(&self, code: &str) -> Call<MeetLobbyList> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/community/meetings/{code}/lobby",
            &[&code],
        )
    }

    /// `GET /v1/community/meetings/{code}/participants` - quem está dentro.
    ///
    /// A lista da sessão no ar, com as faixas de cada um, para montar a sala ao
    /// entrar ou ao reconectar o stream. Quem está dentro ou administra.
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `GET /v1/community/meetings/{code}/participants`
    #[inline]
    pub fn list_participants(&self, code: &str) -> Call<MeetParticipantList> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/community/meetings/{code}/participants",
            &[&code],
        )
    }

    /// `GET /v1/community/meetings/{code}/recordings` - as gravações da reunião.
    ///
    /// Uma série recorrente usa a mesma reunião, então a lista junta as
    /// gravações de todas as vezes em que ela esteve no ar.
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `GET /v1/community/meetings/{code}/recordings`
    #[inline]
    pub fn list_recordings(&self, code: &str) -> ops::MeetingsListRecordings {
        ops::MeetingsListRecordings(Call::json(
            &self.0,
            Method::GET,
            "/v1/community/meetings/{code}/recordings",
            &[&code],
        ))
    }

    /// `GET /v1/community/meetings/{code}/lobby/me/stream` - espera a decisão, em SSE.
    ///
    /// SSE de quem espera: só os avisos do próprio pedido (`lobby.admitted`, `lobby.denied`, `lobby.canceled`, `lobby.expired`) e `meeting.locked`/`meeting.ended`, sem nomes nem faixas. Fecha na decisão.
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `GET /v1/community/meetings/{code}/lobby/me/stream`
    #[inline]
    pub fn lobby_stream(&self, code: &str) -> Call<RawResponse> {
        Call::raw(
            &self.0,
            Method::GET,
            "/v1/community/meetings/{code}/lobby/me/stream",
            &[&code],
        )
    }

    /// `GET /v1/community/meetings/{code}/chat` - a conversa da sala.
    ///
    /// O chat da reunião para quem a reunião admitiu, sem `community.chat.*`: lê quem está na sala e, entre ocorrências, quem é da série; escreve só quem está na sala (`can_write`).
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `GET /v1/community/meetings/{code}/chat`
    #[inline]
    pub fn meeting_chat(&self, code: &str) -> Call<MeetingChat> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/community/meetings/{code}/chat",
            &[&code],
        )
    }

    /// `GET /v1/community/meetings/{code}/chat/messages` - a linha principal do chat da sala.
    ///
    /// Contrato único de página, como no chat da equipe: sem cursor as mais recentes, com o `older_cursor` as anteriores, com o `newer_cursor` e `newer=true` as seguintes, com `around` a janela em volta de uma mensagem. A mensagem do convidado sem login vem com `author.guest = true`.
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `GET /v1/community/meetings/{code}/chat/messages`
    #[inline]
    pub fn meeting_chat_messages(&self, code: &str) -> ops::MeetingsMeetingChatMessages {
        ops::MeetingsMeetingChatMessages(Call::json(
            &self.0,
            Method::GET,
            "/v1/community/meetings/{code}/chat/messages",
            &[&code],
        ))
    }

    /// `GET /v1/community/meeting-defaults` - o padrão das reuniões novas da organização.
    ///
    /// O que a reunião criada daqui em diante recebe: quem entra direto, link
    /// público, quem aprova, quem apresenta e se ela roda na rede da empresa
    /// (`company_nodes` diz quantos nós de lá estão no ar). `can_edit` diz se
    /// quem pede grava.
    ///
    /// Rota: `GET /v1/community/meeting-defaults`
    #[inline]
    pub fn meeting_defaults(&self) -> Call<MeetingDefaults> {
        Call::json(&self.0, Method::GET, "/v1/community/meeting-defaults", &[])
    }

    /// `POST /v1/community/meetings/{code}/mute-all` - silencia todos.
    ///
    /// Pausa o microfone de todos menos quem pede; com `lock_audio`, trava o
    /// áudio na mesma ação.
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `POST /v1/community/meetings/{code}/mute-all`
    #[inline]
    pub fn mute_all(&self, code: &str, body: &MeetMuteAllBody) -> Call<MeetMutedAll> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/meetings/{code}/mute-all",
            &[&code],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/community/meetings/{code}/participants/{participant_id}/mute` - silencia alguém.
    ///
    /// Pausa o microfone ou a câmera da pessoa em todos os aparelhos (ela pode
    /// voltar, menos com o áudio travado) ou encerra a tela que ela compartilha.
    ///
    /// - `code`: O código do link da reunião
    /// - `participant_id`: Qualquer lugar vivo da pessoa
    ///
    /// Rota: `POST /v1/community/meetings/{code}/participants/{participant_id}/mute`
    #[inline]
    pub fn mute_participant(
        &self,
        code: &str,
        participant_id: &str,
        body: &MeetMuteBody,
    ) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::POST,
            "/v1/community/meetings/{code}/participants/{participant_id}/mute",
            &[&code, &participant_id],
        );
        call.set_json(body);
        call
    }

    /// `GET /v1/community/meetings/{code}/lobby/me` - o meu pedido.
    ///
    /// O pedido mais recente de quem pede nesta reunião, com o estado lido agora (o vencimento de 15 min vale sem laço).
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `GET /v1/community/meetings/{code}/lobby/me`
    #[inline]
    pub fn my_lobby(&self, code: &str) -> Call<MeetLobbyEntry> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/community/meetings/{code}/lobby/me",
            &[&code],
        )
    }

    /// `POST /v1/community/meetings/{code}/connections/{connection_id}/negotiate` - repassa uma mensagem do navegador.
    ///
    /// A resposta da oferta, a confirmação da assinatura: o envelope vai ao nó
    /// sem ser aberto. Uma negociação por vez por conexão.
    ///
    /// - `code`: O código do link da reunião
    /// - `connection_id`: A conexão de mídia
    ///
    /// Rota: `POST /v1/community/meetings/{code}/connections/{connection_id}/negotiate`
    #[inline]
    pub fn negotiate(
        &self,
        code: &str,
        connection_id: &str,
        body: &MeetNegotiateBody,
    ) -> Call<MeetReply> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/meetings/{code}/connections/{connection_id}/negotiate",
            &[&code, &connection_id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/community/meetings/{code}/connections` - abre (ou retoma) a conexão de mídia.
    ///
    /// Uma conexão por lugar. Devolve a primeira mensagem do motor e os
    /// servidores ICE com a credencial efêmera do TURN. Com `outside` (o ICE não
    /// alcançou o nó da rede da empresa), a conexão vai para um nó da plataforma
    /// ligado ao da empresa por ponte.
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `POST /v1/community/meetings/{code}/connections`
    #[inline]
    pub fn open_connection(&self, code: &str, body: &MeetConnectionBody) -> Call<MeetConnection> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/meetings/{code}/connections",
            &[&code],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/community/meetings/{code}/recordings/{recording_id}/summary/post` - publica o resumo.
    ///
    /// O resumo e as tarefas vão como mensagem de quem gere para a conversa da
    /// reunião, a da série do evento. Repetir a chave não publica de novo.
    ///
    /// - `code`: O código do link da reunião
    /// - `recording_id`: Id da gravação
    ///
    /// Rota: `POST /v1/community/meetings/{code}/recordings/{recording_id}/summary/post`
    #[inline]
    pub fn post_summary(
        &self,
        code: &str,
        recording_id: &str,
        body: &MeetPostSummaryBody,
    ) -> Call<MeetRecordingSummary> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/meetings/{code}/recordings/{recording_id}/summary/post",
            &[&code, &recording_id],
        );
        call.set_json(body);
        call
    }

    /// `GET /v1/community/public/meetings/{code}` - a reunião pelo link. **Sem sessão.**
    ///
    /// Diz se o link aceita convidado sem login (`public_link`), se está trancada e no ar, e o título do evento só quando o link é público. Nunca devolve tenant nem organização.
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `GET /v1/community/public/meetings/{code}` (pública)
    #[inline]
    pub fn public_meeting(&self, code: &str) -> Call<PublicMeeting> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/community/public/meetings/{code}",
            &[&code],
        )
        .public()
    }

    /// `POST /v1/community/meetings/{code}/connections/{connection_id}/tracks` - publica uma faixa.
    ///
    /// Microfone, câmera ou tela, com as camadas do simulcast no vídeo.
    ///
    /// - `code`: O código do link da reunião
    /// - `connection_id`: A conexão de mídia
    ///
    /// Rota: `POST /v1/community/meetings/{code}/connections/{connection_id}/tracks`
    #[inline]
    pub fn publish(
        &self,
        code: &str,
        connection_id: &str,
        body: &MeetPublishBody,
    ) -> Call<MeetPublished> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/meetings/{code}/connections/{connection_id}/tracks",
            &[&code, &connection_id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/community/meetings/{code}/hand` - levanta ou baixa a mão.
    ///
    /// Pelo próprio lugar; a mão é da pessoa (vale em todos os aparelhos). Quem
    /// modera baixa a mão dos outros.
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `POST /v1/community/meetings/{code}/hand`
    #[inline]
    pub fn raise_hand(&self, code: &str, body: &MeetHandBody) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::POST,
            "/v1/community/meetings/{code}/hand",
            &[&code],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/community/meetings/{code}/reactions` - uma reação rápida.
    ///
    /// Um conjunto fechado, nunca texto livre; uma por segundo por lugar.
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `POST /v1/community/meetings/{code}/reactions`
    #[inline]
    pub fn react(&self, code: &str, body: &MeetReactionBody) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::POST,
            "/v1/community/meetings/{code}/reactions",
            &[&code],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/community/meet/hosts` - registra o nó de mídia do computador.
    ///
    /// Só o app desktop pede, com a pessoa logada: o nó (`dsk-<host_id>`) fica
    /// preso à pessoa, à organização e à instalação. O token só busca e responde
    /// comandos do nó; vale 24 h.
    ///
    /// Rota: `POST /v1/community/meet/hosts`
    #[inline]
    pub fn register_host(&self, body: &MeetHostRegisterBody) -> Call<MeetHost> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/community/meet/hosts", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/community/meetings/{code}/keys` - repassa a chave da sala (E2EE).
    ///
    /// O navegador cifra a chave da sala para a chave pública de cada lugar; o
    /// servidor só entrega cada envelope no stream do aparelho destino.
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `POST /v1/community/meetings/{code}/keys`
    #[inline]
    pub fn relay_keys(&self, code: &str, body: &MeetKeysBody) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::POST,
            "/v1/community/meetings/{code}/keys",
            &[&code],
        );
        call.set_json(body);
        call
    }

    /// `DELETE /v1/community/meetings/{code}/participants/{participant_id}` - tira alguém.
    ///
    /// Organizador, coorganizador ou quem administra. A pessoa sai com
    /// `removed` em todos os aparelhos (um `participant.left` por aparelho) e
    /// não entra de novo na mesma sessão.
    ///
    /// - `code`: O código do link da reunião
    /// - `participant_id`: Qualquer lugar (aparelho) vivo da pessoa
    ///
    /// Rota: `DELETE /v1/community/meetings/{code}/participants/{participant_id}`
    #[inline]
    pub fn remove_participant(&self, code: &str, participant_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/community/meetings/{code}/participants/{participant_id}",
            &[&code, &participant_id],
        )
    }

    /// `POST /v1/community/meetings/{code}/connections/{connection_id}/ice` - renova a credencial do TURN.
    ///
    /// Chamada antes de `ice_ttl_secs` vencer: o navegador troca os servidores
    /// ICE dos transportes e reinicia o ICE pelo `negotiate` (`restartIce`). A
    /// conexão e as faixas seguem as mesmas.
    ///
    /// - `code`: O código do link da reunião
    /// - `connection_id`: A conexão de mídia
    ///
    /// Rota: `POST /v1/community/meetings/{code}/connections/{connection_id}/ice`
    #[inline]
    pub fn renew_ice(&self, code: &str, connection_id: &str) -> Call<MeetIceServers> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/community/meetings/{code}/connections/{connection_id}/ice",
            &[&code, &connection_id],
        )
    }

    /// `POST /v1/community/meetings/{code}/keys/request` - pede a chave da sala.
    ///
    /// Quem chegou sem a chave da sala (ou perdeu a época) pede de novo: os outros lugares recebem `key.requested` e um deles repassa por `/keys`. O servidor não guarda nada.
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `POST /v1/community/meetings/{code}/keys/request`
    #[inline]
    pub fn request_key(&self, code: &str, body: &MeetSeatBody) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::POST,
            "/v1/community/meetings/{code}/keys/request",
            &[&code],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/community/meetings/{code}/connections/{connection_id}/quality` - o teto de qualidade de uma assinatura de vídeo.
    ///
    /// É um teto, não um pedido exato: o nó escolhe a camada até ele conforme a
    /// rede, e a troca efetiva não gera aviso no stream da reunião.
    ///
    /// - `code`: O código do link da reunião
    /// - `connection_id`: A conexão de mídia
    ///
    /// Rota: `POST /v1/community/meetings/{code}/connections/{connection_id}/quality`
    #[inline]
    pub fn request_quality(
        &self,
        code: &str,
        connection_id: &str,
        body: &MeetQualityBody,
    ) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::POST,
            "/v1/community/meetings/{code}/connections/{connection_id}/quality",
            &[&code, &connection_id],
        );
        call.set_json(body);
        call
    }

    /// `DELETE /v1/community/meet/hosts/{id}` - revoga o nó do computador.
    ///
    /// O app pede ao parar o nó ou ao sair da conta. O token cai na hora e as
    /// reuniões que estavam no nó migram inteiras para a plataforma.
    ///
    /// - `id`: O host_id
    ///
    /// Rota: `DELETE /v1/community/meet/hosts/{id}`
    #[inline]
    pub fn revoke_host(&self, id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/community/meet/hosts/{id}",
            &[&id],
        )
    }

    /// `POST /v1/community/meetings/{code}/chat/messages` - escreve no chat da sala (idempotente por `client_id`).
    ///
    /// Texto na linha principal, sem thread, menção nem anexo. O `client_id` torna o envio idempotente: repetido, devolve a mesma mensagem com 200 em vez de 201.
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `POST /v1/community/meetings/{code}/chat/messages`
    #[inline]
    pub fn send_meeting_chat_message(
        &self,
        code: &str,
        body: &MeetingChatSendBody,
    ) -> Call<ChatMessageDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/meetings/{code}/chat/messages",
            &[&code],
        );
        call.set_json(body);
        call
    }

    /// `PUT /v1/community/meetings/{code}/audio-lock` - trava ou destrava o áudio.
    ///
    /// Travado, quem não organiza nem apresenta recebe 409 `audio_locked` ao
    /// publicar ou retomar o microfone.
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `PUT /v1/community/meetings/{code}/audio-lock`
    #[inline]
    pub fn set_audio_lock(&self, code: &str, body: &MeetAudioLockBody) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::PUT,
            "/v1/community/meetings/{code}/audio-lock",
            &[&code],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/community/meetings/{code}/connections/{connection_id}/pause` - pausa ou retoma.
    ///
    /// Uma faixa própria (microfone mudo, câmera desligada) ou uma assinatura
    /// própria (parar de receber um vídeo fora da tela).
    ///
    /// - `code`: O código do link da reunião
    /// - `connection_id`: A conexão de mídia
    ///
    /// Rota: `POST /v1/community/meetings/{code}/connections/{connection_id}/pause`
    #[inline]
    pub fn set_paused(&self, code: &str, connection_id: &str, body: &MeetPauseBody) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::POST,
            "/v1/community/meetings/{code}/connections/{connection_id}/pause",
            &[&code, &connection_id],
        );
        call.set_json(body);
        call
    }

    /// `PUT /v1/community/meetings/{code}/participants/{participant_id}/presenter` - faz ou desfaz apresentador.
    ///
    /// Desfeito com `who_presents = presenters`, a tela dele se encerra; com o
    /// áudio travado, o microfone pausa.
    ///
    /// - `code`: O código do link da reunião
    /// - `participant_id`: Qualquer lugar vivo da pessoa
    ///
    /// Rota: `PUT /v1/community/meetings/{code}/participants/{participant_id}/presenter`
    #[inline]
    pub fn set_presenter(
        &self,
        code: &str,
        participant_id: &str,
        body: &MeetPresenterBody,
    ) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::PUT,
            "/v1/community/meetings/{code}/participants/{participant_id}/presenter",
            &[&code, &participant_id],
        );
        call.set_json(body);
        call
    }

    /// `PUT /v1/community/meetings/{code}/spotlight` - o destaque para todos.
    ///
    /// Até 4 lugares, na ordem; vazio tira o destaque. Quem sai do destaque ao
    /// sair da sala sai também da lista.
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `PUT /v1/community/meetings/{code}/spotlight`
    #[inline]
    pub fn set_spotlight(&self, code: &str, body: &MeetSpotlightBody) -> Call<()> {
        let mut call = Call::empty(
            &self.0,
            Method::PUT,
            "/v1/community/meetings/{code}/spotlight",
            &[&code],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/community/chat/conversations/{id}/meeting` - Reunir agora.
    ///
    /// Abre a reunião instantânea da conversa (ou devolve a aberta) e toca para
    /// quem participa. Quem participa da conversa entra direto; a reunião fecha
    /// quando a sala acaba.
    ///
    /// - `id`: A conversa
    ///
    /// Rota: `POST /v1/community/chat/conversations/{id}/meeting`
    #[inline]
    pub fn start_chat_meeting(&self, id: &str) -> Call<Meeting> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/community/chat/conversations/{id}/meeting",
            &[&id],
        )
    }

    /// `POST /v1/community/meetings/{code}/recordings` - começa a gravar.
    ///
    /// Quem modera grava pelo próprio lugar vivo; uma gravação por vez na
    /// sessão. A sala é avisada antes de o gravador ligar, e a gravação para
    /// sozinha quando esse lugar sai ou a sessão acaba.
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `POST /v1/community/meetings/{code}/recordings`
    #[inline]
    pub fn start_recording(
        &self,
        code: &str,
        body: &MeetStartRecordingBody,
    ) -> Call<MeetRecording> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/meetings/{code}/recordings",
            &[&code],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/community/meetings/{code}/recordings/{recording_id}/stop` - para a gravação.
    ///
    /// Quem gravou ou quem gere a reunião. As partes que ainda faltam sobem até
    /// 30 minutos depois de parar.
    ///
    /// - `code`: O código do link da reunião
    /// - `recording_id`: Id da gravação
    ///
    /// Rota: `POST /v1/community/meetings/{code}/recordings/{recording_id}/stop`
    #[inline]
    pub fn stop_recording(&self, code: &str, recording_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::POST,
            "/v1/community/meetings/{code}/recordings/{recording_id}/stop",
            &[&code, &recording_id],
        )
    }

    /// `GET /v1/community/meetings/{code}/stream` - os avisos da reunião, em SSE.
    ///
    /// Server-Sent Events com os avisos da sessão em que quem pede está: evento
    /// `meet`, `id` com a sequência do stream e `data` com `kind` e os ids.
    /// Keep-alive a cada 25 s. Ao reconectar, o cliente relê a lista de
    /// participantes.
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `GET /v1/community/meetings/{code}/stream`
    #[inline]
    pub fn stream(&self, code: &str) -> ops::MeetingsStream {
        ops::MeetingsStream(Call::raw(
            &self.0,
            Method::GET,
            "/v1/community/meetings/{code}/stream",
            &[&code],
        ))
    }

    /// `POST /v1/community/meetings/{code}/connections/{connection_id}/subscriptions` - assina faixas em lote.
    ///
    /// Até 50 por pedido. Devolve a oferta que o navegador aplica e confirma por
    /// `negotiate`; só então a mídia corre.
    ///
    /// - `code`: O código do link da reunião
    /// - `connection_id`: A conexão de mídia
    ///
    /// Rota: `POST /v1/community/meetings/{code}/connections/{connection_id}/subscriptions`
    #[inline]
    pub fn subscribe(
        &self,
        code: &str,
        connection_id: &str,
        body: &MeetSubscribeBody,
    ) -> Call<MeetSubscribed> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/meetings/{code}/connections/{connection_id}/subscriptions",
            &[&code, &connection_id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/community/meetings/{code}/recordings/{recording_id}/summary` - resume.
    ///
    /// O assistente do `ia` lê a transcrição com quem falou e devolve
    /// o resumo e as tarefas, no idioma pedido.
    ///
    /// - `code`: O código do link da reunião
    /// - `recording_id`: Id da gravação
    ///
    /// Rota: `POST /v1/community/meetings/{code}/recordings/{recording_id}/summary`
    #[inline]
    pub fn summarize(
        &self,
        code: &str,
        recording_id: &str,
        body: &MeetSummarizeBody,
    ) -> Call<MeetRecordingSummary> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/meetings/{code}/recordings/{recording_id}/summary",
            &[&code, &recording_id],
        );
        call.set_json(body);
        call
    }

    /// `DELETE /v1/community/meetings/{code}/connections/{connection_id}/tracks/{track_id}` - retira uma faixa própria.
    ///
    /// O pedido ao nó segue pela fila do serviço; quem recebia a faixa vê
    /// `track.unpublished` no stream. Repetir (a faixa já acabou) é sucesso.
    ///
    /// - `code`: O código do link da reunião
    /// - `connection_id`: A conexão de mídia
    /// - `track_id`: A faixa própria
    ///
    /// Rota: `DELETE /v1/community/meetings/{code}/connections/{connection_id}/tracks/{track_id}`
    #[inline]
    pub fn unpublish(&self, code: &str, connection_id: &str, track_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/community/meetings/{code}/connections/{connection_id}/tracks/{track_id}",
            &[&code, &connection_id, &track_id],
        )
    }

    /// `POST /v1/community/meetings/{code}/connections/{connection_id}/unsubscribe` - encerra assinaturas próprias.
    ///
    /// O nó pode devolver uma oferta nova (envelope opaco) para o navegador
    /// responder pelo `negotiate`; sem mudança de mídia, a resposta vem sem ela.
    ///
    /// - `code`: O código do link da reunião
    /// - `connection_id`: A conexão de mídia
    ///
    /// Rota: `POST /v1/community/meetings/{code}/connections/{connection_id}/unsubscribe`
    #[inline]
    pub fn unsubscribe(
        &self,
        code: &str,
        connection_id: &str,
        body: &MeetUnsubscribeBody,
    ) -> Call<MeetReply> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/meetings/{code}/connections/{connection_id}/unsubscribe",
            &[&code, &connection_id],
        );
        call.set_json(body);
        call
    }

    /// `PATCH /v1/community/meetings/{code}` - política de entrada e coorganizadores.
    ///
    /// Muda quem entra direto e a lista de coorganizadores. Organizador,
    /// coorganizador ou quem administra as reuniões da organização.
    ///
    /// - `code`: O código do link da reunião
    ///
    /// Rota: `PATCH /v1/community/meetings/{code}`
    #[inline]
    pub fn update_meeting(&self, code: &str, body: &MeetingPatch) -> Call<Meeting> {
        let mut call = Call::json(
            &self.0,
            Method::PATCH,
            "/v1/community/meetings/{code}",
            &[&code],
        );
        call.set_json(body);
        call
    }

    /// `PUT /v1/community/meeting-defaults` - grava o padrão da organização.
    ///
    /// As reuniões que já existem não mudam; o prazo de guarda da gravação vale
    /// para todas as gravações da organização.
    ///
    /// Rota: `PUT /v1/community/meeting-defaults`
    #[inline]
    pub fn update_meeting_defaults(&self, body: &MeetingDefaultsBody) -> Call<MeetingDefaults> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/community/meeting-defaults", &[]);
        call.set_json(body);
        call
    }

    /// `PUT /v1/community/meetings/{code}/recordings/{recording_id}/parts/{track}/{seq}` - sobe uma parte, em fluxo até o Files.
    ///
    /// Só quem gravou, enquanto grava e até 30 minutos depois de parar. Vídeo
    /// de até 10 minutos, áudio de 1 minuto com a linha do tempo de quem falou.
    /// Repetir a mesma posição é sucesso e devolve a parte que já estava.
    ///
    /// - `code`: O código do link da reunião
    /// - `recording_id`: Id da gravação
    /// - `track`: video ou audio
    /// - `seq`: A posição na trilha, a partir de 0
    ///
    /// Rota: `PUT /v1/community/meetings/{code}/recordings/{recording_id}/parts/{track}/{seq}`
    #[inline]
    pub fn upload_part(
        &self,
        code: &str,
        recording_id: &str,
        track: CommunityMeetRecordingTrack,
        seq: i32,
        meta: &MeetRecordingPartMeta,
        file: FilePart,
    ) -> Call<MeetRecordingPart> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/community/meetings/{code}/recordings/{recording_id}/parts/{track}/{seq}",
            &[&code, &recording_id, &track, &seq],
        );
        call.set_multipart(Some(meta), file);
        call
    }
}

/// Rotas de `community.public`. Acesso: `fz.community().public()`.
#[derive(Debug, Clone)]
pub struct Public(pub(crate) Ferrazio);

impl Public {
    /// `GET /v1/community/public/invite/ics` - o `.ics` do convite, para pôr na agenda do convidado.
    ///
    /// Sem sessão, com o token no cabeçalho `X-Community-Invite-Token`. Sai
    /// `METHOD:REQUEST`, ou `CANCEL` com o evento cancelado, só com o próprio
    /// convidado na lista de participantes.
    ///
    /// Rota: `GET /v1/community/public/invite/ics` (pública)
    #[inline]
    pub fn download_public_invite_ics(&self, x_community_invite_token: &str) -> Call<RawResponse> {
        let mut call =
            Call::raw(&self.0, Method::GET, "/v1/community/public/invite/ics", &[]).public();
        call.set_header("x-community-invite-token", x_community_invite_token);
        call
    }

    /// `GET /v1/community/public/invite` - o convite pelo token do cabeçalho.
    ///
    /// Sem sessão: quem prova o direito é o token do link do e-mail, mandado no
    /// cabeçalho `X-Community-Invite-Token` e nunca no caminho nem na query. Todo
    /// desfecho negativo é `404`.
    ///
    /// Rota: `GET /v1/community/public/invite` (pública)
    #[inline]
    pub fn get_public_invite(&self, x_community_invite_token: &str) -> Call<CommunityPublicInvite> {
        let mut call =
            Call::json(&self.0, Method::GET, "/v1/community/public/invite", &[]).public();
        call.set_header("x-community-invite-token", x_community_invite_token);
        call
    }

    /// `GET /v1/community/public/feeds/{token}` - a assinatura do calendário.
    ///
    /// O token vai no caminho porque o Google e o Outlook só buscam uma URL. É
    /// segredo de 256 bits, guardado só em hash, girável e revogável pelo dono.
    ///
    /// - `token`: Token da assinatura (com ou sem o.ics no fim)
    ///
    /// Rota: `GET /v1/community/public/feeds/{token}` (pública)
    #[inline]
    pub fn read_calendar_feed(&self, token: &str) -> Call<RawResponse> {
        Call::raw(
            &self.0,
            Method::GET,
            "/v1/community/public/feeds/{token}",
            &[&token],
        )
        .public()
    }

    /// `POST /v1/community/public/invite/respond` - a resposta do convidado de fora.
    ///
    /// Sem sessão: o token do link do e-mail vem no cabeçalho
    /// `X-Community-Invite-Token`. Aceita `accepted`, `tentative` ou `declined`;
    /// evento cancelado responde 409 `invite_canceled` e token ruim, 404 opaco.
    ///
    /// Rota: `POST /v1/community/public/invite/respond` (pública)
    #[inline]
    pub fn respond_public_invite(
        &self,
        body: &CommunityPublicRespondBody,
        x_community_invite_token: &str,
    ) -> Call<CommunityPublicInvite> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/community/public/invite/respond",
            &[],
        )
        .public();
        call.set_json(body);
        call.set_header("x-community-invite-token", x_community_invite_token);
        call
    }
}

/// Rotas de `community.settings`. Acesso: `fz.community().settings()`.
#[derive(Debug, Clone)]
pub struct Settings(pub(crate) Ferrazio);

impl Settings {
    /// `GET /v1/community/settings` - a política de convidados.
    ///
    /// Diz quem pode ser convidado para um evento da organização: só membros
    /// (`internal_only`), membros e pessoas do cadastro (`members_and_persons`) ou
    /// qualquer e-mail (`anyone`), opcionalmente limitado a uma lista de domínios.
    ///
    /// Rota: `GET /v1/community/settings`
    #[inline]
    pub fn get_settings(&self) -> Call<CommunitySettings> {
        Call::json(&self.0, Method::GET, "/v1/community/settings", &[])
    }

    /// `PUT /v1/community/settings` - grava a política de convidados
    /// (`community.settings.manage`).
    ///
    /// Com `anyone`, uma lista de domínios não vazia limita os e-mails aceitos a
    /// esses domínios.
    ///
    /// Rota: `PUT /v1/community/settings`
    #[inline]
    pub fn put_settings(&self, body: &CommunitySettingsBody) -> Call<CommunitySettings> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/community/settings", &[]);
        call.set_json(body);
        call
    }
}
