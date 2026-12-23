//! Tipos do módulo `passkeys`.
// Gerado por scripts/generate.ts. Não edite.

use serde::{Deserialize, Serialize};

/// Request body for `POST /v1/auth/passkeys/register/begin`.
///
/// Optional friendly label for the passkey being registered (e.g. the device
/// name). Empty/absent means "no label".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct BeginPasskeyRegistrationBody {
    /// Friendly name for the passkey. Defaults to an empty string when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl BeginPasskeyRegistrationBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self { name: None }
    }

    /// Preenche `name`.
    #[must_use]
    #[inline]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }
}

/// Request body for `POST /v1/auth/passkeys/login/finish`.
///
/// Carries the `auth_id` from the begin step and the browser's
/// `PublicKeyCredential` (as a raw JSON string in `credential_json`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FinishPasskeyAuthenticationBody {
    /// Snowflake (decimal string) returned by the begin step. Binds the finish to
    /// the correct pending authentication challenge in `iam`.
    pub auth_id: String,
    /// The browser's `PublicKeyCredential` serialised as a JSON string - the output
    /// of `navigator.credentials.get`. Forwarded opaque to `iam`.
    pub credential_json: String,
}

impl FinishPasskeyAuthenticationBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(auth_id: impl Into<String>, credential_json: impl Into<String>) -> Self {
        Self {
            auth_id: auth_id.into(),
            credential_json: credential_json.into(),
        }
    }
}

/// Request body for `POST /v1/auth/passkeys/register/finish`.
///
/// Carries the `registration_id` from the begin step and the browser's
/// `RegisterPublicKeyCredential` (as a raw JSON string in `credential_json`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FinishPasskeyRegistrationBody {
    /// The browser's `RegisterPublicKeyCredential` serialised as a JSON string -
    /// the output of `navigator.credentials.create`. Forwarded opaque to `iam`.
    pub credential_json: String,
    /// Optional friendly name for the passkey. Empty when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Snowflake (decimal string) returned by the begin step. Binds the finish to
    /// the correct pending registration state in `iam`.
    pub registration_id: String,
}

impl FinishPasskeyRegistrationBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(credential_json: impl Into<String>, registration_id: impl Into<String>) -> Self {
        Self {
            credential_json: credential_json.into(),
            registration_id: registration_id.into(),
            name: None,
        }
    }

    /// Preenche `name`.
    #[must_use]
    #[inline]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }
}

/// Início do registro de passkey (`POST /v1/auth/passkeys/register/begin`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PasskeyRegistrationBeginResponse {
    /// `CreationChallengeResponse` serializado em JSON, a entregar a
    /// `navigator.credentials.create`.
    pub options_json: String,
    /// Snowflake (string decimal) do registro pendente; reenviar no finish.
    pub registration_id: String,
}
