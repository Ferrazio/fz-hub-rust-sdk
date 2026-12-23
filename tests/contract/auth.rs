// Gerado por scripts/generate.ts. Não edite.

use crate::harness::{self, Contract};

#[test]
fn types() {
    let mut t = Contract::shapes();
    t.shape::<ferrazio::auth::AcceptBody>("AcceptBody");
    t.shape::<ferrazio::auth::AccountantAcceptBody>("AccountantAcceptBody");
    t.shape::<ferrazio::auth::AccountantClientDto>("AccountantClientDto");
    t.shape::<ferrazio::auth::AccountantClientPageDto>("AccountantClientPageDto");
    t.shape::<ferrazio::auth::AccountantCurrentDto>("AccountantCurrentDto");
    t.shape::<ferrazio::auth::AccountantDelegationDto>("AccountantDelegationDto");
    t.shape::<ferrazio::auth::AccountantSessionSwitchDto>("AccountantSessionSwitchDto");
    t.shape::<ferrazio::auth::AdditionalFactorRequiredResponse>("AdditionalFactorRequiredResponse");
    t.shape::<ferrazio::auth::AppCodeDto>("AppCodeDto");
    t.shape::<ferrazio::auth::AppGrantType>("AppGrantType");
    t.shape::<ferrazio::auth::AppMembershipDto>("AppMembershipDto");
    t.shape::<ferrazio::auth::AppTokenBody>("AppTokenBody");
    t.shape::<ferrazio::auth::AppTokenDto>("AppTokenDto");
    t.shape::<ferrazio::auth::AuthorizationServerMetadataDto>("AuthorizationServerMetadataDto");
    t.shape::<ferrazio::auth::AuthorizedAppDto>("AuthorizedAppDto");
    t.shape::<ferrazio::auth::AuthorizedAppListDto>("AuthorizedAppListDto");
    t.shape::<ferrazio::auth::IamEntryConfigDto>("IamEntryConfigDto");
    t.shape::<ferrazio::auth::IamEntryLogoDto>("IamEntryLogoDto");
    t.shape::<ferrazio::auth::IamEntrySsoProviderDto>("IamEntrySsoProviderDto");
    t.shape::<ferrazio::auth::IamEntryThemeDto>("IamEntryThemeDto");
    t.shape::<ferrazio::auth::IamLoginDomainDto>("IamLoginDomainDto");
    t.shape::<ferrazio::auth::IngressBody>("IngressBody");
    t.shape::<ferrazio::auth::IngressChallengeResponse>("IngressChallengeResponse");
    t.shape::<ferrazio::auth::IngressCompleteResponse>("IngressCompleteResponse");
    t.shape::<ferrazio::auth::IngressSessionResponse>("IngressSessionResponse");
    t.shape::<ferrazio::auth::LivenessStep>("LivenessStep");
    t.shape::<ferrazio::auth::LoginBody>("LoginBody");
    t.shape::<ferrazio::auth::LoginOkResponse>("LoginOkResponse");
    t.shape::<ferrazio::auth::LoginResponse>("LoginResponse");
    t.shape::<ferrazio::auth::LoginTenantBody>("LoginTenantBody");
    t.shape::<ferrazio::auth::LoginTenantOptionDto>("LoginTenantOptionDto");
    t.shape::<ferrazio::auth::LoginVerificationChannelDto>("LoginVerificationChannelDto");
    t.shape::<ferrazio::auth::LoginVerificationChannelKind>("LoginVerificationChannelKind");
    t.shape::<ferrazio::auth::LoginVerificationRequiredResponse>(
        "LoginVerificationRequiredResponse",
    );
    t.shape::<ferrazio::auth::LoginVerificationSendBody>("LoginVerificationSendBody");
    t.shape::<ferrazio::auth::LoginVerificationSentResponse>("LoginVerificationSentResponse");
    t.shape::<ferrazio::auth::LoginVerificationVerifyBody>("LoginVerificationVerifyBody");
    t.shape::<ferrazio::auth::McpAuthorizationRequestDto>("McpAuthorizationRequestDto");
    t.shape::<ferrazio::auth::McpBearerType>("McpBearerType");
    t.shape::<ferrazio::auth::McpConnectionDto>("McpConnectionDto");
    t.shape::<ferrazio::auth::McpConnectionListDto>("McpConnectionListDto");
    t.shape::<ferrazio::auth::McpConsentBody>("McpConsentBody");
    t.shape::<ferrazio::auth::McpConsentDto>("McpConsentDto");
    t.shape::<ferrazio::auth::McpConsentOrganizationDto>("McpConsentOrganizationDto");
    t.shape::<ferrazio::auth::McpGrantType>("McpGrantType");
    t.shape::<ferrazio::auth::McpIntrospectForm>("McpIntrospectForm");
    t.shape::<ferrazio::auth::McpIntrospectedTokenType>("McpIntrospectedTokenType");
    t.shape::<ferrazio::auth::McpIntrospectionDto>("McpIntrospectionDto");
    t.shape::<ferrazio::auth::McpRegisterBody>("McpRegisterBody");
    t.shape::<ferrazio::auth::McpRegisteredClientDto>("McpRegisteredClientDto");
    t.shape::<ferrazio::auth::McpRevokeForm>("McpRevokeForm");
    t.shape::<ferrazio::auth::McpTokenDto>("McpTokenDto");
    t.shape::<ferrazio::auth::McpTokenForm>("McpTokenForm");
    t.shape::<ferrazio::auth::MeResponse>("MeResponse");
    t.shape::<ferrazio::auth::NotMeBody>("NotMeBody");
    t.shape::<ferrazio::auth::PasswordResetConfirmBody>("PasswordResetConfirmBody");
    t.shape::<ferrazio::auth::PasswordResetRequestBody>("PasswordResetRequestBody");
    t.shape::<ferrazio::auth::PlanProofBody>("PlanProofBody");
    t.shape::<ferrazio::auth::PlanProofDto>("PlanProofDto");
    t.shape::<ferrazio::auth::SsoDiscoverDto>("SsoDiscoverDto");
    t.shape::<ferrazio::auth::SsoDiscoveredIdpDto>("SsoDiscoveredIdpDto");
    t.shape::<ferrazio::auth::TenantChoiceRequiredResponse>("TenantChoiceRequiredResponse");
    t.shape::<ferrazio::auth::MfaRequiredResponse>("MfaRequiredResponse");
    t.finish();
}

#[tokio::test]
async fn calls_0() {
    let mut t = Contract::calls().await;
    t.call(
        "POST",
        "/v1/auth/accountant/accept",
        "/v1/auth/accountant/accept",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.auth()
                    .accept_accountant_invite(&harness::sample("AccountantAcceptBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/auth/login-invite/accept",
        "/v1/auth/login-invite/accept",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.auth()
                    .accept_login_invite(&harness::sample("AcceptBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/oauth/authorize",
        "/oauth/authorize",
        &[
            "response_type=s 1",
            "client_id=s 1",
            "redirect_uri=s 1",
            "scope=s 1",
            "state=s 1",
            "code_challenge=s 1",
            "code_challenge_method=s 1",
            "resource=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.auth()
                    .authorize()
                    .response_type("s 1")
                    .client_id("s 1")
                    .redirect_uri("s 1")
                    .scope("s 1")
                    .state("s 1")
                    .code_challenge("s 1")
                    .code_challenge_method("s 1")
                    .resource("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/auth/oauth/consent",
        "/v1/auth/oauth/consent",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.auth()
                    .consent(&harness::sample("McpConsentBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/auth/accountant/current",
        "/v1/auth/accountant/current",
        &[],
        &[],
        |fz| Box::pin(async move { fz.auth().current().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/auth/sso/discover",
        "/v1/auth/sso/discover",
        &["domain=s 1"],
        &[],
        |fz| Box::pin(async move { fz.auth().discover().domain("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/auth/accountant/clients/{link_id}/enter",
        "/v1/auth/accountant/clients/s%201/enter",
        &[],
        &[],
        |fz| Box::pin(async move { fz.auth().enter_client("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/auth/entry-config",
        "/v1/auth/entry-config",
        &["tenant_id=s 1", "host=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.auth()
                    .entry_config()
                    .tenant_id("s 1")
                    .host("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/auth/apps/token",
        "/v1/auth/apps/token",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.auth()
                    .exchange_token(&harness::sample("AppTokenBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/auth/oauth/requests/{id}",
        "/v1/auth/oauth/requests/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.auth().get_request("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/auth/ingress/challenge",
        "/v1/auth/ingress/challenge",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.auth()
                    .ingress_challenge(&harness::sample("IngressBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/auth/ingress/complete",
        "/v1/auth/ingress/complete",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.auth()
                    .ingress_complete(&harness::sample("IngressBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/auth/oauth/introspect",
        "/v1/auth/oauth/introspect",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.auth()
                    .introspect(&harness::sample("McpIntrospectForm"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/auth/apps/{app_id}/code",
        "/v1/auth/apps/s%201/code",
        &[],
        &[],
        |fz| Box::pin(async move { fz.auth().issue_code("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/auth/accountant/leave",
        "/v1/auth/accountant/leave",
        &[],
        &[],
        |fz| Box::pin(async move { fz.auth().leave_client().send().await.map(drop) }),
    )
    .await;
    t.call("GET", "/v1/auth/apps", "/v1/auth/apps", &[], &[], |fz| {
        Box::pin(async move { fz.auth().list_apps().send().await.map(drop) })
    })
    .await;
    t.call(
        "GET",
        "/v1/auth/accountant/clients",
        "/v1/auth/accountant/clients",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.auth()
                    .list_clients()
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
        "/v1/auth/oauth/connections",
        "/v1/auth/oauth/connections",
        &[],
        &[],
        |fz| Box::pin(async move { fz.auth().list_connections().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/auth/oauth/connections/mine",
        "/v1/auth/oauth/connections/mine",
        &[],
        &[],
        |fz| Box::pin(async move { fz.auth().list_my_connections().send().await.map(drop) }),
    )
    .await;
    t.call("POST", "/v1/auth/login", "/v1/auth/login", &[], &[], |fz| {
        Box::pin(async move {
            fz.auth()
                .login(&harness::sample("LoginBody"))
                .send()
                .await
                .map(drop)
        })
    })
    .await;
    t.call(
        "POST",
        "/v1/auth/login-alert/not-me",
        "/v1/auth/login-alert/not-me",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.auth()
                    .login_alert_not_me(&harness::sample("NotMeBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/auth/login-domain",
        "/v1/auth/login-domain",
        &["host=s 1"],
        &[],
        |fz| Box::pin(async move { fz.auth().login_domain("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/auth/login/tenant",
        "/v1/auth/login/tenant",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.auth()
                    .login_tenant(&harness::sample("LoginTenantBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/auth/login/verification/send",
        "/v1/auth/login/verification/send",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.auth()
                    .login_verification_send(&harness::sample("LoginVerificationSendBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/auth/login/verification/verify",
        "/v1/auth/login/verification/verify",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.auth()
                    .login_verification_verify(&harness::sample("LoginVerificationVerifyBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/auth/logout",
        "/v1/auth/logout",
        &[],
        &[],
        |fz| Box::pin(async move { fz.auth().logout().send().await.map(drop) }),
    )
    .await;
    t.call("GET", "/v1/auth/me", "/v1/auth/me", &[], &[], |fz| {
        Box::pin(async move { fz.auth().me().send().await.map(drop) })
    })
    .await;
    t.call(
        "GET",
        "/v1/auth/apps/membership",
        "/v1/auth/apps/membership",
        &["user_id=s 1", "organization_id=s 1", "permission=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.auth()
                    .membership("s 1", "s 1")
                    .permission("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/.well-known/oauth-authorization-server",
        "/.well-known/oauth-authorization-server",
        &[],
        &[],
        |fz| Box::pin(async move { fz.auth().metadata().send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/auth/password-reset/confirm",
        "/v1/auth/password-reset/confirm",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.auth()
                    .password_reset_confirm(&harness::sample("PasswordResetConfirmBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/auth/password-reset/request",
        "/v1/auth/password-reset/request",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.auth()
                    .password_reset_request(&harness::sample("PasswordResetRequestBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/auth/plan-proofs",
        "/v1/auth/plan-proofs",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.auth()
                    .prove_plan(&harness::sample("PlanProofBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/auth/accountant/clients/{link_id}",
        "/v1/auth/accountant/clients/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.auth().quit_client("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/oauth/register",
        "/oauth/register",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.auth()
                    .register(&harness::sample("McpRegisterBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call("POST", "/oauth/revoke", "/oauth/revoke", &[], &[], |fz| {
        Box::pin(async move {
            fz.auth()
                .revoke(&harness::sample("McpRevokeForm"))
                .send()
                .await
                .map(drop)
        })
    })
    .await;
    t.call(
        "DELETE",
        "/v1/auth/oauth/connections/{id}",
        "/v1/auth/oauth/connections/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.auth().revoke_connection("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "DELETE",
        "/v1/auth/oauth/connections/mine/{id}",
        "/v1/auth/oauth/connections/mine/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.auth().revoke_my_connection("s 1").send().await.map(drop) }),
    )
    .await;
    t.call("POST", "/oauth/token", "/oauth/token", &[], &[], |fz| {
        Box::pin(async move {
            fz.auth()
                .token(&harness::sample("McpTokenForm"))
                .send()
                .await
                .map(drop)
        })
    })
    .await;
    t.finish();
}
