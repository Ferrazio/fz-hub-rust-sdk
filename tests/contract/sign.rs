// Gerado por scripts/generate.ts. Não edite.

use crate::harness::{self, Contract};

#[test]
fn types() {
    let mut t = Contract::shapes();
    t.shape::<ferrazio::sign::SignAcceptMarksBody>("SignAcceptMarksBody");
    t.shape::<ferrazio::sign::SignAgentAckDto>("SignAgentAckDto");
    t.shape::<ferrazio::sign::SignAgentCertificatesBody>("SignAgentCertificatesBody");
    t.shape::<ferrazio::sign::SignAgentJobDto>("SignAgentJobDto");
    t.shape::<ferrazio::sign::SignAgentOfferedCertificateDto>("SignAgentOfferedCertificateDto");
    t.shape::<ferrazio::sign::SignAgentPairBody>("SignAgentPairBody");
    t.shape::<ferrazio::sign::SignAgentPairedDto>("SignAgentPairedDto");
    t.shape::<ferrazio::sign::SignAgentSignatureBody>("SignAgentSignatureBody");
    t.shape::<ferrazio::sign::SignAnchorState>("SignAnchorState");
    t.shape::<ferrazio::sign::SignAuthPolicy>("SignAuthPolicy");
    t.shape::<ferrazio::sign::SignBatchBody>("SignBatchBody");
    t.shape::<ferrazio::sign::SignBatchDetailDto>("SignBatchDetailDto");
    t.shape::<ferrazio::sign::SignBatchDto>("SignBatchDto");
    t.shape::<ferrazio::sign::SignBatchRowBody>("SignBatchRowBody");
    t.shape::<ferrazio::sign::SignBatchRowDto>("SignBatchRowDto");
    t.shape::<ferrazio::sign::SignBatchRowStatus>("SignBatchRowStatus");
    t.shape::<ferrazio::sign::SignBatchSignerDto>("SignBatchSignerDto");
    t.shape::<ferrazio::sign::SignBatchesPageDto>("SignBatchesPageDto");
    t.shape::<ferrazio::sign::SignCancelBody>("SignCancelBody");
    t.shape::<ferrazio::sign::SignCodeSentDto>("SignCodeSentDto");
    t.shape::<ferrazio::sign::SignCopyRequestBody>("SignCopyRequestBody");
    t.shape::<ferrazio::sign::SignCopyRequestedDto>("SignCopyRequestedDto");
    t.shape::<ferrazio::sign::SignDayDto>("SignDayDto");
    t.shape::<ferrazio::sign::SignDaysPageDto>("SignDaysPageDto");
    t.shape::<ferrazio::sign::SignDeclineBody>("SignDeclineBody");
    t.shape::<ferrazio::sign::SignDiscardBody>("SignDiscardBody");
    t.shape::<ferrazio::sign::SignDiscardDto>("SignDiscardDto");
    t.shape::<ferrazio::sign::SignDiscardReason>("SignDiscardReason");
    t.shape::<ferrazio::sign::SignDiscardedStatus>("SignDiscardedStatus");
    t.shape::<ferrazio::sign::SignEnvelopeDetailDto>("SignEnvelopeDetailDto");
    t.shape::<ferrazio::sign::SignEnvelopeDto>("SignEnvelopeDto");
    t.shape::<ferrazio::sign::SignEnvelopeMeta>("SignEnvelopeMeta");
    t.shape::<ferrazio::sign::SignEnvelopeStatus>("SignEnvelopeStatus");
    t.shape::<ferrazio::sign::SignEnvelopesPageDto>("SignEnvelopesPageDto");
    t.shape::<ferrazio::sign::SignEventDto>("SignEventDto");
    t.shape::<ferrazio::sign::SignEventKind>("SignEventKind");
    t.shape::<ferrazio::sign::SignExtendBody>("SignExtendBody");
    t.shape::<ferrazio::sign::SignFieldBody>("SignFieldBody");
    t.shape::<ferrazio::sign::SignFieldDto>("SignFieldDto");
    t.shape::<ferrazio::sign::SignFieldUpdateBody>("SignFieldUpdateBody");
    t.shape::<ferrazio::sign::SignFieldValueDto>("SignFieldValueDto");
    t.shape::<ferrazio::sign::SignFieldsPageDto>("SignFieldsPageDto");
    t.shape::<ferrazio::sign::SignFormBody>("SignFormBody");
    t.shape::<ferrazio::sign::SignFormBoxDto>("SignFormBoxDto");
    t.shape::<ferrazio::sign::SignFormDetailDto>("SignFormDetailDto");
    t.shape::<ferrazio::sign::SignFormDto>("SignFormDto");
    t.shape::<ferrazio::sign::SignFormFieldKind>("SignFormFieldKind");
    t.shape::<ferrazio::sign::SignFormMeta>("SignFormMeta");
    t.shape::<ferrazio::sign::SignFormPartyDto>("SignFormPartyDto");
    t.shape::<ferrazio::sign::SignFormPartyKind>("SignFormPartyKind");
    t.shape::<ferrazio::sign::SignFormPartySignerDto>("SignFormPartySignerDto");
    t.shape::<ferrazio::sign::SignFormPickDto>("SignFormPickDto");
    t.shape::<ferrazio::sign::SignFormProfileKey>("SignFormProfileKey");
    t.shape::<ferrazio::sign::SignFormSlotDto>("SignFormSlotDto");
    t.shape::<ferrazio::sign::SignFormUpdateBody>("SignFormUpdateBody");
    t.shape::<ferrazio::sign::SignFormValueDto>("SignFormValueDto");
    t.shape::<ferrazio::sign::SignFormsPageDto>("SignFormsPageDto");
    t.shape::<ferrazio::sign::SignFromFormBody>("SignFromFormBody");
    t.shape::<ferrazio::sign::SignFromTemplateBody>("SignFromTemplateBody");
    t.shape::<ferrazio::sign::SignIcpAgentBegunDto>("SignIcpAgentBegunDto");
    t.shape::<ferrazio::sign::SignIcpAgentCertificateDto>("SignIcpAgentCertificateDto");
    t.shape::<ferrazio::sign::SignIcpAgentRequestBody>("SignIcpAgentRequestBody");
    t.shape::<ferrazio::sign::SignIcpAgentStateDto>("SignIcpAgentStateDto");
    t.shape::<ferrazio::sign::SignIcpAgentStatusBody>("SignIcpAgentStatusBody");
    t.shape::<ferrazio::sign::SignIcpAgentStep>("SignIcpAgentStep");
    t.shape::<ferrazio::sign::SignIcpAlgorithm>("SignIcpAlgorithm");
    t.shape::<ferrazio::sign::SignIcpHolder>("SignIcpHolder");
    t.shape::<ferrazio::sign::SignIcpPrepareBody>("SignIcpPrepareBody");
    t.shape::<ferrazio::sign::SignIcpPreparedDto>("SignIcpPreparedDto");
    t.shape::<ferrazio::sign::SignIcpSignatureDto>("SignIcpSignatureDto");
    t.shape::<ferrazio::sign::SignImportDto>("SignImportDto");
    t.shape::<ferrazio::sign::SignImportMeta>("SignImportMeta");
    t.shape::<ferrazio::sign::SignImportPartyDto>("SignImportPartyDto");
    t.shape::<ferrazio::sign::SignImportPartyInput>("SignImportPartyInput");
    t.shape::<ferrazio::sign::SignImportsPageDto>("SignImportsPageDto");
    t.shape::<ferrazio::sign::SignInviteDto>("SignInviteDto");
    t.shape::<ferrazio::sign::SignInvitePeerDto>("SignInvitePeerDto");
    t.shape::<ferrazio::sign::SignMailOpenBody>("SignMailOpenBody");
    t.shape::<ferrazio::sign::SignMailSender>("SignMailSender");
    t.shape::<ferrazio::sign::SignMarkDto>("SignMarkDto");
    t.shape::<ferrazio::sign::SignMarkInputDto>("SignMarkInputDto");
    t.shape::<ferrazio::sign::SignMarkKind>("SignMarkKind");
    t.shape::<ferrazio::sign::SignMarksGroup>("SignMarksGroup");
    t.shape::<ferrazio::sign::SignMoveBody>("SignMoveBody");
    t.shape::<ferrazio::sign::SignPageDto>("SignPageDto");
    t.shape::<ferrazio::sign::SignPageImageDto>("SignPageImageDto");
    t.shape::<ferrazio::sign::SignPagesDto>("SignPagesDto");
    t.shape::<ferrazio::sign::SignPagesMeta>("SignPagesMeta");
    t.shape::<ferrazio::sign::SignPasskeyAssertionDto>("SignPasskeyAssertionDto");
    t.shape::<ferrazio::sign::SignPasskeyStartedDto>("SignPasskeyStartedDto");
    t.shape::<ferrazio::sign::SignPreviewSignerDto>("SignPreviewSignerDto");
    t.shape::<ferrazio::sign::SignReceivedDto>("SignReceivedDto");
    t.shape::<ferrazio::sign::SignReceivedPageDto>("SignReceivedPageDto");
    t.shape::<ferrazio::sign::SignReminderKind>("SignReminderKind");
    t.shape::<ferrazio::sign::SignReminderPlanDto>("SignReminderPlanDto");
    t.shape::<ferrazio::sign::SignSealKeyDto>("SignSealKeyDto");
    t.shape::<ferrazio::sign::SignSealKeysDto>("SignSealKeysDto");
    t.shape::<ferrazio::sign::SignSettingsBody>("SignSettingsBody");
    t.shape::<ferrazio::sign::SignSettingsDto>("SignSettingsDto");
    t.shape::<ferrazio::sign::SignSignatureBody>("SignSignatureBody");
    t.shape::<ferrazio::sign::SignSignerDto>("SignSignerDto");
    t.shape::<ferrazio::sign::SignSignerFieldDto>("SignSignerFieldDto");
    t.shape::<ferrazio::sign::SignSignerInput>("SignSignerInput");
    t.shape::<ferrazio::sign::SignSignerRole>("SignSignerRole");
    t.shape::<ferrazio::sign::SignSignerStatus>("SignSignerStatus");
    t.shape::<ferrazio::sign::SignSigningOrder>("SignSigningOrder");
    t.shape::<ferrazio::sign::SignStampDto>("SignStampDto");
    t.shape::<ferrazio::sign::SignStoredMarkKind>("SignStoredMarkKind");
    t.shape::<ferrazio::sign::SignTemplateBody>("SignTemplateBody");
    t.shape::<ferrazio::sign::SignTemplateDraftPreviewBody>("SignTemplateDraftPreviewBody");
    t.shape::<ferrazio::sign::SignTemplateDto>("SignTemplateDto");
    t.shape::<ferrazio::sign::SignTemplateFieldDto>("SignTemplateFieldDto");
    t.shape::<ferrazio::sign::SignTemplatePreviewBody>("SignTemplatePreviewBody");
    t.shape::<ferrazio::sign::SignTemplateUpdateBody>("SignTemplateUpdateBody");
    t.shape::<ferrazio::sign::SignTemplatesPageDto>("SignTemplatesPageDto");
    t.shape::<ferrazio::sign::SignVaultAudience>("SignVaultAudience");
    t.shape::<ferrazio::sign::SignVaultAudienceDto>("SignVaultAudienceDto");
    t.shape::<ferrazio::sign::SignVaultAudiencesDto>("SignVaultAudiencesDto");
    t.shape::<ferrazio::sign::SignVaultBody>("SignVaultBody");
    t.shape::<ferrazio::sign::SignVaultCircleKind>("SignVaultCircleKind");
    t.shape::<ferrazio::sign::SignVaultDetailDto>("SignVaultDetailDto");
    t.shape::<ferrazio::sign::SignVaultDto>("SignVaultDto");
    t.shape::<ferrazio::sign::SignVaultEventDto>("SignVaultEventDto");
    t.shape::<ferrazio::sign::SignVaultEventKind>("SignVaultEventKind");
    t.shape::<ferrazio::sign::SignVaultMemberBody>("SignVaultMemberBody");
    t.shape::<ferrazio::sign::SignVaultMemberDto>("SignVaultMemberDto");
    t.shape::<ferrazio::sign::SignVaultOpeningDto>("SignVaultOpeningDto");
    t.shape::<ferrazio::sign::SignVaultReach>("SignVaultReach");
    t.shape::<ferrazio::sign::SignVaultRole>("SignVaultRole");
    t.shape::<ferrazio::sign::SignVaultRoleOrEmpty>("SignVaultRoleOrEmpty");
    t.shape::<ferrazio::sign::SignVaultSavedDto>("SignVaultSavedDto");
    t.shape::<ferrazio::sign::SignVaultSubjectKind>("SignVaultSubjectKind");
    t.shape::<ferrazio::sign::SignVaultUnlockBody>("SignVaultUnlockBody");
    t.shape::<ferrazio::sign::SignVaultsDto>("SignVaultsDto");
    t.shape::<ferrazio::sign::SignViewChannel>("SignViewChannel");
    t.shape::<ferrazio::sign::SignWhatsappKind>("SignWhatsappKind");
    t.shape::<ferrazio::sign::SignWhatsappOutcome>("SignWhatsappOutcome");
    t.shape::<ferrazio::sign::SignWhatsappRejection>("SignWhatsappRejection");
    t.shape::<ferrazio::sign::SignWhatsappSendDto>("SignWhatsappSendDto");
    t.shape::<ferrazio::sign::SignWhatsappState>("SignWhatsappState");
    t.finish();
}

#[tokio::test]
async fn calls_0() {
    let mut t = Contract::calls().await;
    t.call(
        "POST",
        "/v1/sign/batches/{id}/cancel",
        "/v1/sign/batches/s%201/cancel",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .batches()
                    .cancel_sign_batch("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sign/batches",
        "/v1/sign/batches",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .batches()
                    .create_sign_batch(&harness::sample("SignBatchBody"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sign/batches/{id}",
        "/v1/sign/batches/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .batches()
                    .get_sign_batch("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sign/batches",
        "/v1/sign/batches",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .batches()
                    .list_sign_batches()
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
        "/v1/sign/envelopes/{id}/cancel",
        "/v1/sign/envelopes/s%201/cancel",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .envelopes()
                    .cancel_sign_envelope("s 1", &harness::sample("SignCancelBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sign/envelopes",
        "/v1/sign/envelopes",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .envelopes()
                    .create_sign_envelope(
                        &harness::sample("SignEnvelopeMeta"),
                        ferrazio::FilePart::new("a.txt", "abc"),
                    )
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
        "/v1/sign/envelopes/from-template",
        "/v1/sign/envelopes/from-template",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .envelopes()
                    .create_sign_envelope_from_template(&harness::sample("SignFromTemplateBody"))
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
        "/v1/sign/envelopes/{id}/discard",
        "/v1/sign/envelopes/s%201/discard",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .envelopes()
                    .discard_sign_envelope("s 1", &harness::sample("SignDiscardBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sign/envelopes/{id}/document",
        "/v1/sign/envelopes/s%201/document",
        &["signed=true", "complete=true"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .envelopes()
                    .download_sign_document("s 1")
                    .signed(true)
                    .complete(true)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sign/envelopes/{id}/package",
        "/v1/sign/envelopes/s%201/package",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .envelopes()
                    .download_sign_package("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sign/envelopes/{id}/extend",
        "/v1/sign/envelopes/s%201/extend",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .envelopes()
                    .extend_sign_envelope("s 1", &harness::sample("SignExtendBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sign/envelopes/{id}",
        "/v1/sign/envelopes/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .envelopes()
                    .get_sign_envelope("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sign/envelopes",
        "/v1/sign/envelopes",
        &[
            "page_size=7",
            "page_token=s 1",
            "status=draft",
            "search=s 1",
            "origin_kind=s 1",
            "origin_ref=s 1",
            "vault_id=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .envelopes()
                    .list_sign_envelopes()
                    .page_size(7)
                    .page_token("s 1")
                    .status(ferrazio::sign::SignEnvelopeStatus::from("draft"))
                    .search("s 1")
                    .origin_kind("s 1")
                    .origin_ref("s 1")
                    .vault_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sign/envelopes/{id}/move",
        "/v1/sign/envelopes/s%201/move",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .envelopes()
                    .move_sign_envelope("s 1", &harness::sample("SignMoveBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sign/envelopes/{id}/signers/{signer_id}/copy",
        "/v1/sign/envelopes/s%201/signers/s%201/copy",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .envelopes()
                    .reissue_sign_copy("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sign/envelopes/{id}/signers/{signer_id}/remind",
        "/v1/sign/envelopes/s%201/signers/s%201/remind",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .envelopes()
                    .remind_sign_signer("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call("POST", "/v1/sign/pages", "/v1/sign/pages", &[], &[], |fz| {
        Box::pin(async move {
            fz.sign()
                .envelopes()
                .render_sign_pages(
                    &harness::sample("SignPagesMeta"),
                    ferrazio::FilePart::new("a.txt", "abc"),
                )
                .send()
                .await
                .map(drop)
        })
    })
    .await;
    t.call(
        "POST",
        "/v1/sign/envelopes/{id}/send",
        "/v1/sign/envelopes/s%201/send",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .envelopes()
                    .send_sign_envelope("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sign/fields/{id}/archive",
        "/v1/sign/fields/s%201/archive",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .forms()
                    .archive_sign_field("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sign/forms/{id}/archive",
        "/v1/sign/forms/s%201/archive",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .forms()
                    .archive_sign_form("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sign/forms/{id}/envelopes",
        "/v1/sign/forms/s%201/envelopes",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .forms()
                    .create_sign_envelope_from_form("s 1", &harness::sample("SignFromFormBody"))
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
        "/v1/sign/fields",
        "/v1/sign/fields",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .forms()
                    .create_sign_field(&harness::sample("SignFieldBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call("POST", "/v1/sign/forms", "/v1/sign/forms", &[], &[], |fz| {
        Box::pin(async move {
            fz.sign()
                .forms()
                .create_sign_form(
                    &harness::sample("SignFormMeta"),
                    ferrazio::FilePart::new("a.txt", "abc"),
                )
                .send()
                .await
                .map(drop)
        })
    })
    .await;
    t.call(
        "GET",
        "/v1/sign/forms/{id}/document",
        "/v1/sign/forms/s%201/document",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .forms()
                    .download_sign_form("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sign/forms/{id}",
        "/v1/sign/forms/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .forms()
                    .get_sign_form("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sign/fields",
        "/v1/sign/fields",
        &["page_size=7", "page_token=s 1", "archived=true"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .forms()
                    .list_sign_fields()
                    .page_size(7)
                    .page_token("s 1")
                    .archived(true)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sign/forms",
        "/v1/sign/forms",
        &["page_size=7", "page_token=s 1", "archived=true"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .forms()
                    .list_sign_forms()
                    .page_size(7)
                    .page_token("s 1")
                    .archived(true)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/sign/fields/{id}",
        "/v1/sign/fields/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .forms()
                    .update_sign_field("s 1", &harness::sample("SignFieldUpdateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/sign/forms/{id}",
        "/v1/sign/forms/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .forms()
                    .update_sign_form("s 1", &harness::sample("SignFormUpdateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sign/public/invite/marks",
        "/v1/sign/public/invite/marks",
        &[],
        &["x-sign-token"],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .public()
                    .accept_sign_marks(&harness::sample("SignAcceptMarksBody"), "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sign/public/invite/icp/agent",
        "/v1/sign/public/invite/icp/agent",
        &[],
        &["x-sign-token"],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .public()
                    .begin_sign_icp_agent("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sign/public/invite/passkey",
        "/v1/sign/public/invite/passkey",
        &[],
        &["x-sign-token"],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .public()
                    .begin_sign_passkey("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sign/public/invite/decline",
        "/v1/sign/public/invite/decline",
        &[],
        &["x-sign-token"],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .public()
                    .decline_sign_invite(&harness::sample("SignDeclineBody"), "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sign/public/invite/document",
        "/v1/sign/public/invite/document",
        &["signed=true", "complete=true"],
        &["x-sign-token"],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .public()
                    .download_sign_invite_document("s 1")
                    .signed(true)
                    .complete(true)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sign/public/invite/package",
        "/v1/sign/public/invite/package",
        &[],
        &["x-sign-token"],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .public()
                    .download_sign_invite_package("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sign/public/invite/icp/agent/status",
        "/v1/sign/public/invite/icp/agent/status",
        &[],
        &["x-sign-token"],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .public()
                    .get_sign_icp_agent(&harness::sample("SignIcpAgentStatusBody"), "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sign/public/days",
        "/v1/sign/public/days",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .public()
                    .list_sign_days()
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
        "/v1/sign/public/keys",
        "/v1/sign/public/keys",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .public()
                    .list_sign_seal_keys()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sign/public/agent/next",
        "/v1/sign/public/agent/next",
        &[],
        &["x-sign-agent-token"],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .public()
                    .next_sign_agent_job("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sign/public/agent/certificates",
        "/v1/sign/public/agent/certificates",
        &[],
        &["x-sign-agent-token"],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .public()
                    .offer_sign_agent_certificates(
                        &harness::sample("SignAgentCertificatesBody"),
                        "s 1",
                    )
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
        "POST",
        "/v1/sign/public/invite/open",
        "/v1/sign/public/invite/open",
        &[],
        &["x-sign-token"],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .public()
                    .open_sign_invite("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sign/public/agent/pair",
        "/v1/sign/public/agent/pair",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .public()
                    .pair_sign_agent(&harness::sample("SignAgentPairBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sign/public/invite/icp/prepare",
        "/v1/sign/public/invite/icp/prepare",
        &[],
        &["x-sign-token"],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .public()
                    .prepare_sign_icp(&harness::sample("SignIcpPrepareBody"), "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sign/public/mail/opened",
        "/v1/sign/public/mail/opened",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .public()
                    .record_sign_mail_open(&harness::sample("SignMailOpenBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sign/public/invite/pages",
        "/v1/sign/public/invite/pages",
        &["first=7", "limit=7"],
        &["x-sign-token"],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .public()
                    .render_sign_invite_pages("s 1")
                    .first(7)
                    .limit(7)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sign/public/invite/code",
        "/v1/sign/public/invite/code",
        &[],
        &["x-sign-token"],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .public()
                    .request_sign_code("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sign/public/verify",
        "/v1/sign/public/verify",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .public()
                    .request_sign_copy(&harness::sample("SignCopyRequestBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sign/public/invite/icp/agent/request",
        "/v1/sign/public/invite/icp/agent/request",
        &[],
        &["x-sign-token"],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .public()
                    .request_sign_icp_agent_signature(
                        &harness::sample("SignIcpAgentRequestBody"),
                        "s 1",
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
        "/v1/sign/public/agent/signature",
        "/v1/sign/public/agent/signature",
        &[],
        &["x-sign-agent-token"],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .public()
                    .submit_sign_agent_signature(&harness::sample("SignAgentSignatureBody"), "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sign/public/invite/sign",
        "/v1/sign/public/invite/sign",
        &[],
        &["x-sign-token"],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .public()
                    .submit_sign_signature(&harness::sample("SignSignatureBody"), "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sign/received/{id}/document",
        "/v1/sign/received/s%201/document",
        &["signed=true", "complete=true"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .received()
                    .download_sign_received_document("s 1")
                    .signed(true)
                    .complete(true)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sign/received/{id}/package",
        "/v1/sign/received/s%201/package",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .received()
                    .download_sign_received_package("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sign/received/{id}",
        "/v1/sign/received/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .received()
                    .get_sign_received("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sign/received",
        "/v1/sign/received",
        &["vault_id=s 1"],
        &["x-sign-token"],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .received()
                    .keep_sign_received("s 1")
                    .vault_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sign/received",
        "/v1/sign/received",
        &["page_size=7", "page_token=s 1", "vault_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .received()
                    .list_sign_received()
                    .page_size(7)
                    .page_token("s 1")
                    .vault_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sign/settings",
        "/v1/sign/settings",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .settings()
                    .get_sign_settings()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/sign/settings",
        "/v1/sign/settings",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .settings()
                    .update_sign_settings(&harness::sample("SignSettingsBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sign/templates/{id}/archive",
        "/v1/sign/templates/s%201/archive",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .templates()
                    .archive_sign_template("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sign/templates",
        "/v1/sign/templates",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .templates()
                    .create_sign_template(&harness::sample("SignTemplateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sign/templates/{id}",
        "/v1/sign/templates/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .templates()
                    .get_sign_template("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sign/templates",
        "/v1/sign/templates",
        &["page_size=7", "page_token=s 1", "archived=true"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .templates()
                    .list_sign_templates()
                    .page_size(7)
                    .page_token("s 1")
                    .archived(true)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sign/templates/{id}/preview",
        "/v1/sign/templates/s%201/preview",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .templates()
                    .preview_sign_template("s 1", &harness::sample("SignTemplatePreviewBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sign/templates/preview",
        "/v1/sign/templates/preview",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .templates()
                    .preview_sign_template_draft(&harness::sample("SignTemplateDraftPreviewBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/sign/templates/{id}",
        "/v1/sign/templates/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .templates()
                    .update_sign_template("s 1", &harness::sample("SignTemplateUpdateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sign/vaults",
        "/v1/sign/vaults",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .vaults()
                    .create_sign_vault(&harness::sample("SignVaultBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/sign/imports/{id}",
        "/v1/sign/imports/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .vaults()
                    .delete_sign_import("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/sign/vaults/{id}",
        "/v1/sign/vaults/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .vaults()
                    .delete_sign_vault("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sign/imports/{id}/document",
        "/v1/sign/imports/s%201/document",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .vaults()
                    .download_sign_import("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sign/imports/{id}",
        "/v1/sign/imports/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .vaults()
                    .get_sign_import("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sign/vaults/{id}",
        "/v1/sign/vaults/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .vaults()
                    .get_sign_vault("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sign/imports",
        "/v1/sign/imports",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .vaults()
                    .import_sign_document(
                        &harness::sample("SignImportMeta"),
                        ferrazio::FilePart::new("a.txt", "abc"),
                    )
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sign/imports",
        "/v1/sign/imports",
        &[
            "page_size=7",
            "page_token=s 1",
            "vault_id=s 1",
            "search=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .vaults()
                    .list_sign_imports()
                    .page_size(7)
                    .page_token("s 1")
                    .vault_id("s 1")
                    .search("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sign/vaults",
        "/v1/sign/vaults",
        &[],
        &[],
        |fz| Box::pin(async move { fz.sign().vaults().list_sign_vaults().send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/sign/vaults/{id}/lock",
        "/v1/sign/vaults/s%201/lock",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .vaults()
                    .lock_sign_vault("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sign/imports/{id}/move",
        "/v1/sign/imports/s%201/move",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .vaults()
                    .move_sign_import("s 1", &harness::sample("SignMoveBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/sign/vaults/{id}/members",
        "/v1/sign/vaults/s%201/members",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .vaults()
                    .put_sign_vault_member("s 1", &harness::sample("SignVaultMemberBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/sign/vaults/{id}/members/{kind}/{subject_id}",
        "/v1/sign/vaults/s%201/members/s%201/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .vaults()
                    .remove_sign_vault_member("s 1", "s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/sign/vaults/audiences",
        "/v1/sign/vaults/audiences",
        &["query=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .vaults()
                    .search_sign_vault_audiences()
                    .query("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sign/vaults/{id}/unlock",
        "/v1/sign/vaults/s%201/unlock",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .vaults()
                    .unlock_sign_vault("s 1", &harness::sample("SignVaultUnlockBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/sign/vaults/{id}",
        "/v1/sign/vaults/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.sign()
                    .vaults()
                    .update_sign_vault("s 1", &harness::sample("SignVaultBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}
