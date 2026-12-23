// Gerado por scripts/generate.ts. Não edite.

use crate::harness::{self, Contract};

#[test]
fn types() {
    let mut t = Contract::shapes();
    t.shape::<ferrazio::mfa::ActivateTotpBody>("ActivateTotpBody");
    t.shape::<ferrazio::mfa::ConfirmTotpBody>("ConfirmTotpBody");
    t.shape::<ferrazio::mfa::ConfirmWhatsappMfaBody>("ConfirmWhatsappMfaBody");
    t.shape::<ferrazio::mfa::EnrollTotpBody>("EnrollTotpBody");
    t.shape::<ferrazio::mfa::FinishMfaPasskeyBody>("FinishMfaPasskeyBody");
    t.shape::<ferrazio::mfa::MfaChallengeBody>("MfaChallengeBody");
    t.shape::<ferrazio::mfa::MfaChallengeTokenBody>("MfaChallengeTokenBody");
    t.shape::<ferrazio::mfa::MfaChannelResponse>("MfaChannelResponse");
    t.shape::<ferrazio::mfa::MfaLoginMethod>("MfaLoginMethod");
    t.shape::<ferrazio::mfa::MfaMethodOptionDto>("MfaMethodOptionDto");
    t.shape::<ferrazio::mfa::MfaMethodsResponse>("MfaMethodsResponse");
    t.shape::<ferrazio::mfa::OAuthIdentityInfoSchema>("OAuthIdentityInfoSchema");
    t.shape::<ferrazio::mfa::PasskeyInfoSchema>("PasskeyInfoSchema");
    t.shape::<ferrazio::mfa::RecoveryCodesResponse>("RecoveryCodesResponse");
    t.shape::<ferrazio::mfa::SecurityOverviewResponse>("SecurityOverviewResponse");
    t.shape::<ferrazio::mfa::TotpEnrollResponse>("TotpEnrollResponse");
    t.shape::<ferrazio::mfa::TotpMethodSchema>("TotpMethodSchema");
    t.shape::<ferrazio::mfa::VerifyMfaBody>("VerifyMfaBody");
    t.shape::<ferrazio::mfa::WhatsappMfaEnrollResponse>("WhatsappMfaEnrollResponse");
    t.shape::<ferrazio::mfa::PasskeyAuthenticationBeginResponse>(
        "PasskeyAuthenticationBeginResponse",
    );
    t.shape::<ferrazio::mfa::SessionIssuedResponse>("SessionIssuedResponse");
    t.finish();
}

#[tokio::test]
async fn calls_0() {
    let mut t = Contract::calls().await;
    t.call(
        "POST",
        "/v1/auth/mfa/activate-totp",
        "/v1/auth/mfa/activate-totp",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.mfa()
                    .activate_totp(&harness::sample("ActivateTotpBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/auth/mfa/passkey/begin",
        "/v1/auth/mfa/passkey/begin",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.mfa()
                    .begin_mfa_passkey(&harness::sample("MfaChallengeTokenBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/auth/mfa/confirm-totp",
        "/v1/auth/mfa/confirm-totp",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.mfa()
                    .confirm_totp(&harness::sample("ConfirmTotpBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/auth/mfa/confirm-whatsapp",
        "/v1/auth/mfa/confirm-whatsapp",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.mfa()
                    .confirm_whatsapp_mfa(&harness::sample("ConfirmWhatsappMfaBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/auth/passkeys/{passkey_id}",
        "/v1/auth/passkeys/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.mfa().delete_passkey("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "DELETE",
        "/v1/auth/mfa/{mfa_id}",
        "/v1/auth/mfa/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.mfa().disable_mfa_method("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/auth/mfa/enroll-totp",
        "/v1/auth/mfa/enroll-totp",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.mfa()
                    .enroll_totp(&harness::sample("EnrollTotpBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/auth/mfa/enroll-whatsapp",
        "/v1/auth/mfa/enroll-whatsapp",
        &[],
        &[],
        |fz| Box::pin(async move { fz.mfa().enroll_whatsapp_mfa().send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/auth/mfa/passkey/finish",
        "/v1/auth/mfa/passkey/finish",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.mfa()
                    .finish_mfa_passkey(&harness::sample("FinishMfaPasskeyBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/auth/mfa/recovery-codes",
        "/v1/auth/mfa/recovery-codes",
        &[],
        &[],
        |fz| Box::pin(async move { fz.mfa().generate_recovery_codes().send().await.map(drop) }),
    )
    .await;
    t.call("GET", "/v1/auth/mfa", "/v1/auth/mfa", &[], &[], |fz| {
        Box::pin(async move { fz.mfa().get_security_overview().send().await.map(drop) })
    })
    .await;
    t.call(
        "POST",
        "/v1/auth/mfa/challenge",
        "/v1/auth/mfa/challenge",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.mfa()
                    .issue_mfa_challenge(&harness::sample("MfaChallengeBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/auth/mfa/methods",
        "/v1/auth/mfa/methods",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.mfa()
                    .list_mfa_methods(&harness::sample("MfaChallengeTokenBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/auth/mfa/verify",
        "/v1/auth/mfa/verify",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.mfa()
                    .verify_mfa(&harness::sample("VerifyMfaBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}
