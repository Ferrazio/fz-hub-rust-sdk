//! Rotas do módulo `mfa`.
// Gerado por scripts/generate.ts. Não edite.

use super::{
    ActivateTotpBody, ConfirmTotpBody, ConfirmWhatsappMfaBody, EnrollTotpBody,
    FinishMfaPasskeyBody, MfaChallengeBody, MfaChallengeTokenBody, MfaChannelResponse,
    MfaMethodsResponse, PasskeyAuthenticationBeginResponse, RecoveryCodesResponse,
    SecurityOverviewResponse, SessionIssuedResponse, TotpEnrollResponse, VerifyMfaBody,
    WhatsappMfaEnrollResponse,
};
use crate::{Call, Ferrazio};
use reqwest::Method;

/// Rotas de `mfa`. Acesso: `fz.mfa()`.
#[derive(Debug, Clone)]
pub struct Mfa(pub(crate) Ferrazio);

impl Mfa {
    /// `POST /v1/auth/mfa/activate-totp` - authenticated route (Bearer token required).
    ///
    /// Activates a TOTP enrollment that was already confirmed via `confirm_totp`. This
    /// is the deferred second step of the split 2FA flow: it is called when the user
    /// confirms they have saved the recovery codes. After a successful call, MFA is
    /// active for the account - all future logins will require a TOTP code.
    ///
    /// # Security note
    ///
    /// Splitting confirmation from activation lets the client guarantee the user has
    /// stored the recovery codes before MFA becomes mandatory, avoiding lockouts.
    ///
    /// Respostas:
    /// - `200 OK` - `{}`
    /// - `400` - nenhum enrollment pendente para o `mfa_id`
    /// - `401` - sessão inválida ou expirada
    /// - `503` - `auth` indisponível
    ///
    /// Rota: `POST /v1/auth/mfa/activate-totp`
    #[inline]
    pub fn activate_totp(&self, body: &ActivateTotpBody) -> Call<()> {
        let mut call = Call::empty(&self.0, Method::POST, "/v1/auth/mfa/activate-totp", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/auth/mfa/passkey/begin`: rota pública, passkey como segundo fator.
    ///
    /// Começa a cerimônia só com as passkeys da conta do desafio, presa ao token
    /// de etapa: a asserção não serve a outro desafio.
    ///
    /// Rota: `POST /v1/auth/mfa/passkey/begin` (pública)
    #[inline]
    pub fn begin_mfa_passkey(
        &self,
        body: &MfaChallengeTokenBody,
    ) -> Call<PasskeyAuthenticationBeginResponse> {
        let mut call =
            Call::json(&self.0, Method::POST, "/v1/auth/mfa/passkey/begin", &[]).public();
        call.set_json(body);
        call
    }

    /// `POST /v1/auth/mfa/confirm-totp` - authenticated route (Bearer token required).
    ///
    /// Confirms TOTP enrollment by verifying the first code produced by the authenticator app.
    /// After a successful call, MFA is permanently active for the account - all future logins
    /// will require a TOTP code.
    ///
    /// # Security note
    ///
    /// The confirmation step ensures the user has correctly imported the secret into their
    /// authenticator before MFA is activated. Skipping it would risk locking users out if
    /// they scan the QR code incorrectly or dismiss the setup flow prematurely.
    ///
    /// Respostas:
    /// - `200 OK` - `{ recovery_codes }`
    /// - `400`: JSON malformado
    /// - `401` - sessão inválida ou expirada
    /// - `412`: nenhum enrollment de TOTP pendente
    /// - `422`: código TOTP inválido ou vazio
    /// - `503` - `auth` indisponível
    ///
    /// Rota: `POST /v1/auth/mfa/confirm-totp`
    #[inline]
    pub fn confirm_totp(&self, body: &ConfirmTotpBody) -> Call<RecoveryCodesResponse> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/auth/mfa/confirm-totp", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/auth/mfa/confirm-whatsapp`: confere o código do cadastro e ativa
    /// o WhatsApp como fator. Código errado gasta o desafio: a tela pede
    /// outro código.
    ///
    /// # Errors
    /// - `401`: sessão inválida ou expirada.
    /// - `409`: o método já está ativo (`mfa_whatsapp_active`).
    /// - `422`: código inválido, vencido ou de outro desafio.
    /// - `428`: a sessão precisa confirmar o segundo fator antes (`step_up_required`).
    /// - `503`: `iam` indisponível.
    ///
    /// Rota: `POST /v1/auth/mfa/confirm-whatsapp`
    #[inline]
    pub fn confirm_whatsapp_mfa(&self, body: &ConfirmWhatsappMfaBody) -> Call<()> {
        let mut call = Call::empty(&self.0, Method::POST, "/v1/auth/mfa/confirm-whatsapp", &[]);
        call.set_json(body);
        call
    }

    /// `DELETE /v1/auth/passkeys/{passkey_id}` - authenticated route; removes a passkey.
    ///
    /// Idempotente: remover uma passkey inexistente também retorna sucesso.
    ///
    /// # Errors
    /// - `401`: sessão inválida/expirada.
    /// - `503`: `iam` indisponível.
    ///
    /// - `passkey_id`: ID da passkey (WebAuthn) a remover
    ///
    /// Rota: `DELETE /v1/auth/passkeys/{passkey_id}`
    #[inline]
    pub fn delete_passkey(&self, passkey_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/auth/passkeys/{passkey_id}",
            &[&passkey_id],
        )
    }

    /// `DELETE /v1/auth/mfa/{mfa_id}` - rota autenticada; remove (soft) um método MFA.
    ///
    /// Idempotente: remover um método inexistente também retorna sucesso.
    ///
    /// # Errors
    /// - `401`: sessão inválida/expirada.
    /// - `503`: `iam` indisponível.
    ///
    /// - `mfa_id`: ID do método MFA (TOTP) a remover
    ///
    /// Rota: `DELETE /v1/auth/mfa/{mfa_id}`
    #[inline]
    pub fn disable_mfa_method(&self, mfa_id: &str) -> Call<()> {
        Call::empty(&self.0, Method::DELETE, "/v1/auth/mfa/{mfa_id}", &[&mfa_id])
    }

    /// `POST /v1/auth/mfa/enroll-totp` - authenticated route (Bearer token required).
    ///
    /// Initiates TOTP enrollment for the authenticated user. Returns the base32-encoded
    /// secret and an `otpauth://` URI. The client should render the URI as a QR code
    /// that the user scans with their authenticator app.
    ///
    /// # Flow
    ///
    /// Respostas:
    /// - `200 OK` - `{ totp_secret, totp_uri, mfa_id }`
    /// - `401` - sessão inválida ou expirada
    /// - `503` - `auth` indisponível
    ///
    /// Rota: `POST /v1/auth/mfa/enroll-totp`
    #[inline]
    pub fn enroll_totp(&self, body: &EnrollTotpBody) -> Call<TotpEnrollResponse> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/auth/mfa/enroll-totp", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/auth/mfa/enroll-whatsapp`: começa o cadastro do WhatsApp como
    /// fator.
    ///
    /// O `iam` usa o WhatsApp da conta, o mesmo dos avisos de entrada, e manda
    /// um código de seis dígitos para ele, com cópia no e-mail principal.
    ///
    /// # Errors
    /// - `401`: sessão inválida ou expirada.
    /// - `409`: o método já está ativo (`mfa_whatsapp_active`).
    /// - `412`: a conta não tem WhatsApp cadastrado (`whatsapp_phone_missing`).
    /// - `428`: a sessão precisa confirmar o segundo fator antes (`step_up_required`).
    /// - `503`: `iam` indisponível.
    ///
    /// Rota: `POST /v1/auth/mfa/enroll-whatsapp`
    #[inline]
    pub fn enroll_whatsapp_mfa(&self) -> Call<WhatsappMfaEnrollResponse> {
        Call::json(&self.0, Method::POST, "/v1/auth/mfa/enroll-whatsapp", &[])
    }

    /// `POST /v1/auth/mfa/passkey/finish`: rota pública, conclui a passkey do 2FA.
    ///
    /// Confere a asserção contra a cerimônia do mesmo desafio e emite a sessão
    /// completa, com o cookie `fz_session`, igual ao `/v1/auth/mfa/verify`.
    /// Asserção recusada conta como tentativa errada do desafio.
    ///
    /// Rota: `POST /v1/auth/mfa/passkey/finish` (pública)
    #[inline]
    pub fn finish_mfa_passkey(&self, body: &FinishMfaPasskeyBody) -> Call<SessionIssuedResponse> {
        let mut call =
            Call::json(&self.0, Method::POST, "/v1/auth/mfa/passkey/finish", &[]).public();
        call.set_json(body);
        call
    }

    /// `POST /v1/auth/mfa/recovery-codes` - rota autenticada; gera um lote novo.
    ///
    /// Substitui o conjunto inteiro de recovery codes do usuário e devolve os novos
    /// **em claro, uma única vez**: o `iam` guarda só o hash. A ativação do 2FA
    /// entrega um lote de 8; gasto ou perdido o lote, esta é a forma de voltar a
    /// ter uma saída sem depender do autenticador.
    ///
    /// # Errors
    /// - `401`: sessão inválida/expirada.
    /// - `503`: `iam` indisponível.
    ///
    /// Rota: `POST /v1/auth/mfa/recovery-codes`
    #[inline]
    pub fn generate_recovery_codes(&self) -> Call<RecoveryCodesResponse> {
        Call::json(&self.0, Method::POST, "/v1/auth/mfa/recovery-codes", &[])
    }

    /// `GET /v1/auth/mfa` - rota autenticada; visão geral de segurança da conta.
    ///
    /// Retorna os métodos TOTP cadastrados (id, nome, data, verificado), o email e
    /// o telefone principais **mascarados**, as passkeys e as contas de terceiro
    /// vinculadas (`oauth_identities`: `id`, `provider`, `account_label`,
    /// `created_at`; nunca token do provider).
    ///
    /// # Errors
    /// - `401`: sessão inválida/expirada.
    /// - `503`: `iam` indisponível.
    ///
    /// Rota: `GET /v1/auth/mfa`
    #[inline]
    pub fn get_security_overview(&self) -> Call<SecurityOverviewResponse> {
        Call::json(&self.0, Method::GET, "/v1/auth/mfa", &[])
    }

    /// `POST /v1/auth/mfa/challenge`: rota pública, troca o canal do desafio.
    ///
    /// `whatsapp` manda um código novo e o anterior deixa de valer (só o código do
    /// canal escolhido vale); `totp` passa a esperar o aplicativo. O limite de
    /// envios e o prazo são os do desafio, e as tentativas erradas somam entre
    /// os canais.
    ///
    /// Rota: `POST /v1/auth/mfa/challenge` (pública)
    #[inline]
    pub fn issue_mfa_challenge(&self, body: &MfaChallengeBody) -> Call<MfaChannelResponse> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/auth/mfa/challenge", &[]).public();
        call.set_json(body);
        call
    }

    /// `POST /v1/auth/mfa/methods`: rota pública, "Tentar de outra forma" no 2FA.
    ///
    /// Lista os métodos ativos da conta do desafio, com o destino mascarado, sem
    /// consumir o desafio. Só abre com o token de etapa do login.
    ///
    /// Rota: `POST /v1/auth/mfa/methods` (pública)
    #[inline]
    pub fn list_mfa_methods(&self, body: &MfaChallengeTokenBody) -> Call<MfaMethodsResponse> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/auth/mfa/methods", &[]).public();
        call.set_json(body);
        call
    }

    /// `POST /v1/auth/mfa/verify` - public route; verifies the TOTP code and issues a full session.
    ///
    /// Called after a login that returned `mfa_required: true`. The challenge token is consumed
    /// on the first successful call (single-use): subsequent attempts with the same token return
    /// `401`. On success the returned session has `mfa_passed: true`.
    ///
    /// # Flow
    ///
    /// 1. Client submits `mfa_challenge_token` (from the login `200 OK`) + current TOTP code.
    /// 2. `auth` validates the challenge token and the TOTP code.
    /// 3. On success, `auth` promotes the pending session to a full session and returns the
    ///  permanent opaque session token.
    /// 4.
    ///
    /// Respostas:
    /// - `200 OK`: `{ token, user_id, tenant_id, expires_in }`
    /// - `400`: body inválido / código TOTP inválido
    /// - `401`: challenge token expirado ou inválido
    /// - `503`: `auth` indisponível
    ///
    /// Rota: `POST /v1/auth/mfa/verify` (pública)
    #[inline]
    pub fn verify_mfa(&self, body: &VerifyMfaBody) -> Call<SessionIssuedResponse> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/auth/mfa/verify", &[]).public();
        call.set_json(body);
        call
    }
}
