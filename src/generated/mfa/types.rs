//! Tipos do módulo `mfa`.
// Gerado por scripts/generate.ts. Não edite.

use crate::types::{Secret, string_enum};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Request body for `POST /v1/auth/mfa/activate-totp`.
///
/// Sent after a successful `confirm_totp` call, once the user confirms they have
/// saved the recovery codes ("I saved my codes"). This is the step that actually
/// activates TOTP for the account - from here on, all future logins require a code.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ActivateTotpBody {
    /// Snowflake (decimal string) of the already-confirmed TOTP method returned by
    /// `enroll_totp`/`confirm_totp` in the `mfa_id` field. Binds the activation to
    /// the correct pending enrollment so `iam` activates the right secret.
    pub mfa_id: String,
}

impl ActivateTotpBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(mfa_id: impl Into<String>) -> Self {
        Self {
            mfa_id: mfa_id.into(),
        }
    }
}

/// Request body for `POST /v1/auth/mfa/confirm-totp`.
///
/// Sent after a successful `enroll_totp` call to activate TOTP for the account.
/// The code proves that the client's authenticator app has successfully imported
/// the secret - without this confirmation step, enrollment could be left in a
/// broken state where MFA is "enabled" but the user has no working authenticator.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ConfirmTotpBody {
    /// Snowflake (decimal string) of the pending TOTP method returned by
    /// `enroll_totp` in the `mfa_id` field. Binds this confirmation to the correct
    /// pending enrollment so `iam` activates the right secret.
    pub mfa_id: String,
    /// Campo `totp_code`.
    pub totp_code: Secret,
}

impl ConfirmTotpBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(mfa_id: impl Into<String>, totp_code: impl Into<Secret>) -> Self {
        Self {
            mfa_id: mfa_id.into(),
            totp_code: totp_code.into(),
        }
    }
}

/// Request body for `POST /v1/auth/mfa/confirm-whatsapp`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ConfirmWhatsappMfaBody {
    /// Challenge returned by `enroll-whatsapp`. Single use.
    pub challenge_token: Secret,
    /// 6-digit code received on WhatsApp or by e-mail.
    pub code: String,
}

impl ConfirmWhatsappMfaBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(challenge_token: impl Into<Secret>, code: impl Into<String>) -> Self {
        Self {
            challenge_token: challenge_token.into(),
            code: code.into(),
        }
    }
}

/// Request body for `POST /v1/auth/mfa/enroll-totp`.
///
/// Optional friendly label for the TOTP method being enrolled (e.g. the device
/// name).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct EnrollTotpBody {
    /// Campo `name`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl EnrollTotpBody {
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

/// Corpo de `POST /v1/auth/mfa/passkey/finish`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FinishMfaPasskeyBody {
    /// `auth_id` devolvido pelo `/v1/auth/mfa/passkey/begin`.
    pub auth_id: String,
    /// `PublicKeyCredential` de `navigator.credentials.get` em JSON, repassado
    /// opaco ao `iam`.
    pub credential_json: String,
    /// Token de etapa devolvido pelo login quando `mfa_required: true`.
    pub mfa_challenge_token: Secret,
}

impl FinishMfaPasskeyBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        auth_id: impl Into<String>,
        credential_json: impl Into<String>,
        mfa_challenge_token: impl Into<Secret>,
    ) -> Self {
        Self {
            auth_id: auth_id.into(),
            credential_json: credential_json.into(),
            mfa_challenge_token: mfa_challenge_token.into(),
        }
    }
}

/// Corpo de `POST /v1/auth/mfa/challenge`: troca o canal do desafio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MfaChallengeBody {
    /// `totp` ou `whatsapp`. A passkey tem rota própria
    /// (`/v1/auth/mfa/passkey/begin`); e-mail não é segundo fator.
    pub channel: String,
    /// Token de etapa devolvido pelo login quando `mfa_required: true`.
    pub mfa_challenge_token: Secret,
}

impl MfaChallengeBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(channel: impl Into<String>, mfa_challenge_token: impl Into<Secret>) -> Self {
        Self {
            channel: channel.into(),
            mfa_challenge_token: mfa_challenge_token.into(),
        }
    }
}

/// Corpo de `POST /v1/auth/mfa/methods` e `POST /v1/auth/mfa/passkey/begin`.
///
/// Só o token de etapa do login (`mfa_challenge_token`), que nasce depois da
/// senha: sem ele, nada revela os métodos da conta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MfaChallengeTokenBody {
    /// Token de etapa devolvido pelo login quando `mfa_required: true`.
    pub mfa_challenge_token: Secret,
}

impl MfaChallengeTokenBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(mfa_challenge_token: impl Into<Secret>) -> Self {
        Self {
            mfa_challenge_token: mfa_challenge_token.into(),
        }
    }
}

/// Troca de canal do desafio de MFA (`POST /v1/auth/mfa/challenge`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MfaChannelResponse {
    /// Destino mascarado do código, quando houve envio.
    pub destination: Option<String>,
    /// Segundos que restam ao desafio (o prazo não renova na troca).
    #[serde(with = "crate::wire::exact")]
    pub expires_in: i64,
    /// Método que o desafio passa a esperar.
    pub method: MfaLoginMethod,
    /// Envios que ainda restam.
    pub sends_left: i32,
}

string_enum! {
    /// Segundo fator aceito no login: só documenta os valores, o fio é texto.
    pub enum MfaLoginMethod {
        Totp = "totp",
        Whatsapp = "whatsapp",
        Passkey = "passkey",
    }
}

/// Um método do "Tentar de outra forma" no 2FA do login.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MfaMethodOptionDto {
    /// `false` quando o método está ativo mas sem destino verificado: a tela
    /// mostra a opção desabilitada.
    pub available: bool,
    /// Destino mascarado (WhatsApp: `+55 (17) *******04`). Ausente para
    /// aplicativo e passkey.
    pub destination: Option<String>,
    /// `totp`, `whatsapp` ou `passkey`. E-mail não é segundo fator.
    pub method: MfaLoginMethod,
}

/// Métodos do desafio de MFA (`POST /v1/auth/mfa/methods`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MfaMethodsResponse {
    /// Método que o desafio espera agora (`totp` ou `whatsapp`).
    pub current: String,
    /// Segundos que restam ao desafio.
    #[serde(with = "crate::wire::exact")]
    pub expires_in: i64,
    /// Métodos ativos da conta, o aplicativo primeiro.
    pub methods: Vec<MfaMethodOptionDto>,
    /// Envios de código que ainda restam neste desafio.
    pub sends_left: i32,
}

/// Uma conta de terceiro vinculada, na visão geral de segurança. Nunca carrega
/// token do provider.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OAuthIdentityInfoSchema {
    /// Como a conta se apresenta no provider (login, e-mail ou nome). Pode ser vazio.
    pub account_label: String,
    /// Quando o vínculo foi criado, instante RFC 3339 UTC.
    pub created_at: DateTime<Utc>,
    /// Snowflake da identidade (string decimal), usado para desvinculá-la.
    pub id: String,
    /// Provider canônico (`google`, `github`, `microsoft`).
    pub provider: String,
}

/// Uma passkey (WebAuthn) cadastrada, na visão geral de segurança.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PasskeyInfoSchema {
    /// Criação, instante RFC 3339 UTC.
    pub created_at: DateTime<Utc>,
    /// Snowflake da passkey (string decimal), usado para removê-la.
    pub id: String,
    /// Último uso, instante RFC 3339 UTC; `null` se nunca usada.
    pub last_used_at: Option<DateTime<Utc>>,
    /// Nome amigável dado pelo usuário (pode ser vazio).
    pub name: String,
    /// Domínio próprio de login onde a passkey nasceu e o único onde ela
    /// funciona. Vazio = domínio da plataforma.
    pub rp_id: String,
}

/// Lote de recovery codes, em claro e uma única vez (`POST /v1/auth/mfa/confirm-totp`
/// e `POST /v1/auth/mfa/recovery-codes`).
///
/// O `iam` guarda só o hash: perdido este lote, a única saída é gerar outro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RecoveryCodesResponse {
    /// Os códigos de uso único, em claro. **Tratar como segredo**: mostrar ao
    /// usuário uma vez e não logar nem cachear.
    pub recovery_codes: Vec<String>,
}

/// Visão geral de segurança da conta (`GET /v1/auth/mfa`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SecurityOverviewResponse {
    /// E-mail principal mascarado (vazio se não houver).
    pub main_email_masked: String,
    /// Telefone principal mascarado (vazio se não houver).
    pub main_phone_masked: String,
    /// Contas de terceiro vinculadas, pela data do vínculo.
    pub oauth_identities: Vec<OAuthIdentityInfoSchema>,
    /// Quantidade de passkeys cadastradas.
    pub passkey_count: i32,
    /// Passkeys cadastradas, com metadados de exibição.
    pub passkeys: Vec<PasskeyInfoSchema>,
    /// Recovery codes ainda não usados; a tela avisa quando chega a zero.
    pub recovery_codes_remaining: i32,
    /// Métodos TOTP do usuário.
    pub totps: Vec<TotpMethodSchema>,
    /// Snowflake (string decimal) do método WhatsApp ativo, para
    /// `DELETE /v1/auth/mfa/{mfa_id}`. Vazio sem o método.
    pub whatsapp_mfa_id: String,
    /// Número que recebe o código, mascarado. Vazio sem o método.
    pub whatsapp_mfa_phone_masked: String,
}

/// Resposta do enrollment TOTP (`POST /auth/mfa/enroll-totp`).
///
/// O enrollment não está ativo até que o cliente confirme via
/// `POST /auth/mfa/confirm-totp` com um código TOTP válido gerado a partir
/// do `totp_secret`. Isso garante que o usuário realmente configurou o app
/// autenticador antes de obrigar MFA no próximo login.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TotpEnrollResponse {
    /// Identificador Snowflake (string decimal) do método MFA criado em estado
    /// **pendente**.
    ///
    /// Precisa ser guardado pelo cliente e reenviado em
    /// `POST /v1/auth/mfa/confirm-totp` e `POST /v1/auth/mfa/activate-totp`:
    /// é ele que amarra a confirmação ao enrollment certo. Sem ele o fluxo de
    /// cadastro não fecha, porque o `iam` não sabe qual segredo pendente
    /// ativar.
    pub mfa_id: String,
    /// Segredo TOTP em base32 (ex: `JBSWY3DPEHPK3PXP`). Para entrada manual
    /// no app autenticador quando o QR code não pode ser lido.
    /// **Tratar como segredo** - não logar, não cachear.
    pub totp_secret: Secret,
    /// URI `otpauth://totp/<label>?secret=<base32>&issuer=<issuer>`.
    /// Encode como QR code no cliente para scan pelo app autenticador (Google
    /// Authenticator, Aegis, etc.). A URI inclui o `totp_secret`.
    pub totp_uri: Secret,
}

/// Um método TOTP cadastrado, na visão geral de segurança.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TotpMethodSchema {
    /// Criação do método, instante RFC 3339 UTC.
    pub created_at: DateTime<Utc>,
    /// Snowflake do método MFA (string decimal), usado para removê-lo.
    pub id: String,
    /// `true` se o enrollment foi confirmado.
    pub is_verified: bool,
    /// Nome amigável dado pelo usuário (pode ser vazio).
    pub name: String,
}

/// Request body for `POST /v1/auth/mfa/verify`.
///
/// Completes the MFA challenge initiated by a login that returned `mfa_required: true`.
/// Both fields are required: the challenge token scopes the verification to the correct
/// pending session, and the TOTP code proves possession of the authenticator device.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VerifyMfaBody {
    /// Short-lived, single-use challenge token received in the `mfa_challenge_token` field
    /// of the `200 OK` login response when `mfa_required: true`. It binds this verification
    /// to the specific pending authentication session in `auth` - clients must not reuse
    /// or store this token beyond the immediate MFA step.
    pub mfa_challenge_token: Secret,
    /// Campo `totp_code`.
    pub totp_code: Secret,
}

impl VerifyMfaBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(mfa_challenge_token: impl Into<Secret>, totp_code: impl Into<Secret>) -> Self {
        Self {
            mfa_challenge_token: mfa_challenge_token.into(),
            totp_code: totp_code.into(),
        }
    }
}

/// Início do cadastro do WhatsApp como fator
/// (`POST /v1/auth/mfa/enroll-whatsapp`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WhatsappMfaEnrollResponse {
    /// Desafio do cadastro, a reenviar em `confirm-whatsapp`. Uso único.
    pub challenge_token: Secret,
    /// Validade do código em segundos.
    #[serde(with = "crate::wire::exact")]
    pub expires_in: i64,
    /// Número que recebe o código, mascarado (ex.: `+55 *********89`).
    pub phone_masked: String,
}
