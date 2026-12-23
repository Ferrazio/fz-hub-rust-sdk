//! Rotas de aplicativo OAuth (código de autorização com PKCE, renovação e revogação).

use std::fmt;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use percent_encoding::utf8_percent_encode;
use reqwest::Method;
use serde::{Deserialize, Serialize};

use crate::call::{Call, RequestOptions, SEGMENT};
use crate::client::Ferrazio;
use crate::error::Result;
use crate::types::Secret;

/// Credencial do aplicativo, enviada como HTTP Basic.
#[derive(Debug, Clone)]
pub struct OAuthClient {
    client_id: String,
    client_secret: Secret,
}

impl OAuthClient {
    /// Credencial recebida no cadastro do aplicativo.
    pub fn new(client_id: impl Into<String>, client_secret: impl Into<Secret>) -> Self {
        OAuthClient {
            client_id: client_id.into(),
            client_secret: client_secret.into(),
        }
    }

    fn options(&self) -> RequestOptions {
        let encode = |text: &str| utf8_percent_encode(text, SEGMENT).to_string();
        let pair = format!(
            "{}:{}",
            encode(&self.client_id),
            encode(self.client_secret.expose())
        );
        RequestOptions::new().header("authorization", format!("Basic {}", STANDARD.encode(pair)))
    }
}

/// Par de tokens. O refresh token gira a cada uso: grave o novo antes de usar o de acesso.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OAuthTokens {
    /// Token de acesso.
    pub access_token: Secret,
    /// Sempre `Bearer`.
    pub token_type: String,
    /// Segundos até `access_token` expirar.
    pub expires_in: i64,
    /// Token de renovação.
    pub refresh_token: Secret,
    /// Escopos concedidos, separados por espaço.
    pub scope: String,
    /// Instalação do aplicativo.
    pub installation_id: String,
    /// Conta dona da instalação.
    pub tenant_id: String,
    /// Organização da instalação.
    pub organization_id: String,
}

/// Instalação por trás do token atual.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OAuthInstallation {
    /// Instalação do aplicativo.
    pub installation_id: String,
    /// Id público do aplicativo.
    pub client_id: String,
    /// Conta dona da instalação.
    pub tenant_id: String,
    /// Organização da instalação.
    pub organization_id: String,
    /// Escopos que o dono concedeu.
    pub granted_scopes: Vec<String>,
    /// Escopos que o aplicativo declara como obrigatórios.
    pub required_scopes: Vec<String>,
    /// Escopos que o aplicativo declara como opcionais.
    pub optional_scopes: Vec<String>,
}

/// Rotas de aplicativo OAuth. Venha por [`Ferrazio::oauth_app`].
#[derive(Clone)]
pub struct OAuthApp(Ferrazio);

impl fmt::Debug for OAuthApp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OAuthApp")
    }
}

impl OAuthApp {
    pub(crate) fn new(client: Ferrazio) -> Self {
        OAuthApp(client)
    }

    /// Troca o código de autorização pelo primeiro par de tokens.
    pub async fn exchange_code(
        &self,
        client: &OAuthClient,
        code: &str,
        redirect_uri: &str,
        code_verifier: &str,
    ) -> Result<OAuthTokens> {
        #[derive(Serialize)]
        struct Form<'a> {
            grant_type: &'a str,
            code: &'a str,
            redirect_uri: &'a str,
            code_verifier: &'a str,
        }
        self.token(
            client,
            &Form {
                grant_type: "authorization_code",
                code,
                redirect_uri,
                code_verifier,
            },
        )
        .await
    }

    /// Renova o par. `scope` só para pedir menos escopos que os concedidos.
    pub async fn refresh(
        &self,
        client: &OAuthClient,
        refresh_token: &str,
        scope: Option<&str>,
    ) -> Result<OAuthTokens> {
        #[derive(Serialize)]
        struct Form<'a> {
            grant_type: &'a str,
            refresh_token: &'a str,
            scope: Option<&'a str>,
        }
        self.token(
            client,
            &Form {
                grant_type: "refresh_token",
                refresh_token,
                scope,
            },
        )
        .await
    }

    async fn token(&self, client: &OAuthClient, form: &impl Serialize) -> Result<OAuthTokens> {
        let mut call: Call<OAuthTokens> =
            Call::json(&self.0, Method::POST, "/v1/oauth/token", &[]).public();
        call.set_form(form);
        call.options(client.options()).send().await
    }

    /// Revoga um token de acesso ou de renovação.
    pub async fn revoke(&self, client: &OAuthClient, token: &str) -> Result<()> {
        #[derive(Serialize)]
        struct Form<'a> {
            token: &'a str,
        }
        let mut call = Call::empty(&self.0, Method::POST, "/v1/oauth/revoke", &[]).public();
        call.set_form(&Form { token });
        call.options(client.options()).send().await
    }

    /// Instalação e escopos do token de acesso em uso.
    pub async fn installation(&self) -> Result<OAuthInstallation> {
        Call::json(&self.0, Method::GET, "/v1/oauth/installation", &[])
            .send()
            .await
    }

    /// Verificador dos eventos do aplicativo, com as chaves de
    /// `GET /v1/oauth/signing-keys`. Crie um só e reaproveite.
    #[cfg(feature = "webhooks")]
    pub fn verifier(&self) -> crate::webhooks::WebhookVerifier {
        crate::webhooks::WebhookVerifier::new(crate::webhooks::ApiKeys {
            client: self.0.clone(),
            route: "/v1/oauth/signing-keys",
        })
    }
}
