// Gerado por scripts/generate.ts. Não edite.

use crate::harness::{self, Contract};

#[test]
fn types() {
    let mut t = Contract::shapes();
    t.shape::<ferrazio::community::ChatAssist>("ChatAssist");
    t.shape::<ferrazio::community::ChatAssistAskBody>("ChatAssistAskBody");
    t.shape::<ferrazio::community::ChatAssistCitation>("ChatAssistCitation");
    t.shape::<ferrazio::community::ChatAssistRewriteBody>("ChatAssistRewriteBody");
    t.shape::<ferrazio::community::ChatAssistScopeBody>("ChatAssistScopeBody");
    t.shape::<ferrazio::community::ChatAssistSearchBody>("ChatAssistSearchBody");
    t.shape::<ferrazio::community::ChatAssistTone>("ChatAssistTone");
    t.shape::<ferrazio::community::ChatAttachmentDto>("ChatAttachmentDto");
    t.shape::<ferrazio::community::ChatBroadcastBody>("ChatBroadcastBody");
    t.shape::<ferrazio::community::ChatBroadcastStats>("ChatBroadcastStats");
    t.shape::<ferrazio::community::ChatChannelBody>("ChatChannelBody");
    t.shape::<ferrazio::community::ChatConversationDetail>("ChatConversationDetail");
    t.shape::<ferrazio::community::ChatConversationLabel>("ChatConversationLabel");
    t.shape::<ferrazio::community::ChatConversationPage>("ChatConversationPage");
    t.shape::<ferrazio::community::ChatConversationPatch>("ChatConversationPatch");
    t.shape::<ferrazio::community::ChatConversationSummary>("ChatConversationSummary");
    t.shape::<ferrazio::community::ChatDirectBody>("ChatDirectBody");
    t.shape::<ferrazio::community::ChatEditBody>("ChatEditBody");
    t.shape::<ferrazio::community::ChatGroupBody>("ChatGroupBody");
    t.shape::<ferrazio::community::ChatLastMessageDto>("ChatLastMessageDto");
    t.shape::<ferrazio::community::ChatLinkPreviewDto>("ChatLinkPreviewDto");
    t.shape::<ferrazio::community::ChatMemberDto>("ChatMemberDto");
    t.shape::<ferrazio::community::ChatMembersBody>("ChatMembersBody");
    t.shape::<ferrazio::community::ChatMembersDto>("ChatMembersDto");
    t.shape::<ferrazio::community::ChatMessageDto>("ChatMessageDto");
    t.shape::<ferrazio::community::ChatMessagePage>("ChatMessagePage");
    t.shape::<ferrazio::community::ChatMessageQuote>("ChatMessageQuote");
    t.shape::<ferrazio::community::ChatMuteBody>("ChatMuteBody");
    t.shape::<ferrazio::community::ChatPinned>("ChatPinned");
    t.shape::<ferrazio::community::ChatPinnedPage>("ChatPinnedPage");
    t.shape::<ferrazio::community::ChatPlaceChannelsBody>("ChatPlaceChannelsBody");
    t.shape::<ferrazio::community::ChatPresence>("ChatPresence");
    t.shape::<ferrazio::community::ChatPresenceBody>("ChatPresenceBody");
    t.shape::<ferrazio::community::ChatPresenceList>("ChatPresenceList");
    t.shape::<ferrazio::community::ChatReaction>("ChatReaction");
    t.shape::<ferrazio::community::ChatReactor>("ChatReactor");
    t.shape::<ferrazio::community::ChatReactorPage>("ChatReactorPage");
    t.shape::<ferrazio::community::ChatReadBody>("ChatReadBody");
    t.shape::<ferrazio::community::ChatRepliesPage>("ChatRepliesPage");
    t.shape::<ferrazio::community::ChatSaved>("ChatSaved");
    t.shape::<ferrazio::community::ChatSavedPage>("ChatSavedPage");
    t.shape::<ferrazio::community::ChatScheduleBody>("ChatScheduleBody");
    t.shape::<ferrazio::community::ChatScheduled>("ChatScheduled");
    t.shape::<ferrazio::community::ChatScheduledPage>("ChatScheduledPage");
    t.shape::<ferrazio::community::ChatScheduledPatchBody>("ChatScheduledPatchBody");
    t.shape::<ferrazio::community::ChatSearchHit>("ChatSearchHit");
    t.shape::<ferrazio::community::ChatSearchPage>("ChatSearchPage");
    t.shape::<ferrazio::community::ChatSection>("ChatSection");
    t.shape::<ferrazio::community::ChatSectionBody>("ChatSectionBody");
    t.shape::<ferrazio::community::ChatSectionList>("ChatSectionList");
    t.shape::<ferrazio::community::ChatSectionOrderBody>("ChatSectionOrderBody");
    t.shape::<ferrazio::community::ChatSendBody>("ChatSendBody");
    t.shape::<ferrazio::community::ChatThread>("ChatThread");
    t.shape::<ferrazio::community::ChatThreadPage>("ChatThreadPage");
    t.shape::<ferrazio::community::ChatTypingBody>("ChatTypingBody");
    t.shape::<ferrazio::community::ChatUserDto>("ChatUserDto");
    t.shape::<ferrazio::community::CommunityAttendee>("CommunityAttendee");
    t.shape::<ferrazio::community::CommunityAttendeeBody>("CommunityAttendeeBody");
    t.shape::<ferrazio::community::CommunityAttendeeKind>("CommunityAttendeeKind");
    t.shape::<ferrazio::community::CommunityAttendeeResponse>("CommunityAttendeeResponse");
    t.shape::<ferrazio::community::CommunityAudience>("CommunityAudience");
    t.shape::<ferrazio::community::CommunityAudienceList>("CommunityAudienceList");
    t.shape::<ferrazio::community::CommunityCalendar>("CommunityCalendar");
    t.shape::<ferrazio::community::CommunityCalendarAccess>("CommunityCalendarAccess");
    t.shape::<ferrazio::community::CommunityCalendarBody>("CommunityCalendarBody");
    t.shape::<ferrazio::community::CommunityCalendarFeed>("CommunityCalendarFeed");
    t.shape::<ferrazio::community::CommunityCalendarGrant>("CommunityCalendarGrant");
    t.shape::<ferrazio::community::CommunityCalendarList>("CommunityCalendarList");
    t.shape::<ferrazio::community::CommunityCalendarSharing>("CommunityCalendarSharing");
    t.shape::<ferrazio::community::CommunityCalendarView>("CommunityCalendarView");
    t.shape::<ferrazio::community::CommunityChatDeclaredPresence>("CommunityChatDeclaredPresence");
    t.shape::<ferrazio::community::CommunityChatKind>("CommunityChatKind");
    t.shape::<ferrazio::community::CommunityChatPresence>("CommunityChatPresence");
    t.shape::<ferrazio::community::CommunityChatRole>("CommunityChatRole");
    t.shape::<ferrazio::community::CommunityChatScheduledStatus>("CommunityChatScheduledStatus");
    t.shape::<ferrazio::community::CommunityChatVisibility>("CommunityChatVisibility");
    t.shape::<ferrazio::community::CommunityCollectiveMember>("CommunityCollectiveMember");
    t.shape::<ferrazio::community::CommunityCreateEventBody>("CommunityCreateEventBody");
    t.shape::<ferrazio::community::CommunityDateOverride>("CommunityDateOverride");
    t.shape::<ferrazio::community::CommunityEditScope>("CommunityEditScope");
    t.shape::<ferrazio::community::CommunityEvent>("CommunityEvent");
    t.shape::<ferrazio::community::CommunityEventDraft>("CommunityEventDraft");
    t.shape::<ferrazio::community::CommunityEventSearchPage>("CommunityEventSearchPage");
    t.shape::<ferrazio::community::CommunityEventStatus>("CommunityEventStatus");
    t.shape::<ferrazio::community::CommunityEventTransparency>("CommunityEventTransparency");
    t.shape::<ferrazio::community::CommunityEventVisibility>("CommunityEventVisibility");
    t.shape::<ferrazio::community::CommunityFreeBusy>("CommunityFreeBusy");
    t.shape::<ferrazio::community::CommunityGrantSubject>("CommunityGrantSubject");
    t.shape::<ferrazio::community::CommunityImportError>("CommunityImportError");
    t.shape::<ferrazio::community::CommunityImportMode>("CommunityImportMode");
    t.shape::<ferrazio::community::CommunityImportReport>("CommunityImportReport");
    t.shape::<ferrazio::community::CommunityInterval>("CommunityInterval");
    t.shape::<ferrazio::community::CommunityInviteePolicy>("CommunityInviteePolicy");
    t.shape::<ferrazio::community::CommunityMailAuthKind>("CommunityMailAuthKind");
    t.shape::<ferrazio::community::CommunityMailFolderRole>("CommunityMailFolderRole");
    t.shape::<ferrazio::community::CommunityMailOAuthProvider>("CommunityMailOAuthProvider");
    t.shape::<ferrazio::community::CommunityMailOutgoingStatus>("CommunityMailOutgoingStatus");
    t.shape::<ferrazio::community::CommunityMailPriority>("CommunityMailPriority");
    t.shape::<ferrazio::community::CommunityMailSendStatus>("CommunityMailSendStatus");
    t.shape::<ferrazio::community::CommunityMailTls>("CommunityMailTls");
    t.shape::<ferrazio::community::CommunityMailboxKind>("CommunityMailboxKind");
    t.shape::<ferrazio::community::CommunityMailboxStatus>("CommunityMailboxStatus");
    t.shape::<ferrazio::community::CommunityMeetApprovalPolicy>("CommunityMeetApprovalPolicy");
    t.shape::<ferrazio::community::CommunityMeetAskKind>("CommunityMeetAskKind");
    t.shape::<ferrazio::community::CommunityMeetClosedReason>("CommunityMeetClosedReason");
    t.shape::<ferrazio::community::CommunityMeetDeviceMode>("CommunityMeetDeviceMode");
    t.shape::<ferrazio::community::CommunityMeetEngine>("CommunityMeetEngine");
    t.shape::<ferrazio::community::CommunityMeetEntry>("CommunityMeetEntry");
    t.shape::<ferrazio::community::CommunityMeetLobbyBypass>("CommunityMeetLobbyBypass");
    t.shape::<ferrazio::community::CommunityMeetLobbyKind>("CommunityMeetLobbyKind");
    t.shape::<ferrazio::community::CommunityMeetLobbyState>("CommunityMeetLobbyState");
    t.shape::<ferrazio::community::CommunityMeetParticipantState>("CommunityMeetParticipantState");
    t.shape::<ferrazio::community::CommunityMeetQuality>("CommunityMeetQuality");
    t.shape::<ferrazio::community::CommunityMeetReaction>("CommunityMeetReaction");
    t.shape::<ferrazio::community::CommunityMeetRecordingStop>("CommunityMeetRecordingStop");
    t.shape::<ferrazio::community::CommunityMeetRecordingTrack>("CommunityMeetRecordingTrack");
    t.shape::<ferrazio::community::CommunityMeetRole>("CommunityMeetRole");
    t.shape::<ferrazio::community::CommunityMeetSkipReason>("CommunityMeetSkipReason");
    t.shape::<ferrazio::community::CommunityMeetStatus>("CommunityMeetStatus");
    t.shape::<ferrazio::community::CommunityMeetTrackSource>("CommunityMeetTrackSource");
    t.shape::<ferrazio::community::CommunityMeetTranscriptStatus>("CommunityMeetTranscriptStatus");
    t.shape::<ferrazio::community::CommunityMeetWhoPresents>("CommunityMeetWhoPresents");
    t.shape::<ferrazio::community::CommunityMemberFreeBusy>("CommunityMemberFreeBusy");
    t.shape::<ferrazio::community::CommunityOccurrence>("CommunityOccurrence");
    t.shape::<ferrazio::community::CommunityOccurrenceList>("CommunityOccurrenceList");
    t.shape::<ferrazio::community::CommunityPreferences>("CommunityPreferences");
    t.shape::<ferrazio::community::CommunityPublicInvite>("CommunityPublicInvite");
    t.shape::<ferrazio::community::CommunityPublicRespondBody>("CommunityPublicRespondBody");
    t.shape::<ferrazio::community::CommunityRespondBody>("CommunityRespondBody");
    t.shape::<ferrazio::community::CommunitySchedule>("CommunitySchedule");
    t.shape::<ferrazio::community::CommunityScheduleBody>("CommunityScheduleBody");
    t.shape::<ferrazio::community::CommunityScheduleList>("CommunityScheduleList");
    t.shape::<ferrazio::community::CommunitySettings>("CommunitySettings");
    t.shape::<ferrazio::community::CommunitySettingsBody>("CommunitySettingsBody");
    t.shape::<ferrazio::community::CommunitySettingsSource>("CommunitySettingsSource");
    t.shape::<ferrazio::community::CommunityTimeRange>("CommunityTimeRange");
    t.shape::<ferrazio::community::CommunityTrash>("CommunityTrash");
    t.shape::<ferrazio::community::CommunityTrashedCalendar>("CommunityTrashedCalendar");
    t.shape::<ferrazio::community::CommunityTrashedEvent>("CommunityTrashedEvent");
    t.shape::<ferrazio::community::CommunityUpdateEventBody>("CommunityUpdateEventBody");
    t.shape::<ferrazio::community::CommunityWeeklyWindow>("CommunityWeeklyWindow");
    t.shape::<ferrazio::community::ConnectMailboxBody>("ConnectMailboxBody");
    t.shape::<ferrazio::community::CreateMailFolderBody>("CreateMailFolderBody");
    t.shape::<ferrazio::community::CreateMailOutgoingBody>("CreateMailOutgoingBody");
    t.shape::<ferrazio::community::DeleteMailFolderDto>("DeleteMailFolderDto");
    t.shape::<ferrazio::community::DeleteMailboxResultDto>("DeleteMailboxResultDto");
    t.shape::<ferrazio::community::FinishMailOAuthBody>("FinishMailOAuthBody");
    t.shape::<ferrazio::community::FinishMailOAuthDto>("FinishMailOAuthDto");
    t.shape::<ferrazio::community::MailAddressHitDto>("MailAddressHitDto");
    t.shape::<ferrazio::community::MailAttachmentDto>("MailAttachmentDto");
    t.shape::<ferrazio::community::MailByAddressDto>("MailByAddressDto");
    t.shape::<ferrazio::community::MailCheckDto>("MailCheckDto");
    t.shape::<ferrazio::community::MailDraftContentDto>("MailDraftContentDto");
    t.shape::<ferrazio::community::MailFolderDto>("MailFolderDto");
    t.shape::<ferrazio::community::MailFolderListDto>("MailFolderListDto");
    t.shape::<ferrazio::community::MailMessageDto>("MailMessageDto");
    t.shape::<ferrazio::community::MailMessageHeaderDto>("MailMessageHeaderDto");
    t.shape::<ferrazio::community::MailMessagesPageDto>("MailMessagesPageDto");
    t.shape::<ferrazio::community::MailOutgoingDto>("MailOutgoingDto");
    t.shape::<ferrazio::community::MailOutgoingFileDto>("MailOutgoingFileDto");
    t.shape::<ferrazio::community::MailOutgoingListDto>("MailOutgoingListDto");
    t.shape::<ferrazio::community::MailOutgoingRemovedDto>("MailOutgoingRemovedDto");
    t.shape::<ferrazio::community::MailSearchDto>("MailSearchDto");
    t.shape::<ferrazio::community::MailSendDto>("MailSendDto");
    t.shape::<ferrazio::community::MailServerDto>("MailServerDto");
    t.shape::<ferrazio::community::MailboxDto>("MailboxDto");
    t.shape::<ferrazio::community::MailboxListDto>("MailboxListDto");
    t.shape::<ferrazio::community::MailboxSettingsBody>("MailboxSettingsBody");
    t.shape::<ferrazio::community::MailboxTestDto>("MailboxTestDto");
    t.shape::<ferrazio::community::MeetAskBody>("MeetAskBody");
    t.shape::<ferrazio::community::MeetAudioLockBody>("MeetAudioLockBody");
    t.shape::<ferrazio::community::MeetConnection>("MeetConnection");
    t.shape::<ferrazio::community::MeetConnectionBody>("MeetConnectionBody");
    t.shape::<ferrazio::community::MeetDevice>("MeetDevice");
    t.shape::<ferrazio::community::MeetEnvelope>("MeetEnvelope");
    t.shape::<ferrazio::community::MeetGuestAskBody>("MeetGuestAskBody");
    t.shape::<ferrazio::community::MeetHandBody>("MeetHandBody");
    t.shape::<ferrazio::community::MeetHeartbeatBody>("MeetHeartbeatBody");
    t.shape::<ferrazio::community::MeetHost>("MeetHost");
    t.shape::<ferrazio::community::MeetHostCommand>("MeetHostCommand");
    t.shape::<ferrazio::community::MeetHostCommands>("MeetHostCommands");
    t.shape::<ferrazio::community::MeetHostCommandsBody>("MeetHostCommandsBody");
    t.shape::<ferrazio::community::MeetHostRefusal>("MeetHostRefusal");
    t.shape::<ferrazio::community::MeetHostRegisterBody>("MeetHostRegisterBody");
    t.shape::<ferrazio::community::MeetHostReplyBody>("MeetHostReplyBody");
    t.shape::<ferrazio::community::MeetIceServer>("MeetIceServer");
    t.shape::<ferrazio::community::MeetIceServers>("MeetIceServers");
    t.shape::<ferrazio::community::MeetJoin>("MeetJoin");
    t.shape::<ferrazio::community::MeetJoinBody>("MeetJoinBody");
    t.shape::<ferrazio::community::MeetKeyEnvelope>("MeetKeyEnvelope");
    t.shape::<ferrazio::community::MeetKeysBody>("MeetKeysBody");
    t.shape::<ferrazio::community::MeetLayerBody>("MeetLayerBody");
    t.shape::<ferrazio::community::MeetLobbyAdmitted>("MeetLobbyAdmitted");
    t.shape::<ferrazio::community::MeetLobbyAsk>("MeetLobbyAsk");
    t.shape::<ferrazio::community::MeetLobbyEntry>("MeetLobbyEntry");
    t.shape::<ferrazio::community::MeetLobbyList>("MeetLobbyList");
    t.shape::<ferrazio::community::MeetMuteAllBody>("MeetMuteAllBody");
    t.shape::<ferrazio::community::MeetMuteBody>("MeetMuteBody");
    t.shape::<ferrazio::community::MeetMutedAll>("MeetMutedAll");
    t.shape::<ferrazio::community::MeetNegotiateBody>("MeetNegotiateBody");
    t.shape::<ferrazio::community::MeetParticipant>("MeetParticipant");
    t.shape::<ferrazio::community::MeetParticipantList>("MeetParticipantList");
    t.shape::<ferrazio::community::MeetPauseBody>("MeetPauseBody");
    t.shape::<ferrazio::community::MeetPostSummaryBody>("MeetPostSummaryBody");
    t.shape::<ferrazio::community::MeetPowChallenge>("MeetPowChallenge");
    t.shape::<ferrazio::community::MeetPresenterBody>("MeetPresenterBody");
    t.shape::<ferrazio::community::MeetPublishBody>("MeetPublishBody");
    t.shape::<ferrazio::community::MeetPublished>("MeetPublished");
    t.shape::<ferrazio::community::MeetQualityBody>("MeetQualityBody");
    t.shape::<ferrazio::community::MeetReactionBody>("MeetReactionBody");
    t.shape::<ferrazio::community::MeetRecording>("MeetRecording");
    t.shape::<ferrazio::community::MeetRecordingDetail>("MeetRecordingDetail");
    t.shape::<ferrazio::community::MeetRecordingPage>("MeetRecordingPage");
    t.shape::<ferrazio::community::MeetRecordingPart>("MeetRecordingPart");
    t.shape::<ferrazio::community::MeetRecordingPartMeta>("MeetRecordingPartMeta");
    t.shape::<ferrazio::community::MeetRecordingSummary>("MeetRecordingSummary");
    t.shape::<ferrazio::community::MeetReply>("MeetReply");
    t.shape::<ferrazio::community::MeetSeatBody>("MeetSeatBody");
    t.shape::<ferrazio::community::MeetSkippedTrack>("MeetSkippedTrack");
    t.shape::<ferrazio::community::MeetSpeakerSpan>("MeetSpeakerSpan");
    t.shape::<ferrazio::community::MeetSpotlightBody>("MeetSpotlightBody");
    t.shape::<ferrazio::community::MeetStartRecordingBody>("MeetStartRecordingBody");
    t.shape::<ferrazio::community::MeetSubscribeBody>("MeetSubscribeBody");
    t.shape::<ferrazio::community::MeetSubscribed>("MeetSubscribed");
    t.shape::<ferrazio::community::MeetSubscription>("MeetSubscription");
    t.shape::<ferrazio::community::MeetSummarizeBody>("MeetSummarizeBody");
    t.shape::<ferrazio::community::MeetTodo>("MeetTodo");
    t.shape::<ferrazio::community::MeetTrack>("MeetTrack");
    t.shape::<ferrazio::community::MeetTranscriptChunk>("MeetTranscriptChunk");
    t.shape::<ferrazio::community::MeetTranscriptLine>("MeetTranscriptLine");
    t.shape::<ferrazio::community::MeetTranscriptPage>("MeetTranscriptPage");
    t.shape::<ferrazio::community::MeetTranscriptProgress>("MeetTranscriptProgress");
    t.shape::<ferrazio::community::MeetUnsubscribeBody>("MeetUnsubscribeBody");
    t.shape::<ferrazio::community::Meeting>("Meeting");
    t.shape::<ferrazio::community::MeetingChat>("MeetingChat");
    t.shape::<ferrazio::community::MeetingChatSendBody>("MeetingChatSendBody");
    t.shape::<ferrazio::community::MeetingDefaults>("MeetingDefaults");
    t.shape::<ferrazio::community::MeetingDefaultsBody>("MeetingDefaultsBody");
    t.shape::<ferrazio::community::MeetingDetail>("MeetingDetail");
    t.shape::<ferrazio::community::MeetingPatch>("MeetingPatch");
    t.shape::<ferrazio::community::MoveMailMessageBody>("MoveMailMessageBody");
    t.shape::<ferrazio::community::MoveMailMessageDto>("MoveMailMessageDto");
    t.shape::<ferrazio::community::PublicMeeting>("PublicMeeting");
    t.shape::<ferrazio::community::RenameMailFolderBody>("RenameMailFolderBody");
    t.shape::<ferrazio::community::ScheduleMailOutgoingBody>("ScheduleMailOutgoingBody");
    t.shape::<ferrazio::community::SendMailBody>("SendMailBody");
    t.shape::<ferrazio::community::StartMailOAuthBody>("StartMailOAuthBody");
    t.shape::<ferrazio::community::StartMailOAuthDto>("StartMailOAuthDto");
    t.shape::<ferrazio::community::TestMailboxBody>("TestMailboxBody");
    t.shape::<ferrazio::community::UpdateMailMessageBody>("UpdateMailMessageBody");
    t.shape::<ferrazio::community::UpdateMailboxBody>("UpdateMailboxBody");
    t.finish();
}

#[tokio::test]
async fn calls_0() {
    let mut t = Contract::calls().await;
    t.call(
        "POST",
        "/v1/community/schedules",
        "/v1/community/schedules",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .availability()
                    .create_schedule(&harness::sample("CommunityScheduleBody"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/community/schedules/{id}",
        "/v1/community/schedules/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .availability()
                    .delete_schedule("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/schedules",
        "/v1/community/schedules",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .availability()
                    .list_schedules()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/free-busy",
        "/v1/community/free-busy",
        &[
            "from=2026-01-02T03:04:05Z",
            "to=2026-01-02T03:04:05Z",
            "member_ids=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .availability()
                    .query_free_busy(harness::instant(), harness::instant())
                    .member_ids("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/community/schedules/{id}",
        "/v1/community/schedules/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .availability()
                    .update_schedule("s 1", &harness::sample("CommunityScheduleBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/calendars",
        "/v1/community/calendars",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .calendar()
                    .create_calendar(&harness::sample("CommunityCalendarBody"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/events",
        "/v1/community/events",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .calendar()
                    .create_event(&harness::sample("CommunityCreateEventBody"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/community/calendars/{id}",
        "/v1/community/calendars/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .calendar()
                    .delete_calendar("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/community/calendars/{id}/feed",
        "/v1/community/calendars/s%201/feed",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .calendar()
                    .delete_calendar_feed("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/community/events/{id}",
        "/v1/community/events/s%201",
        &[
            "expected_version=7",
            "scope=this",
            "instance_start=2026-01-02T03:04:05Z",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .calendar()
                    .delete_event("s 1", 7)
                    .scope(ferrazio::community::CommunityEditScope::from("this"))
                    .instance_start(harness::instant())
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/events/{id}/ics",
        "/v1/community/events/s%201/ics",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .calendar()
                    .export_event("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/calendars/{id}/feed",
        "/v1/community/calendars/s%201/feed",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .calendar()
                    .get_calendar_feed("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/events/{id}",
        "/v1/community/events/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .calendar()
                    .get_event("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/preferences",
        "/v1/community/preferences",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .calendar()
                    .get_preferences()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/calendars/{id}/import",
        "/v1/community/calendars/s%201/import",
        &["mode=analyze"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .calendar()
                    .import_ics("s 1", ferrazio::FilePart::new("a.txt", "abc"))
                    .mode(ferrazio::community::CommunityImportMode::from("analyze"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/calendars",
        "/v1/community/calendars",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .calendar()
                    .list_calendars()
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/occurrences",
        "/v1/community/occurrences",
        &[
            "from=2026-01-02T03:04:05Z",
            "to=2026-01-02T03:04:05Z",
            "calendar_ids=s 1",
            "include_invitations=true",
            "include_canceled=true",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .calendar()
                    .list_occurrences(harness::instant(), harness::instant())
                    .calendar_ids("s 1")
                    .include_invitations(true)
                    .include_canceled(true)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/trash",
        "/v1/community/trash",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .calendar()
                    .list_trash()
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/calendars/{id}/feed",
        "/v1/community/calendars/s%201/feed",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .calendar()
                    .put_calendar_feed("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/community/preferences",
        "/v1/community/preferences",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .calendar()
                    .put_preferences(&harness::sample("CommunityPreferences"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/events/{id}/response",
        "/v1/community/events/s%201/response",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .calendar()
                    .respond_event("s 1", &harness::sample("CommunityRespondBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/calendars/{id}/restore",
        "/v1/community/calendars/s%201/restore",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .calendar()
                    .restore_calendar("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/events/{id}/restore",
        "/v1/community/events/s%201/restore",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .calendar()
                    .restore_event("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/audiences",
        "/v1/community/audiences",
        &["q=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .calendar()
                    .search_audiences("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/events/search",
        "/v1/community/events/search",
        &[
            "q=s 1",
            "calendar_ids=s 1",
            "include_invitations=true",
            "page_size=7",
            "page_token=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .calendar()
                    .search_events("s 1")
                    .calendar_ids("s 1")
                    .include_invitations(true)
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/community/calendars/{id}",
        "/v1/community/calendars/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .calendar()
                    .update_calendar("s 1", &harness::sample("CommunityCalendarBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/community/events/{id}",
        "/v1/community/events/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .calendar()
                    .update_event("s 1", &harness::sample("CommunityUpdateEventBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/chat/conversations/{id}/members",
        "/v1/community/chat/conversations/s%201/members",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .add_members("s 1", &harness::sample("ChatMembersBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/community/chat/messages/{id}/reactions/{emoji}",
        "/v1/community/chat/messages/s%201/reactions/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .add_reaction("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/chat/assist/conversations/{id}/ask",
        "/v1/community/chat/assist/conversations/s%201/ask",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .assist_ask("s 1", &harness::sample("ChatAssistAskBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/chat/assist/conversations/{id}/reply",
        "/v1/community/chat/assist/conversations/s%201/reply",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .assist_reply("s 1", &harness::sample("ChatAssistScopeBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/chat/assist/rewrite",
        "/v1/community/chat/assist/rewrite",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .assist_rewrite(&harness::sample("ChatAssistRewriteBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/chat/assist/search",
        "/v1/community/chat/assist/search",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .assist_search(&harness::sample("ChatAssistSearchBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/chat/assist/conversations/{id}/summary",
        "/v1/community/chat/assist/conversations/s%201/summary",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .assist_summary("s 1", &harness::sample("ChatAssistScopeBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/chat/channels/browse",
        "/v1/community/chat/channels/browse",
        &["q=s 1", "limit=7", "cursor=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .browse_channels()
                    .q("s 1")
                    .limit(7)
                    .cursor("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/community/chat/scheduled/{id}",
        "/v1/community/chat/scheduled/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .cancel_scheduled("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/chat/broadcasts",
        "/v1/community/chat/broadcasts",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .create_broadcast(&harness::sample("ChatBroadcastBody"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/chat/channels",
        "/v1/community/chat/channels",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .create_channel(&harness::sample("ChatChannelBody"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/chat/groups",
        "/v1/community/chat/groups",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .create_group(&harness::sample("ChatGroupBody"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/chat/sections",
        "/v1/community/chat/sections",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .create_section(&harness::sample("ChatSectionBody"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}

#[tokio::test]
async fn calls_1() {
    let mut t = Contract::calls().await;
    t.call(
        "DELETE",
        "/v1/community/chat/messages/{id}",
        "/v1/community/chat/messages/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .delete_message("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/community/chat/sections/{id}",
        "/v1/community/chat/sections/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .delete_section("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/chat/attachments/{id}",
        "/v1/community/chat/attachments/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .download_attachment("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/community/chat/messages/{id}",
        "/v1/community/chat/messages/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .edit_message("s 1", &harness::sample("ChatEditBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/community/chat/messages/{id}/follow",
        "/v1/community/chat/messages/s%201/follow",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .follow_thread("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/chat/conversations/{id}",
        "/v1/community/chat/conversations/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .get_conversation("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/chat/messages/{id}/link-preview",
        "/v1/community/chat/messages/s%201/link-preview",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .get_link_preview("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/chat/messages/{id}",
        "/v1/community/chat/messages/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .get_message("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/chat/presence",
        "/v1/community/chat/presence",
        &["user_ids=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .get_presence("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/chat/conversations/{id}/join",
        "/v1/community/chat/conversations/s%201/join",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .join_conversation("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/chat/conversations/{id}/leave",
        "/v1/community/chat/conversations/s%201/leave",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .leave_conversation("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/chat/conversations",
        "/v1/community/chat/conversations",
        &["kind=direct", "archived=true", "limit=7", "cursor=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .list_conversations()
                    .kind(ferrazio::community::CommunityChatKind::from("direct"))
                    .archived(true)
                    .limit(7)
                    .cursor("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/chat/conversations/{id}/messages",
        "/v1/community/chat/conversations/s%201/messages",
        &["limit=7", "cursor=s 1", "newer=true", "around=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .list_messages("s 1")
                    .limit(7)
                    .cursor("s 1")
                    .newer(true)
                    .around("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/chat/conversations/{id}/pins",
        "/v1/community/chat/conversations/s%201/pins",
        &["limit=7", "cursor=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .list_pins("s 1")
                    .limit(7)
                    .cursor("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/chat/messages/{id}/reactions",
        "/v1/community/chat/messages/s%201/reactions",
        &["emoji=s 1", "limit=7", "cursor=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .list_reactions("s 1", "s 1")
                    .limit(7)
                    .cursor("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/chat/messages/{id}/replies",
        "/v1/community/chat/messages/s%201/replies",
        &["limit=7", "cursor=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .list_replies("s 1")
                    .limit(7)
                    .cursor("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/chat/saved",
        "/v1/community/chat/saved",
        &["limit=7", "cursor=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .list_saved()
                    .limit(7)
                    .cursor("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/chat/scheduled",
        "/v1/community/chat/scheduled",
        &["status=pending", "limit=7", "cursor=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .list_scheduled()
                    .status(ferrazio::community::CommunityChatScheduledStatus::from(
                        "pending",
                    ))
                    .limit(7)
                    .cursor("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/chat/sections",
        "/v1/community/chat/sections",
        &[],
        &[],
        |fz| Box::pin(async move { fz.community().chat().list_sections().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/community/chat/threads",
        "/v1/community/chat/threads",
        &["limit=7", "cursor=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .list_threads()
                    .limit(7)
                    .cursor("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/chat/conversations/{id}/read",
        "/v1/community/chat/conversations/s%201/read",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .mark_read("s 1", &harness::sample("ChatReadBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/community/chat/conversations/{id}/mute",
        "/v1/community/chat/conversations/s%201/mute",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .mute_conversation("s 1", &harness::sample("ChatMuteBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/chat/directs",
        "/v1/community/chat/directs",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .open_direct(&harness::sample("ChatDirectBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/community/chat/sections/order",
        "/v1/community/chat/sections/order",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .order_sections(&harness::sample("ChatSectionOrderBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/community/chat/messages/{id}/pin",
        "/v1/community/chat/messages/s%201/pin",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .pin_message("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/community/chat/sections/channels",
        "/v1/community/chat/sections/channels",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .place_channels(&harness::sample("ChatPlaceChannelsBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/community/chat/conversations/{id}/members/{user_id}",
        "/v1/community/chat/conversations/s%201/members/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .remove_member("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/community/chat/messages/{id}/reactions/{emoji}",
        "/v1/community/chat/messages/s%201/reactions/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .remove_reaction("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/community/chat/messages/{id}/saved",
        "/v1/community/chat/messages/s%201/saved",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .save_message("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/chat/conversations/{id}/scheduled",
        "/v1/community/chat/conversations/s%201/scheduled",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .schedule_message("s 1", &harness::sample("ChatScheduleBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/chat/search",
        "/v1/community/chat/search",
        &[
            "q=s 1",
            "conversation_id=s 1",
            "author_id=s 1",
            "from=2026-01-02T03:04:05Z",
            "to=2026-01-02T03:04:05Z",
            "limit=7",
            "cursor=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .search_messages("s 1")
                    .conversation_id("s 1")
                    .author_id("s 1")
                    .from(harness::instant())
                    .to(harness::instant())
                    .limit(7)
                    .cursor("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/chat/conversations/{id}/messages",
        "/v1/community/chat/conversations/s%201/messages",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .send_message("s 1", &harness::sample("ChatSendBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/chat/conversations/{id}/typing",
        "/v1/community/chat/conversations/s%201/typing",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .send_typing("s 1", &harness::sample("ChatTypingBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/community/chat/presence",
        "/v1/community/chat/presence",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .set_presence(&harness::sample("ChatPresenceBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/chat/stream",
        "/v1/community/chat/stream",
        &[],
        &["last-event-id"],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .stream()
                    .last_event_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/community/chat/messages/{id}/follow",
        "/v1/community/chat/messages/s%201/follow",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .unfollow_thread("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/community/chat/conversations/{id}/mute",
        "/v1/community/chat/conversations/s%201/mute",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .unmute_conversation("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/community/chat/messages/{id}/pin",
        "/v1/community/chat/messages/s%201/pin",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .unpin_message("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/community/chat/messages/{id}/saved",
        "/v1/community/chat/messages/s%201/saved",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .unsave_message("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/community/chat/conversations/{id}",
        "/v1/community/chat/conversations/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .update_conversation("s 1", &harness::sample("ChatConversationPatch"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}

#[tokio::test]
async fn calls_2() {
    let mut t = Contract::calls().await;
    t.call(
        "PATCH",
        "/v1/community/chat/scheduled/{id}",
        "/v1/community/chat/scheduled/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .update_scheduled("s 1", &harness::sample("ChatScheduledPatchBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/community/chat/sections/{id}",
        "/v1/community/chat/sections/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .update_section("s 1", &harness::sample("ChatSectionBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/chat/conversations/{id}/attachments",
        "/v1/community/chat/conversations/s%201/attachments",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .chat()
                    .upload_attachment("s 1", ferrazio::FilePart::new("a.txt", "abc"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/mail/me/mailboxes/{id}/messages/{folder}/{uid}/attachments/{index}",
        "/v1/community/mail/me/mailboxes/s%201/messages/s%201/7/attachments/7",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .me_attachment("s 1", "s 1", 7, 7)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/mail/me/by-address",
        "/v1/community/mail/me/by-address",
        &["address=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .me_by_address("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/mail/me/mailboxes",
        "/v1/community/mail/me/mailboxes",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .me_connect(&harness::sample("ConnectMailboxBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/mail/me/mailboxes/{id}/folders",
        "/v1/community/mail/me/mailboxes/s%201/folders",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .me_create_folder("s 1", &harness::sample("CreateMailFolderBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/community/mail/me/mailboxes/{id}",
        "/v1/community/mail/me/mailboxes/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .me_delete("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/community/mail/me/mailboxes/{id}/folders/{folder}",
        "/v1/community/mail/me/mailboxes/s%201/folders/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .me_delete_folder("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/mail/me/mailboxes/{id}/folders/{folder}/read",
        "/v1/community/mail/me/mailboxes/s%201/folders/s%201/read",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .me_folder_read("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/mail/me/mailboxes/{id}/folders",
        "/v1/community/mail/me/mailboxes/s%201/folders",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .me_folders("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/mail/me/mailboxes",
        "/v1/community/mail/me/mailboxes",
        &[],
        &[],
        |fz| Box::pin(async move { fz.community().mail().me_list().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/community/mail/me/mailboxes/{id}/messages",
        "/v1/community/mail/me/mailboxes/s%201/messages",
        &["folder=s 1", "filter=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .me_messages("s 1", "s 1")
                    .filter("s 1")
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/mail/me/mailboxes/{id}/messages/{folder}/{uid}/move",
        "/v1/community/mail/me/mailboxes/s%201/messages/s%201/7/move",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .me_move("s 1", "s 1", 7, &harness::sample("MoveMailMessageBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/mail/me/oauth/finish",
        "/v1/community/mail/me/oauth/finish",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .me_oauth_finish(&harness::sample("FinishMailOAuthBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/mail/me/oauth/start",
        "/v1/community/mail/me/oauth/start",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .me_oauth_start(&harness::sample("StartMailOAuthBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/mail/me/mailboxes/{id}/messages/{folder}/{uid}",
        "/v1/community/mail/me/mailboxes/s%201/messages/s%201/7",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .me_open("s 1", "s 1", 7)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/mail/me/mailboxes/{id}/outgoing/{oid}/cancel",
        "/v1/community/mail/me/mailboxes/s%201/outgoing/s%201/cancel",
        &["confirm_unknown=true"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .me_outgoing_cancel("s 1", "s 1")
                    .confirm_unknown(true)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/mail/me/mailboxes/{id}/outgoing",
        "/v1/community/mail/me/mailboxes/s%201/outgoing",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .me_outgoing_create("s 1", &harness::sample("CreateMailOutgoingBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/community/mail/me/mailboxes/{id}/outgoing/{oid}",
        "/v1/community/mail/me/mailboxes/s%201/outgoing/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .me_outgoing_discard("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/mail/me/mailboxes/{id}/outgoing/{oid}/files/{file_id}",
        "/v1/community/mail/me/mailboxes/s%201/outgoing/s%201/files/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .me_outgoing_file("s 1", "s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/community/mail/me/mailboxes/{id}/outgoing/{oid}/files/{file_id}",
        "/v1/community/mail/me/mailboxes/s%201/outgoing/s%201/files/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .me_outgoing_file_remove("s 1", "s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/mail/me/mailboxes/{id}/outgoing/{oid}",
        "/v1/community/mail/me/mailboxes/s%201/outgoing/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .me_outgoing_get("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/mail/me/mailboxes/{id}/outgoing",
        "/v1/community/mail/me/mailboxes/s%201/outgoing",
        &["view=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .me_outgoing_list("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/mail/me/mailboxes/{id}/outgoing/{oid}/schedule",
        "/v1/community/mail/me/mailboxes/s%201/outgoing/s%201/schedule",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .me_outgoing_schedule(
                        "s 1",
                        "s 1",
                        &harness::sample("ScheduleMailOutgoingBody"),
                    )
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/community/mail/me/mailboxes/{id}/outgoing/{oid}",
        "/v1/community/mail/me/mailboxes/s%201/outgoing/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .me_outgoing_update("s 1", "s 1", &harness::sample("MailDraftContentDto"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/mail/me/mailboxes/{id}/outgoing/{oid}/files",
        "/v1/community/mail/me/mailboxes/s%201/outgoing/s%201/files",
        &["inline=true", "content_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .me_outgoing_upload("s 1", "s 1", ferrazio::FilePart::new("a.txt", "abc"))
                    .inline(true)
                    .content_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/community/mail/me/mailboxes/{id}/folders/{folder}",
        "/v1/community/mail/me/mailboxes/s%201/folders/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .me_rename_folder("s 1", "s 1", &harness::sample("RenameMailFolderBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/mail/me/mailboxes/{id}/search",
        "/v1/community/mail/me/mailboxes/s%201/search",
        &["q=s 1", "folder=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .me_search("s 1", "s 1")
                    .folder("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/mail/me/mailboxes/{id}/send",
        "/v1/community/mail/me/mailboxes/s%201/send",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .me_send("s 1", &harness::sample("SendMailBody"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/community/mail/me/mailboxes/{id}/settings",
        "/v1/community/mail/me/mailboxes/s%201/settings",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .me_settings("s 1", &harness::sample("MailboxSettingsBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/mail/me/mailboxes/{id}/sync",
        "/v1/community/mail/me/mailboxes/s%201/sync",
        &[],
        &[],
        |fz| Box::pin(async move { fz.community().mail().me_sync("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/community/mail/me/test",
        "/v1/community/mail/me/test",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .me_test(&harness::sample("TestMailboxBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/community/mail/me/mailboxes/{id}",
        "/v1/community/mail/me/mailboxes/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .me_update("s 1", &harness::sample("UpdateMailboxBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/community/mail/me/mailboxes/{id}/messages/{folder}/{uid}",
        "/v1/community/mail/me/mailboxes/s%201/messages/s%201/7",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .me_update_message("s 1", "s 1", 7, &harness::sample("UpdateMailMessageBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/mail/oauth/callback",
        "/v1/community/mail/oauth/callback",
        &["state=s 1", "code=s 1", "error=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .oauth_callback()
                    .state("s 1")
                    .code("s 1")
                    .error("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/mail/shared/mailboxes/{id}/messages/{folder}/{uid}/attachments/{index}",
        "/v1/community/mail/shared/mailboxes/s%201/messages/s%201/7/attachments/7",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .shared_attachment("s 1", "s 1", 7, 7)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/mail/shared/by-address",
        "/v1/community/mail/shared/by-address",
        &["address=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .shared_by_address("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/mail/shared/mailboxes",
        "/v1/community/mail/shared/mailboxes",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .shared_connect(&harness::sample("ConnectMailboxBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/mail/shared/mailboxes/{id}/folders",
        "/v1/community/mail/shared/mailboxes/s%201/folders",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .shared_create_folder("s 1", &harness::sample("CreateMailFolderBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}

#[tokio::test]
async fn calls_3() {
    let mut t = Contract::calls().await;
    t.call(
        "DELETE",
        "/v1/community/mail/shared/mailboxes/{id}",
        "/v1/community/mail/shared/mailboxes/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .shared_delete("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/community/mail/shared/mailboxes/{id}/folders/{folder}",
        "/v1/community/mail/shared/mailboxes/s%201/folders/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .shared_delete_folder("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/mail/shared/mailboxes/{id}/folders/{folder}/read",
        "/v1/community/mail/shared/mailboxes/s%201/folders/s%201/read",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .shared_folder_read("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/mail/shared/mailboxes/{id}/folders",
        "/v1/community/mail/shared/mailboxes/s%201/folders",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .shared_folders("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/mail/shared/mailboxes",
        "/v1/community/mail/shared/mailboxes",
        &[],
        &[],
        |fz| Box::pin(async move { fz.community().mail().shared_list().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/community/mail/shared/mailboxes/{id}/messages",
        "/v1/community/mail/shared/mailboxes/s%201/messages",
        &["folder=s 1", "filter=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .shared_messages("s 1", "s 1")
                    .filter("s 1")
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/mail/shared/mailboxes/{id}/messages/{folder}/{uid}/move",
        "/v1/community/mail/shared/mailboxes/s%201/messages/s%201/7/move",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .shared_move("s 1", "s 1", 7, &harness::sample("MoveMailMessageBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/mail/shared/oauth/finish",
        "/v1/community/mail/shared/oauth/finish",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .shared_oauth_finish(&harness::sample("FinishMailOAuthBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/mail/shared/oauth/start",
        "/v1/community/mail/shared/oauth/start",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .shared_oauth_start(&harness::sample("StartMailOAuthBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/mail/shared/mailboxes/{id}/messages/{folder}/{uid}",
        "/v1/community/mail/shared/mailboxes/s%201/messages/s%201/7",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .shared_open("s 1", "s 1", 7)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/mail/shared/mailboxes/{id}/outgoing/{oid}/cancel",
        "/v1/community/mail/shared/mailboxes/s%201/outgoing/s%201/cancel",
        &["confirm_unknown=true"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .shared_outgoing_cancel("s 1", "s 1")
                    .confirm_unknown(true)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/mail/shared/mailboxes/{id}/outgoing",
        "/v1/community/mail/shared/mailboxes/s%201/outgoing",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .shared_outgoing_create("s 1", &harness::sample("CreateMailOutgoingBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/community/mail/shared/mailboxes/{id}/outgoing/{oid}",
        "/v1/community/mail/shared/mailboxes/s%201/outgoing/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .shared_outgoing_discard("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/mail/shared/mailboxes/{id}/outgoing/{oid}/files/{file_id}",
        "/v1/community/mail/shared/mailboxes/s%201/outgoing/s%201/files/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .shared_outgoing_file("s 1", "s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/community/mail/shared/mailboxes/{id}/outgoing/{oid}/files/{file_id}",
        "/v1/community/mail/shared/mailboxes/s%201/outgoing/s%201/files/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .shared_outgoing_file_remove("s 1", "s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/mail/shared/mailboxes/{id}/outgoing/{oid}",
        "/v1/community/mail/shared/mailboxes/s%201/outgoing/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .shared_outgoing_get("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/mail/shared/mailboxes/{id}/outgoing",
        "/v1/community/mail/shared/mailboxes/s%201/outgoing",
        &["view=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .shared_outgoing_list("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/mail/shared/mailboxes/{id}/outgoing/{oid}/schedule",
        "/v1/community/mail/shared/mailboxes/s%201/outgoing/s%201/schedule",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .shared_outgoing_schedule(
                        "s 1",
                        "s 1",
                        &harness::sample("ScheduleMailOutgoingBody"),
                    )
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/community/mail/shared/mailboxes/{id}/outgoing/{oid}",
        "/v1/community/mail/shared/mailboxes/s%201/outgoing/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .shared_outgoing_update("s 1", "s 1", &harness::sample("MailDraftContentDto"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/mail/shared/mailboxes/{id}/outgoing/{oid}/files",
        "/v1/community/mail/shared/mailboxes/s%201/outgoing/s%201/files",
        &["inline=true", "content_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .shared_outgoing_upload("s 1", "s 1", ferrazio::FilePart::new("a.txt", "abc"))
                    .inline(true)
                    .content_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/community/mail/shared/mailboxes/{id}/folders/{folder}",
        "/v1/community/mail/shared/mailboxes/s%201/folders/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .shared_rename_folder("s 1", "s 1", &harness::sample("RenameMailFolderBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/mail/shared/mailboxes/{id}/search",
        "/v1/community/mail/shared/mailboxes/s%201/search",
        &["q=s 1", "folder=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .shared_search("s 1", "s 1")
                    .folder("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/mail/shared/mailboxes/{id}/send",
        "/v1/community/mail/shared/mailboxes/s%201/send",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .shared_send("s 1", &harness::sample("SendMailBody"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/community/mail/shared/mailboxes/{id}/settings",
        "/v1/community/mail/shared/mailboxes/s%201/settings",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .shared_settings("s 1", &harness::sample("MailboxSettingsBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/mail/shared/mailboxes/{id}/sync",
        "/v1/community/mail/shared/mailboxes/s%201/sync",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .shared_sync("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/mail/shared/test",
        "/v1/community/mail/shared/test",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .shared_test(&harness::sample("TestMailboxBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/community/mail/shared/mailboxes/{id}",
        "/v1/community/mail/shared/mailboxes/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .shared_update("s 1", &harness::sample("UpdateMailboxBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/community/mail/shared/mailboxes/{id}/messages/{folder}/{uid}",
        "/v1/community/mail/shared/mailboxes/s%201/messages/s%201/7",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .mail()
                    .shared_update_message(
                        "s 1",
                        "s 1",
                        7,
                        &harness::sample("UpdateMailMessageBody"),
                    )
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/meetings/{code}/lobby/admit-all",
        "/v1/community/meetings/s%201/lobby/admit-all",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .admit_all_lobby("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/meetings/{code}/lobby/{request_id}/admit",
        "/v1/community/meetings/s%201/lobby/s%201/admit",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .admit_lobby("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/public/meetings/{code}/lobby",
        "/v1/community/public/meetings/s%201/lobby",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .ask_as_guest("s 1", &harness::sample("MeetGuestAskBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/meetings/{code}/lobby",
        "/v1/community/meetings/s%201/lobby",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .ask_lobby("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/meetings/{code}/participants/{participant_id}/ask",
        "/v1/community/meetings/s%201/participants/s%201/ask",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .ask_participant("s 1", "s 1", &harness::sample("MeetAskBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/community/meetings/{code}/lobby/me",
        "/v1/community/meetings/s%201/lobby/me",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .cancel_lobby("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/chat/conversations/{id}/meeting",
        "/v1/community/chat/conversations/s%201/meeting",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .chat_meeting("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/community/meetings/{code}/recordings/{recording_id}",
        "/v1/community/meetings/s%201/recordings/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .delete_recording("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/meetings/{code}/lobby/{request_id}/deny",
        "/v1/community/meetings/s%201/lobby/s%201/deny",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .deny_lobby("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/meetings/{code}/recordings/{recording_id}/parts/{track}/{seq}",
        "/v1/community/meetings/s%201/recordings/s%201/parts/video/7",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .download_part(
                        "s 1",
                        "s 1",
                        ferrazio::community::CommunityMeetRecordingTrack::from("video"),
                        7,
                    )
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/meetings/{code}/end",
        "/v1/community/meetings/s%201/end",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .end_meeting("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/meetings/{code}",
        "/v1/community/meetings/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .get_meeting("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}

#[tokio::test]
async fn calls_4() {
    let mut t = Contract::calls().await;
    t.call(
        "GET",
        "/v1/community/meetings/{code}/recordings/{recording_id}",
        "/v1/community/meetings/s%201/recordings/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .get_recording("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/meetings/{code}/recordings/{recording_id}/summary",
        "/v1/community/meetings/s%201/recordings/s%201/summary",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .get_summary("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/meetings/{code}/recordings/{recording_id}/transcript",
        "/v1/community/meetings/s%201/recordings/s%201/transcript",
        &["limit=7", "cursor=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .get_transcript("s 1", "s 1")
                    .limit(7)
                    .cursor("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/public/meetings/{code}/lobby/admit-all",
        "/v1/community/public/meetings/s%201/lobby/admit-all",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .guest_admit_all("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/public/meetings/{code}/lobby/{request_id}/admit",
        "/v1/community/public/meetings/s%201/lobby/s%201/admit",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .guest_admit_lobby("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/community/public/meetings/{code}/lobby/me",
        "/v1/community/public/meetings/s%201/lobby/me",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .guest_cancel_lobby("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/public/meetings/{code}/chat/messages",
        "/v1/community/public/meetings/s%201/chat/messages",
        &["limit=7", "cursor=s 1", "newer=true", "around=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .guest_chat_messages("s 1")
                    .limit(7)
                    .cursor("s 1")
                    .newer(true)
                    .around("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/public/meetings/{code}/lobby/{request_id}/deny",
        "/v1/community/public/meetings/s%201/lobby/s%201/deny",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .guest_deny("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/public/meetings/{code}/heartbeat",
        "/v1/community/public/meetings/s%201/heartbeat",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .guest_heartbeat("s 1", &harness::sample("MeetHeartbeatBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/public/meetings/{code}/join",
        "/v1/community/public/meetings/s%201/join",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .guest_join("s 1", &harness::sample("MeetJoinBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/public/meetings/{code}/leave",
        "/v1/community/public/meetings/s%201/leave",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .guest_leave("s 1", &harness::sample("MeetSeatBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/public/meetings/{code}/lobby",
        "/v1/community/public/meetings/s%201/lobby",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .guest_list_lobby("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/public/meetings/{code}/lobby/me/stream",
        "/v1/community/public/meetings/s%201/lobby/me/stream",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .guest_lobby_stream("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/public/meetings/{code}/chat",
        "/v1/community/public/meetings/s%201/chat",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .guest_meeting_chat("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/public/meetings/{code}/lobby/me",
        "/v1/community/public/meetings/s%201/lobby/me",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .guest_my_lobby("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/public/meetings/{code}/connections/{connection_id}/negotiate",
        "/v1/community/public/meetings/s%201/connections/s%201/negotiate",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .guest_negotiate("s 1", "s 1", &harness::sample("MeetNegotiateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/public/meetings/{code}/connections",
        "/v1/community/public/meetings/s%201/connections",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .guest_open_connection("s 1", &harness::sample("MeetConnectionBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/public/meetings/{code}/participants",
        "/v1/community/public/meetings/s%201/participants",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .guest_participants("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/public/meetings/{code}/connections/{connection_id}/pause",
        "/v1/community/public/meetings/s%201/connections/s%201/pause",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .guest_pause("s 1", "s 1", &harness::sample("MeetPauseBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/public/meetings/{code}/connections/{connection_id}/tracks",
        "/v1/community/public/meetings/s%201/connections/s%201/tracks",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .guest_publish("s 1", "s 1", &harness::sample("MeetPublishBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/public/meetings/{code}/connections/{connection_id}/quality",
        "/v1/community/public/meetings/s%201/connections/s%201/quality",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .guest_quality("s 1", "s 1", &harness::sample("MeetQualityBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/public/meetings/{code}/hand",
        "/v1/community/public/meetings/s%201/hand",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .guest_raise_hand("s 1", &harness::sample("MeetHandBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/public/meetings/{code}/reactions",
        "/v1/community/public/meetings/s%201/reactions",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .guest_react("s 1", &harness::sample("MeetReactionBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/public/meetings/{code}/keys",
        "/v1/community/public/meetings/s%201/keys",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .guest_relay_keys("s 1", &harness::sample("MeetKeysBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/public/meetings/{code}/connections/{connection_id}/ice",
        "/v1/community/public/meetings/s%201/connections/s%201/ice",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .guest_renew_ice("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/public/meetings/{code}/keys/request",
        "/v1/community/public/meetings/s%201/keys/request",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .guest_request_key("s 1", &harness::sample("MeetSeatBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/public/meetings/{code}/chat/messages",
        "/v1/community/public/meetings/s%201/chat/messages",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .guest_send_chat_message("s 1", &harness::sample("MeetingChatSendBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/public/meetings/{code}/stream",
        "/v1/community/public/meetings/s%201/stream",
        &["seat_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .guest_stream("s 1")
                    .seat_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/public/meetings/{code}/connections/{connection_id}/subscriptions",
        "/v1/community/public/meetings/s%201/connections/s%201/subscriptions",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .guest_subscribe("s 1", "s 1", &harness::sample("MeetSubscribeBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/community/public/meetings/{code}/connections/{connection_id}/tracks/{track_id}",
        "/v1/community/public/meetings/s%201/connections/s%201/tracks/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .guest_unpublish("s 1", "s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/public/meetings/{code}/connections/{connection_id}/unsubscribe",
        "/v1/community/public/meetings/s%201/connections/s%201/unsubscribe",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .guest_unsubscribe("s 1", "s 1", &harness::sample("MeetUnsubscribeBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/meetings/{code}/heartbeat",
        "/v1/community/meetings/s%201/heartbeat",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .heartbeat("s 1", &harness::sample("MeetHeartbeatBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/public/meet-hosts/{id}/commands",
        "/v1/community/public/meet-hosts/s%201/commands",
        &[],
        &["x-meet-host-token"],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .host_commands("s 1", &harness::sample("MeetHostCommandsBody"), "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/public/meet-hosts/{id}/replies",
        "/v1/community/public/meet-hosts/s%201/replies",
        &[],
        &["x-meet-host-token"],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .host_reply("s 1", &harness::sample("MeetHostReplyBody"), "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/public/meetings/challenges",
        "/v1/community/public/meetings/challenges",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .issue_challenge()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/meetings/{code}/join",
        "/v1/community/meetings/s%201/join",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .join_meeting("s 1", &harness::sample("MeetJoinBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/meetings/{code}/leave",
        "/v1/community/meetings/s%201/leave",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .leave_meeting("s 1", &harness::sample("MeetSeatBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/meetings/{code}/lobby",
        "/v1/community/meetings/s%201/lobby",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .list_lobby("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/meetings/{code}/participants",
        "/v1/community/meetings/s%201/participants",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .list_participants("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/meetings/{code}/recordings",
        "/v1/community/meetings/s%201/recordings",
        &["limit=7", "cursor=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .list_recordings("s 1")
                    .limit(7)
                    .cursor("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}

#[tokio::test]
async fn calls_5() {
    let mut t = Contract::calls().await;
    t.call(
        "GET",
        "/v1/community/meetings/{code}/lobby/me/stream",
        "/v1/community/meetings/s%201/lobby/me/stream",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .lobby_stream("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/meetings/{code}/chat",
        "/v1/community/meetings/s%201/chat",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .meeting_chat("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/meetings/{code}/chat/messages",
        "/v1/community/meetings/s%201/chat/messages",
        &["limit=7", "cursor=s 1", "newer=true", "around=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .meeting_chat_messages("s 1")
                    .limit(7)
                    .cursor("s 1")
                    .newer(true)
                    .around("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/meeting-defaults",
        "/v1/community/meeting-defaults",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .meeting_defaults()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/meetings/{code}/mute-all",
        "/v1/community/meetings/s%201/mute-all",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .mute_all("s 1", &harness::sample("MeetMuteAllBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/meetings/{code}/participants/{participant_id}/mute",
        "/v1/community/meetings/s%201/participants/s%201/mute",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .mute_participant("s 1", "s 1", &harness::sample("MeetMuteBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/meetings/{code}/lobby/me",
        "/v1/community/meetings/s%201/lobby/me",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .my_lobby("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/meetings/{code}/connections/{connection_id}/negotiate",
        "/v1/community/meetings/s%201/connections/s%201/negotiate",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .negotiate("s 1", "s 1", &harness::sample("MeetNegotiateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/meetings/{code}/connections",
        "/v1/community/meetings/s%201/connections",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .open_connection("s 1", &harness::sample("MeetConnectionBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/meetings/{code}/recordings/{recording_id}/summary/post",
        "/v1/community/meetings/s%201/recordings/s%201/summary/post",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .post_summary("s 1", "s 1", &harness::sample("MeetPostSummaryBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/public/meetings/{code}",
        "/v1/community/public/meetings/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .public_meeting("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/meetings/{code}/connections/{connection_id}/tracks",
        "/v1/community/meetings/s%201/connections/s%201/tracks",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .publish("s 1", "s 1", &harness::sample("MeetPublishBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/meetings/{code}/hand",
        "/v1/community/meetings/s%201/hand",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .raise_hand("s 1", &harness::sample("MeetHandBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/meetings/{code}/reactions",
        "/v1/community/meetings/s%201/reactions",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .react("s 1", &harness::sample("MeetReactionBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/meet/hosts",
        "/v1/community/meet/hosts",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .register_host(&harness::sample("MeetHostRegisterBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/meetings/{code}/keys",
        "/v1/community/meetings/s%201/keys",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .relay_keys("s 1", &harness::sample("MeetKeysBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/community/meetings/{code}/participants/{participant_id}",
        "/v1/community/meetings/s%201/participants/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .remove_participant("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/meetings/{code}/connections/{connection_id}/ice",
        "/v1/community/meetings/s%201/connections/s%201/ice",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .renew_ice("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/meetings/{code}/keys/request",
        "/v1/community/meetings/s%201/keys/request",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .request_key("s 1", &harness::sample("MeetSeatBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/meetings/{code}/connections/{connection_id}/quality",
        "/v1/community/meetings/s%201/connections/s%201/quality",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .request_quality("s 1", "s 1", &harness::sample("MeetQualityBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/community/meet/hosts/{id}",
        "/v1/community/meet/hosts/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .revoke_host("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/meetings/{code}/chat/messages",
        "/v1/community/meetings/s%201/chat/messages",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .send_meeting_chat_message("s 1", &harness::sample("MeetingChatSendBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/community/meetings/{code}/audio-lock",
        "/v1/community/meetings/s%201/audio-lock",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .set_audio_lock("s 1", &harness::sample("MeetAudioLockBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/meetings/{code}/connections/{connection_id}/pause",
        "/v1/community/meetings/s%201/connections/s%201/pause",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .set_paused("s 1", "s 1", &harness::sample("MeetPauseBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/community/meetings/{code}/participants/{participant_id}/presenter",
        "/v1/community/meetings/s%201/participants/s%201/presenter",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .set_presenter("s 1", "s 1", &harness::sample("MeetPresenterBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/community/meetings/{code}/spotlight",
        "/v1/community/meetings/s%201/spotlight",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .set_spotlight("s 1", &harness::sample("MeetSpotlightBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/chat/conversations/{id}/meeting",
        "/v1/community/chat/conversations/s%201/meeting",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .start_chat_meeting("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/meetings/{code}/recordings",
        "/v1/community/meetings/s%201/recordings",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .start_recording("s 1", &harness::sample("MeetStartRecordingBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/meetings/{code}/recordings/{recording_id}/stop",
        "/v1/community/meetings/s%201/recordings/s%201/stop",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .stop_recording("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/meetings/{code}/stream",
        "/v1/community/meetings/s%201/stream",
        &["seat_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .stream("s 1")
                    .seat_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/meetings/{code}/connections/{connection_id}/subscriptions",
        "/v1/community/meetings/s%201/connections/s%201/subscriptions",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .subscribe("s 1", "s 1", &harness::sample("MeetSubscribeBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/meetings/{code}/recordings/{recording_id}/summary",
        "/v1/community/meetings/s%201/recordings/s%201/summary",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .summarize("s 1", "s 1", &harness::sample("MeetSummarizeBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/community/meetings/{code}/connections/{connection_id}/tracks/{track_id}",
        "/v1/community/meetings/s%201/connections/s%201/tracks/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .unpublish("s 1", "s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/community/meetings/{code}/connections/{connection_id}/unsubscribe",
        "/v1/community/meetings/s%201/connections/s%201/unsubscribe",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .unsubscribe("s 1", "s 1", &harness::sample("MeetUnsubscribeBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/community/meetings/{code}",
        "/v1/community/meetings/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .update_meeting("s 1", &harness::sample("MeetingPatch"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/community/meeting-defaults",
        "/v1/community/meeting-defaults",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .update_meeting_defaults(&harness::sample("MeetingDefaultsBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/community/meetings/{code}/recordings/{recording_id}/parts/{track}/{seq}",
        "/v1/community/meetings/s%201/recordings/s%201/parts/video/7",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .meetings()
                    .upload_part(
                        "s 1",
                        "s 1",
                        ferrazio::community::CommunityMeetRecordingTrack::from("video"),
                        7,
                        &harness::sample("MeetRecordingPartMeta"),
                        ferrazio::FilePart::new("a.txt", "abc"),
                    )
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/public/invite/ics",
        "/v1/community/public/invite/ics",
        &[],
        &["x-community-invite-token"],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .public()
                    .download_public_invite_ics("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/public/invite",
        "/v1/community/public/invite",
        &[],
        &["x-community-invite-token"],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .public()
                    .get_public_invite("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/public/feeds/{token}",
        "/v1/community/public/feeds/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .public()
                    .read_calendar_feed("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}

#[tokio::test]
async fn calls_6() {
    let mut t = Contract::calls().await;
    t.call(
        "POST",
        "/v1/community/public/invite/respond",
        "/v1/community/public/invite/respond",
        &[],
        &["x-community-invite-token"],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .public()
                    .respond_public_invite(&harness::sample("CommunityPublicRespondBody"), "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/community/settings",
        "/v1/community/settings",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .settings()
                    .get_settings()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/community/settings",
        "/v1/community/settings",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.community()
                    .settings()
                    .put_settings(&harness::sample("CommunitySettingsBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}
