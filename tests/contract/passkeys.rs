// Gerado por scripts/generate.ts. Não edite.

use crate::harness::{self, Contract};

#[test]
fn types() {
    let mut t = Contract::shapes();
    t.shape::<ferrazio::passkeys::BeginPasskeyRegistrationBody>("BeginPasskeyRegistrationBody");
    t.shape::<ferrazio::passkeys::FinishPasskeyAuthenticationBody>(
        "FinishPasskeyAuthenticationBody",
    );
    t.shape::<ferrazio::passkeys::FinishPasskeyRegistrationBody>("FinishPasskeyRegistrationBody");
    t.shape::<ferrazio::passkeys::PasskeyRegistrationBeginResponse>(
        "PasskeyRegistrationBeginResponse",
    );
    t.shape::<ferrazio::passkeys::PasskeyAuthenticationBeginResponse>(
        "PasskeyAuthenticationBeginResponse",
    );
    t.shape::<ferrazio::passkeys::SessionIssuedResponse>("SessionIssuedResponse");
    t.finish();
}

#[tokio::test]
async fn calls_0() {
    let mut t = Contract::calls().await;
    t.call(
        "POST",
        "/v1/auth/passkeys/login/begin",
        "/v1/auth/passkeys/login/begin",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.passkeys()
                    .begin_passkey_authentication()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/auth/passkeys/register/begin",
        "/v1/auth/passkeys/register/begin",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.passkeys()
                    .begin_passkey_registration(&harness::sample("BeginPasskeyRegistrationBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/auth/passkeys/login/finish",
        "/v1/auth/passkeys/login/finish",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.passkeys()
                    .finish_passkey_authentication(&harness::sample(
                        "FinishPasskeyAuthenticationBody",
                    ))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/auth/passkeys/register/finish",
        "/v1/auth/passkeys/register/finish",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.passkeys()
                    .finish_passkey_registration(&harness::sample("FinishPasskeyRegistrationBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}
